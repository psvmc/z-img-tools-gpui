//! 浅色 / 深色主题色板。所有界面颜色都从这里取，禁止在组件里硬编码色值。

use gpui::{Hsla, Pixels, px, rgb, rgba};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static SCALE_MILLI: AtomicU32 = AtomicU32::new(1000);
static DARK: AtomicBool = AtomicBool::new(false);

pub(crate) fn set_scale_factor(scale: f32) {
    SCALE_MILLI.store((scale.max(0.5) * 1000.0) as u32, Ordering::Relaxed);
}

pub(crate) fn scale_factor() -> f32 {
    SCALE_MILLI.load(Ordering::Relaxed) as f32 / 1000.0
}

pub(crate) fn set_dark(dark: bool) {
    DARK.store(dark, Ordering::Relaxed);
}

pub(crate) fn is_dark() -> bool {
    DARK.load(Ordering::Relaxed)
}

/// 1 个物理像素的细分割线：把逻辑宽度换算成恰好一个物理像素。
pub(crate) fn hairline() -> Pixels {
    let scale = scale_factor().max(1.0);
    px(1.0 / scale)
}

fn c(value: u32) -> Hsla {
    rgb(value).into()
}

fn ca(value: u32) -> Hsla {
    rgba(value).into()
}

/// 按主题选择色值：浅色 / 深色。
fn pick(light: u32, dark: u32) -> Hsla {
    c(if is_dark() { dark } else { light })
}

fn picka(light: u32, dark: u32) -> Hsla {
    ca(if is_dark() { dark } else { light })
}

pub(crate) fn shell() -> Hsla {
    pick(0xf5f7fc, 0x14161d)
}
pub(crate) fn main_bg() -> Hsla {
    pick(0xffffff, 0x1b1e26)
}
pub(crate) fn sidebar() -> Hsla {
    pick(0xf5f7fc, 0x20232c)
}
pub(crate) fn card() -> Hsla {
    pick(0xffffff, 0x262a35)
}
pub(crate) fn card_hover() -> Hsla {
    pick(0xf2f4fa, 0x2e3340)
}
pub(crate) fn card_active() -> Hsla {
    pick(0xeef1fb, 0x323848)
}
pub(crate) fn input_bg() -> Hsla {
    pick(0xf4f6fc, 0x2e3340)
}
pub(crate) fn surface() -> Hsla {
    pick(0xf7f9fd, 0x222631)
}
pub(crate) fn border() -> Hsla {
    pick(0xdde1ee, 0x363b4a)
}
pub(crate) fn border_light() -> Hsla {
    pick(0xcdd2e3, 0x4b5264)
}
pub(crate) fn text_primary() -> Hsla {
    pick(0x1a1d2e, 0xe8eaf2)
}
pub(crate) fn text_secondary() -> Hsla {
    pick(0x5a6078, 0xb0b6c8)
}
pub(crate) fn text_muted() -> Hsla {
    pick(0x8b90a5, 0x828a9e)
}
pub(crate) fn accent() -> Hsla {
    pick(0x1aad5a, 0x34d078)
}
pub(crate) fn accent_hover() -> Hsla {
    pick(0x25c468, 0x45e08a)
}
pub(crate) fn accent_soft() -> Hsla {
    picka(0x1aad5a1f, 0x34d0781f)
}
/// 主色 / 渐变底上的图标与文字色。
pub(crate) fn on_accent() -> Hsla {
    pick(0xffffff, 0xffffff)
}
pub(crate) fn success() -> Hsla {
    pick(0x18b05c, 0x34c978)
}
pub(crate) fn success_soft() -> Hsla {
    picka(0x18b05c1f, 0x34c9781f)
}
pub(crate) fn danger() -> Hsla {
    pick(0xd46a52, 0xe8806a)
}
pub(crate) fn danger_soft() -> Hsla {
    picka(0xd46a521f, 0xe8806a1f)
}
pub(crate) fn warning() -> Hsla {
    pick(0xe8b84d, 0xf0c45c)
}
pub(crate) fn warning_soft() -> Hsla {
    picka(0xe8b84d1f, 0xf0c45c1f)
}
pub(crate) fn info() -> Hsla {
    pick(0x4a8fe7, 0x6ba6ee)
}
pub(crate) fn overlay() -> Hsla {
    ca(0x00000099)
}
pub(crate) fn menu_tint() -> Hsla {
    pick(0xb8e6ce, 0x2c5542)
}
pub(crate) fn active_card_from() -> Hsla {
    pick(0xdef4e8, 0x244031)
}
pub(crate) fn active_card_to() -> Hsla {
    pick(0xeff9f3, 0x203028)
}
pub(crate) fn active_card_border() -> Hsla {
    pick(0x70c69e, 0x3c8a63)
}
pub(crate) fn active_ring() -> Hsla {
    picka(0x18b05c38, 0x34c97838)
}
pub(crate) fn active_glow() -> Hsla {
    picka(0x18b05c29, 0x34c97829)
}
/// 卡片悬浮投影：浅色下极淡的冷色阴影，深色下加深。
pub(crate) fn card_shadow() -> Hsla {
    picka(0x1a1d2e14, 0x00000059)
}

pub(crate) fn radius() -> Pixels {
    px(8.0)
}

pub(crate) fn radius_lg() -> Pixels {
    px(12.0)
}
