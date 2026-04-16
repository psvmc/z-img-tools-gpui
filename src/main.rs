mod app;
mod backend;
mod ui;
mod utils;

use app::ImageToolApp;
use gpui::{
    prelude::*, px, size, App, Application, Bounds, KeyBinding, WindowBounds, WindowOptions,
};

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.bind_keys([
            KeyBinding::new("backspace", ui::number_input::Backspace, None),
            KeyBinding::new("delete", ui::number_input::Delete, None),
            KeyBinding::new("left", ui::number_input::Left, None),
            KeyBinding::new("right", ui::number_input::Right, None),
            KeyBinding::new("shift-left", ui::number_input::SelectLeft, None),
            KeyBinding::new("shift-right", ui::number_input::SelectRight, None),
            KeyBinding::new("cmd-a", ui::number_input::SelectAll, None),
            KeyBinding::new("ctrl-a", ui::number_input::SelectAll, None),
            KeyBinding::new("cmd-v", ui::number_input::Paste, None),
            KeyBinding::new("ctrl-v", ui::number_input::Paste, None),
            KeyBinding::new("cmd-c", ui::number_input::Copy, None),
            KeyBinding::new("ctrl-c", ui::number_input::Copy, None),
            KeyBinding::new("cmd-x", ui::number_input::Cut, None),
            KeyBinding::new("ctrl-x", ui::number_input::Cut, None),
            KeyBinding::new("home", ui::number_input::Home, None),
            KeyBinding::new("end", ui::number_input::End, None),
            KeyBinding::new("ctrl-cmd-space", ui::number_input::ShowCharacterPalette, None),
        ]);
        let bounds = Bounds::centered(None, size(px(1200.0), px(680.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("图片压缩转换".into()),
                    appears_transparent: false,
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| ImageToolApp::new(window, cx)),
        )
        .expect("failed to open gpui window");
        cx.activate(true);
    });
}
