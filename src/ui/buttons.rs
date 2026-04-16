use crate::app::ImageToolApp;
use gpui::{div, prelude::*, rgb, Context};

pub(crate) fn mode_radio_card(
    id: &'static str,
    icon: &'static str,
    title: &'static str,
    desc: &'static str,
    active: bool,
    cx: &mut Context<ImageToolApp>,
    on_click: impl Fn(&mut ImageToolApp, &mut Context<ImageToolApp>) + 'static,
) -> impl IntoElement {
    let border = if active {
        rgb(0x6366f1)
    } else {
        rgb(0xe8eaef)
    };
    let bg = if active { rgb(0xeef2ff) } else { rgb(0xffffff) };
    div()
        .id(id)
        .px_3()
        .py_1p5()
        .bg(bg)
        .rounded_md()
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .flex()
        .gap_3()
        .items_start()
        .child(
            div()
                .text_sm()
                .text_color(if active {
                    rgb(0x6366f1)
                } else {
                    rgb(0x8b90a5)
                })
                .child(icon),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(rgb(0x1a1d2e))
                        .child(title),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x8b90a5))
                        .child(desc),
                ),
        )
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
}

pub(crate) fn btn_primary(
    id: &'static str,
    label: &'static str,
    cx: &mut Context<ImageToolApp>,
    on_click: impl Fn(&mut ImageToolApp, &mut Context<ImageToolApp>) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px_3()
        .py_1p5()
        .bg(rgb(0x6366f1))
        .text_color(rgb(0xffffff))
        .rounded_md()
        .cursor_pointer()
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(label)
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
}

pub(crate) fn btn_teal_solid(
    id: &'static str,
    label: &'static str,
    cx: &mut Context<ImageToolApp>,
    on_click: impl Fn(&mut ImageToolApp, &mut Context<ImageToolApp>) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px_3()
        .py_1p5()
        .bg(rgb(0x0d9488))
        .text_color(rgb(0xffffff))
        .rounded_md()
        .cursor_pointer()
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(label)
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
}

pub(crate) fn btn_slate_solid(
    id: &'static str,
    label: &'static str,
    cx: &mut Context<ImageToolApp>,
    on_click: impl Fn(&mut ImageToolApp, &mut Context<ImageToolApp>) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px_3()
        .py_1p5()
        .bg(rgb(0x64748b))
        .text_color(rgb(0xffffff))
        .rounded_md()
        .cursor_pointer()
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(label)
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
}

pub(crate) fn btn_danger_solid(
    id: &'static str,
    label: &'static str,
    cx: &mut Context<ImageToolApp>,
    on_click: impl Fn(&mut ImageToolApp, &mut Context<ImageToolApp>) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px_3()
        .py_1p5()
        .bg(rgb(0xef4444))
        .text_color(rgb(0xffffff))
        .rounded_md()
        .cursor_pointer()
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(label)
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
}
