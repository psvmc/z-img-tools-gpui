use crate::app::{ToastKind, ToastState};
use crate::ui::theme;
use gpui::{div, prelude::*, px, FontWeight, IntoElement};
use gpui_component::Icon;

pub(crate) fn render_toast(toast: &ToastState) -> impl IntoElement {
    let (bar, icon) = match toast.kind {
        ToastKind::Default => (theme::accent(), "icons/alert-circle.svg"),
        ToastKind::Success => (theme::success(), "icons/circle-check.svg"),
        ToastKind::Warning => (theme::warning(), "icons/warning-triangle.svg"),
        ToastKind::Error => (theme::danger(), "icons/circle-x.svg"),
    };

    div()
        .absolute()
        .bottom(px(24.))
        .left(px(0.))
        .right(px(0.))
        .flex()
        .justify_center()
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(12.))
                .min_w(px(320.))
                .max_w(px(440.))
                .px(px(16.))
                .py(px(14.))
                .rounded(px(12.))
                .border(theme::hairline())
                .border_l_4()
                .border_color(bar)
                .bg(theme::card())
                .shadow_lg()
                .child(
                    Icon::empty()
                        .path(icon)
                        .size(px(22.))
                        .text_color(bar),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(px(20.))
                        .text_color(theme::text_primary())
                        .child(toast.message.clone()),
                ),
        )
}
