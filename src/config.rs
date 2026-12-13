//! 用户设置的本地持久化（模式、参数、输出目录）。

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct AppConfig {
    pub(crate) mode: String,
    pub(crate) png_level: u8,
    pub(crate) jpeg_quality: u8,
    pub(crate) convert_format: String,
    pub(crate) convert_quality: u8,
    #[serde(alias = "webp_lossless")]
    pub(crate) convert_lossless: bool,
    pub(crate) scale_mode: String,
    pub(crate) scale_width: u32,
    pub(crate) scale_height: u32,
    pub(crate) scale_percent: u32,
    pub(crate) scale_upscale: bool,
    pub(crate) strip_metadata: bool,
    pub(crate) dark_mode: bool,
    pub(crate) rename: bool,
    pub(crate) output_dir: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            mode: "png".to_string(),
            png_level: 3,
            jpeg_quality: 90,
            convert_format: "webp".to_string(),
            convert_quality: 90,
            convert_lossless: false,
            scale_mode: "fit".to_string(),
            scale_width: 1280,
            scale_height: 0,
            scale_percent: 150,
            scale_upscale: true,
            strip_metadata: true,
            dark_mode: false,
            rename: false,
            output_dir: None,
        }
    }
}

/// 配置所在的基础目录：Windows 用 `%APPDATA%`，macOS 用 `~/Library/Application Support`，
/// 其他平台遵循 `XDG_CONFIG_HOME`（缺省 `~/.config`）。
fn config_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME")
            .map(|home| PathBuf::from(home).join("Library").join("Application Support"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    }
}

/// 读取配置；文件缺失或内容损坏时回退到默认值。
pub(crate) fn load() -> AppConfig {
    config_dir()
        .map(|dir| load_from(&dir))
        .unwrap_or_default()
}

/// 写入配置；任何错误都静默忽略，不影响主流程。
pub(crate) fn save(config: &AppConfig) {
    if let Some(dir) = config_dir() {
        save_to(&dir, config);
    }
}

fn load_from(base: &std::path::Path) -> AppConfig {
    let Ok(text) = fs::read_to_string(base.join("z-img-tools-gpui").join("settings.json")) else {
        return AppConfig::default();
    };
    // 兼容被其他编辑器写入的 UTF-8 BOM。
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    serde_json::from_str(text).unwrap_or_default()
}

fn save_to(base: &std::path::Path, config: &AppConfig) {
    let dir = base.join("z-img-tools-gpui");
    let _ = fs::create_dir_all(&dir);
    if let Ok(text) = serde_json::to_string_pretty(config) {
        let _ = fs::write(dir.join("settings.json"), text);
    }
}

#[cfg(test)]
mod tests {
    use super::{AppConfig, load_from, save_to};

    fn temp_base(name: &str) -> std::path::PathBuf {
        let base = std::env::temp_dir().join(format!(
            "z-img-tools-config-test-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        let _ = std::fs::create_dir_all(&base);
        base
    }

    #[test]
    fn roundtrip_settings() {
        let base = temp_base("roundtrip");
        let config = AppConfig {
            mode: "convert".to_string(),
            png_level: 5,
            jpeg_quality: 80,
            convert_format: "png".to_string(),
            convert_quality: 85,
            convert_lossless: true,
            scale_mode: "stretch".to_string(),
            scale_width: 800,
            scale_height: 600,
            scale_percent: 200,
            scale_upscale: false,
            strip_metadata: false,
            dark_mode: true,
            rename: true,
            output_dir: Some("D:\\out".to_string()),
        };
        save_to(&base, &config);
        let loaded = load_from(&base);
        assert_eq!(loaded.mode, "convert");
        assert_eq!(loaded.png_level, 5);
        assert_eq!(loaded.jpeg_quality, 80);
        assert_eq!(loaded.convert_format, "png");
        assert_eq!(loaded.convert_quality, 85);
        assert!(loaded.convert_lossless);
        assert_eq!(loaded.scale_mode, "stretch");
        assert_eq!(loaded.scale_width, 800);
        assert_eq!(loaded.scale_height, 600);
        assert_eq!(loaded.scale_percent, 200);
        assert!(!loaded.scale_upscale);
        assert!(!loaded.strip_metadata);
        assert!(loaded.dark_mode);
        assert!(loaded.rename);
        assert_eq!(loaded.output_dir.as_deref(), Some("D:\\out"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn legacy_webp_lossless_maps_to_convert_lossless() {
        let base = temp_base("legacy-webp");
        let dir = base.join("z-img-tools-gpui");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("settings.json"), r#"{"webp_lossless":true}"#).unwrap();
        let loaded = load_from(&base);
        assert!(loaded.convert_lossless);
        assert_eq!(loaded.convert_format, "webp");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn corrupted_file_falls_back_to_default() {
        let base = temp_base("corrupted");
        let dir = base.join("z-img-tools-gpui");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("settings.json"), b"{not json").unwrap();
        let loaded = load_from(&base);
        assert_eq!(loaded.mode, "png");
        assert_eq!(loaded.png_level, 3);
        assert!(!loaded.rename);
        assert!(loaded.output_dir.is_none());
        let _ = std::fs::remove_dir_all(&base);
    }
}
