use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use thiserror::Error;

static CANCELLED: AtomicBool = AtomicBool::new(false);

pub fn cancel_reset() {
    CANCELLED.store(false, Ordering::SeqCst);
}

pub fn cancel_set() {
    CANCELLED.store(true, Ordering::SeqCst);
}

pub fn is_cancelled() -> bool {
    CANCELLED.load(Ordering::SeqCst)
}

#[derive(Debug, Error)]
pub enum ImageOpError {
    #[error("读取文件失败: {0}")]
    Io(#[from] std::io::Error),
    #[error("图片解码失败: {0}")]
    Image(#[from] image::ImageError),
    #[error("PNG 优化失败: {0}")]
    Oxipng(String),
    #[error("不支持的文件类型: {0}")]
    Unsupported(String),
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct FileProcessResult {
    pub path: String,
    pub success: bool,
    pub message: Option<String>,
    pub original_bytes: Option<u64>,
    pub output_bytes: Option<u64>,
    pub output_path: Option<String>,
}

#[derive(Debug, Clone)]
pub enum CompressMode {
    PngLossless { level: u8 },
    Jpeg { quality: u8 },
    Webp { quality: u8, lossless: bool },
    Resize { width: u32, height: u32 },
}

#[derive(Debug, Clone)]
pub struct BatchRequest {
    pub paths: Vec<String>,
    pub output_dir: Option<String>,
    pub mode: CompressMode,
    pub rename: bool,
}

pub fn extension_lower(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
}

pub fn is_png(path: &Path) -> bool {
    extension_lower(path).as_deref() == Some("png")
}

pub fn dest_path(input: &Path, out_dir: Option<&Path>, new_ext: &str, tag: &str) -> PathBuf {
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "image".to_string());
    let filename = format!("{stem}{tag}.{new_ext}");
    match out_dir {
        Some(dir) => dir.join(filename),
        None => input.with_file_name(filename),
    }
}
