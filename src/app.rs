use crate::backend::{
    BatchRequest, CompressMode, FileProcessResult, IconGenRequest, IconGenResult, IconGenTarget,
    ProgressEvent, cancel_set, generate_icons, process_batch, scan_dir_images,
};
use crate::update::{self, UpdateInfo};
use crate::utils::snap_quality_60_100;
use futures::{channel::mpsc, stream::StreamExt};
use gpui::{AppContext as _, Context, Entity, SharedString, Subscription, Timer, Window};
use gpui_component::{
    IndexPath,
    dropdown::{DropdownEvent, DropdownState},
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
    Webp,
    Resize,
    IconGen,
}

impl ModeKey {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            ModeKey::Png => "png",
            ModeKey::Jpeg => "jpeg",
            ModeKey::Webp => "webp",
            ModeKey::Resize => "resize",
            ModeKey::IconGen => "icon-gen",
        }
    }

    pub(crate) fn title(self) -> &'static str {
        match self {
            ModeKey::Png => "PNG 无损压缩",
            ModeKey::Jpeg => "JPG 压缩",
            ModeKey::Webp => "转为 WebP",
            ModeKey::Resize => "等比缩放",
            ModeKey::IconGen => "图标生成",
        }
    }

    pub(crate) fn desc(self) -> &'static str {
        match self {
            ModeKey::Png => "oxipng 优化，画质不变",
            ModeKey::Jpeg => "可调质量，仅 jpg/jpeg",
            ModeKey::Webp => "多格式解码输出 WebP",
            ModeKey::Resize => "只缩小不放大",
            ModeKey::IconGen => "从 PNG 生成多尺寸图标",
        }
    }

    pub(crate) fn icon(self) -> &'static str {
        match self {
            ModeKey::Png => "icons/bolt.svg",
            ModeKey::Jpeg => "icons/image.svg",
            ModeKey::Webp => "icons/webp.svg",
            ModeKey::Resize => "icons/resize.svg",
            ModeKey::IconGen => "icons/icon-gen.svg",
        }
    }

    /// 由配置文件中保存的标识恢复模式。
    pub(crate) fn parse(value: &str) -> ModeKey {
        match value {
            "jpeg" => ModeKey::Jpeg,
            "webp" => ModeKey::Webp,
            "resize" => ModeKey::Resize,
            "icon-gen" => ModeKey::IconGen,
            _ => ModeKey::Png,
        }
    }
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
    Default,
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
    pub(crate) webp_quality: u8,
    pub(crate) webp_lossless: bool,
    pub(crate) resize_width: u32,
    pub(crate) resize_height: u32,
    pub(crate) resize_w_input: Entity<InputState>,
    pub(crate) resize_h_input: Entity<InputState>,
    pub(crate) png_slider: Entity<SliderState>,
    pub(crate) jpeg_slider: Entity<SliderState>,
    pub(crate) webp_slider: Entity<SliderState>,
    pub(crate) completed: usize,
    pub(crate) total: usize,
    pub(crate) file_status: HashMap<String, FileStatus>,
    pub(crate) file_info: HashMap<String, FileInfo>,
    pub(crate) results: Vec<FileProcessResult>,

    pub(crate) icon_source: Option<String>,
    pub(crate) icon_source_size: Option<u64>,
    pub(crate) icon_output_dir: Option<String>,
    pub(crate) icon_target: IconGenTarget,
    pub(crate) icon_target_dropdown: Entity<DropdownState<Vec<SharedString>>>,
    pub(crate) icon_results: Vec<IconGenResult>,
    pub(crate) is_generating: bool,

    pub(crate) show_confirm: bool,
    pub(crate) confirm_message: String,
    pub(crate) show_settings: bool,
    pub(crate) update_state: UpdateState,
    pub(crate) toast: Option<ToastState>,
    toast_seq: u64,

    _subscriptions: Vec<Subscription>,
}

impl ImageToolApp {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let config = crate::config::load();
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
        let webp_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(40.0)
                .step(5.0)
                .default_value((snap_quality_60_100(config.webp_quality) as i32 - 60) as f32)
        });

        let target_items: Vec<SharedString> = IconGenTarget::ALL
            .iter()
            .map(|target| SharedString::from(target.label()))
            .collect();
        let icon_target_dropdown =
            cx.new(|cx| DropdownState::new(target_items, Some(IndexPath::new(0)), window, cx));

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
            cx.subscribe(&webp_slider, |this, _, event: &SliderEvent, cx| {
                let SliderEvent::Change(value) = event;
                this.webp_quality =
                    snap_quality_60_100((value.end().round() as i32 + 60).clamp(60, 100) as u8);
                this.persist();
                cx.notify();
            }),
        );

        subscriptions.push(cx.subscribe(
            &icon_target_dropdown,
            |this, _, event: &DropdownEvent<Vec<SharedString>>, cx| {
                if let DropdownEvent::Confirm(Some(value)) = event {
                    this.icon_target = IconGenTarget::from_label(value.as_ref());
                    cx.notify();
                }
            },
        ));

        Self {
            mode: ModeKey::parse(&config.mode),
            paths: Vec::new(),
            output_dir: config.output_dir.clone(),
            status_text: "就绪".to_string(),
            is_processing: false,
            is_stopping: false,
            rename: config.rename,
            png_level: config.png_level.clamp(1, 6),
            jpeg_quality: snap_quality_60_100(config.jpeg_quality),
            webp_quality: snap_quality_60_100(config.webp_quality),
            webp_lossless: config.webp_lossless,
            resize_width: 1920,
            resize_height: 0,
            resize_w_input,
            resize_h_input,
            png_slider,
            jpeg_slider,
            webp_slider,
            completed: 0,
            total: 0,
            file_status: HashMap::new(),
            file_info: HashMap::new(),
            results: Vec::new(),
            icon_source: None,
            icon_source_size: None,
            icon_output_dir: None,
            icon_target: IconGenTarget::Web,
            icon_target_dropdown,
            icon_results: Vec::new(),
            is_generating: false,
            show_confirm: false,
            confirm_message: String::new(),
            show_settings: false,
            update_state: UpdateState::Idle,
            toast: None,
            toast_seq: 0,
            _subscriptions: subscriptions,
        }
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
            webp_quality: self.webp_quality,
            webp_lossless: self.webp_lossless,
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

    pub(crate) fn clear_all(&mut self, cx: &mut Context<Self>) {
        self.paths.clear();
        self.output_dir = None;
        self.file_status.clear();
        self.file_info.clear();
        self.results.clear();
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
            ModeKey::Webp => CompressMode::Webp {
                quality: snap_quality_60_100(self.webp_quality),
                lossless: self.webp_lossless,
            },
            ModeKey::Resize => CompressMode::Resize {
                width: self.resize_width,
                height: self.resize_height,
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
        self.start_processing(cx);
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

        self.is_processing = true;
        self.is_stopping = false;
        self.completed = 0;
        self.total = self.paths.len();
        self.results.clear();
        self.file_status.clear();
        for path in &self.paths {
            self.file_status.insert(path.clone(), FileStatus::Pending);
            let info = self.file_info.entry(path.clone()).or_default();
            info.target_size = None;
            info.target_name = None;
            info.error = None;
        }
        self.status_text = format!("处理中… 0 / {}", self.paths.len());
        self.persist();
        cx.notify();

        let request = BatchRequest {
            paths: self.paths.clone(),
            output_dir: self.output_dir.clone(),
            mode: self.build_mode(),
            rename: self.rename,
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

            if let Some(entity) = weak.upgrade() {
                let _ = async_cx.update_entity(&entity, |app, cx| {
                    app.is_processing = false;
                    app.is_stopping = false;
                    app.results = results;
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
                                app.show_toast(
                                    format!("发现新版本 v{}", info.version),
                                    ToastKind::Default,
                                    cx,
                                );
                                app.update_state = UpdateState::Available(info);
                            }
                            Ok(None) => {
                                app.update_state = UpdateState::UpToDate;
                                app.show_toast(
                                    format!("已是最新版本（v{}）", ImageToolApp::version()),
                                    ToastKind::Success,
                                    cx,
                                );
                            }
                            Err(error) => {
                                app.update_state = UpdateState::Error(error.clone());
                                app.show_toast(
                                    format!("检查更新失败：{error}"),
                                    ToastKind::Error,
                                    cx,
                                );
                            }
                        }
                        cx.notify();
                    });
                }
            }
        })
        .detach();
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
