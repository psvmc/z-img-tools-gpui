//! 与参考项目一致的浅色主题色板。

use gpui::{Hsla, Pixels, px, rgb, rgba};
use std::sync::atomic::{AtomicU32, Ordering};

static SCALE_MILLI: AtomicU32 = AtomicU32::new(1000);

pub(crate) fn set_scale_factor(scale: f32) {
    SCALE_MILLI.store((scale.max(0.5) * 1000.0) as u32, Ordering::Relaxed);
}

pub(crate) fn scale_factor() -> f32 {
    SCALE_MILLI.load(Ordering::Relaxed) as f32 / 1000.0
}

/// 1 个物理像素的细分割线：把逻辑宽度换算成恰好一个物理像素。
/// 直接写 1px 逻辑宽度在 150% 缩放下会变成 1.5 个物理像素，GPUI 的抗锯齿
/// 会因元素边界裁切导致左右/上下深浅不一，这里按缩放比换算后线条更细也更均匀。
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

pub(crate) fn shell() -> Hsla {
    c(0xf5f7fc)
}

pub(crate) fn main_bg() -> Hsla {
    c(0xf0f2f8)
}

pub(crate) fn sidebar() -> Hsla {
    c(0xffffff)
}

pub(crate) fn card() -> Hsla {
    c(0xffffff)
}

pub(crate) fn card_hover() -> Hsla {
    c(0xf2f4fa)
}

pub(crate) fn card_active() -> Hsla {
    c(0xeef1fb)
}

pub(crate) fn input_bg() -> Hsla {
    c(0xf4f6fc)
}

/// 分组面板底色：比白色略冷的浅灰，用于在白卡之间制造层次
pub(crate) fn surface() -> Hsla {
    c(0xf7f9fd)
}

/// 状态栏等次级面板底色
pub(crate) fn surface_alt() -> Hsla {
    c(0xeef2f9)
}

pub(crate) fn border() -> Hsla {
    c(0xdde1ee)
}

pub(crate) fn border_light() -> Hsla {
    c(0xcdd2e3)
}

pub(crate) fn text_primary() -> Hsla {
    c(0x1a1d2e)
}

pub(crate) fn text_secondary() -> Hsla {
    c(0x5a6078)
}

pub(crate) fn text_muted() -> Hsla {
    c(0x8b90a5)
}

pub(crate) fn accent() -> Hsla {
    c(0x1aad5a)
}

pub(crate) fn accent_hover() -> Hsla {
    c(0x25c468)
}

pub(crate) fn accent_soft() -> Hsla {
    ca(0x1aad5a1f)
}

pub(crate) fn success() -> Hsla {
    c(0x18b05c)
}

pub(crate) fn success_soft() -> Hsla {
    ca(0x18b05c1f)
}

pub(crate) fn danger() -> Hsla {
    c(0xd46a52)
}

pub(crate) fn danger_soft() -> Hsla {
    ca(0xd46a521f)
}

pub(crate) fn warning() -> Hsla {
    c(0xe8b84d)
}

pub(crate) fn warning_soft() -> Hsla {
    ca(0xe8b84d1f)
}

pub(crate) fn info() -> Hsla {
    c(0x4a8fe7)
}

pub(crate) fn overlay() -> Hsla {
    ca(0x00000099)
}

/// 菜单、下拉列表项的悬停与选中底色：主色浅色底，保证深色文字可读。
pub(crate) fn menu_tint() -> Hsla {
    c(0xb8e6ce)
}

/// 选中态卡片渐变起始色（success 14% 与白色混合，不透明避免阴影透出）
pub(crate) fn active_card_from() -> Hsla {
    c(0xdef4e8)
}

/// 选中态卡片渐变结束色（success 7% 与白色混合）
pub(crate) fn active_card_to() -> Hsla {
    c(0xeff9f3)
}

/// 选中态卡片描边（success 55% 与 border 混合）
pub(crate) fn active_card_border() -> Hsla {
    c(0x70c69e)
}

/// 选中态 1px 外环（success 22%）
pub(crate) fn active_ring() -> Hsla {
    ca(0x18b05c38)
}

/// 选中态柔和投影（success 16%）
pub(crate) fn active_glow() -> Hsla {
    ca(0x18b05c29)
}

pub(crate) fn radius() -> Pixels {
    px(8.0)
}

pub(crate) fn radius_lg() -> Pixels {
    px(12.0)
}
