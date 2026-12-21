//! 自定义顶部标题栏：关闭系统原生标题栏，由应用自绘白底栏（品牌标识 + 窗口控制按钮），
//! 与侧边栏、底部状态栏风格保持一致。

use crate::ui::theme;
use gpui::{
    FontWeight, InteractiveElement, IntoElement, ParentElement, Pixels, Styled, Window,
    WindowControlArea, div, px,
};
use gpui_component::Icon;

pub(crate) const TITLE_BAR_HEIGHT: Pixels = px(38.);

/// 隐藏系统标题栏、由 [`render_title_bar`] 绘制的窗口配置。
/// 仍保留窗口标题供任务栏与 Alt+Tab 显示。
pub(crate) fn titlebar_options(title: String) -> gpui::TitlebarOptions {
    gpui::TitlebarOptions {
        title: Some(title.into()),
        appears_transparent: true,
        ..Default::default()
    }
}

/// 顶部标题栏：左侧为窗口拖拽区（渐变 Logo + 应用名 + 支持格式），右侧为最小化 / 最大化（还原）/ 关闭。
/// 点击与拖拽由系统非客户区命中测试处理（`WindowControlArea`），无需手动注册点击事件。
pub(crate) fn render_title_bar(window: &Window) -> impl IntoElement {
    let maximized = window.is_maximized();
    div()
        .id("app_title_bar")
        .flex_shrink_0()
        .w_full()
        .h(TITLE_BAR_HEIGHT)
        .flex()
        .items_center()
        .bg(theme::card())
        .border_b(theme::hairline())
        .border_color(theme::border().alpha(0.9))
        .child(
            div()
                .id("title_bar_drag")
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .items_center()
                .gap(px(8.))
                .pl(px(14.))
                .window_control_area(WindowControlArea::Drag)
                .child(
                    div()
                        .flex_shrink_0()
                        .size(px(20.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(gpui::linear_gradient(
                            135.,
                            gpui::linear_color_stop(theme::accent(), 0.),
                            gpui::linear_color_stop(theme::success(), 1.),
                        ))
                        .child(
                            Icon::empty()
                                .path("icons/bolt.svg")
                                .size(px(12.))
                                .text_color(theme::on_accent()),
                        ),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text_primary())
                        .child("图片压缩转换"),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .w(theme::hairline())
                        .h(px(14.))
                        .bg(theme::border()),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(16.))
                        .text_color(theme::text_muted())
                        .child("PNG · JPG · WebP"),
                ),
        )
        .child(window_control_button(
            "title_min",
            "icons/win-minimize.svg",
            WindowControlArea::Min,
            false,
        ))
        .child(window_control_button(
            "title_max",
            if maximized {
                "icons/win-restore.svg"
            } else {
                "icons/win-maximize.svg"
            },
            WindowControlArea::Max,
            false,
        ))
        .child(window_control_button(
            "title_close",
            "icons/x.svg",
            WindowControlArea::Close,
            true,
        ))
}

fn window_control_button(
    id: &'static str,
    icon: &'static str,
    area: WindowControlArea,
    close: bool,
) -> impl IntoElement {
    let hover_bg = if close {
        theme::danger()
    } else {
        theme::card_hover()
    };
    let hover_fg = if close {
        theme::on_accent()
    } else {
        theme::text_primary()
    };

    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(44.))
        .h_full()
        .cursor_pointer()
        .window_control_area(area)
        .text_color(theme::text_secondary())
        .hover(move |style| style.bg(hover_bg).text_color(hover_fg))
        .child(Icon::empty().path(icon).size(px(12.)))
}
