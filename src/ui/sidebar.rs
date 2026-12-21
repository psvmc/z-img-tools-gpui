use crate::app::{ImageToolApp, ModeKey};
use crate::backend::{ConvertFormat, ScaleMode};
use crate::ui::theme;
use crate::utils::png_level_hint;
use gpui::{BoxShadow, Context, FontWeight, IntoElement, div, point, prelude::*, px};
use gpui_component::{
    Disableable, Icon, Sizable,
    input::TextInput, slider::Slider, switch::Switch,
};

const PNG_LEVEL_SHORT: [&str; 6] = ["快速", "较快", "标准", "较强", "强力", "极限"];

/// 参数设置面板：位于文件列表右侧，与文件列表同高的圆角卡片。
pub(crate) fn render_params_sidebar(
    app: &mut ImageToolApp,
    cx: &mut Context<ImageToolApp>,
) -> impl IntoElement {
    div()
        .w(px(320.))
        .flex_shrink_0()
        .min_h_0()
        .flex()
        .flex_col()
        .rounded(px(12.))
        .border(theme::hairline())
        .border_color(theme::border().alpha(0.9))
        .bg(theme::card())
        .shadow(vec![BoxShadow {
            color: theme::card_shadow(),
            offset: point(px(0.), px(2.)),
            blur_radius: px(10.),
            spread_radius: px(0.),
        }])
        .child(
            div()
                .id("params_sidebar")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(px(12.))
                .p(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(
                            div()
                                .w(px(4.))
                                .h(px(20.))
                                .rounded_full()
                                .bg(gpui::linear_gradient(
                                    180.,
                                    gpui::linear_color_stop(theme::accent(), 0.),
                                    gpui::linear_color_stop(theme::success(), 1.),
                                )),
                        )
                        .child(
                            div()
                                .text_size(px(15.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::text_primary())
                                .child("参数设置"),
                        ),
                )
                .child(render_params_panel(app, cx)),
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
        .gap(px(10.))
        .p(px(10.))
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
                    theme::surface()
                })
                .child(
                    Icon::empty()
                        .path(mode.icon())
                        .size(px(16.))
                        .text_color(if active {
                            theme::success()
                        } else {
                            theme::text_secondary()
                        }),
                ),
        )
        .child(
            div()
                .min_w_0()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if active {
                    theme::accent()
                } else {
                    theme::text_primary()
                })
                .child(mode.title()),
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            if this.is_processing {
                return;
            }
            this.mode = mode;
            this.persist();
            cx.notify();
            // 新模式首次显示的滑块需要先经第一帧布局测量，再补一帧绘制到正确位置。
            ImageToolApp::settle_slider_layout(window, cx);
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
                .px(px(8.))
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

/// 当前模式参数设置面板，由右侧参数设置栏渲染。
pub(crate) fn render_params_panel(
    app: &mut ImageToolApp,
    cx: &mut Context<ImageToolApp>,
) -> impl IntoElement {
    let mode = app.mode;
    let png_slider = app.png_slider.clone();
    let jpeg_slider = app.jpeg_slider.clone();
    let convert_slider = app.convert_slider.clone();
    let scale_w_input = app.scale_w_input.clone();
    let scale_h_input = app.scale_h_input.clone();
    let scale_percent_input = app.scale_percent_input.clone();
    let resize_w_input = app.resize_w_input.clone();
    let resize_h_input = app.resize_h_input.clone();

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .when(app.is_processing, |this| this.opacity(0.55))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .p(px(14.))
                .rounded(px(12.))
                .border(theme::hairline())
                .border_color(theme::border().alpha(0.55))
                .bg(theme::surface())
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
                                            .text_color(theme::text_primary())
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
                    .child(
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
                                            .text_color(theme::text_primary())
                                            .child("剥离元数据"),
                                    )
                                    .child(
                                        Switch::new("strip_metadata")
                                            .cursor_pointer()
                                            .checked(app.strip_metadata)
                                            .disabled(app.is_processing)
                                            .on_click(cx.listener(|this, checked, _, cx| {
                                                this.strip_metadata = *checked;
                                                this.persist();
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(hint("移除 EXIF 等元数据，保护隐私并减小体积")),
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
                    ModeKey::Convert => div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(theme::text_muted())
                                        .child("目标格式"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .gap(px(6.))
                                        .children(
                                            [
                                                ConvertFormat::Png,
                                                ConvertFormat::Jpeg,
                                                ConvertFormat::Webp,
                                            ]
                                            .into_iter()
                                            .map(|format| {
                                                let active = app.convert_format == format;
                                                div()
                                                    .id(format.as_str())
                                                    .flex_1()
                                                    .h(px(28.))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(px(8.))
                                                    .border(theme::hairline())
                                                    .border_color(if active {
                                                        theme::success()
                                                    } else {
                                                        theme::border()
                                                    })
                                                    .bg(if active {
                                                        theme::success().alpha(0.12)
                                                    } else {
                                                        theme::card()
                                                    })
                                                    .text_size(px(12.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(if active {
                                                        theme::success()
                                                    } else {
                                                        theme::text_secondary()
                                                    })
                                                    .cursor_pointer()
                                                    .child(format.label())
                                                    .on_click(cx.listener(move |this, _, window, cx| {
                                                        if this.is_processing {
                                                            return;
                                                        }
                                                        this.convert_format = format;
                                                        this.persist();
                                                        cx.notify();
                                                        // 目标格式切换会挂载/隐藏质量滑块，补一帧让其按实测宽度重绘。
                                                        ImageToolApp::settle_slider_layout(window, cx);
                                                    }))
                                            }),
                                        ),
                                ),
                        )
                        .child(hint("源文件不会被修改，输出使用目标格式后缀"))
                        .when(app.convert_format == ConvertFormat::Webp, |this| {
                            this.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(12.))
                                    .child(
                                        div()
                                            .flex_1()
                                        .text_size(px(13.))
                                        .text_color(theme::text_primary())
                                        .child("WebP 无损"),
                                    )
                                    .child(
                                        Switch::new("convert_lossless")
                                            .cursor_pointer()
                                            .checked(app.convert_lossless)
                                            .disabled(app.is_processing)
                                            .on_click(cx.listener(|this, checked, _, cx| {
                                                this.convert_lossless = *checked;
                                                this.persist();
                                                cx.notify();
                                            })),
                                    ),
                            )
                        })
                        .when(app.convert_format != ConvertFormat::Png, |this| {
                            this.child(
                                if app.convert_format == ConvertFormat::Webp
                                    && app.convert_lossless
                                {
                                    slider_row(
                                        "质量",
                                        "无损",
                                        Slider::new(&convert_slider).disabled(true),
                                    )
                                    .into_any_element()
                                } else {
                                    slider_row(
                                        "质量",
                                        app.convert_quality.to_string(),
                                        Slider::new(&convert_slider).disabled(app.is_processing),
                                    )
                                    .into_any_element()
                                },
                            )
                        }),
                    ModeKey::Scale => div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(theme::text_muted())
                                        .child("缩放方式"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .gap(px(6.))
                                        .children(
                                            [ScaleMode::Fit, ScaleMode::Stretch, ScaleMode::Percent]
                                                .into_iter()
                                                .map(|sm| {
                                                    let active = app.scale_mode == sm;
                                                    div()
                                                        .id(sm.as_str())
                                                        .flex_1()
                                                        .h(px(28.))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .rounded(px(8.))
                                                        .border(theme::hairline())
                                                        .border_color(if active {
                                                            theme::success()
                                                        } else {
                                                            theme::border()
                                                        })
                                                        .bg(if active {
                                                            theme::success().alpha(0.12)
                                                        } else {
                                                            theme::card()
                                                        })
                                                        .text_size(px(12.))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(if active {
                                                            theme::success()
                                                        } else {
                                                            theme::text_secondary()
                                                        })
                                                        .cursor_pointer()
                                                        .child(sm.label())
                                                        .on_click(cx.listener(move |this, _, _, cx| {
                                                            if this.is_processing {
                                                                return;
                                                            }
                                                            this.scale_mode = sm;
                                                            this.persist();
                                                            cx.notify();
                                                        }))
                                                }),
                                        ),
                                ),
                        )
                        .when(app.scale_mode != ScaleMode::Percent, |this| {
                            this.child(
                                div()
                                    .grid()
                                    .grid_cols(2)
                                    .gap(px(8.))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(4.))
                                            .child(
                                                div().text_size(px(12.)).text_color(theme::text_muted()).child("宽度")
                                            )
                                            .child(
                                                TextInput::new(&scale_w_input)
                                                    .border(theme::hairline()).small().w_full()
                                                    .disabled(app.is_processing),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(4.))
                                            .child(
                                                div().text_size(px(12.)).text_color(theme::text_muted()).child("高度")
                                            )
                                            .child(
                                                TextInput::new(&scale_h_input)
                                                    .border(theme::hairline()).small().w_full()
                                                    .disabled(app.is_processing),
                                            ),
                                    ),
                            )
                        })
                        .when(app.scale_mode == ScaleMode::Percent, |this| {
                            this.child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .child(
                                        div().text_size(px(12.)).text_color(theme::text_muted()).child("缩放百分比（%）")
                                    )
                                    .child(
                                        TextInput::new(&scale_percent_input)
                                            .border(theme::hairline()).small().w_full()
                                            .disabled(app.is_processing),
                                    ),
                            )
                        })
                        .when(app.scale_mode == ScaleMode::Fit, |this| {
                            this.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(12.))
                                    .child(
                                        div().flex_1().text_size(px(13.)).text_color(theme::text_primary()).child("允许放大")
                                    )
                                    .child(
                                        Switch::new("scale_upscale")
                                            .cursor_pointer()
                                            .checked(app.scale_upscale)
                                            .disabled(app.is_processing)
                                            .on_click(cx.listener(|this, checked, _, cx| {
                                                this.scale_upscale = *checked;
                                                this.persist();
                                                cx.notify();
                                            })),
                                    ),
                            )
                        })
                        .child(hint("等比模式填一项即可，另一项按原图比例计算")),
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
                    ModeKey::Crop => div(),
                    ModeKey::IconGen => div(),
                }),
        )
}

pub(crate) fn render_sidebar(
    app: &mut ImageToolApp,
    cx: &mut Context<ImageToolApp>,
) -> impl IntoElement {
    div()
        .w(px(184.))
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
                .child(mode_card(app, ModeKey::Convert, cx))
                .child(mode_card(app, ModeKey::Resize, cx))
                .child(mode_card(app, ModeKey::Scale, cx))
                .child(mode_card(app, ModeKey::Crop, cx))
                .child(mode_card(app, ModeKey::IconGen, cx)),
        )
        .child(
            div()
                .flex_shrink_0()
                .h(px(38.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .px(px(14.))
                .bg(theme::sidebar())
                .border_t(theme::hairline())
                .border_color(theme::border().alpha(0.9))
                .child(
                    div()
                        .h(px(26.))
                        .flex()
                        .items_center()
                        .px(px(10.))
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
                        .h(px(26.))
                        .flex()
                        .items_center()
                        .px(px(12.))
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
