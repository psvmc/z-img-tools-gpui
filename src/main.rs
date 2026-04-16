mod backend;
mod number_input;

use backend::{
    cancel_set, process_batch, scan_dir_images, BatchRequest, CompressMode, ProgressEvent,
};
use futures::{channel::mpsc, stream::StreamExt};
use gpui::{
    div, prelude::*, px, relative, rgb, size, App, Application, Bounds, Context, Entity, KeyBinding,
    Render, Window, WindowBounds, WindowOptions,
};
use number_input::{NumericField, ResizeParent};
use rfd::FileDialog;
use std::collections::HashMap;
use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModeKey {
    Png,
    Jpeg,
    Webp,
    Resize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileStatus {
    Pending,
    Processing,
    Success,
    Error,
}

impl FileStatus {
    fn label(self) -> &'static str {
        match self {
            FileStatus::Pending => "待处理",
            FileStatus::Processing => "处理中",
            FileStatus::Success => "成功",
            FileStatus::Error => "失败",
        }
    }
}

impl ResizeParent for ImageToolApp {
    fn set_resize_width(&mut self, v: u32) {
        self.resize_width = v;
    }

    fn set_resize_height(&mut self, v: u32) {
        self.resize_height = v;
    }
}

impl ModeKey {
    fn as_str(self) -> &'static str {
        match self {
            ModeKey::Png => "png",
            ModeKey::Jpeg => "jpeg",
            ModeKey::Webp => "webp",
            ModeKey::Resize => "resize",
        }
    }
}

struct ImageToolApp {
    mode: ModeKey,
    paths: Vec<String>,
    output_dir: Option<String>,
    status_text: String,
    is_processing: bool,
    rename: bool,
    png_level: u8,
    jpeg_quality: u8,
    webp_quality: u8,
    webp_lossless: bool,
    resize_width: u32,
    resize_height: u32,
    resize_w_input: Entity<NumericField<ImageToolApp>>,
    resize_h_input: Entity<NumericField<ImageToolApp>>,
    completed: usize,
    total: usize,
    last_processed: Option<String>,
    file_status: HashMap<String, FileStatus>,
    /// 从磁盘读取；处理完成后可用结果中的值覆盖
    file_original_bytes: HashMap<String, Option<u64>>,
    /// 仅处理成功时写入输出文件大小
    file_output_bytes: HashMap<String, u64>,
    /// 源路径 → 输出文件完整路径（成功时由后端写入）
    file_output_paths: HashMap<String, String>,
}

impl ImageToolApp {
    fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let parent = cx.entity();
        let resize_w_input = cx.new(|cx| NumericField::new(parent.clone(), true, "1920", cx));
        let resize_h_input = cx.new(|cx| NumericField::new(parent.clone(), false, "0", cx));
        Self {
            mode: ModeKey::Png,
            paths: Vec::new(),
            output_dir: None,
            status_text: "就绪".to_string(),
            is_processing: false,
            rename: false,
            png_level: 3,
            jpeg_quality: snap_quality_60_100(90),
            webp_quality: snap_quality_60_100(90),
            webp_lossless: false,
            resize_width: 1920,
            resize_height: 0,
            resize_w_input,
            resize_h_input,
            completed: 0,
            total: 0,
            last_processed: None,
            file_status: HashMap::new(),
            file_original_bytes: HashMap::new(),
            file_output_bytes: HashMap::new(),
            file_output_paths: HashMap::new(),
        }
    }

    fn record_original_size(&mut self, path: &str) {
        let len = fs::metadata(path).ok().map(|m| m.len());
        self.file_original_bytes.insert(path.to_string(), len);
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
        }
    }

    fn pick_files(&mut self, cx: &mut Context<Self>) {
        if let Some(selected) = FileDialog::new()
            .add_filter(
                "图片",
                &["png", "jpg", "jpeg", "webp", "gif", "bmp", "tif", "tiff"],
            )
            .pick_files()
        {
            for path in selected {
                let p = path.to_string_lossy().into_owned();
                if !self.paths.contains(&p) {
                    self.record_original_size(&p);
                    self.paths.push(p);
                }
            }
            self.status_text = format!("已添加 {} 个文件", self.paths.len());
            cx.notify();
        }
    }

    fn pick_folder(&mut self, cx: &mut Context<Self>) {
        if let Some(dir) = FileDialog::new().pick_folder() {
            let dir_str = dir.to_string_lossy().into_owned();
            let files = scan_dir_images(&dir_str, self.mode.as_str());
            if files.is_empty() {
                self.status_text = "该文件夹下没有符合当前模式的图片".to_string();
            } else {
                for p in files {
                    if !self.paths.contains(&p) {
                        self.record_original_size(&p);
                        self.paths.push(p);
                    }
                }
                self.status_text = format!("已添加 {} 个文件", self.paths.len());
            }
            cx.notify();
        }
    }

    fn pick_output_dir(&mut self, cx: &mut Context<Self>) {
        if let Some(dir) = FileDialog::new().pick_folder() {
            self.output_dir = Some(dir.to_string_lossy().into_owned());
            cx.notify();
        }
    }

    fn clear_all(&mut self, cx: &mut Context<Self>) {
        self.paths.clear();
        self.output_dir = None;
        self.file_status.clear();
        self.file_original_bytes.clear();
        self.file_output_bytes.clear();
        self.file_output_paths.clear();
        self.completed = 0;
        self.total = 0;
        self.last_processed = None;
        self.status_text = "就绪".to_string();
        cx.notify();
    }

    fn start_processing(&mut self, cx: &mut Context<Self>) {
        if self.paths.is_empty() {
            self.status_text = "请先选择图片".to_string();
            cx.notify();
            return;
        }

        self.is_processing = true;
        self.completed = 0;
        self.total = self.paths.len();
        self.last_processed = None;
        self.file_status.clear();
        for p in &self.paths {
            self.file_status.insert(p.clone(), FileStatus::Pending);
        }
        self.status_text = format!("处理中... 0 / {}", self.paths.len());
        self.file_output_bytes.clear();
        self.file_output_paths.clear();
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

            while let Some(event) = rx.next().await {
                if let Some(entity) = weak.upgrade() {
                    let _ = async_cx.update_entity(&entity, |app, cx| {
                        if let Some(result) = event.result {
                            let done = event.index + 1;
                            app.completed = done;
                            app.total = event.total;
                            app.last_processed = Some(event.path.clone());
                            if let Some(ob) = result.original_bytes {
                                app.file_original_bytes
                                    .insert(event.path.clone(), Some(ob));
                            }
                            if result.success {
                                if let Some(nb) = result.output_bytes {
                                    app.file_output_bytes.insert(event.path.clone(), nb);
                                }
                                if let Some(out_path) = result.output_path {
                                    app.file_output_paths
                                        .insert(event.path.clone(), out_path);
                                }
                            }
                            app.file_status.insert(
                                event.path.clone(),
                                if result.success {
                                    FileStatus::Success
                                } else {
                                    FileStatus::Error
                                },
                            );
                            app.status_text =
                                format!("处理中... {} / {}", done, event.total);
                        } else {
                            app.file_status
                                .insert(event.path.clone(), FileStatus::Processing);
                        }
                        cx.notify();
                    });
                }
            }

            let results = join_handle.join().expect("process_batch thread panicked");
            let success_count = results.iter().filter(|r| r.success).count();
            let done_count = results.len();

            if let Some(entity) = weak.upgrade() {
                let _ = async_cx.update_entity(&entity, |app, cx| {
                    app.is_processing = false;
                    app.status_text = if done_count < total_files {
                        format!("已停止：已完成 {} / {}", success_count, total_files)
                    } else {
                        format!("完成：{} / {} 成功", success_count, total_files)
                    };
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn stop_processing(&mut self, cx: &mut Context<Self>) {
        cancel_set();
        self.status_text = "正在停止...".to_string();
        cx.notify();
    }

}

fn short_name(path: &str) -> String {
    path.replace('\\', "/")
        .split('/')
        .next_back()
        .unwrap_or(path)
        .to_string()
}

fn format_bytes_u64(v: u64) -> String {
    if v < 1024 {
        format!("{v} B")
    } else if v < 1024 * 1024 {
        format!("{:.1} KB", v as f64 / 1024.0)
    } else {
        format!("{:.2} MB", v as f64 / (1024.0 * 1024.0))
    }
}

/// 参考源项目 Sidebar.vue 中 PNG 等级说明
fn png_level_hint(level: u8) -> &'static str {
    match level.clamp(1, 6) {
        1 => "快速 — 速度最快，压缩率较低",
        2 => "较快 — 速度与压缩率平衡偏快",
        3 => "标准 — 默认平衡方案",
        4 => "较强 — 压缩率较高，速度稍慢",
        5 => "强力 — 高压缩率，耗时较长",
        _ => "极限 — 最高压缩率，耗时最长",
    }
}

const PNG_LEVEL_IDS: [&str; 6] = [
    "png_lvl_1", "png_lvl_2", "png_lvl_3", "png_lvl_4", "png_lvl_5", "png_lvl_6",
];

/// JPG/WebP 质量：60–100，步长 10
const QUALITY_STEPS: [u8; 5] = [60, 70, 80, 90, 100];

const JPEG_QUALITY_IDS: [&str; 5] = [
    "jpeg_q_60", "jpeg_q_70", "jpeg_q_80", "jpeg_q_90", "jpeg_q_100",
];

const WEBP_QUALITY_IDS: [&str; 5] = [
    "webp_q_60", "webp_q_70", "webp_q_80", "webp_q_90", "webp_q_100",
];

fn snap_quality_60_100(q: u8) -> u8 {
    let q = q.clamp(60, 100);
    let step = ((q - 60 + 5) / 10).min(4);
    60 + step * 10
}

fn set_jpeg_quality(this: &mut ImageToolApp, q: u8) {
    this.jpeg_quality = q;
}

fn set_webp_quality(this: &mut ImageToolApp, q: u8) {
    this.webp_quality = q;
}

/// 质量 60–100 分段点选（与 PNG 等级条同款交互）
fn quality_segments(
    current: u8,
    ids: [&'static str; 5],
    cx: &mut Context<ImageToolApp>,
    apply: fn(&mut ImageToolApp, u8),
) -> impl IntoElement {
    div()
        .flex()
        .w_full()
        .gap_1()
        .children(QUALITY_STEPS.iter().copied().enumerate().map(|(i, q)| {
            let active = q == current;
            div()
                .id(ids[i])
                .flex_1()
                .min_w(px(28.0))
                .py_1p5()
                .rounded_md()
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .font_weight(if active {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::MEDIUM
                })
                .text_color(if active {
                    rgb(0xffffff)
                } else {
                    rgb(0x6b7280)
                })
                .bg(if active {
                    rgb(0x6366f1)
                } else {
                    rgb(0xf0f2f8)
                })
                .child(format!("{q}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    apply(this, q);
                    cx.notify();
                }))
        }))
}

/// PNG 等级 1–6 分段点选，替代「等级 − / +」
fn png_level_segments(current: u8, cx: &mut Context<ImageToolApp>) -> impl IntoElement {
    div()
        .flex()
        .w_full()
        .gap_1()
        .children((1_u8..=6).map(|lv| {
            let active = lv == current;
            div()
                .id(PNG_LEVEL_IDS[(lv - 1) as usize])
                .flex_1()
                .min_w(px(28.0))
                .py_1p5()
                .rounded_md()
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .font_weight(if active {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::MEDIUM
                })
                .text_color(if active {
                    rgb(0xffffff)
                } else {
                    rgb(0x6b7280)
                })
                .bg(if active {
                    rgb(0x6366f1)
                } else {
                    rgb(0xf0f2f8)
                })
                .child(format!("{lv}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.png_level = lv;
                    cx.notify();
                }))
        }))
}

fn mode_radio_card(
    id: &'static str,
    icon: &'static str,
    title: &'static str,
    desc: &'static str,
    active: bool,
    cx: &mut Context<ImageToolApp>,
    on_click: impl Fn(&mut ImageToolApp, &mut Context<ImageToolApp>) + 'static,
) -> impl IntoElement {
    let border = if active {
        rgb(0x6366f1)
    } else {
        rgb(0xe8eaef)
    };
    let bg = if active { rgb(0xeef2ff) } else { rgb(0xffffff) };
    div()
        .id(id)
        .px_3()
        .py_1p5()
        .bg(bg)
        .rounded_md()
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .flex()
        .gap_3()
        .items_start()
        .child(
            div()
                .text_sm()
                .text_color(if active {
                    rgb(0x6366f1)
                } else {
                    rgb(0x8b90a5)
                })
                .child(icon),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(rgb(0x1a1d2e))
                        .child(title),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x8b90a5))
                        .child(desc),
                ),
        )
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
}

fn btn_primary(
    id: &'static str,
    label: &'static str,
    cx: &mut Context<ImageToolApp>,
    on_click: impl Fn(&mut ImageToolApp, &mut Context<ImageToolApp>) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px_3()
        .py_1p5()
        .bg(rgb(0x6366f1))
        .text_color(rgb(0xffffff))
        .rounded_md()
        .cursor_pointer()
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(label)
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
}

/// 实心青绿，与紫色主按钮区分
fn btn_teal_solid(
    id: &'static str,
    label: &'static str,
    cx: &mut Context<ImageToolApp>,
    on_click: impl Fn(&mut ImageToolApp, &mut Context<ImageToolApp>) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px_3()
        .py_1p5()
        .bg(rgb(0x0d9488))
        .text_color(rgb(0xffffff))
        .rounded_md()
        .cursor_pointer()
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(label)
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
}

/// 实心灰蓝，输出目录等次要操作
fn btn_slate_solid(
    id: &'static str,
    label: &'static str,
    cx: &mut Context<ImageToolApp>,
    on_click: impl Fn(&mut ImageToolApp, &mut Context<ImageToolApp>) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px_3()
        .py_1p5()
        .bg(rgb(0x64748b))
        .text_color(rgb(0xffffff))
        .rounded_md()
        .cursor_pointer()
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(label)
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
}

fn btn_danger_solid(
    id: &'static str,
    label: &'static str,
    cx: &mut Context<ImageToolApp>,
    on_click: impl Fn(&mut ImageToolApp, &mut Context<ImageToolApp>) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px_3()
        .py_1p5()
        .bg(rgb(0xef4444))
        .text_color(rgb(0xffffff))
        .rounded_md()
        .cursor_pointer()
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(label)
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
}

impl Render for ImageToolApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0xf5f7fa))
            .text_color(rgb(0x1a1d2e))
            .p_0()
            .flex()
            .flex_col()
            .gap_0()
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .p_4()
                    .gap_4()
                    .bg(rgb(0xf5f7fa))
                    .child(
                        div()
                            .w(px(260.0))
                            .h_full()
                            .bg(rgb(0xffffff))
                            .rounded_md()
                            .p_3()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x8b90a5))
                                    .child("处理模式"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(mode_radio_card(
                                        "mode_png",
                                        "⚡",
                                        "PNG 无损压缩",
                                        "oxipng 优化，画质不变",
                                        self.mode == ModeKey::Png,
                                        cx,
                                        |this, cx| {
                                            this.mode = ModeKey::Png;
                                            cx.notify();
                                        },
                                    ))
                                    .child(mode_radio_card(
                                        "mode_jpeg",
                                        "🖼",
                                        "JPG 压缩",
                                        "可调质量，仅 jpg/jpeg",
                                        self.mode == ModeKey::Jpeg,
                                        cx,
                                        |this, cx| {
                                            this.mode = ModeKey::Jpeg;
                                            cx.notify();
                                        },
                                    ))
                                    .child(mode_radio_card(
                                        "mode_webp",
                                        "📄",
                                        "转为 WebP",
                                        "多格式解码输出 WebP",
                                        self.mode == ModeKey::Webp,
                                        cx,
                                        |this, cx| {
                                            this.mode = ModeKey::Webp;
                                            cx.notify();
                                        },
                                    ))
                                    .child(mode_radio_card(
                                        "mode_resize",
                                        "🔍",
                                        "等比缩放",
                                        "只缩小不放大",
                                        self.mode == ModeKey::Resize,
                                        cx,
                                        |this, cx| {
                                            this.mode = ModeKey::Resize;
                                            cx.notify();
                                        },
                                    )),
                            )
                            .child(div().h(px(1.0)).bg(rgb(0xdde1ee)))
                            .child(
                                div()
                                    .id("rename_block")
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.rename = !this.rename;
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .child(div().text_sm().child("重命名输出文件"))
                                            .child(
                                                div()
                                                    .w(px(36.0))
                                                    .h(px(20.0))
                                                    .rounded_full()
                                                    .bg(if self.rename {
                                                        rgb(0x6366f1)
                                                    } else {
                                                        rgb(0xe5e7eb)
                                                    })
                                                    .flex()
                                                    .items_center()
                                                    .px(px(2.0))
                                                    .child(if self.rename {
                                                        div()
                                                            .flex_1()
                                                            .flex()
                                                            .justify_end()
                                                            .child(
                                                                div()
                                                                    .w(px(16.0))
                                                                    .h(px(16.0))
                                                                    .rounded_full()
                                                                    .bg(rgb(0xffffff)),
                                                            )
                                                    } else {
                                                        div()
                                                            .flex_1()
                                                            .flex()
                                                            .justify_start()
                                                            .child(
                                                                div()
                                                                    .w(px(16.0))
                                                                    .h(px(16.0))
                                                                    .rounded_full()
                                                                    .bg(rgb(0xffffff)),
                                                            )
                                                    }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0x8b90a5))
                                            .child(if self.rename {
                                                "添加模式后缀，如 _pngopt、_jpg 等"
                                            } else {
                                                "保持源文件名，仅在需要时更改后缀"
                                            }),
                                    ),
                            )
                            .child(match self.mode {
                                ModeKey::Png => div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .child(div().text_sm().text_color(rgb(0x5a6078)).child("压缩程度"))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(rgb(0x6366f1))
                                                    .child(format!("{} / 6", self.png_level)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .h(px(8.0))
                                            .w_full()
                                            .bg(rgb(0xe7eaf5))
                                            .rounded_full()
                                            .child(
                                                div()
                                                    .h(px(8.0))
                                                    .w(relative(self.png_level as f32 / 6.0))
                                                    .bg(rgb(0x6366f1))
                                                    .rounded_full(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0x8b90a5))
                                            .child(png_level_hint(self.png_level)),
                                    )
                                    .child(png_level_segments(self.png_level, cx)),
                                ModeKey::Jpeg => div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .child(div().text_sm().text_color(rgb(0x5a6078)).child("质量"))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(rgb(0x6366f1))
                                                    .child(format!("{}", self.jpeg_quality)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .h(px(8.0))
                                            .w_full()
                                            .bg(rgb(0xe7eaf5))
                                            .rounded_full()
                                            .child(
                                                div()
                                                    .h(px(8.0))
                                                    .w(relative(self.jpeg_quality as f32 / 100.0))
                                                    .bg(rgb(0x6366f1))
                                                    .rounded_full(),
                                            ),
                                    )
                                    .child(quality_segments(
                                        self.jpeg_quality,
                                        JPEG_QUALITY_IDS,
                                        cx,
                                        set_jpeg_quality,
                                    )),
                                ModeKey::Webp => div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .child(div().text_sm().text_color(rgb(0x5a6078)).child("质量"))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(rgb(0x6366f1))
                                                    .child(if self.webp_lossless {
                                                        "无损".to_string()
                                                    } else {
                                                        format!("{}", self.webp_quality)
                                                    }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .h(px(8.0))
                                            .w_full()
                                            .bg(rgb(0xe7eaf5))
                                            .rounded_full()
                                            .child(if self.webp_lossless {
                                                div()
                                                    .h(px(8.0))
                                                    .w_full()
                                                    .bg(rgb(0x6366f1))
                                                    .rounded_full()
                                            } else {
                                                div()
                                                    .h(px(8.0))
                                                    .w(relative(self.webp_quality as f32 / 100.0))
                                                    .bg(rgb(0x6366f1))
                                                    .rounded_full()
                                            }),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .w_full()
                                            .gap_1()
                                            .items_center()
                                            .child(if self.webp_lossless {
                                                div()
                                                    .flex_1()
                                                    .min_w(px(0.))
                                                    .py_1p5()
                                                    .rounded_md()
                                                    .bg(rgb(0xf0f2f8))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .text_xs()
                                                    .text_color(rgb(0x8b90a5))
                                                    .child("无损模式")
                                            } else {
                                                div()
                                                    .flex_1()
                                                    .min_w(px(0.))
                                                    .child(quality_segments(
                                                        self.webp_quality,
                                                        WEBP_QUALITY_IDS,
                                                        cx,
                                                        set_webp_quality,
                                                    ))
                                            })
                                            .child({
                                                let loss_on = self.webp_lossless;
                                                div()
                                                    .id("webp_lossless")
                                                    .flex_shrink_0()
                                                    .min_w(px(44.0))
                                                    .py_1p5()
                                                    .px_2()
                                                    .rounded_md()
                                                    .cursor_pointer()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .text_xs()
                                                    .font_weight(if loss_on {
                                                        gpui::FontWeight::SEMIBOLD
                                                    } else {
                                                        gpui::FontWeight::MEDIUM
                                                    })
                                                    .text_color(if loss_on {
                                                        rgb(0xffffff)
                                                    } else {
                                                        rgb(0x6b7280)
                                                    })
                                                    .bg(if loss_on {
                                                        rgb(0x6366f1)
                                                    } else {
                                                        rgb(0xf0f2f8)
                                                    })
                                                    .child("无损")
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.webp_lossless = !this.webp_lossless;
                                                        cx.notify();
                                                    }))
                                            }),
                                    ),
                                ModeKey::Resize => div()
                                    .flex()
                                    .flex_row()
                                    .flex_nowrap()
                                    .gap_1()
                                    .items_center()
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .text_sm()
                                            .text_color(rgb(0x5a6078))
                                            .child("宽度"),
                                    )
                                    .child(self.resize_w_input.clone())
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .text_sm()
                                            .text_color(rgb(0x5a6078))
                                            .child("高度"),
                                    )
                                    .child(self.resize_h_input.clone()),
                            }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .bg(rgb(0xf0f2f8))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .min_h_0()
                                    .bg(rgb(0xffffff))
                                    .rounded_md()
                                    .p_3()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .child("文件队列"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_wrap()
                                            .w_full()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_wrap()
                                                    .gap_2()
                                                    .child(btn_primary("pick_files", "+ 选择图片", cx, |this, cx| {
                                                        this.pick_files(cx);
                                                    }))
                                                    .child(btn_teal_solid("pick_folder", "选择文件夹", cx, |this, cx| {
                                                        this.pick_folder(cx);
                                                    }))
                                                    .child(
                                                        div()
                                                            .ml_4()
                                                            .child(btn_slate_solid("pick_output", "输出目录", cx, |this, cx| {
                                                                this.pick_output_dir(cx);
                                                            })),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_wrap()
                                                    .gap_2()
                                                    .items_center()
                                                    .child(
                                                        div()
                                                            .id("run_or_stop")
                                                            .px_3()
                                                            .py_1p5()
                                                            .bg(if self.is_processing {
                                                                rgb(0xf59e0b)
                                                            } else {
                                                                rgb(0x10b981)
                                                            })
                                                            .text_color(rgb(0xffffff))
                                                            .rounded_md()
                                                            .cursor_pointer()
                                                            .text_sm()
                                                            .font_weight(gpui::FontWeight::MEDIUM)
                                                            .child(if self.is_processing {
                                                                "停止处理"
                                                            } else {
                                                                "开始处理"
                                                            })
                                                            .on_click(cx.listener(|this, _, _, cx| {
                                                                if this.is_processing {
                                                                    this.stop_processing(cx);
                                                                } else {
                                                                    this.start_processing(cx);
                                                                }
                                                            })),
                                                    )
                                                    .child(btn_danger_solid("clear_all", "清空", cx, |this, cx| {
                                                        this.clear_all(cx);
                                                    })),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0x8b90a5))
                                            .child(match &self.output_dir {
                                                Some(dir) => {
                                                    format!("输出目录：{}", dir)
                                                }
                                                None => {
                                                    "未指定输出目录时，结果保存在源文件同目录"
                                                        .to_string()
                                                }
                                            }),
                                    )
                                    .child(
                                        div()
                                            .id("file_list_scroll")
                                            .flex_1()
                                            .min_h_0()
                                            .overflow_y_scroll()
                                            .bg(rgb(0xffffff))
                                            .rounded_md()
                                            .border_1()
                                            .border_color(rgb(0xdde1ee))
                                            .p_2()
                                            .child(if self.paths.is_empty() {
                                                div()
                                                    .w_full()
                                                    .min_h(px(120.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .text_sm()
                                                    .text_color(rgb(0x8b90a5))
                                                    .child("暂无文件")
                                            } else {
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_1()
                                                    .children(self.paths.iter().enumerate().map(
                                                        |(idx, path)| {
                                                            let status = self
                                                                .file_status
                                                                .get(path)
                                                                .copied()
                                                                .unwrap_or(FileStatus::Pending);
                                                            let badge_bg = match status {
                                                                FileStatus::Pending => rgb(0xf4f6fc),
                                                                FileStatus::Processing => {
                                                                    rgb(0xeef1fb)
                                                                }
                                                                FileStatus::Success => rgb(0xe7f7f3),
                                                                FileStatus::Error => rgb(0xfbecea),
                                                            };
                                                            let badge_fg = match status {
                                                                FileStatus::Pending => rgb(0x8b90a5),
                                                                FileStatus::Processing => {
                                                                    rgb(0x6366f1)
                                                                }
                                                                FileStatus::Success => rgb(0x10b981),
                                                                FileStatus::Error => rgb(0xef4444),
                                                            };
                                                            div()
                                                                .flex()
                                                                .items_center()
                                                                .justify_between()
                                                                .gap_2()
                                                                .bg(rgb(0xf9faff))
                                                                .rounded_sm()
                                                                .px_2()
                                                                .py_1()
                                                                .child(
                                                                    div()
                                                                        .flex_1()
                                                                        .min_w_0()
                                                                        .flex()
                                                                        .flex_col()
                                                                        .gap_0p5()
                                                                        .child(
                                                                            div().text_sm().child({
                                                                                let line =
                                                                                    if status
                                                                                        == FileStatus::Success
                                                                                    {
                                                                                        if let Some(
                                                                                            out,
                                                                                        ) = self
                                                                                            .file_output_paths
                                                                                            .get(
                                                                                                path,
                                                                                            )
                                                                                        {
                                                                                            format!(
                                                                                                "{}. {} → {}",
                                                                                                idx + 1,
                                                                                                short_name(
                                                                                                    path,
                                                                                                ),
                                                                                                short_name(
                                                                                                    out,
                                                                                                ),
                                                                                            )
                                                                                        } else {
                                                                                            format!(
                                                                                                "{}. {}",
                                                                                                idx + 1,
                                                                                                short_name(
                                                                                                    path,
                                                                                                ),
                                                                                            )
                                                                                        }
                                                                                    } else {
                                                                                        format!(
                                                                                            "{}. {}",
                                                                                            idx + 1,
                                                                                            short_name(
                                                                                                path,
                                                                                            ),
                                                                                        )
                                                                                    };
                                                                                line
                                                                            }),
                                                                        )
                                                                        .child({
                                                                            let orig = self
                                                                                .file_original_bytes
                                                                                .get(path)
                                                                                .copied()
                                                                                .flatten();
                                                                            let out = self
                                                                                .file_output_bytes
                                                                                .get(path)
                                                                                .copied();
                                                                            let size_text =
                                                                                match (
                                                                                    status,
                                                                                    orig,
                                                                                    out,
                                                                                ) {
                                                                                    (
                                                                                        FileStatus::Success,
                                                                                        Some(o),
                                                                                        Some(ot),
                                                                                    ) => format!(
                                                                                        "{} → {}",
                                                                                        format_bytes_u64(o),
                                                                                        format_bytes_u64(ot)
                                                                                    ),
                                                                                    (
                                                                                        FileStatus::Success,
                                                                                        Some(o),
                                                                                        None,
                                                                                    ) => format_bytes_u64(o),
                                                                                    (_, Some(o), _) => {
                                                                                        format_bytes_u64(o)
                                                                                    }
                                                                                    _ => "-".to_string(),
                                                                                };
                                                                            div()
                                                                                .text_xs()
                                                                                .text_color(rgb(0x8b90a5))
                                                                                .child(size_text)
                                                                        }),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .flex_shrink_0()
                                                                        .text_xs()
                                                                        .bg(badge_bg)
                                                                        .text_color(badge_fg)
                                                                        .px_2()
                                                                        .py_0p5()
                                                                        .rounded_full()
                                                                        .child(status.label()),
                                                                )
                                                        },
                                                    ))
                                            }),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .h(px(36.0))
                    .bg(rgb(0xffffff))
                    .border_t_1()
                    .border_color(rgb(0xdde1ee))
                    .px_4()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .text_color(rgb(0x8b90a5))
                    .child(div().child(self.status_text.clone()))
                    .child(div().child(format!("{} 个文件", self.paths.len()))),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.bind_keys([
            KeyBinding::new("backspace", number_input::Backspace, None),
            KeyBinding::new("delete", number_input::Delete, None),
            KeyBinding::new("left", number_input::Left, None),
            KeyBinding::new("right", number_input::Right, None),
            KeyBinding::new("shift-left", number_input::SelectLeft, None),
            KeyBinding::new("shift-right", number_input::SelectRight, None),
            KeyBinding::new("cmd-a", number_input::SelectAll, None),
            KeyBinding::new("ctrl-a", number_input::SelectAll, None),
            KeyBinding::new("cmd-v", number_input::Paste, None),
            KeyBinding::new("ctrl-v", number_input::Paste, None),
            KeyBinding::new("cmd-c", number_input::Copy, None),
            KeyBinding::new("ctrl-c", number_input::Copy, None),
            KeyBinding::new("cmd-x", number_input::Cut, None),
            KeyBinding::new("ctrl-x", number_input::Cut, None),
            KeyBinding::new("home", number_input::Home, None),
            KeyBinding::new("end", number_input::End, None),
            KeyBinding::new("ctrl-cmd-space", number_input::ShowCharacterPalette, None),
        ]);
        let bounds = Bounds::centered(None, size(px(1280.0), px(820.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("图片压缩转换".into()),
                    appears_transparent: false,
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| ImageToolApp::new(window, cx)),
        )
        .expect("failed to open gpui window");
        cx.activate(true);
    });
}
