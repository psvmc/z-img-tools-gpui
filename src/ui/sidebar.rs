use crate::app::{ImageToolApp, ModeKey};
use crate::ui::buttons::mode_radio_card;
use crate::ui::segments::{
    png_level_segments, quality_segments, JPEG_QUALITY_IDS, WEBP_QUALITY_IDS, set_jpeg_quality,
    set_webp_quality,
};
use crate::utils::png_level_hint;
use gpui::{div, prelude::*, px, rgb, relative, Context};

pub(crate) fn render_sidebar(app: &mut ImageToolApp, cx: &mut Context<ImageToolApp>) -> impl IntoElement {
    div()
        .w(px(260.0))
        .h_full()
        .bg(rgb(0xffffff))
        .rounded_md()
        .p_3()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .text_xs()
                .text_color(rgb(0x8b90a5))
                .child("处理模式"),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(mode_radio_card(
                    "mode_png",
                    "⚡",
                    "PNG 无损压缩",
                    "oxipng 优化，画质不变",
                    app.mode == ModeKey::Png,
                    cx,
                    |this, cx| {
                        this.mode = ModeKey::Png;
                        cx.notify();
                    },
                ))
                .child(mode_radio_card(
                    "mode_jpeg",
                    "🖼",
                    "JPG 压缩",
                    "可调质量，仅 jpg/jpeg",
                    app.mode == ModeKey::Jpeg,
                    cx,
                    |this, cx| {
                        this.mode = ModeKey::Jpeg;
                        cx.notify();
                    },
                ))
                .child(mode_radio_card(
                    "mode_webp",
                    "📄",
                    "转为 WebP",
                    "多格式解码输出 WebP",
                    app.mode == ModeKey::Webp,
                    cx,
                    |this, cx| {
                        this.mode = ModeKey::Webp;
                        cx.notify();
                    },
                ))
                .child(mode_radio_card(
                    "mode_resize",
                    "🔍",
                    "等比缩放",
                    "只缩小不放大",
                    app.mode == ModeKey::Resize,
                    cx,
                    |this, cx| {
                        this.mode = ModeKey::Resize;
                        cx.notify();
                    },
                )),
        )
        .child(div().h(px(1.0)).bg(rgb(0xdde1ee)))
        .child(
            div()
                .id("rename_block")
                .flex()
                .flex_col()
                .gap_2()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.rename = !this.rename;
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().text_sm().child("重命名输出文件"))
                        .child(
                            div()
                                .w(px(36.0))
                                .h(px(20.0))
                                .rounded_full()
                                .bg(if app.rename {
                                    rgb(0x6366f1)
                                } else {
                                    rgb(0xe5e7eb)
                                })
                                .flex()
                                .items_center()
                                .px(px(2.0))
                                .child(if app.rename {
                                    div()
                                        .flex_1()
                                        .flex()
                                        .justify_end()
                                        .child(
                                            div()
                                                .w(px(16.0))
                                                .h(px(16.0))
                                                .rounded_full()
                                                .bg(rgb(0xffffff)),
                                        )
                                } else {
                                    div()
                                        .flex_1()
                                        .flex()
                                        .justify_start()
                                        .child(
                                            div()
                                                .w(px(16.0))
                                                .h(px(16.0))
                                                .rounded_full()
                                                .bg(rgb(0xffffff)),
                                        )
                                }),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x8b90a5))
                        .child(if app.rename {
                            "添加模式后缀，如 _pngopt、_jpg 等"
                        } else {
                            "保持源文件名，仅在需要时更改后缀"
                        }),
                ),
        )
        .child(match app.mode {
            ModeKey::Png => div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().text_sm().text_color(rgb(0x5a6078)).child("压缩程度"))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(0x6366f1))
                                .child(format!("{} / 6", app.png_level)),
                        ),
                )
                .child(
                    div()
                        .h(px(8.0))
                        .w_full()
                        .bg(rgb(0xe7eaf5))
                        .rounded_full()
                        .child(
                            div()
                                .h(px(8.0))
                                .w(relative(app.png_level as f32 / 6.0))
                                .bg(rgb(0x6366f1))
                                .rounded_full(),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x8b90a5))
                        .child(png_level_hint(app.png_level)),
                )
                .child(png_level_segments(app.png_level, cx)),
            ModeKey::Jpeg => div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().text_sm().text_color(rgb(0x5a6078)).child("质量"))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(0x6366f1))
                                .child(format!("{}", app.jpeg_quality)),
                        ),
                )
                .child(
                    div()
                        .h(px(8.0))
                        .w_full()
                        .bg(rgb(0xe7eaf5))
                        .rounded_full()
                        .child(
                            div()
                                .h(px(8.0))
                                .w(relative(app.jpeg_quality as f32 / 100.0))
                                .bg(rgb(0x6366f1))
                                .rounded_full(),
                        ),
                )
                .child(quality_segments(
                    app.jpeg_quality,
                    JPEG_QUALITY_IDS,
                    cx,
                    set_jpeg_quality,
                )),
            ModeKey::Webp => div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().text_sm().text_color(rgb(0x5a6078)).child("质量"))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(0x6366f1))
                                .child(if app.webp_lossless {
                                    "无损".to_string()
                                } else {
                                    format!("{}", app.webp_quality)
                                }),
                        ),
                )
                .child(
                    div()
                        .h(px(8.0))
                        .w_full()
                        .bg(rgb(0xe7eaf5))
                        .rounded_full()
                        .child(if app.webp_lossless {
                            div()
                                .h(px(8.0))
                                .w_full()
                                .bg(rgb(0x6366f1))
                                .rounded_full()
                        } else {
                            div()
                                .h(px(8.0))
                                .w(relative(app.webp_quality as f32 / 100.0))
                                .bg(rgb(0x6366f1))
                                .rounded_full()
                        }),
                )
                .child(
                    div()
                        .flex()
                        .w_full()
                        .gap_1()
                        .items_center()
                        .child(if app.webp_lossless {
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .py_1p5()
                                .rounded_md()
                                .bg(rgb(0xf0f2f8))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_xs()
                                .text_color(rgb(0x8b90a5))
                                .child("无损模式")
                        } else {
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .child(quality_segments(
                                    app.webp_quality,
                                    WEBP_QUALITY_IDS,
                                    cx,
                                    set_webp_quality,
                                ))
                        })
                        .child({
                            let loss_on = app.webp_lossless;
                            div()
                                .id("webp_lossless")
                                .flex_shrink_0()
                                .min_w(px(44.0))
                                .py_1p5()
                                .px_2()
                                .rounded_md()
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_xs()
                                .font_weight(if loss_on {
                                    gpui::FontWeight::SEMIBOLD
                                } else {
                                    gpui::FontWeight::MEDIUM
                                })
                                .text_color(if loss_on {
                                    rgb(0xffffff)
                                } else {
                                    rgb(0x6b7280)
                                })
                                .bg(if loss_on {
                                    rgb(0x6366f1)
                                } else {
                                    rgb(0xf0f2f8)
                                })
                                .child("无损")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.webp_lossless = !this.webp_lossless;
                                    cx.notify();
                                }))
                        }),
                ),
            ModeKey::Resize => div()
                .flex()
                .flex_row()
                .flex_nowrap()
                .gap_1()
                .items_center()
                .child(
                    div()
                        .flex_shrink_0()
                        .text_sm()
                        .text_color(rgb(0x5a6078))
                        .child("宽度"),
                )
                .child(app.resize_w_input.clone())
                .child(
                    div()
                        .flex_shrink_0()
                        .text_sm()
                        .text_color(rgb(0x5a6078))
                        .child("高度"),
                )
                .child(app.resize_h_input.clone()),
        })
}
