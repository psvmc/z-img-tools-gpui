use crate::backend::{
    cancel_set, process_batch, scan_dir_images, BatchRequest, CompressMode, ProgressEvent,
};
use futures::{channel::mpsc, stream::StreamExt};
use gpui::{prelude::*, Context, Entity, Window};
use crate::ui::number_input::{NumericField, ResizeParent};
use crate::utils::snap_quality_60_100;
use rfd::FileDialog;
use std::collections::HashMap;
use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ModeKey {
    Png,
    Jpeg,
    Webp,
    Resize,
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

impl ResizeParent for ImageToolApp {
    fn set_resize_width(&mut self, v: u32) {
        self.resize_width = v;
    }

    fn set_resize_height(&mut self, v: u32) {
        self.resize_height = v;
    }
}

impl ModeKey {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            ModeKey::Png => "png",
            ModeKey::Jpeg => "jpeg",
            ModeKey::Webp => "webp",
            ModeKey::Resize => "resize",
        }
    }
}

pub(crate) struct ImageToolApp {
    pub(crate) mode: ModeKey,
    pub(crate) paths: Vec<String>,
    pub(crate) output_dir: Option<String>,
    pub(crate) status_text: String,
    pub(crate) is_processing: bool,
    pub(crate) rename: bool,
    pub(crate) png_level: u8,
    pub(crate) jpeg_quality: u8,
    pub(crate) webp_quality: u8,
    pub(crate) webp_lossless: bool,
    pub(crate) resize_width: u32,
    pub(crate) resize_height: u32,
    pub(crate) resize_w_input: Entity<NumericField<ImageToolApp>>,
    pub(crate) resize_h_input: Entity<NumericField<ImageToolApp>>,
    pub(crate) completed: usize,
    pub(crate) total: usize,
    pub(crate) last_processed: Option<String>,
    pub(crate) file_status: HashMap<String, FileStatus>,
    pub(crate) file_original_bytes: HashMap<String, Option<u64>>,
    pub(crate) file_output_bytes: HashMap<String, u64>,
    pub(crate) file_output_paths: HashMap<String, String>,
}

impl ImageToolApp {
    pub(crate) fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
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

    pub(crate) fn pick_files(&mut self, cx: &mut Context<Self>) {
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

    pub(crate) fn pick_folder(&mut self, cx: &mut Context<Self>) {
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

    pub(crate) fn pick_output_dir(&mut self, cx: &mut Context<Self>) {
        if let Some(dir) = FileDialog::new().pick_folder() {
            self.output_dir = Some(dir.to_string_lossy().into_owned());
            cx.notify();
        }
    }

    pub(crate) fn clear_all(&mut self, cx: &mut Context<Self>) {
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

    pub(crate) fn start_processing(&mut self, cx: &mut Context<Self>) {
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

    pub(crate) fn stop_processing(&mut self, cx: &mut Context<Self>) {
        cancel_set();
        self.status_text = "正在停止...".to_string();
        cx.notify();
    }
}
