use crate::app::{ImageToolApp, ToastKind};
use crate::ui::theme;
use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement, MouseButton};
use gpui_component::{
    button::{Button, ButtonVariants as _},
    Icon,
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
                                .flex_1()
                                .h(px(36.))
                                .icon(Icon::empty().path("icons/x.svg"))
                                .label("取消")
                                .on_click(cx.listener(|this, _, _, cx| this.cancel_confirm(cx))),
                        )
                        .child(
                            Button::new("confirm_ok")
                                .border(theme::hairline())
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

pub(crate) fn render_settings(
    _app: &ImageToolApp,
    cx: &mut Context<ImageToolApp>,
) -> impl IntoElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .occlude()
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
                .w(px(360.))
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
                        .py(px(13.))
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
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::text_secondary())
                                .child("软件更新"),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(12.))
                                .px(px(10.))
                                .py(px(8.))
                                .rounded(px(8.))
                                .bg(theme::input_bg())
                                .border(theme::hairline())
                                .border_color(theme::border().alpha(0.75))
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
                        .child(
                            div()
                                .text_size(px(12.))
                                .line_height(px(18.))
                                .text_color(theme::text_muted())
                                .child("当前 GPUI 版本暂未接入自动更新。"),
                        )
                        .child(
                            Button::new("check_update")
                                .border(theme::hairline())
                                .primary()
                                .w_full()
                                .h(px(36.))
                                .label("检查更新")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.show_toast(
                                        "当前 GPUI 版本暂未接入自动更新",
                                        ToastKind::Default,
                                        cx,
                                    );
                                })),
                        ),
                ),
        )
}
