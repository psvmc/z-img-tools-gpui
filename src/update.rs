//! GitHub Release 更新检查与安装包下载。

use regex::Regex;
use serde::Deserialize;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// 发布仓库（与 Cargo package repository 保持一致）。
pub(crate) const REPO: &str = "psvmc/z-img-tools-gpui";
/// 自动更新使用的安装包名称（固定不变，便于拼下载地址）。
pub(crate) const INSTALLER_ASSET: &str = "z-img-tools-gpui-amd64-installer.exe";

const API_URL: &str = "https://api.github.com/repos/psvmc/z-img-tools-gpui/releases/latest";
const FEED_URL: &str = "https://github.com/psvmc/z-img-tools-gpui/releases.atom";

#[derive(Clone, Debug)]
pub(crate) struct UpdateInfo {
    /// 新版本号，不含前缀 v
    pub(crate) version: String,
    /// 发布说明（Markdown 原文）
    pub(crate) notes: String,
    /// Release 页面地址
    pub(crate) release_url: String,
    /// 安装包下载地址；为空表示该版本没有可自动安装的产物
    pub(crate) asset_url: Option<String>,
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    html_url: String,
    #[serde(default)]
    assets: Vec<ApiAsset>,
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    browser_download_url: String,
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout(Duration::from_secs(30))
        .user_agent(concat!("z-img-tools-gpui/", env!("CARGO_PKG_VERSION")))
        .build()
}

fn download_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(60))
        .user_agent(concat!("z-img-tools-gpui/", env!("CARGO_PKG_VERSION")))
        .build()
}

/// 检查是否有比 `current` 更新的版本。
///
/// 优先走 GitHub REST API；接口限流（403）或不可用时回退到 releases Atom 订阅源。
pub(crate) fn check(current: &str) -> Result<Option<UpdateInfo>, String> {
    match check_api(current) {
        Ok(result) => Ok(result),
        Err(api_error) => check_feed(current)
            .map_err(|feed_error| format!("{api_error}；备用接口也失败：{feed_error}")),
    }
}

fn check_api(current: &str) -> Result<Option<UpdateInfo>, String> {
    let body = agent()
        .get(API_URL)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|error| format!("GitHub API 请求失败：{error}"))?
        .into_string()
        .map_err(|error| format!("读取 GitHub 响应失败：{error}"))?;

    let release: ApiRelease =
        serde_json::from_str(&body).map_err(|error| format!("解析更新信息失败：{error}"))?;

    if compare_versions(&release.tag_name, current) <= 0 {
        return Ok(None);
    }

    let asset = if cfg!(windows) {
        release
            .assets
            .iter()
            .find(|asset| asset.name.eq_ignore_ascii_case(INSTALLER_ASSET))
            .or_else(|| {
                release.assets.iter().find(|asset| {
                    let name = asset.name.to_ascii_lowercase();
                    name.contains("installer") && name.ends_with(".exe")
                })
            })
    } else {
        None
    };

    Ok(Some(UpdateInfo {
        version: strip_v(&release.tag_name).to_string(),
        notes: release.body.unwrap_or_default(),
        release_url: release.html_url,
        asset_url: asset.map(|asset| asset.browser_download_url.clone()),
    }))
}

fn check_feed(current: &str) -> Result<Option<UpdateInfo>, String> {
    let feed = agent()
        .get(FEED_URL)
        .call()
        .map_err(|error| format!("请求 releases 订阅源失败：{error}"))?
        .into_string()
        .map_err(|error| format!("读取 releases 订阅源失败：{error}"))?;

    let entries = Regex::new(r"(?s)<entry>(.*?)</entry>")
        .map_err(|error| format!("初始化订阅源解析失败：{error}"))?;
    let ids = Regex::new(r"<id>tag:github\.com,2008:Repository/[0-9]+/([^<]+)</id>")
        .map_err(|error| format!("初始化订阅源解析失败：{error}"))?;

    let mut latest: Option<String> = None;
    for entry in entries.captures_iter(&feed) {
        let Some(id) = ids.captures(&entry[1]) else {
            continue;
        };
        let tag = id[1].trim();
        if compare_versions(tag, current) <= 0 {
            continue;
        }
        let newer = latest
            .as_deref()
            .is_none_or(|best| compare_versions(tag, best) > 0);
        if newer {
            latest = Some(tag.to_string());
        }
    }

    let Some(tag) = latest else {
        return Ok(None);
    };
    let tag = strip_v(&tag).to_string();
    let release_url = format!("https://github.com/{REPO}/releases/tag/v{tag}");
    let asset_url = installer_url(&tag);

    Ok(Some(UpdateInfo {
        version: tag,
        notes: String::new(),
        release_url,
        asset_url,
    }))
}

/// 仅 Windows 支持应用内自动安装，其他平台打开 Release 页面手动下载。
fn installer_url(tag: &str) -> Option<String> {
    if cfg!(windows) {
        Some(format!(
            "https://github.com/{REPO}/releases/download/v{tag}/{INSTALLER_ASSET}"
        ))
    } else {
        None
    }
}

/// 下载安装包到临时目录，`progress` 会收到 (已下载字节, 总字节)。
pub(crate) fn download_installer(
    url: &str,
    mut progress: impl FnMut(u64, Option<u64>),
) -> Result<PathBuf, String> {
    let response = download_agent()
        .get(url)
        .call()
        .map_err(|error| format!("下载安装包失败：{error}"))?;

    let total = response
        .header("Content-Length")
        .and_then(|value| value.parse::<u64>().ok());
    let mut reader = response.into_reader();

    let path = std::env::temp_dir().join(INSTALLER_ASSET);
    if path.exists() {
        let _ = fs::remove_file(&path);
    }
    let mut file =
        fs::File::create(&path).map_err(|error| format!("创建临时安装包失败：{error}"))?;

    let mut buffer = [0u8; 64 * 1024];
    let mut written = 0u64;
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|error| format!("下载安装包中断：{error}"))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])
            .map_err(|error| format!("写入安装包失败：{error}"))?;
        written += read as u64;
        progress(written, total);
    }
    file.flush()
        .map_err(|error| format!("写入安装包失败：{error}"))?;
    drop(file);

    if written == 0 {
        return Err("下载到的安装包为空".to_string());
    }
    Ok(path)
}

/// 以独立进程启动安装程序；调用方随后应立即退出，便于安装包替换文件。
pub(crate) fn launch_installer(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;

        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

        std::process::Command::new(path)
            .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
            .spawn()
            .map_err(|error| format!("启动安装程序失败：{error}"))?;
    }

    #[cfg(not(windows))]
    {
        let _ = path;
        return Err("当前平台不支持自动安装，请前往 Release 页面手动下载".to_string());
    }

    Ok(())
}

/// 去掉版本号可能带的前缀 `v`。
fn strip_v(version: &str) -> &str {
    let version = version.trim();
    version
        .strip_prefix('v')
        .or_else(|| version.strip_prefix('V'))
        .unwrap_or(version)
}

/// 按点分数字段比较版本号，预发布版本（如 1.9.0-rc.1）小于同号正式版。
pub(crate) fn compare_versions(a: &str, b: &str) -> i32 {
    let (a_core, a_pre) = split_version(a);
    let (b_core, b_pre) = split_version(b);

    for index in 0..a_core.len().max(b_core.len()) {
        let a_value = a_core.get(index).copied().unwrap_or(0);
        let b_value = b_core.get(index).copied().unwrap_or(0);
        if a_value != b_value {
            return if a_value < b_value { -1 } else { 1 };
        }
    }

    match (a_pre.is_empty(), b_pre.is_empty()) {
        (true, true) => 0,
        (true, false) => 1,
        (false, true) => -1,
        (false, false) => match a_pre.cmp(b_pre) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Greater => 1,
            std::cmp::Ordering::Equal => 0,
        },
    }
}

fn split_version(version: &str) -> (Vec<u64>, &str) {
    let version = strip_v(version);
    let version = version.split('+').next().unwrap_or(version);

    let (core, pre) = match version.find('-') {
        Some(index) => (&version[..index], &version[index + 1..]),
        None => (version, ""),
    };

    let segments = core
        .split('.')
        .filter(|segment| !segment.is_empty())
        .map(|segment| segment.parse::<u64>().unwrap_or(0))
        .collect();

    (segments, pre)
}

#[cfg(test)]
mod tests {
    use super::compare_versions;

    #[test]
    fn version_ordering() {
        assert_eq!(compare_versions("v1.2.3", "1.2.3"), 0);
        assert_eq!(compare_versions("1.2", "1.2.0"), 0);
        assert_eq!(compare_versions("1.10.0", "1.9.9"), 1);
        assert_eq!(compare_versions("0.1.0", "0.1.1"), -1);
        assert_eq!(compare_versions("1.9.0-rc.1", "1.9.0"), -1);
        assert_eq!(compare_versions("1.9.0-beta.2", "1.9.0-beta.1"), 1);
        assert_eq!(compare_versions("v2.0.0+build.7", "2.0.0"), 0);
    }
}
