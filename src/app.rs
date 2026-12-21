use crate::backend::{
    BatchRequest, CompressMode, ConvertFormat, FileProcessResult, IconGenRequest, IconGenResult,
    IconGenTarget, ProgressEvent, ScaleMode, cancel_set, generate_icons, process_batch,
    scan_dir_images,
};
use crate::update::{self, UpdateInfo};
use crate::utils::snap_quality_60_100;
use futures::{channel::mpsc, stream::StreamExt};
use gpui::{AppContext as _, Context, Entity, Subscription, Timer, Window};
use gpui_component::{
    input::{InputEvent, InputState},
    slider::{SliderEvent, SliderState},
};
use regex::Regex;
use rfd::FileDialog;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ModeKey {
    Png,
    Jpeg,
    Convert,
    Resize,
    Scale,
    Crop,
    IconGen,
}

impl ModeKey {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            ModeKey::Png => "png",
            ModeKey::Jpeg => "jpeg",
            ModeKey::Convert => "convert",
            ModeKey::Resize => "resize",
            ModeKey::Scale => "scale",
            ModeKey::Crop => "crop",
            ModeKey::IconGen => "icon-gen",
        }
    }

    pub(crate) fn title(self) -> &'static str {
        match self {
            ModeKey::Png => "PNG 无损压缩",
            ModeKey::Jpeg => "JPG 压缩",
            ModeKey::Convert => "格式互转",
            ModeKey::Resize => "尺寸等比压缩",
            ModeKey::Scale => "图片缩放",
            ModeKey::Crop => "图片裁剪",
            ModeKey::IconGen => "图标生成",
        }
    }

    /// 该模式是否有参数设置（有则显示右侧参数面板，无则为左中布局）。
    pub(crate) fn has_params(self) -> bool {
        !matches!(self, ModeKey::Crop | ModeKey::IconGen)
    }

    /// 模式副标题：显示在中间内容区标题右侧的小字说明。
    pub(crate) fn desc(self) -> &'static str {
        match self {
            ModeKey::Png => "oxipng 优化，画质不变",
            ModeKey::Jpeg => "可调质量，仅 jpg/jpeg",
            ModeKey::Convert => "PNG / JPG / WebP 任意互转",
            ModeKey::Resize => "只缩小不放大",
            ModeKey::Scale => "等比 / 拉伸 / 百分比，可放大",
            ModeKey::Crop => "可视化选区裁剪单张图片",
            ModeKey::IconGen => "从 PNG 生成多尺寸图标",
        }
    }

    pub(crate) fn icon(self) -> &'static str {
        match self {
            ModeKey::Png => "icons/bolt.svg",
            ModeKey::Jpeg => "icons/image.svg",
            ModeKey::Convert => "icons/convert.svg",
            ModeKey::Resize => "icons/resize.svg",
            ModeKey::Scale => "icons/scale.svg",
            ModeKey::Crop => "icons/crop.svg",
            ModeKey::IconGen => "icons/icon-gen.svg",
        }
    }

    /// 由配置文件中保存的标识恢复模式。
    pub(crate) fn parse(value: &str) -> ModeKey {
        match value {
            "jpeg" => ModeKey::Jpeg,
            "webp" => ModeKey::Convert,
            "convert" => ModeKey::Convert,
            "resize" => ModeKey::Resize,
            "scale" => ModeKey::Scale,
            "crop" => ModeKey::Crop,
            "icon-gen" => ModeKey::IconGen,
            _ => ModeKey::Png,
        }
    }
}

/// 裁剪选区四角拖拽手柄。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CropHandle {
    NorthWest,
    NorthEast,
    SouthWest,
    SouthEast,
}

/// 确认弹窗确认后要执行的动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConfirmAction {
    StartProcessing,
    ClearAll,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileStatus {
    Pending,
    Processing,
    Success,
    Error,
}

impl FileStatus {
    pub(crate) fn label(self) -> &'static str {
        match self {
            FileStatus::Pending => "待处理",
            FileStatus::Processing => "处理中",
            FileStatus::Success => "成功",
            FileStatus::Error => "失败",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct FileInfo {
    pub(crate) source_size: Option<u64>,
    pub(crate) target_size: Option<u64>,
    pub(crate) target_name: Option<String>,
    /// 处理失败时的原因，供队列行内展示。
    pub(crate) error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToastKind {
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub(crate) struct ToastState {
    pub(crate) message: String,
    pub(crate) kind: ToastKind,
}

/// 设置弹窗内“软件更新”区域的状态。
#[derive(Debug, Clone)]
pub(crate) enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    Available(UpdateInfo),
    Downloading { written: u64, total: Option<u64> },
    Error(String),
}

enum UpdateEvent {
    Progress(u64, Option<u64>),
    Finished(Result<std::path::PathBuf, String>),
}

pub(crate) struct ImageToolApp {
    pub(crate) mode: ModeKey,
    pub(crate) paths: Vec<String>,
    pub(crate) output_dir: Option<String>,
    pub(crate) status_text: String,
    pub(crate) is_processing: bool,
    pub(crate) is_stopping: bool,
    pub(crate) rename: bool,
    pub(crate) png_level: u8,
    pub(crate) jpeg_quality: u8,
    pub(crate) convert_format: ConvertFormat,
    pub(crate) convert_quality: u8,
    pub(crate) convert_lossless: bool,
    pub(crate) strip_metadata: bool,
    pub(crate) convert_slider: Entity<SliderState>,
    pub(crate) scale_mode: ScaleMode,
    pub(crate) scale_width: u32,
    pub(crate) scale_height: u32,
    pub(crate) scale_percent: u32,
    pub(crate) scale_upscale: bool,
    pub(crate) scale_w_input: Entity<InputState>,
    pub(crate) scale_h_input: Entity<InputState>,
    pub(crate) scale_percent_input: Entity<InputState>,
    pub(crate) resize_width: u32,
    pub(crate) resize_height: u32,
    pub(crate) resize_w_input: Entity<InputState>,
    pub(crate) resize_h_input: Entity<InputState>,
    pub(crate) png_slider: Entity<SliderState>,
    pub(crate) jpeg_slider: Entity<SliderState>,
    pub(crate) completed: usize,
    pub(crate) total: usize,
    pub(crate) file_status: HashMap<String, FileStatus>,
    pub(crate) file_info: HashMap<String, FileInfo>,
    pub(crate) results: Vec<FileProcessResult>,
    /// 最近一次批处理的汇总：原大小、输出大小、成功数。
    pub(crate) last_summary: Option<(u64, u64, usize)>,

    /// 裁剪页面状态：源文件、原图尺寸、输出目录、选区（原图坐标 x/y/w/h）、拖拽起点。
    pub(crate) crop_source: Option<String>,
    pub(crate) crop_source_w: u32,
    pub(crate) crop_source_h: u32,
    pub(crate) crop_output_dir: Option<String>,
    pub(crate) crop_selection: Option<(u32, u32, u32, u32)>,
    pub(crate) crop_drag_start: Option<(f32, f32)>,
    pub(crate) crop_drag_handle: Option<CropHandle>,
    /// 拖角开始时锁定的选区边界 (left, top, right, bottom)，原图坐标。
    pub(crate) crop_handle_anchor: Option<(f32, f32, f32, f32)>,
    /// 拖拽整体移动选区：起点（原图坐标）。
    pub(crate) crop_move_start: Option<(f32, f32)>,
    /// 拖拽整体移动选区：起始时的选区 (x, y, w, h)。
    pub(crate) crop_move_anchor: Option<(u32, u32, u32, u32)>,
    pub(crate) crop_message: Option<String>,

    pub(crate) icon_source: Option<String>,
    pub(crate) icon_source_size: Option<u64>,
    pub(crate) icon_output_dir: Option<String>,
    pub(crate) icon_target: IconGenTarget,
    pub(crate) icon_target_open: bool,
    pub(crate) icon_results: Vec<IconGenResult>,
    pub(crate) is_generating: bool,

    pub(crate) show_confirm: bool,
    pub(crate) confirm_action: ConfirmAction,
    pub(crate) confirm_message: String,
    pub(crate) show_settings: bool,
    /// 发现新版本时弹出的更新确认框。
    pub(crate) show_update_dialog: bool,
    /// 弹窗打开时持有焦点，让 Esc/Enter 沿焦点路径派发到弹窗。
    pub(crate) dialog_focus: gpui::FocusHandle,
    /// 更新确认框独立的焦点句柄，避免与设置/确认弹窗争抢键盘事件。
    pub(crate) update_dialog_focus: gpui::FocusHandle,
    pub(crate) update_state: UpdateState,
    pub(crate) toast: Option<ToastState>,
    toast_seq: u64,

    _subscriptions: Vec<Subscription>,
}

impl ImageToolApp {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let config = crate::config::load();
        crate::ui::theme::set_dark(config.dark_mode);
        let digits = Regex::new(r"^\d{0,6}$").unwrap();
        let resize_w_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("1920")
                .pattern(digits.clone())
        });
        let resize_h_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("0")
                .pattern(digits.clone())
        });
        let scale_w_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(&config.scale_width.to_string())
                .pattern(digits.clone())
        });
        let scale_h_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(&config.scale_height.to_string())
                .pattern(digits.clone())
        });
        let scale_percent_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(&config.scale_percent.to_string())
                .pattern(digits.clone())
        });

        let png_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(5.0)
                .step(1.0)
                .default_value((config.png_level.clamp(1, 6) - 1) as f32)
        });
        let jpeg_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(40.0)
                .step(5.0)
                .default_value((snap_quality_60_100(config.jpeg_quality) as i32 - 60) as f32)
        });
        let convert_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(40.0)
                .step(5.0)
                .default_value((snap_quality_60_100(config.convert_quality) as i32 - 60) as f32)
        });

        let mut subscriptions = Vec::new();

        subscriptions.push(
            cx.subscribe(&resize_w_input, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.resize_width = this
                        .resize_w_input
                        .read(cx)
                        .value()
                        .trim()
                        .parse()
                        .unwrap_or(0);
                    cx.notify();
                }
            }),
        );
        subscriptions.push(
            cx.subscribe(&resize_h_input, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.resize_height = this
                        .resize_h_input
                        .read(cx)
                        .value()
                        .trim()
                        .parse()
                        .unwrap_or(0);
                    cx.notify();
                }
            }),
        );

        for (input, field) in [
            (&scale_w_input, 0u8),
            (&scale_h_input, 1),
            (&scale_percent_input, 2),
        ] {
            let input = input.clone();
            subscriptions.push(cx.subscribe(&input, move |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = this
                        .scale_w_input
                        .read(cx)
                        .value()
                        .trim()
                        .parse()
                        .unwrap_or(0);
                    let value = match field {
                        0 => value,
                        1 => this
                            .scale_h_input
                            .read(cx)
                            .value()
                            .trim()
                            .parse()
                            .unwrap_or(0),
                        _ => this
                            .scale_percent_input
                            .read(cx)
                            .value()
                            .trim()
                            .parse()
                            .unwrap_or(100),
                    };
                    match field {
                        0 => this.scale_width = value,
                        1 => this.scale_height = value,
                        _ => this.scale_percent = value,
                    }
                    this.persist();
                    cx.notify();
                }
            }));
        }

        subscriptions.push(
            cx.subscribe(&png_slider, |this, _, event: &SliderEvent, cx| {
                let SliderEvent::Change(value) = event;
                this.png_level = (value.end().round() as i32 + 1).clamp(1, 6) as u8;
                this.persist();
                cx.notify();
            }),
        );
        subscriptions.push(
            cx.subscribe(&jpeg_slider, |this, _, event: &SliderEvent, cx| {
                let SliderEvent::Change(value) = event;
                this.jpeg_quality =
                    snap_quality_60_100((value.end().round() as i32 + 60).clamp(60, 100) as u8);
                this.persist();
                cx.notify();
            }),
        );
        subscriptions.push(
            cx.subscribe(&convert_slider, |this, _, event: &SliderEvent, cx| {
                let SliderEvent::Change(value) = event;
                this.convert_quality =
                    snap_quality_60_100((value.end().round() as i32 + 60).clamp(60, 100) as u8);
                this.persist();
                cx.notify();
            }),
        );

        // 参数栏滑块按上一帧实测宽度绘制；启动后补一帧让其按真实宽度重绘。
        Self::settle_slider_layout(window, cx);

        let mut app = Self {
            mode: ModeKey::parse(&config.mode),
            paths: Vec::new(),
            output_dir: config.output_dir.clone(),
            status_text: "就绪".to_string(),
            is_processing: false,
            is_stopping: false,
            rename: config.rename,
            png_level: config.png_level.clamp(1, 6),
            jpeg_quality: snap_quality_60_100(config.jpeg_quality),
            convert_format: ConvertFormat::parse(&config.convert_format),
            convert_quality: snap_quality_60_100(config.convert_quality),
            convert_lossless: config.convert_lossless,
            strip_metadata: config.strip_metadata,
            convert_slider,
            scale_mode: ScaleMode::parse(&config.scale_mode),
            scale_width: config.scale_width,
            scale_height: config.scale_height,
            scale_percent: config.scale_percent,
            scale_upscale: config.scale_upscale,
            scale_w_input,
            scale_h_input,
            scale_percent_input,
            resize_width: 1920,
            resize_height: 0,
            resize_w_input,
            resize_h_input,
            png_slider,
            jpeg_slider,
            completed: 0,
            total: 0,
            file_status: HashMap::new(),
            file_info: HashMap::new(),
            results: Vec::new(),
            last_summary: None,
            crop_source: None,
            crop_source_w: 0,
            crop_source_h: 0,
            crop_output_dir: None,
            crop_selection: None,
            crop_drag_start: None,
            crop_drag_handle: None,
            crop_handle_anchor: None,
            crop_move_start: None,
            crop_move_anchor: None,
            crop_message: None,
            icon_source: None,
            icon_source_size: None,
            icon_output_dir: None,
            icon_target: IconGenTarget::Web,
            icon_target_open: false,
            icon_results: Vec::new(),
            is_generating: false,
            show_confirm: false,
            confirm_action: ConfirmAction::StartProcessing,
            confirm_message: String::new(),
            show_settings: false,
            show_update_dialog: false,
            dialog_focus: cx.focus_handle(),
            update_dialog_focus: cx.focus_handle(),
            update_state: UpdateState::Idle,
            toast: None,
            toast_seq: 0,
            _subscriptions: subscriptions,
        };

        // 启动时静默检查更新：发现新版本会自动弹出更新提示。
        app.check_update_on_startup(cx);
        app
    }

    /// 参数栏滑块组件按上一帧实测宽度绘制，首次挂载时首帧宽度为 0，会短暂画错。
    /// 这里跨两帧安排一次重绘：第一帧完成布局测量，第二帧开始前触发刷新，使滑块立即绘制到正确位置。
    pub(crate) fn settle_slider_layout(window: &mut Window, cx: &mut Context<Self>) {
        let entity_id = cx.entity_id();
        cx.on_next_frame(window, move |_, window, _| {
            window.on_next_frame(move |_, cx| cx.notify(entity_id));
        });
    }

    pub(crate) fn version() -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    /// 把当前参数写入本地配置；写入失败时静默忽略，不影响使用。
    pub(crate) fn persist(&self) {
        crate::config::save(&crate::config::AppConfig {
            mode: self.mode.as_str().to_string(),
            png_level: self.png_level,
            jpeg_quality: self.jpeg_quality,
            convert_format: self.convert_format.as_str().to_string(),
            convert_quality: self.convert_quality,
            convert_lossless: self.convert_lossless,
            scale_mode: self.scale_mode.as_str().to_string(),
            scale_width: self.scale_width,
            scale_height: self.scale_height,
            scale_percent: self.scale_percent,
            scale_upscale: self.scale_upscale,
            strip_metadata: self.strip_metadata,
            dark_mode: crate::ui::theme::is_dark(),
            rename: self.rename,
            output_dir: self.output_dir.clone(),
        });
    }

    fn ensure_file_info(&mut self, path: &str) {
        self.file_info
            .entry(path.to_string())
            .or_insert_with(|| FileInfo {
                source_size: fs::metadata(path).ok().map(|meta| meta.len()),
                ..Default::default()
            });
        self.file_status
            .entry(path.to_string())
            .or_insert(FileStatus::Pending);
    }

    pub(crate) fn add_paths(&mut self, new_paths: Vec<String>, cx: &mut Context<Self>) {
        let mut expanded = Vec::new();
        for path in new_paths {
            if Path::new(&path).is_dir() {
                expanded.extend(scan_dir_images(&path, self.mode.as_str()));
            } else {
                expanded.push(path);
            }
        }

        let mut added = 0;
        for path in expanded {
            if !self.paths.contains(&path) {
                self.paths.push(path.clone());
                self.ensure_file_info(&path);
                added += 1;
            }
        }

        if added > 0 {
            self.status_text = format!("已添加 {} 个文件", self.paths.len());
        }
        cx.notify();
    }

    pub(crate) fn pick_files(&mut self, cx: &mut Context<Self>) {
        if let Some(selected) = FileDialog::new()
            .add_filter(
                "图片",
                &["png", "jpg", "jpeg", "webp", "gif", "bmp", "tif", "tiff"],
            )
            .pick_files()
        {
            let paths = selected
                .into_iter()
                .map(|path| path.to_string_lossy().into_owned())
                .collect();
            self.add_paths(paths, cx);
        }
    }

    pub(crate) fn pick_folder(&mut self, cx: &mut Context<Self>) {
        if let Some(dir) = FileDialog::new().pick_folder() {
            let dir = dir.to_string_lossy().into_owned();
            self.status_text = "正在扫描文件夹…".to_string();
            cx.notify();
            let files = scan_dir_images(&dir, self.mode.as_str());
            if files.is_empty() {
                self.status_text = "该文件夹下没有找到符合当前模式的图片。".to_string();
                cx.notify();
            } else {
                let count = files.len();
                self.add_paths(files, cx);
                self.status_text = format!("已添加 {count} 个文件");
                cx.notify();
            }
        }
    }

    pub(crate) fn pick_output_dir(&mut self, cx: &mut Context<Self>) {
        if let Some(dir) = FileDialog::new().pick_folder() {
            self.output_dir = Some(dir.to_string_lossy().into_owned());
            self.persist();
            cx.notify();
        }
    }

    /// 清除已选输出目录，恢复为源文件所在目录。
    pub(crate) fn clear_output_dir(&mut self, cx: &mut Context<Self>) {
        if self.output_dir.take().is_some() {
            self.persist();
            self.show_toast("已恢复为源文件所在目录", ToastKind::Success, cx);
            cx.notify();
        }
    }

    /// 请求清空列表：列表非空时先弹确认。
    pub(crate) fn request_clear(&mut self, cx: &mut Context<Self>) {
        if self.paths.is_empty() {
            return;
        }
        self.confirm_action = ConfirmAction::ClearAll;
        self.confirm_message = format!("确定要清空当前 {} 个文件吗？", self.paths.len());
        self.show_confirm = true;
        cx.notify();
    }

    pub(crate) fn clear_all(&mut self, cx: &mut Context<Self>) {
        self.paths.clear();
        self.file_status.clear();
        self.file_info.clear();
        self.results.clear();
        self.last_summary = None;
        self.completed = 0;
        self.total = 0;
        self.status_text = "就绪".to_string();
        self.persist();
        cx.notify();
    }

    fn build_mode(&self) -> CompressMode {
        match self.mode {
            ModeKey::Png => CompressMode::PngLossless {
                level: self.png_level,
            },
            ModeKey::Jpeg => CompressMode::Jpeg {
                quality: snap_quality_60_100(self.jpeg_quality),
            },
            ModeKey::Convert => CompressMode::Convert {
                target: self.convert_format,
                quality: snap_quality_60_100(self.convert_quality),
                lossless: self.convert_lossless,
            },
            ModeKey::Resize => CompressMode::Resize {
                width: self.resize_width,
                height: self.resize_height,
            },
            ModeKey::Scale => CompressMode::Scale {
                mode: self.scale_mode,
                width: self.scale_width,
                height: self.scale_height,
                percent: self.scale_percent,
                upscale: self.scale_upscale,
            },
            ModeKey::Crop => CompressMode::Resize {
                width: 0,
                height: 0,
            },
            ModeKey::IconGen => CompressMode::Resize {
                width: 0,
                height: 0,
            },
        }
    }

    pub(crate) fn request_start(&mut self, cx: &mut Context<Self>) {
        if self.paths.is_empty() {
            self.show_toast("请先选择至少一张图片", ToastKind::Warning, cx);
            return;
        }

        if self.output_dir.is_none() {
            self.confirm_action = ConfirmAction::StartProcessing;
            self.confirm_message = if self.rename {
                "未选择输出目录：结果保存在源文件所在目录，文件名带模式后缀，不会覆盖原文件。是否继续？"
                    .to_string()
            } else {
                "未选择输出目录：结果会直接覆盖同名源文件，缩放还会替换原图尺寸且无法还原。是否继续？"
                    .to_string()
            };
            self.show_confirm = true;
            cx.notify();
            return;
        }

        self.start_processing(cx);
    }

    pub(crate) fn confirm_start(&mut self, cx: &mut Context<Self>) {
        self.show_confirm = false;
        match self.confirm_action {
            ConfirmAction::StartProcessing => self.start_processing(cx),
            ConfirmAction::ClearAll => self.clear_all(cx),
        }
    }

    pub(crate) fn cancel_confirm(&mut self, cx: &mut Context<Self>) {
        self.show_confirm = false;
        cx.notify();
    }

    fn start_processing(&mut self, cx: &mut Context<Self>) {
        if self.paths.is_empty() {
            self.show_toast("请先选择至少一张图片", ToastKind::Warning, cx);
            return;
        }
        self.run_batch(self.paths.clone(), true, cx);
    }

    /// 对指定路径执行一次批处理；全量处理与单文件重试共用。
    /// `reset_all` 为 true 时重置所有文件状态，false 时只更新目标路径。
    fn run_batch(&mut self, paths: Vec<String>, reset_all: bool, cx: &mut Context<Self>) {
        if paths.is_empty() {
            return;
        }
        if self.is_processing {
            self.show_toast("正在处理中，请稍候", ToastKind::Warning, cx);
            return;
        }

        self.is_processing = true;
        self.is_stopping = false;
        self.completed = 0;
        self.total = paths.len();
        if reset_all {
            self.results.clear();
            self.file_status.clear();
        }
        for path in &paths {
            self.file_status.insert(path.clone(), FileStatus::Pending);
            let info = self.file_info.entry(path.clone()).or_default();
            info.target_size = None;
            info.target_name = None;
            info.error = None;
        }
        self.status_text = format!("处理中… 0 / {}", paths.len());
        self.persist();
        cx.notify();

        let request = BatchRequest {
            paths,
            output_dir: self.output_dir.clone(),
            mode: self.build_mode(),
            rename: self.rename,
            strip_metadata: self.strip_metadata,
        };
        let total_files = request.paths.len();

        cx.spawn(async move |weak, async_cx| {
            let (tx, mut rx) = mpsc::unbounded::<ProgressEvent>();
            let join_handle = std::thread::spawn(move || {
                process_batch(request, |event| {
                    let _ = tx.unbounded_send(event);
                })
            });

            let mut last_notify = Instant::now();

            loop {
                let Some(event) = rx.next().await else {
                    break;
                };
                let mut batch = vec![event];
                while let Ok(next) = rx.try_recv() {
                    batch.push(next);
                }

                if let Some(entity) = weak.upgrade() {
                    let _ = async_cx.update_entity(&entity, |app, cx| {
                        for event in batch {
                            if let Some(result) = event.result {
                                app.completed += 1;
                                app.total = event.total;
                                app.status_text =
                                    format!("处理中… {} / {}", app.completed, event.total);

                                let info = app.file_info.entry(event.path.clone()).or_default();
                                if let Some(original) = result.original_bytes {
                                    info.source_size = Some(original);
                                }
                                if result.success {
                                    info.target_size = result.output_bytes;
                                    info.target_name = result
                                        .output_path
                                        .as_deref()
                                        .map(crate::utils::short_name);
                                    info.error = None;
                                } else {
                                    info.error = result.message.clone();
                                }
                                app.file_status.insert(
                                    event.path.clone(),
                                    if result.success {
                                        FileStatus::Success
                                    } else {
                                        FileStatus::Error
                                    },
                                );
                            } else {
                                app.file_status
                                    .insert(event.path.clone(), FileStatus::Processing);
                            }
                        }

                        if last_notify.elapsed() >= Duration::from_millis(40) {
                            last_notify = Instant::now();
                            cx.notify();
                        }
                    });
                }
            }

            let results = join_handle.join().expect("process_batch thread panicked");
            let success_count = results.iter().filter(|result| result.success).count();
            let done_count = results.len();
            let original_total: u64 = results
                .iter()
                .filter(|result| result.success)
                .filter_map(|result| result.original_bytes)
                .sum();
            let output_total: u64 = results
                .iter()
                .filter(|result| result.success)
                .filter_map(|result| result.output_bytes)
                .sum();

            if let Some(entity) = weak.upgrade() {
                let _ = async_cx.update_entity(&entity, |app, cx| {
                    app.is_processing = false;
                    app.is_stopping = false;
                    if reset_all {
                        app.last_summary = Some((original_total, output_total, success_count));
                        app.results = results;
                    } else {
                        // 单文件重试：合并结果，汇总按最新一次成功结果展示。
                        app.results
                            .retain(|item| !results.iter().any(|r| r.path == item.path));
                        app.results.extend(results);
                        if success_count > 0 {
                            app.last_summary = Some((original_total, output_total, success_count));
                        }
                    }
                    app.status_text = if done_count < total_files {
                        format!("已停止：已完成 {} / {}", success_count, total_files)
                    } else {
                        format!("完成：{} / {} 成功", success_count, total_files)
                    };
                    if done_count > 0 {
                        app.show_toast(
                            format!("处理完成：{} / {} 成功", success_count, done_count),
                            ToastKind::Success,
                            cx,
                        );
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    // ---- 交互式裁剪 ----

    pub(crate) fn pick_crop_source(&mut self, cx: &mut Context<Self>) {
        if let Some(selected) = FileDialog::new()
            .add_filter("图片", &["png", "jpg", "jpeg", "webp", "bmp"])
            .pick_file()
        {
            let path = selected.to_string_lossy().into_owned();
            let dims = image::open(&path)
                .map(|img| {
                    use image::GenericImageView;
                    img.dimensions()
                })
                .ok();
            self.crop_source = Some(path);
            if let Some((w, h)) = dims {
                self.crop_source_w = w;
                self.crop_source_h = h;
                self.crop_selection = Some((w / 10, h / 10, w * 4 / 5, h * 4 / 5));
            }
            self.crop_message = None;
            cx.notify();
        }
    }

    pub(crate) fn pick_crop_output_dir(&mut self, cx: &mut Context<Self>) {
        if let Some(dir) = FileDialog::new().pick_folder() {
            self.crop_output_dir = Some(dir.to_string_lossy().into_owned());
            cx.notify();
        }
    }

    /// 拖拽起点：把窗口坐标换算为原图坐标（调用方已换算好）。
    pub(crate) fn crop_drag_begin(&mut self, point: (f32, f32), cx: &mut Context<Self>) {
        self.crop_drag_start = Some(point);
        self.crop_drag_handle = None;
        cx.notify();
    }

    /// 四角手柄拖拽起点：记录手柄并锁定当前选区边界作为锚点。
    pub(crate) fn crop_handle_begin(&mut self, handle: CropHandle, cx: &mut Context<Self>) {
        self.crop_drag_handle = Some(handle);
        self.crop_drag_start = None;
        // 锁定拖拽开始时的选区边界，全程基于锚点计算，避免逐帧读取
        // 变化中的选区造成固定角漂移、选区跳动。
        self.crop_handle_anchor = self.crop_selection.map(|(x, y, w, h)| {
            (
                x as f32,
                y as f32,
                (x + w) as f32,
                (y + h) as f32,
            )
        });
        cx.notify();
    }

    /// 四角手柄拖拽更新：基于锁定的锚点固定对角点并调整选区。
    pub(crate) fn crop_handle_update(&mut self, current: (f32, f32), cx: &mut Context<Self>) {
        let Some(handle) = self.crop_drag_handle else {
            return;
        };
        let Some((left, top, right, bottom)) = self.crop_handle_anchor else {
            return;
        };
        let min = 1.0_f32;
        let src_w = self.crop_source_w as f32;
        let src_h = self.crop_source_h as f32;

        let (nx, ny, nw, nh) = match handle {
            CropHandle::NorthWest => {
                let nx = current.0.max(0.0).min(right - min);
                let ny = current.1.max(0.0).min(bottom - min);
                (nx, ny, right - nx, bottom - ny)
            }
            CropHandle::NorthEast => {
                let nr = current.0.max(left + min).min(src_w);
                let ny = current.1.max(0.0).min(bottom - min);
                (left, ny, nr - left, bottom - ny)
            }
            CropHandle::SouthWest => {
                let nx = current.0.max(0.0).min(right - min);
                let nb = current.1.max(top + min).min(src_h);
                (nx, top, right - nx, nb - top)
            }
            CropHandle::SouthEast => {
                let nr = current.0.max(left + min).min(src_w);
                let nb = current.1.max(top + min).min(src_h);
                (left, top, nr - left, nb - top)
            }
        };
        if nw >= min && nh >= min {
            self.crop_selection = Some((nx as u32, ny as u32, nw as u32, nh as u32));
        }
        cx.notify();
    }

    /// 整体移动选区拖拽起点：记录起点与起始选区。
    pub(crate) fn crop_move_begin(&mut self, point: (f32, f32), cx: &mut Context<Self>) {
        self.crop_move_start = Some(point);
        self.crop_move_anchor = self.crop_selection;
        // 移动模式下不应误用新建选区或拖角状态。
        self.crop_drag_start = None;
        self.crop_drag_handle = None;
        self.crop_handle_anchor = None;
        cx.notify();
    }

    /// 整体移动选区：选区尺寸不变，按拖拽位移平移，并限制在原图范围内。
    pub(crate) fn crop_move_update(&mut self, current: (f32, f32), cx: &mut Context<Self>) {
        let (Some(start), Some((x, y, w, h))) = (self.crop_move_start, self.crop_move_anchor) else {
            return;
        };
        let src_w = self.crop_source_w as f32;
        let src_h = self.crop_source_h as f32;
        let dx = current.0 - start.0;
        let dy = current.1 - start.1;
        // 平移后左上角限制在 [0, 原图尺寸 - 选区尺寸] 内，保证整块选区不出界。
        let nx = (x as f32 + dx).clamp(0.0, (src_w - w as f32).max(0.0));
        let ny = (y as f32 + dy).clamp(0.0, (src_h - h as f32).max(0.0));
        self.crop_selection = Some((nx as u32, ny as u32, w, h));
        cx.notify();
    }

    /// 拖拽更新：根据起点和当前点生成选区（原图坐标）。
    pub(crate) fn crop_drag_update(&mut self, current: (f32, f32), cx: &mut Context<Self>) {
        let Some((sx, sy)) = self.crop_drag_start else {
            return;
        };
        let x = sx.min(current.0).max(0.0);
        let y = sy.min(current.1).max(0.0);
        let w = (sx - current.0).abs().min(self.crop_source_w as f32 - x);
        let h = (sy - current.1).abs().min(self.crop_source_h as f32 - y);
        if w >= 1.0 && h >= 1.0 {
            self.crop_selection = Some((x as u32, y as u32, w as u32, h as u32));
        }
        cx.notify();
    }

    pub(crate) fn crop_drag_end(&mut self, cx: &mut Context<Self>) {
        self.crop_drag_start = None;
        self.crop_drag_handle = None;
        self.crop_handle_anchor = None;
        self.crop_move_start = None;
        self.crop_move_anchor = None;
        cx.notify();
    }

    pub(crate) fn start_crop(&mut self, cx: &mut Context<Self>) {
        let (Some(source), Some(output_dir), Some((x, y, w, h))) = (
            self.crop_source.clone(),
            self.crop_output_dir.clone(),
            self.crop_selection,
        ) else {
            self.crop_message = Some("请先选择图片、输出目录并框选区域".to_string());
            cx.notify();
            return;
        };
        let stem = Path::new(&source)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "image".to_string());
        let ext = Path::new(&source)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png");
        let output = Path::new(&output_dir)
            .join(format!("{stem}_crop.{ext}"))
            .to_string_lossy()
            .into_owned();

        match crate::backend::crop::crop_image(
            Path::new(&source),
            Path::new(&output),
            x,
            y,
            w,
            h,
        ) {
            Ok((original, result)) => {
                let saved = if original > 0 {
                    ((1.0 - result as f64 / original as f64) * 100.0).max(0.0)
                } else {
                    0.0
                };
                self.crop_message = Some(format!(
                    "已裁剪 {w}×{h} → {}（节省 {saved:.0}%）：{output}",
                    crate::utils::format_bytes_u64(result)
                ));
            }
            Err(error) => self.crop_message = Some(format!("裁剪失败：{error}")),
        }
        cx.notify();
    }

    /// 从队列移除单个文件。
    pub(crate) fn remove_path(&mut self, path: String, cx: &mut Context<Self>) {
        if self.is_processing {
            return;
        }
        self.paths.retain(|item| item != &path);
        self.file_status.remove(&path);
        self.file_info.remove(&path);
        self.results.retain(|result| result.path != path);
        self.status_text = format!("已移除 1 个文件，剩余 {} 个", self.paths.len());
        cx.notify();
    }

    /// 重试单个失败文件（仅处理该文件，不干扰其他队列项）。
    pub(crate) fn retry_path(&mut self, path: String, cx: &mut Context<Self>) {
        if self.is_processing {
            return;
        }
        let info = self.file_info.entry(path.clone()).or_default();
        info.error = None;
        self.file_status.insert(path.clone(), FileStatus::Pending);
        self.run_batch(vec![path], false, cx);
    }

    /// 打开输出目录（未指定时使用源文件的父目录）。
    pub(crate) fn open_output_dir(&self, cx: &mut Context<Self>) {
        let dir = self
            .output_dir
            .clone()
            .or_else(|| {
                self.results
                    .iter()
                    .find_map(|result| result.output_path.as_deref())
                    .and_then(|path| Path::new(path).parent().map(|p| p.to_string_lossy().into_owned()))
            })
            .or_else(|| {
                self.paths
                    .first()
                    .and_then(|path| Path::new(path).parent())
                    .map(|p| p.to_string_lossy().into_owned())
            });
        let Some(dir) = dir else {
            return;
        };
        #[cfg(windows)]
        let _ = std::process::Command::new("explorer").arg(&dir).spawn();
        #[cfg(target_os = "macos")]
        let _ = std::process::Command::new("open").arg(&dir).spawn();
        #[cfg(not(any(windows, target_os = "macos")))]
        let _ = std::process::Command::new("xdg-open").arg(&dir).spawn();
        let _ = cx;
    }

    /// 切换深浅主题并刷新 gpui-component 主题。
    pub(crate) fn set_dark_mode(&mut self, dark: bool, cx: &mut Context<Self>) {
        crate::ui::theme::set_dark(dark);
        crate::configure_theme(cx);
        self.persist();
        cx.notify();
    }

    pub(crate) fn stop_processing(&mut self, cx: &mut Context<Self>) {
        self.is_stopping = true;
        cancel_set();
        self.status_text = "正在停止…".to_string();
        cx.notify();
    }

    pub(crate) fn pick_icon_source(&mut self, cx: &mut Context<Self>) {
        if let Some(path) = FileDialog::new()
            .add_filter("PNG Image", &["png"])
            .pick_file()
        {
            let path = path.to_string_lossy().into_owned();
            self.icon_source_size = fs::metadata(&path).ok().map(|meta| meta.len());
            self.icon_source = Some(path);
            self.icon_results.clear();
            cx.notify();
        }
    }

    pub(crate) fn pick_icon_output_dir(&mut self, cx: &mut Context<Self>) {
        if let Some(dir) = FileDialog::new().pick_folder() {
            self.icon_output_dir = Some(dir.to_string_lossy().into_owned());
            cx.notify();
        }
    }

    pub(crate) fn start_icon_gen(&mut self, cx: &mut Context<Self>) {
        let Some(source) = self.icon_source.clone() else {
            self.show_toast("请先选择源图片", ToastKind::Warning, cx);
            return;
        };
        let Some(output) = self.icon_output_dir.clone() else {
            self.show_toast("请先选择输出目录", ToastKind::Warning, cx);
            return;
        };

        self.is_generating = true;
        self.icon_results.clear();
        self.status_text = "正在生成图标…".to_string();
        cx.notify();

        let request = IconGenRequest {
            input_path: source,
            output_dir: output,
            target: self.icon_target,
        };

        cx.spawn(async move |weak, async_cx| {
            let (tx, mut rx) = mpsc::unbounded::<Vec<IconGenResult>>();
            std::thread::spawn(move || {
                let results = match generate_icons(
                    Path::new(&request.input_path),
                    Path::new(&request.output_dir),
                    request.target,
                ) {
                    Ok(items) => items
                        .into_iter()
                        .map(|(filename, file_size)| IconGenResult {
                            filename,
                            success: true,
                            message: None,
                            file_size: Some(file_size),
                        })
                        .collect(),
                    Err(error) => vec![IconGenResult {
                        filename: String::new(),
                        success: false,
                        message: Some(error.to_string()),
                        file_size: None,
                    }],
                };
                let _ = tx.unbounded_send(results);
            });

            if let Some(results) = rx.next().await {
                if let Some(entity) = weak.upgrade() {
                    let _ = async_cx.update_entity(&entity, |app, cx| {
                        let success_count = results.iter().filter(|result| result.success).count();
                        let total = results.len();
                        app.icon_results = results;
                        app.is_generating = false;
                        app.status_text = if success_count == total {
                            format!("图标生成完成：{total} 个文件")
                        } else {
                            format!("图标生成：{success_count} / {total} 成功")
                        };
                        if success_count == total {
                            app.show_toast(
                                format!("成功生成 {success_count} 个图标"),
                                ToastKind::Success,
                                cx,
                            );
                        } else if success_count == 0 {
                            app.show_toast("图标生成失败", ToastKind::Error, cx);
                        } else {
                            app.show_toast(
                                format!("生成完成：{success_count}/{total} 成功"),
                                ToastKind::Warning,
                                cx,
                            );
                        }
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }

    pub(crate) fn check_update(&mut self, cx: &mut Context<Self>) {
        self.start_update_check(false, cx);
    }

    /// 启动时静默检查更新：只有发现新版本才弹出提示，网络失败不打扰用户。
    fn check_update_on_startup(&mut self, cx: &mut Context<Self>) {
        self.start_update_check(true, cx);
    }

    fn start_update_check(&mut self, silent: bool, cx: &mut Context<Self>) {
        if matches!(
            self.update_state,
            UpdateState::Checking | UpdateState::Downloading { .. }
        ) {
            return;
        }

        self.update_state = UpdateState::Checking;
        cx.notify();

        cx.spawn(async move |weak, async_cx| {
            let (tx, mut rx) = mpsc::unbounded::<Result<Option<UpdateInfo>, String>>();
            std::thread::spawn(move || {
                let _ = tx.unbounded_send(update::check(ImageToolApp::version()));
            });

            if let Some(result) = rx.next().await {
                if let Some(entity) = weak.upgrade() {
                    let _ = async_cx.update_entity(&entity, |app, cx| {
                        match result {
                            Ok(Some(info)) => {
                                app.update_state = UpdateState::Available(info);
                                app.show_update_dialog = true;
                                cx.notify();
                            }
                            Ok(None) => {
                                app.update_state = UpdateState::UpToDate;
                                if !silent {
                                    app.show_toast(
                                        format!("已是最新版本（v{}）", ImageToolApp::version()),
                                        ToastKind::Success,
                                        cx,
                                    );
                                }
                                cx.notify();
                            }
                            Err(error) => {
                                if silent {
                                    app.update_state = UpdateState::Idle;
                                } else {
                                    app.update_state = UpdateState::Error(error.clone());
                                    app.show_toast(
                                        format!("检查更新失败：{error}"),
                                        ToastKind::Error,
                                        cx,
                                    );
                                }
                                cx.notify();
                            }
                        }
                    });
                }
            }
        })
        .detach();
    }

    /// 关闭更新提示框；“稍后”只隐藏弹窗，新版本信息仍保留在设置页。
    pub(crate) fn dismiss_update_dialog(&mut self, cx: &mut Context<Self>) {
        if matches!(self.update_state, UpdateState::Downloading { .. }) {
            return;
        }
        self.show_update_dialog = false;
        if matches!(self.update_state, UpdateState::Error(_)) {
            self.update_state = UpdateState::Idle;
        }
        cx.notify();
    }

    /// 更新提示框内点击确认/回车：立即下载安装；非 Windows 平台改为打开下载页。
    pub(crate) fn confirm_update(&mut self, cx: &mut Context<Self>) {
        match &self.update_state {
            UpdateState::Available(info) => {
                if info.asset_url.is_none() {
                    self.show_update_dialog = false;
                }
                self.install_update(cx);
                cx.notify();
            }
            UpdateState::Error(_) => self.retry_check_update(cx),
            _ => {}
        }
    }

    /// 更新失败后重新检查一次，成功会再次弹出提示框。
    pub(crate) fn retry_check_update(&mut self, cx: &mut Context<Self>) {
        if matches!(self.update_state, UpdateState::Downloading { .. }) {
            return;
        }
        self.show_update_dialog = false;
        self.update_state = UpdateState::Idle;
        self.check_update(cx);
    }

    pub(crate) fn install_update(&mut self, cx: &mut Context<Self>) {
        let (asset_url, release_url) = match &self.update_state {
            UpdateState::Available(info) => (info.asset_url.clone(), info.release_url.clone()),
            _ => return,
        };

        let Some(url) = asset_url else {
            cx.open_url(&release_url);
            return;
        };

        self.update_state = UpdateState::Downloading {
            written: 0,
            total: None,
        };
        cx.notify();

        cx.spawn(async move |weak, async_cx| {
            let (tx, mut rx) = mpsc::unbounded::<UpdateEvent>();
            std::thread::spawn(move || {
                let progress_tx = tx.clone();
                let result = update::download_installer(&url, move |written, total| {
                    let _ = progress_tx.unbounded_send(UpdateEvent::Progress(written, total));
                });
                let _ = tx.unbounded_send(UpdateEvent::Finished(result));
            });

            while let Some(event) = rx.next().await {
                match event {
                    UpdateEvent::Progress(written, total) => {
                        if let Some(entity) = weak.upgrade() {
                            let _ = async_cx.update_entity(&entity, |app, cx| {
                                app.update_state = UpdateState::Downloading { written, total };
                                cx.notify();
                            });
                        }
                    }
                    UpdateEvent::Finished(result) => {
                        if let Some(entity) = weak.upgrade() {
                            let _ = async_cx.update_entity(&entity, |app, cx| {
                                match result {
                                    Ok(path) => match update::launch_installer(&path) {
                                        Ok(()) => cx.quit(),
                                        Err(error) => {
                                            app.update_state = UpdateState::Error(error.clone());
                                            app.show_toast(error, ToastKind::Error, cx);
                                        }
                                    },
                                    Err(error) => {
                                        app.update_state = UpdateState::Error(error.clone());
                                        app.show_toast(
                                            format!("下载更新失败：{error}"),
                                            ToastKind::Error,
                                            cx,
                                        );
                                    }
                                }
                                cx.notify();
                            });
                        }
                    }
                }
            }
        })
        .detach();
    }

    pub(crate) fn show_toast(
        &mut self,
        message: impl Into<String>,
        kind: ToastKind,
        cx: &mut Context<Self>,
    ) {
        self.toast_seq = self.toast_seq.wrapping_add(1);
        let seq = self.toast_seq;
        self.toast = Some(ToastState {
            message: message.into(),
            kind,
        });
        cx.notify();

        cx.spawn(async move |weak, async_cx| {
            Timer::after(Duration::from_millis(2500)).await;
            if let Some(entity) = weak.upgrade() {
                let _ = async_cx.update_entity(&entity, |app, cx| {
                    if app.toast_seq == seq {
                        app.toast = None;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }
}
