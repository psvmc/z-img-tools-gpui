use crate::app::ImageToolApp;
use crate::ui::{file_queue, sidebar};
use gpui::{div, prelude::*, px, rgb, Context, Render, Window};

impl Render for ImageToolApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0xf5f7fa))
            .text_color(rgb(0x1a1d2e))
            .p_0()
            .flex()
            .flex_col()
            .gap_0()
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .p_4()
                    .gap_4()
                    .bg(rgb(0xf5f7fa))
                    .child(sidebar::render_sidebar(self, cx))
                    .child(file_queue::render_file_queue(self, cx)),
            )
            .child(
                div()
                    .h(px(36.0))
                    .bg(rgb(0xffffff))
                    .border_t_1()
                    .border_color(rgb(0xdde1ee))
                    .px_4()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .text_color(rgb(0x8b90a5))
                    .child(div().child(self.status_text.clone()))
                    .child(div().child(format!("{} 个文件", self.paths.len()))),
            )
    }
}
