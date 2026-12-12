use super::jpeg::compress_jpeg;
use super::png_opt::compress_png_lossless;
use super::resize::resize_image_only_shrink;
use super::types::{
    BatchRequest, CompressMode, FileProcessResult, ImageOpError, cancel_reset, dest_path,
    extension_lower, is_cancelled,
};
use super::webp::encode_webp;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Clone)]
pub struct ProgressEvent {
    pub total: usize,
    pub path: String,
    pub result: Option<FileProcessResult>,
}

/// 重命名时附在输出文件名上的模式后缀。
fn rename_tag(mode: &CompressMode, rename: bool) -> &'static str {
    if !rename {
        return "";
    }
    match mode {
        CompressMode::PngLossless { .. } => "_pngopt",
        CompressMode::Jpeg { .. } => "_jpg",
        CompressMode::Webp { .. } => "_webp",
        CompressMode::Resize { .. } => "_resize",
    }
}

/// 处理单个文件，返回 (原始字节, 输出字节, 输出路径)。
fn process_one(
    path: &Path,
    mode: &CompressMode,
    out_dir: Option<&Path>,
    tag: &str,
) -> Result<(u64, u64, PathBuf), ImageOpError> {
    match mode {
        CompressMode::PngLossless { level } => {
            let out = dest_path(path, out_dir, "png", tag);
            let (original, output) = compress_png_lossless(path, &out, *level)?;
            Ok((original, output, out))
        }
        CompressMode::Jpeg { quality } => {
            let out = dest_path(path, out_dir, "jpg", tag);
            let (original, output) = compress_jpeg(path, &out, *quality)?;
            Ok((original, output, out))
        }
        CompressMode::Webp { quality, lossless } => {
            let out = dest_path(path, out_dir, "webp", tag);
            let (original, output) = encode_webp(path, &out, *quality, *lossless)?;
            Ok((original, output, out))
        }
        CompressMode::Resize { width, height } => {
            let ext = extension_lower(path).unwrap_or_else(|| "png".to_string());
            let out = dest_path(path, out_dir, &ext, tag);
            let (original, output) = resize_image_only_shrink(path, &out, *width, *height)?;
            Ok((original, output, out))
        }
    }
}

/// 并行处理一批文件；`progress_cb` 可能被多个工作线程同时调用，事件顺序不确定。
pub fn process_batch(
    req: BatchRequest,
    progress_cb: impl Fn(ProgressEvent) + Send + Sync,
) -> Vec<FileProcessResult> {
    cancel_reset();

    let total = req.paths.len();
    if total == 0 {
        return Vec::new();
    }

    let out_dir = req
        .output_dir
        .as_deref()
        .map(Path::new)
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf);
    let tag = rename_tag(&req.mode, req.rename);
    let paths = req.paths;
    let mode = req.mode;

    let next_index = AtomicUsize::new(0);
    let results = Mutex::new(Vec::<(usize, FileProcessResult)>::with_capacity(total));

    let worker_count = std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(4)
        .clamp(1, 8)
        .min(total);

    std::thread::scope(|scope| {
        for _ in 0..worker_count {
            scope.spawn(|| {
                loop {
                    if is_cancelled() {
                        break;
                    }
                    let index = next_index.fetch_add(1, Ordering::SeqCst);
                    if index >= total {
                        break;
                    }

                    let path = &paths[index];
                    progress_cb(ProgressEvent {
                        total,
                        path: path.clone(),
                        result: None,
                    });

                    let result = match process_one(Path::new(path), &mode, out_dir.as_deref(), tag) {
                        Ok((original_bytes, output_bytes, output_path)) => FileProcessResult {
                            path: path.clone(),
                            success: true,
                            message: None,
                            original_bytes: Some(original_bytes),
                            output_bytes: Some(output_bytes),
                            output_path: Some(output_path.to_string_lossy().into_owned()),
                        },
                        Err(error) => FileProcessResult {
                            path: path.clone(),
                            success: false,
                            message: Some(error.to_string()),
                            original_bytes: None,
                            output_bytes: None,
                            output_path: None,
                        },
                    };

                    progress_cb(ProgressEvent {
                        total,
                        path: path.clone(),
                        result: Some(result.clone()),
                    });
                    results.lock().expect("结果锁异常").push((index, result));
                }
            });
        }
    });

    let mut collected = results.into_inner().expect("结果锁异常");
    collected.sort_unstable_by_key(|(index, _)| *index);
    collected
        .into_iter()
        .map(|(_, result)| result)
        .collect::<Vec<_>>()
}
