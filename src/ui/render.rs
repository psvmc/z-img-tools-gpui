use crate::app::ImageToolApp;
use crate::ui::{dialogs, file_queue, sidebar, theme, toast};
use gpui::{div, prelude::*, Context, IntoElement, Render, Window};

impl Render for ImageToolApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(sidebar::render_sidebar(self, cx))
            .child(file_queue::render_main(self, cx));

        let toast = self.toast.clone();
        let confirm = self
            .show_confirm
            .then(|| dialogs::render_confirm(self, cx).into_any_element());
        let settings = self
            .show_settings
            .then(|| dialogs::render_settings(self, cx).into_any_element());

        let mut root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::shell())
            .text_color(theme::text_primary())
            .font_family("Microsoft YaHei UI")
            .child(body);

        if let Some(toast) = toast {
            root = root.child(toast::render_toast(&toast).into_any_element());
        }
        if let Some(confirm) = confirm {
            root = root.child(confirm);
        }
        if let Some(settings) = settings {
            root = root.child(settings);
        }

        root
    }
}
