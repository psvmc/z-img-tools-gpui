#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod assets;
mod backend;
mod config;
mod ui;
mod update;
mod utils;

use app::ImageToolApp;
use assets::Assets;
use gpui::{
    App, AppContext as _, Application, Bounds, WindowBounds, WindowOptions, px, size, white,
};
use gpui_component::{
    Root,
    theme::{Theme, ThemeMode},
};

pub(crate) fn configure_theme(cx: &mut App) {
    let mode = if ui::theme::is_dark() {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, None, cx);
    let theme = Theme::global_mut(cx);

    theme.primary = ui::theme::accent();
    theme.primary_hover = ui::theme::accent_hover();
    theme.primary_active = ui::theme::accent();
    theme.primary_foreground = white();

    theme.background = ui::theme::shell();
    theme.foreground = ui::theme::text_primary();
    theme.border = ui::theme::border();
    theme.input = ui::theme::border();
    theme.muted = ui::theme::input_bg();
    theme.muted_foreground = ui::theme::text_muted();

    theme.secondary = ui::theme::card_hover();
    theme.secondary_hover = ui::theme::card_active();
    theme.secondary_active = ui::theme::border().alpha(0.4);
    theme.secondary_foreground = ui::theme::text_primary();

    theme.success = ui::theme::success();
    theme.success_hover = ui::theme::success();
    theme.success_active = ui::theme::success();
    theme.success_foreground = white();
    theme.danger = ui::theme::danger();
    theme.danger_hover = ui::theme::danger();
    theme.danger_active = ui::theme::danger();
    theme.danger_foreground = white();
    theme.warning = ui::theme::warning();
    theme.warning_foreground = ui::theme::text_primary();
    theme.info = ui::theme::info();
    theme.info_hover = ui::theme::info();
    theme.info_active = ui::theme::info();
    theme.info_foreground = white();

    theme.list = white();
    theme.list_hover = ui::theme::card_hover();
    theme.list_active = ui::theme::accent_soft();
    theme.list_active_border = ui::theme::accent();
    theme.list_head = ui::theme::shell();
    theme.list_even = white();
    theme.popover = white();
    theme.popover_foreground = ui::theme::text_primary();
    theme.accent = ui::theme::menu_tint();
    theme.accent_foreground = ui::theme::text_primary();
    theme.selection = ui::theme::accent().alpha(0.25);
    theme.caret = ui::theme::text_primary();
    theme.scrollbar = ui::theme::main_bg();
    theme.scrollbar_thumb = ui::theme::border_light();
    theme.scrollbar_thumb_hover = ui::theme::text_muted();
    theme.switch = ui::theme::border();
    theme.slider_bar = ui::theme::accent();
    theme.slider_thumb = white();
    theme.ring = ui::theme::accent();

    theme.radius = ui::theme::radius();
    theme.radius_lg = ui::theme::radius_lg();
    theme.font_size = px(14.);
    theme.font_family = "Microsoft YaHei UI".into();
    theme.shadow = true;
}

fn main() {
    Application::new().with_assets(Assets).run(|cx: &mut App| {
        gpui_component::init(cx);
        ui::theme::set_dark(crate::config::load().dark_mode);
        configure_theme(cx);

        let bounds = Bounds::centered(None, size(px(1080.0), px(720.0)), cx);
        let title = format!("图片压缩转换 v{}", ImageToolApp::version());
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some(title.into()),
                    appears_transparent: false,
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| {
                ui::theme::set_scale_factor(window.scale_factor());
                let view = cx.new(|cx| ImageToolApp::new(window, cx));
                cx.new(|cx| Root::new(view.into(), window, cx))
            },
        )
        .expect("failed to open gpui window");
        cx.activate(true);
    });
}
