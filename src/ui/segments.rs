use crate::app::ImageToolApp;
use gpui::{div, prelude::*, px, rgb, Context};

const PNG_LEVEL_IDS: [&str; 6] = [
    "png_lvl_1", "png_lvl_2", "png_lvl_3", "png_lvl_4", "png_lvl_5", "png_lvl_6",
];

const QUALITY_STEPS: [u8; 5] = [60, 70, 80, 90, 100];

pub(crate) const JPEG_QUALITY_IDS: [&str; 5] = [
    "jpeg_q_60", "jpeg_q_70", "jpeg_q_80", "jpeg_q_90", "jpeg_q_100",
];

pub(crate) const WEBP_QUALITY_IDS: [&str; 5] = [
    "webp_q_60", "webp_q_70", "webp_q_80", "webp_q_90", "webp_q_100",
];

pub(crate) fn set_jpeg_quality(this: &mut ImageToolApp, q: u8) {
    this.jpeg_quality = q;
}

pub(crate) fn set_webp_quality(this: &mut ImageToolApp, q: u8) {
    this.webp_quality = q;
}

pub(crate) fn quality_segments(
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

pub(crate) fn png_level_segments(current: u8, cx: &mut Context<ImageToolApp>) -> impl IntoElement {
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
