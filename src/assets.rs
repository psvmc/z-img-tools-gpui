//! 内嵌 SVG 图标资源，供 GPUI / gpui-component 使用。

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

pub struct Assets;

pub const ICON_PATHS: &[&str] = &[
    "icons/alert-circle.svg",
    "icons/bolt.svg",
    "icons/check-circle.svg",
    "icons/check.svg",
    "icons/chevron-down.svg",
    "icons/chevron-down-white.svg",
    "icons/circle-check.svg",
    "icons/circle-x.svg",
    "icons/close.svg",
    "icons/convert.svg",
    "icons/crop.svg",
    "icons/folder-plus.svg",
    "icons/folder.svg",
    "icons/icon-gen.svg",
    "icons/image-empty.svg",
    "icons/image.svg",
    "icons/info.svg",
    "icons/plus.svg",
    "icons/resize.svg",
    "icons/scale.svg",
    "icons/settings.svg",
    "icons/stop-square.svg",
    "icons/trash.svg",
    "icons/triangle-alert.svg",
    "icons/warning-triangle.svg",
    "icons/webp.svg",
    "icons/win-maximize.svg",
    "icons/win-minimize.svg",
    "icons/win-restore.svg",
    "icons/x.svg",
];

fn icon_bytes(path: &str) -> Option<&'static [u8]> {
    Some(match path {
        "icons/alert-circle.svg" => include_bytes!("../assets/icons/alert-circle.svg"),
        "icons/bolt.svg" => include_bytes!("../assets/icons/bolt.svg"),
        "icons/check-circle.svg" => include_bytes!("../assets/icons/check-circle.svg"),
        "icons/check.svg" => include_bytes!("../assets/icons/check.svg"),
        "icons/chevron-down.svg" => include_bytes!("../assets/icons/chevron-down.svg"),
        "icons/chevron-down-white.svg" => {
            include_bytes!("../assets/icons/chevron-down-white.svg")
        }
        "icons/circle-check.svg" => include_bytes!("../assets/icons/circle-check.svg"),
        "icons/circle-x.svg" => include_bytes!("../assets/icons/circle-x.svg"),
        "icons/close.svg" => include_bytes!("../assets/icons/close.svg"),
        "icons/convert.svg" => include_bytes!("../assets/icons/convert.svg"),
        "icons/crop.svg" => include_bytes!("../assets/icons/crop.svg"),
        "icons/folder-plus.svg" => include_bytes!("../assets/icons/folder-plus.svg"),
        "icons/folder.svg" => include_bytes!("../assets/icons/folder.svg"),
        "icons/icon-gen.svg" => include_bytes!("../assets/icons/icon-gen.svg"),
        "icons/image-empty.svg" => include_bytes!("../assets/icons/image-empty.svg"),
        "icons/image.svg" => include_bytes!("../assets/icons/image.svg"),
        "icons/info.svg" => include_bytes!("../assets/icons/info.svg"),
        "icons/plus.svg" => include_bytes!("../assets/icons/plus.svg"),
        "icons/resize.svg" => include_bytes!("../assets/icons/resize.svg"),
        "icons/scale.svg" => include_bytes!("../assets/icons/scale.svg"),
        "icons/settings.svg" => include_bytes!("../assets/icons/settings.svg"),
        "icons/stop-square.svg" => include_bytes!("../assets/icons/stop-square.svg"),
        "icons/trash.svg" => include_bytes!("../assets/icons/trash.svg"),
        "icons/triangle-alert.svg" => include_bytes!("../assets/icons/triangle-alert.svg"),
        "icons/warning-triangle.svg" => include_bytes!("../assets/icons/warning-triangle.svg"),
        "icons/webp.svg" => include_bytes!("../assets/icons/webp.svg"),
        "icons/win-maximize.svg" => include_bytes!("../assets/icons/win-maximize.svg"),
        "icons/win-minimize.svg" => include_bytes!("../assets/icons/win-minimize.svg"),
        "icons/win-restore.svg" => include_bytes!("../assets/icons/win-restore.svg"),
        "icons/x.svg" => include_bytes!("../assets/icons/x.svg"),
        _ => return None,
    })
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(icon_bytes(path).map(Cow::Borrowed))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(ICON_PATHS.iter().map(|p| (*p).into()).collect())
    }
}
