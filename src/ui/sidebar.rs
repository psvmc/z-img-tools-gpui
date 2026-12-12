use crate::app::{ImageToolApp, ModeKey};
use crate::ui::theme;
use crate::utils::png_level_hint;
use gpui::{BoxShadow, Context, FontWeight, IntoElement, div, point, prelude::*, px};
use gpui_component::{
    Disableable, Icon, Sizable, input::TextInput, slider::Slider, switch::Switch,
};

const PNG_LEVEL_SHORT: [&str; 6] = ["快速", "较快", "标准", "较强", "强力", "极限"];

fn section_label(text: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .w(px(3.))
                .h(px(10.))
                .rounded_full()
                .bg(theme::accent().alpha(0.85)),
        )
        .child(
            div()
                .text_size(px(10.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::text_muted())
                .child(text),
        )
}

fn mode_card(
    app: &ImageToolApp,
    mode: ModeKey,
    cx: &mut Context<ImageToolApp>,
) -> impl IntoElement {
    let active = app.mode == mode;
    let active_border = theme::active_card_border();

    div()
        .id(mode.as_str())
        .flex()
        .items_center()
        .gap(px(12.))
        .p(px(11.))
        .rounded(px(12.))
        .border(theme::hairline())
        .border_color(if active {
            active_border
        } else {
            theme::border().alpha(0.7)
        })
        .bg(if active {
            gpui::linear_gradient(
                135.,
                gpui::linear_color_stop(theme::active_card_from(), 0.),
                gpui::linear_color_stop(theme::active_card_to(), 1.),
            )
        } else {
            gpui::Background::from(theme::card())
        })
        .cursor_pointer()
        .when(active, |this| {
            this.shadow(vec![
                BoxShadow {
                    color: theme::active_ring(),
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(1.),
                },
                BoxShadow {
                    color: theme::active_glow(),
                    offset: point(px(0.), px(4.)),
                    blur_radius: px(12.),
                    spread_radius: px(0.),
                },
            ])
        })
        .when(!active, |this| {
            this.hover(|style| {
                style
                    .bg(theme::card_hover())
                    .border_color(theme::success().alpha(0.4))
            })
        })
        .when(app.is_processing, |this| this.opacity(0.55))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(30.))
                .rounded(px(9.))
                .bg(if active {
                    theme::success().alpha(0.16)
                } else {
                    theme::text_muted().alpha(0.09)
                })
                .child(
                    Icon::empty()
                        .path(mode.icon())
                        .size(px(16.))
                        .text_color(if active {
                            theme::success()
                        } else {
                            theme::text_muted()
                        }),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .min_w_0()
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text_primary())
                        .child(mode.title()),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme::text_muted())
                        .child(mode.desc()),
                ),
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            if this.is_processing {
                return;
            }
            this.mode = mode;
            this.persist();
            cx.notify();
        }))
}

fn slider_row(
    label: &'static str,
    value: impl IntoElement,
    slider: impl IntoElement,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .w_full()
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(13.))
                .text_color(theme::text_secondary())
                .child(label),
        )
        .child(div().flex_1().min_w_0().child(slider))
        .child(
            div()
                .flex_shrink_0()
                .min_w(px(46.))
                .flex()
                .justify_center()
                .px(px(7.))
                .py(px(2.))
                .rounded(px(6.))
                .bg(theme::accent().alpha(0.1))
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::accent())
                .child(value),
        )
}

fn hint(text: impl IntoElement) -> impl IntoElement {
    div()
        .text_size(px(11.))
        .line_height(px(16.))
        .text_color(theme::text_muted())
        .child(text)
}

pub(crate) fn render_sidebar(
    app: &mut ImageToolApp,
    cx: &mut Context<ImageToolApp>,
) -> impl IntoElement {
    let mode = app.mode;
    let png_slider = app.png_slider.clone();
    let jpeg_slider = app.jpeg_slider.clone();
    let webp_slider = app.webp_slider.clone();
    let resize_w_input = app.resize_w_input.clone();
    let resize_h_input = app.resize_h_input.clone();

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .p(px(14.))
        .border_t(theme::hairline())
        .border_color(theme::border().alpha(0.75))
        .bg(theme::sidebar())
        .when(app.is_processing, |this| this.opacity(0.55))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .p(px(13.))
                .rounded(px(12.))
                .border(theme::hairline())
                .border_color(theme::border().alpha(0.55))
                .bg(theme::surface())
                .child(section_label("当前模式 · 参数"))
                .when(mode != ModeKey::IconGen, |this| {
                    this.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(12.))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_size(px(13.))
                                            .text_color(theme::text_secondary())
                                            .child("重命名输出文件"),
                                    )
                                    .child(
                                        Switch::new("rename")
                                            .cursor_pointer()
                                            .checked(app.rename)
                                            .disabled(app.is_processing)
                                            .on_click(cx.listener(|this, checked, _, cx| {
                                                this.rename = *checked;
                                                this.persist();
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(hint(if app.rename {
                                "添加模式后缀，如 _pngopt、_jpg 等"
                            } else {
                                "保持源文件名，仅在需要时更改后缀"
                            })),
                    )
                })
                .child(match mode {
                    ModeKey::Png => div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(slider_row(
                            "压缩程度",
                            PNG_LEVEL_SHORT[(app.png_level.clamp(1, 6) - 1) as usize],
                            Slider::new(&png_slider).disabled(app.is_processing),
                        ))
                        .child(hint(png_level_hint(app.png_level))),
                    ModeKey::Jpeg => div().flex().flex_col().gap(px(8.)).child(slider_row(
                        "质量",
                        app.jpeg_quality.to_string(),
                        Slider::new(&jpeg_slider).disabled(app.is_processing),
                    )),
                    ModeKey::Webp => div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(12.))
                                .child(
                                    div()
                                        .flex_1()
                                        .text_size(px(13.))
                                        .text_color(theme::text_secondary())
                                        .child("无损模式"),
                                )
                                .child(
                                    Switch::new("webp_lossless")
                                        .cursor_pointer()
                                        .checked(app.webp_lossless)
                                        .disabled(app.is_processing)
                                        .on_click(cx.listener(|this, checked, _, cx| {
                                            this.webp_lossless = *checked;
                                            this.persist();
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(if app.webp_lossless {
                            slider_row(
                                "质量",
                                "无损",
                                div()
                                    .h(px(20.))
                                    .w_full()
                                    .rounded_full()
                                    .bg(theme::success().alpha(0.25)),
                            )
                            .into_any_element()
                        } else {
                            slider_row(
                                "质量",
                                app.webp_quality.to_string(),
                                Slider::new(&webp_slider).disabled(app.is_processing),
                            )
                            .into_any_element()
                        }),
                    ModeKey::Resize => div()
                        .grid()
                        .grid_cols(2)
                        .gap(px(8.))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(theme::text_muted())
                                        .child("宽度"),
                                )
                                .child(
                                    TextInput::new(&resize_w_input)
                                        .border(theme::hairline())
                                        .small()
                                        .w_full()
                                        .disabled(app.is_processing),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(theme::text_muted())
                                        .child("高度"),
                                )
                                .child(
                                    TextInput::new(&resize_h_input)
                                        .border(theme::hairline())
                                        .small()
                                        .w_full()
                                        .disabled(app.is_processing),
                                ),
                        ),
                    ModeKey::IconGen => div(),
                }),
        );

    div()
        .w(px(272.))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .bg(theme::sidebar())
        .border_r(theme::hairline())
        .border_color(theme::border().alpha(0.88))
        .shadow_md()
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(12.))
                .p(px(16.))
                .pb(px(14.))
                .border_b(theme::hairline())
                .border_color(theme::border().alpha(0.65))
                .child(
                    div()
                        .w(px(4.))
                        .h(px(40.))
                        .rounded(px(4.))
                        .bg(theme::accent())
                        .shadow_sm(),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(17.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::text_primary())
                                .child("图片压缩转换"),
                        )
                        .child(
                            div()
                                .id("open_site")
                                .text_size(px(11.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::text_muted())
                                .cursor_pointer()
                                .hover(|style| style.text_color(theme::accent()))
                                .child("码客说")
                                .on_click(|_, _, cx| cx.open_url("https://www.psvmc.cn/")),
                        ),
                ),
        )
        .child(
            div()
                .id("mode_panel")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(12.))
                .child(mode_card(app, ModeKey::Png, cx))
                .child(mode_card(app, ModeKey::Jpeg, cx))
                .child(mode_card(app, ModeKey::Webp, cx))
                .child(mode_card(app, ModeKey::Resize, cx))
                .child(mode_card(app, ModeKey::IconGen, cx)),
        )
        .when(mode != ModeKey::IconGen, |this| this.child(controls))
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .px(px(14.))
                .py(px(12.))
                .border_t(theme::hairline())
                .border_color(theme::border().alpha(0.88))
                .child(
                    div()
                        .px(px(8.))
                        .py(px(2.))
                        .rounded_full()
                        .border(theme::hairline())
                        .border_color(theme::border())
                        .bg(theme::card())
                        .text_size(px(11.))
                        .text_color(theme::text_muted())
                        .child(format!("v{}", ImageToolApp::version())),
                )
                .child(
                    div()
                        .id("open_settings")
                        .px(px(12.))
                        .py(px(6.))
                        .rounded_full()
                        .border(theme::hairline())
                        .border_color(theme::border().alpha(0.8))
                        .bg(theme::card())
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text_secondary())
                        .cursor_pointer()
                        .hover(|style| {
                            style
                                .text_color(theme::accent())
                                .border_color(theme::accent().alpha(0.35))
                                .bg(theme::card_hover())
                        })
                        .child("设置")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.show_settings = true;
                            cx.notify();
                        })),
                ),
        )
}
