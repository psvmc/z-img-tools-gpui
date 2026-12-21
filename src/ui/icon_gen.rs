use crate::app::ImageToolApp;
use crate::backend::IconGenTarget;
use crate::ui::file_queue::{render_empty, render_status_bar};
use crate::ui::theme;
use crate::utils::{format_bytes_u64, short_name};
use gpui::{
    Context, Corner, FontWeight, IntoElement, MouseButton, anchored, deferred, div, point,
    prelude::*, px,
};
use gpui_component::{
    Disableable, Icon, Sizable,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
};

fn target_menu_item(
    current: IconGenTarget,
    target: IconGenTarget,
    cx: &mut Context<ImageToolApp>,
) -> gpui::AnyElement {
    let selected = target == current;
    div()
        .id(target.label())
        .h(px(28.))
        .px(px(8.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .text_size(px(13.))
        .text_color(theme::text_primary())
        .when(selected, |this| this.bg(theme::menu_tint()))
        .when(!selected, |this| {
            this.hover(|this| this.bg(theme::menu_tint().alpha(0.55)))
        })
        .child(
            div()
                .w(px(14.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .children(selected.then(|| {
                    Icon::empty()
                        .path("icons/check.svg")
                        .size(px(12.))
                        .text_color(theme::accent())
                })),
        )
        .child(div().min_w_0().truncate().child(target.label()))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                this.icon_target = target;
                this.icon_target_open = false;
                cx.notify();
            }),
        )
        .into_any_element()
}

fn path_row(label: &'static str, value: impl IntoElement, empty: bool) -> impl IntoElement {
    div()
        .flex()
        .items_start()
        .gap(px(12.))
        .child(
            div()
                .w(px(72.))
                .flex_shrink_0()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::text_secondary())
                .child(label),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(13.))
                .text_color(if empty {
                    theme::text_muted()
                } else {
                    theme::text_primary()
                })
                .child(value),
        )
}

fn render_result_item(result: &crate::backend::IconGenResult) -> impl IntoElement {
    let ok = result.success;
    let border = if ok {
        theme::success().alpha(0.45)
    } else {
        theme::danger().alpha(0.45)
    };
    let bg = if ok {
        theme::success().alpha(0.06)
    } else {
        theme::danger().alpha(0.06)
    };

    div()
        .flex()
        .items_start()
        .gap(px(10.))
        .p(px(12.))
        .rounded(px(10.))
        .border(theme::hairline())
        .border_color(border)
        .bg(bg)
        .child(
            Icon::empty()
                .path(if ok {
                    "icons/check.svg"
                } else {
                    "icons/circle-x.svg"
                })
                .size(px(20.))
                .text_color(if ok {
                    theme::success()
                } else {
                    theme::danger()
                }),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_size(px(13.))
                        .text_color(theme::text_primary())
                        .child(result.filename.clone()),
                )
                .when_some(result.file_size, |this, size| {
                    this.child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme::text_muted())
                            .child(format_bytes_u64(size)),
                    )
                })
                .when_some(result.message.clone(), |this, message| {
                    this.child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_color(theme::danger())
                            .child(message),
                    )
                }),
        )
}

pub(crate) fn render_icon_gen(
    app: &mut ImageToolApp,
    cx: &mut Context<ImageToolApp>,
) -> impl IntoElement {
    let source_text = match &app.icon_source {
        Some(path) => match app.icon_source_size {
            Some(size) => format!("{}（{}）", short_name(path), format_bytes_u64(size)),
            None => short_name(path),
        },
        None => "未选择".to_string(),
    };
    let output_text = app
        .icon_output_dir
        .clone()
        .unwrap_or_else(|| "未选择".to_string());
    let source_empty = app.icon_source.is_none();
    let output_empty = app.icon_output_dir.is_none();
    let results = app.icon_results.clone();
    let success_count = results.iter().filter(|result| result.success).count();
    let total_bytes: u64 = results
        .iter()
        .filter(|result| result.success)
        .filter_map(|result| result.file_size)
        .sum();

    let generate_disabled = app.is_generating || source_empty || output_empty;

    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .bg(theme::main_bg())
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .gap(px(12.))
                .p(px(16.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .min_w_0()
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .text_size(px(17.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme::text_primary())
                                        .child("图标生成"),
                                )
                                .child(
                                    div()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_size(px(12.))
                                        .line_height(px(16.))
                                        .text_color(theme::text_muted())
                                        .child("从 PNG 生成多尺寸图标"),
                                ),
                        )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            Button::new("icon_source").border(theme::hairline())
                                .cursor_pointer()
                                .primary()
                                .disabled(app.is_generating)
                                .icon(Icon::empty().path("icons/plus.svg"))
                                .label("选择PNG图片")
                                .on_click(cx.listener(|this, _, _, cx| this.pick_icon_source(cx))),
                        )
                        .child(
                            Button::new("icon_output").border(theme::hairline())
                                .cursor_pointer()
                                .ghost()
                                .text_color(theme::success())
                                .disabled(app.is_generating)
                                .icon(Icon::empty().path("icons/folder.svg"))
                                .label("输出目录")
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.pick_icon_output_dir(cx)),
                                ),
                        )
                        .child(div().w(theme::hairline()).h(px(24.)).bg(theme::border()))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text_secondary())
                                        .child("目标平台"),
                                )
                                .child({
                                    let current = app.icon_target;
                                    div()
                                        .relative()
                                        .child(
                                            Button::new("icon_target")
                                                .border(theme::hairline())
                                                .bg(theme::accent().alpha(0.08))
                                                .rounded(px(8.))
                                                .shadow_none()
                                                .cursor_pointer()
                                                .small()
                                                .h(px(28.))
                                                .w(px(164.))
                                                .custom(
                                                    ButtonCustomVariant::new(cx)
                                                        .color(theme::accent().alpha(0.08))
                                                        .foreground(theme::text_primary())
                                                        .border(theme::accent())
                                                        .hover(theme::accent().alpha(0.16))
                                                        .active(theme::accent().alpha(0.24)),
                                                )
                                                .disabled(app.is_generating)
                                                .child(
                                                    div()
                                                        .w(px(140.))
                                                        .flex()
                                                        .items_center()
                                                        .justify_between()
                                                        .gap(px(6.))
                                                        .child(
                                                            div()
                                                                .min_w_0()
                                                                .truncate()
                                                                .text_size(px(13.))
                                                                .child(current.label()),
                                                        )
                                                        .child(
                                                            Icon::empty()
                                                                .path("icons/chevron-down.svg")
                                                                .size(px(14.))
                                                                .text_color(theme::accent()),
                                                        ),
                                                )
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.icon_target_open = true;
                                                    cx.notify();
                                                })),
                                        )
                                        .when(app.icon_target_open && !app.is_generating, |this| {
                                            this.child(
                                                deferred(
                                                    anchored()
                                                        .anchor(Corner::TopLeft)
                                                        .offset(point(px(0.), px(4.)))
                                                        .child(
                                                            div()
                                                                .min_w(px(164.))
                                                                .p(px(4.))
                                                                .flex()
                                                                .flex_col()
                                                                .gap(px(2.))
                                                                .bg(theme::card())
                                                                .border(theme::hairline())
                                                                .border_color(theme::border())
                                                                .rounded(px(10.))
                                                                .shadow_lg()
                                                                .children(
                                                                    IconGenTarget::ALL
                                                                        .into_iter()
                                                                        .map(|target| {
                                                                            target_menu_item(
                                                                                current, target, cx,
                                                                            )
                                                                        }),
                                                                ),
                                                        ),
                                                )
                                                .with_priority(1),
                                            )
                                        })
                                }),
                        )
                        .child(div().flex_1())
                        .child(
                            Button::new("generate_icons").border(theme::hairline())
                                .cursor_pointer()
                                .success()
                                .disabled(generate_disabled)
                                .icon(Icon::empty().path("icons/bolt.svg"))
                                .label(if app.is_generating {
                                    "生成中…"
                                } else {
                                    "生成图标"
                                })
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.start_icon_gen(cx)),
                                ),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(14.))
                .rounded(px(12.))
                .border(theme::hairline())
                .border_color(theme::border())
                .bg(theme::card())
                .child(path_row("源文件", source_text, source_empty))
                .child(path_row("输出目录", output_text, output_empty)),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .gap(px(10.))
                .p(px(14.))
                .rounded(px(12.))
                .border(theme::hairline())
                .border_color(theme::border())
                .bg(theme::card())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::text_secondary())
                                .child("生成结果"),
                        )
                        .when(!app.is_generating && !results.is_empty(), |this| {
                            this.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .text_size(px(12.))
                                    .text_color(theme::text_muted())
                                    .child("总大小")
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::text_secondary())
                                            .child(format_bytes_u64(total_bytes)),
                                    )
                                    .child("·")
                                    .child(format!("{success_count} / {} 成功", results.len())),
                            )
                        }),
                )
                .child(if app.is_generating {
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(10.))
                        .text_size(px(13.))
                        .text_color(theme::text_secondary())
                        .child("正在生成图标，请稍候…")
                        .into_any_element()
                } else {
                    div()
                        .id("icon_results_scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .child(if results.is_empty() {
                            render_empty("尚未生成。请完成上方源文件与输出目录选择后，点击「生成图标」。")
                                .into_any_element()
                        } else {
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(8.))
                                .children(results.iter().map(|result| {
                                    render_result_item(result).into_any_element()
                                }))
                                .into_any_element()
                        })
                        .into_any_element()
                }),
        )
        )
        .child(render_status_bar(
            app,
            app.is_generating,
            format!("{} 个结果", results.len()),
        ))
}
