use crate::app::{ImageToolApp, UpdateState};
use crate::ui::{sidebar, theme};
use crate::update::UpdateInfo;
use crate::utils::format_bytes_u64;
use gpui::{
    Context, FontWeight, IntoElement, KeyDownEvent, MouseButton, div, prelude::*, px, relative,
};
use gpui_component::{
    Disableable, Icon, Sizable,
    button::{Button, ButtonVariants as _},
    switch::Switch,
};

pub(crate) fn render_confirm(
    app: &ImageToolApp,
    cx: &mut Context<ImageToolApp>,
) -> impl IntoElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .occlude()
        .track_focus(&app.dialog_focus)
        .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
            match event.keystroke.key.as_str() {
                "escape" => this.cancel_confirm(cx),
                "enter" => this.confirm_start(cx),
                _ => {}
            }
        }))
        .bg(theme::overlay())
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.cancel_confirm(cx);
            }),
        )
        .child(
            div()
                .w(px(380.))
                .max_w(px(520.))
                .p(px(24.))
                .rounded(px(16.))
                .border(theme::hairline())
                .border_color(theme::border())
                .bg(theme::card())
                .shadow_xl()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(16.))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .size(px(44.))
                        .rounded_full()
                        .bg(theme::warning_soft())
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            Icon::empty()
                                .path("icons/warning-triangle.svg")
                                .size(px(24.))
                                .text_color(theme::warning()),
                        ),
                )
                .child(
                    div()
                        .text_size(px(14.))
                        .line_height(px(22.))
                        .text_center()
                        .text_color(theme::text_secondary())
                        .child(app.confirm_message.clone()),
                )
                .child(
                    div()
                        .flex()
                        .w_full()
                        .gap(px(10.))
                        .child(
                            Button::new("confirm_cancel")
                                .border(theme::hairline())
                                .cursor_pointer()
                                .flex_1()
                                .h(px(36.))
                                .icon(Icon::empty().path("icons/x.svg"))
                                .label("取消")
                                .on_click(cx.listener(|this, _, _, cx| this.cancel_confirm(cx))),
                        )
                        .child(
                            Button::new("confirm_ok")
                                .border(theme::hairline())
                                .cursor_pointer()
                                .primary()
                                .flex_1()
                                .h(px(36.))
                                .icon(Icon::empty().path("icons/check.svg"))
                                .label("确认")
                                .on_click(cx.listener(|this, _, _, cx| this.confirm_start(cx))),
                        ),
                ),
        )
}

fn plain_notes(notes: &str) -> String {
    notes
        .lines()
        .map(|line| {
            let trimmed = line.trim();
            let stripped = trimmed.trim_start_matches('#').trim_start();
            match stripped.strip_prefix("- ") {
                Some(rest) => format!("• {rest}"),
                None => stripped.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_update_available(info: &UpdateInfo, cx: &mut Context<ImageToolApp>) -> impl IntoElement {
    let notes = plain_notes(info.notes.trim());
    let has_asset = info.asset_url.is_some();
    let release_url = info.release_url.clone();

    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(12.))
        .rounded(px(10.))
        .border(theme::hairline())
        .border_color(theme::success().alpha(0.45))
        .bg(theme::success().alpha(0.06))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text_primary())
                        .child(format!("发现新版本 v{}", info.version)),
                )
                .child(
                    div()
                        .id("update_notes_link")
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::accent())
                        .cursor_pointer()
                        .hover(|style| style.text_color(theme::accent_hover()))
                        .child("查看更新说明")
                        .on_click(move |_, _, cx| cx.open_url(&release_url)),
                ),
        )
        .when(!notes.is_empty(), |this| {
            this.child(
                div()
                    .id("update_notes")
                    .max_h(px(96.))
                    .overflow_y_scroll()
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .text_color(theme::text_muted())
                    .child(notes),
            )
        })
        .child(
            div()
                .flex()
                .gap(px(8.))
                .w_full()
                .child(
                    Button::new("update_install")
                        .border(theme::hairline())
                        .cursor_pointer()
                        .primary()
                        .flex_1()
                        .h(px(36.))
                        .label(if has_asset {
                            "下载并安装"
                        } else {
                            "前往下载"
                        })
                        .on_click(cx.listener(|this, _, _, cx| this.install_update(cx))),
                )
                .child(
                    Button::new("update_later")
                        .border(theme::hairline())
                        .cursor_pointer()
                        .ghost()
                        .flex_1()
                        .h(px(36.))
                        .label("稍后")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.update_state = UpdateState::Idle;
                            cx.notify();
                        })),
                ),
        )
}

fn render_update_downloading(written: u64, total: Option<u64>) -> impl IntoElement {
    let total = total.filter(|total| *total > 0);
    let fraction = total
        .map(|total| (written as f32 / total as f32).clamp(0.0, 1.0))
        .unwrap_or(0.0);
    let label = match total {
        Some(total) => format!(
            "正在下载更新… {:.0}%（{} / {}）",
            fraction * 100.0,
            format_bytes_u64(written),
            format_bytes_u64(total)
        ),
        None => format!("正在下载更新… {}", format_bytes_u64(written)),
    };

    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(12.))
                .text_color(theme::text_secondary())
                .child(label),
        )
        .child(
            div()
                .w_full()
                .h(px(6.))
                .rounded_full()
                .bg(theme::input_bg())
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(relative(fraction))
                        .rounded_full()
                        .bg(theme::accent()),
                ),
        )
}

fn render_update_area(app: &mut ImageToolApp, cx: &mut Context<ImageToolApp>) -> impl IntoElement {
    match app.update_state.clone() {
        UpdateState::Available(info) => render_update_available(&info, cx).into_any_element(),
        UpdateState::Downloading { written, total } => {
            render_update_downloading(written, total).into_any_element()
        }
        other => {
            let (message, color) = match other {
                UpdateState::Checking => (
                    "正在从 GitHub 检查更新…".to_string(),
                    theme::text_secondary(),
                ),
                UpdateState::UpToDate => ("已是最新版本。".to_string(), theme::success()),
                UpdateState::Error(error) => (error, theme::danger()),
                _ => (
                    "从 GitHub 获取最新版本并下载安装。".to_string(),
                    theme::text_muted(),
                ),
            };

            div()
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(color)
                .child(message)
                .into_any_element()
        }
    }
}

pub(crate) fn render_settings(
    app: &mut ImageToolApp,
    cx: &mut Context<ImageToolApp>,
) -> impl IntoElement {
    let checking = matches!(&app.update_state, UpdateState::Checking);
    let show_check = !matches!(
        &app.update_state,
        UpdateState::Available(_) | UpdateState::Downloading { .. }
    );

    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .occlude()
        .track_focus(&app.dialog_focus)
        .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
            if event.keystroke.key == "escape" {
                this.show_settings = false;
                cx.notify();
            }
        }))
        .bg(theme::overlay())
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.show_settings = false;
                cx.notify();
            }),
        )
        .child(
            div()
                .w(px(420.))
                .rounded(px(16.))
                .bg(theme::card())
                .border(theme::hairline())
                .border_color(theme::border())
                .shadow_xl()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .px(px(16.))
                        .py(px(14.))
                        .border_b(theme::hairline())
                        .border_color(theme::border())
                        .child(
                            div()
                                .text_size(px(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::text_primary())
                                .child("设置"),
                        )
                        .child(
                            Button::new("settings_close")
                                .border(theme::hairline())
                                .cursor_pointer()
                                .ghost()
                                .icon(Icon::empty().path("icons/x.svg"))
                                .tooltip("关闭")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.show_settings = false;
                                    cx.notify();
                                })),
                        ),
                )
                .child(
                    div()
                        .p(px(16.))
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
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text_secondary())
                                        .child("深色模式"),
                                )
                                .child(
                                    Switch::new("dark_mode")
                                        .cursor_pointer()
                                        .checked(theme::is_dark())
                                        .on_click(cx.listener(|this, checked, _, cx| {
                                            this.set_dark_mode(*checked, cx)
                                        })),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::text_secondary())
                                .child("软件更新"),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .child(
                                    div()
                                        .flex_1()
                                        .h(px(28.))
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(12.))
                                        .child(
                                            div()
                                                .text_size(px(12.))
                                                .text_color(theme::text_secondary())
                                                .child("当前版本"),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(12.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme::text_primary())
                                                .child(format!("v{}", ImageToolApp::version())),
                                        ),
                                )
                                .when(show_check, |this| {
                                    this.child(
                                        Button::new("check_update")
                                            .border(theme::hairline())
                                            .cursor_pointer()
                                            .primary()
                                            .small()
                                            .h(px(28.))
                                            .label(if checking {
                                                "检查中…"
                                            } else {
                                                "检查更新"
                                            })
                                            .disabled(checking)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.check_update(cx)
                                            })),
                                    )
                                }),
                        )
                        .child(render_update_area(app, cx))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(10.))
                                .pt(px(12.))
                                .border_t(theme::hairline())
                                .border_color(theme::border().alpha(0.75))
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text_secondary())
                                        .child("关于"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(12.))
                                        .py(px(4.))
                                        .child(
                                            div()
                                                .text_size(px(12.))
                                                .text_color(theme::text_secondary())
                                                .child("作者"),
                                        )
                                        .child(
                                            div()
                                                .id("author_link")
                                                .flex()
                                                .items_center()
                                                .gap(px(4.))
                                                .text_size(px(12.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme::accent())
                                                .cursor_pointer()
                                                .hover(|style| {
                                                    style.text_color(theme::accent_hover())
                                                })
                                                .child("码客说")
                                                .child(div().text_size(px(11.)).child("↗"))
                                                .on_click(|_, _, cx| {
                                                    cx.open_url("https://www.psvmc.cn/me/")
                                                }),
                                        ),
                                ),
                        ),
                ),
        )
}

/// 参数设置弹窗：把原来侧边栏内嵌的参数面板移到弹窗中。
pub(crate) fn render_params(app: &mut ImageToolApp, cx: &mut Context<ImageToolApp>) -> impl IntoElement {
    let mode_title = app.mode.title();
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .occlude()
        .track_focus(&app.dialog_focus)
        .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
            if event.keystroke.key == "escape" {
                this.show_params = false;
                cx.notify();
            }
        }))
        .bg(theme::overlay())
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.show_params = false;
                cx.notify();
            }),
        )
        .child(
            div()
                .w(px(420.))
                .max_h(px(560.))
                .rounded(px(16.))
                .border(theme::hairline())
                .border_color(theme::border())
                .bg(theme::card())
                .shadow_xl()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .px(px(16.))
                        .py(px(14.))
                        .border_b(theme::hairline())
                        .border_color(theme::border())
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(
                                    div()
                                        .text_size(px(15.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text_primary())
                                        .child("参数设置"),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(theme::text_muted())
                                        .child(mode_title),
                                ),
                        )
                        .child(
                            Button::new("params_close")
                                .border(theme::hairline())
                                .cursor_pointer()
                                .ghost()
                                .icon(Icon::empty().path("icons/x.svg"))
                                .tooltip("关闭")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.show_params = false;
                                    cx.notify();
                                })),
                        ),
                )
                .child(
                    div()
                        .p(px(16.))
                        .child(sidebar::render_params_panel(app, cx)),
                ),
        )
}
