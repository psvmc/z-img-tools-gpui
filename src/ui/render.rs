use crate::app::ImageToolApp;
use crate::ui::{dialogs, file_queue, sidebar, theme, title_bar, toast};
use gpui::{Context, IntoElement, MouseButton, Render, Window, div, prelude::*};

impl Render for ImageToolApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 弹窗打开时把焦点移到最上层弹窗上，键盘事件才会沿焦点路径
        // 派发到弹窗的 on_key_down（见 dialogs.rs）。
        let focus_handle = if self.show_update_dialog {
            Some(&self.update_dialog_focus)
        } else if self.show_confirm || self.show_settings {
            Some(&self.dialog_focus)
        } else {
            None
        };
        if let Some(handle) = focus_handle {
            if !handle.is_focused(window) {
                window.focus(handle);
            }
        }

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
        let update_dialog = self
            .show_update_dialog
            .then(|| dialogs::render_update_dialog(self, cx).into_any_element());

        let mut root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::shell())
            .text_color(theme::text_primary())
            .font_family("Microsoft YaHei UI")
            .child(title_bar::render_title_bar(window))
            .child(body);

        if self.icon_target_open {
            root = root.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.icon_target_open = false;
                            cx.notify();
                        }),
                    ),
            );
        }

        if let Some(confirm) = confirm {
            root = root.child(confirm);
        }
        if let Some(settings) = settings {
            root = root.child(settings);
        }
        if let Some(update_dialog) = update_dialog {
            root = root.child(update_dialog);
        }
        if let Some(toast) = toast {
            root = root.child(toast::render_toast(&toast).into_any_element());
        }

        root
    }
}
