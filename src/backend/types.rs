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
    #[error("ICO 生成失败: {0}")]
    Ico(String),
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

/// 图片缩放方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleMode {
    /// 等比适配：给定宽或高，另一边按比例计算
    Fit,
    /// 强制尺寸：拉伸到指定宽高
    Stretch,
    /// 按百分比缩放
    Percent,
}

impl ScaleMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fit => "fit",
            Self::Stretch => "stretch",
            Self::Percent => "percent",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Fit => "等比",
            Self::Stretch => "拉伸",
            Self::Percent => "百分比",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "stretch" => Self::Stretch,
            "percent" => Self::Percent,
            _ => Self::Fit,
        }
    }
}

/// 通用格式转换的目标格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvertFormat {
    Png,
    Jpeg,
    Webp,
}

impl ConvertFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Webp => "webp",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpeg => "JPG",
            Self::Webp => "WebP",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "png" => Self::Png,
            "jpg" | "jpeg" => Self::Jpeg,
            _ => Self::Webp,
        }
    }
}

#[derive(Debug, Clone)]
pub enum CompressMode {
    PngLossless { level: u8 },
    Jpeg { quality: u8 },
    Resize { width: u32, height: u32 },
    Scale {
        mode: ScaleMode,
        width: u32,
        height: u32,
        percent: u32,
        upscale: bool,
    },
    Convert {
        target: ConvertFormat,
        quality: u8,
        lossless: bool,
    },
}

#[derive(Debug, Clone)]
pub struct BatchRequest {
    pub paths: Vec<String>,
    pub output_dir: Option<String>,
    pub mode: CompressMode,
    pub rename: bool,
    pub strip_metadata: bool,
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

/// 图标生成目标平台。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconGenTarget {
    Web,
    Tauri,
    Android,
    Flutter,
    Electron,
    Wails,
    ChromePlugin,
}

impl IconGenTarget {
    pub const ALL: [IconGenTarget; 7] = [
        Self::Web,
        Self::Android,
        Self::Tauri,
        Self::Wails,
        Self::Electron,
        Self::Flutter,
        Self::ChromePlugin,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Web => "Web",
            Self::Android => "Android",
            Self::Tauri => "Tauri",
            Self::Wails => "Wails",
            Self::Electron => "Electron",
            Self::Flutter => "Flutter",
            Self::ChromePlugin => "ChromePlugin",
        }
    }
}

#[derive(Debug, Clone)]
pub struct IconGenRequest {
    pub input_path: String,
    pub output_dir: String,
    pub target: IconGenTarget,
}

#[derive(Debug, Clone)]
pub struct IconGenResult {
    pub filename: String,
    pub success: bool,
    pub message: Option<String>,
    pub file_size: Option<u64>,
}
