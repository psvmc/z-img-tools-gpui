use crate::app::{FileInfo, FileStatus, ImageToolApp, ModeKey};
use crate::ui::theme;
use crate::utils::{format_bytes_u64, short_name};
use gpui::{Context, ExternalPaths, FontWeight, IntoElement, div, prelude::*, px};
use gpui_component::{
    Disableable, Icon,
    button::{Button, ButtonVariants as _},
};

fn dir_label(app: &ImageToolApp) -> String {
    match &app.output_dir {
        Some(dir) => format!("输出目录：{dir}"),
        None => "未指定输出目录时，结果保存在源文件同目录".to_string(),
    }
}

fn format_opt(value: Option<u64>) -> String {
    value
        .map(format_bytes_u64)
        .unwrap_or_else(|| "—".to_string())
}

fn status_colors(status: FileStatus) -> (gpui::Hsla, gpui::Hsla) {
    match status {
        FileStatus::Pending => (theme::input_bg(), theme::text_muted()),
        FileStatus::Processing => (theme::accent().alpha(0.1), theme::accent()),
        FileStatus::Success => (theme::success_soft(), theme::success()),
        FileStatus::Error => (theme::danger_soft(), theme::danger()),
    }
}

fn action_divider() -> impl IntoElement {
    div().w(px(1.)).h(px(24.)).bg(theme::border())
}

fn render_header(app: &mut ImageToolApp, cx: &mut Context<ImageToolApp>) -> impl IntoElement {
    let title = app.mode.title();
    let hint = dir_label(app);
    let is_processing = app.is_processing;
    let is_stopping = app.is_stopping;

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .min_w_0()
                .child(
                    div()
                        .text_size(px(17.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::text_primary())
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(theme::text_muted())
                        .child(hint),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.))
                .child(
                    Button::new("pick_files")
                        .border(theme::hairline())
                        .cursor_pointer()
                        .primary()
                        .icon(Icon::empty().path("icons/plus.svg"))
                        .label("选择图片")
                        .on_click(cx.listener(|this, _, _, cx| this.pick_files(cx))),
                )
                .child(
                    Button::new("pick_folder")
                        .border(theme::hairline())
                        .cursor_pointer()
                        .info()
                        .icon(Icon::empty().path("icons/folder-plus.svg"))
                        .label("选择文件夹")
                        .on_click(cx.listener(|this, _, _, cx| this.pick_folder(cx))),
                )
                .child(action_divider())
                .child(
                    Button::new("pick_output")
                        .border(theme::hairline())
                        .cursor_pointer()
                        .ghost()
                        .text_color(theme::success())
                        .icon(Icon::empty().path("icons/folder.svg"))
                        .label("输出目录")
                        .on_click(cx.listener(|this, _, _, cx| this.pick_output_dir(cx))),
                )
                .child(div().flex_1())
                .child(
                    Button::new("run_or_stop")
                        .border(theme::hairline())
                        .cursor_pointer()
                        .when(is_processing, |this| this.danger())
                        .when(!is_processing, |this| this.success())
                        .disabled(is_stopping)
                        .icon(Icon::empty().path(if is_processing {
                            "icons/stop-square.svg"
                        } else {
                            "icons/bolt.svg"
                        }))
                        .label(if is_stopping {
                            "正在停止…"
                        } else if is_processing {
                            "停止处理"
                        } else {
                            "开始处理"
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.is_processing {
                                this.stop_processing(cx);
                            } else {
                                this.request_start(cx);
                            }
                        })),
                )
                .child(
                    Button::new("clear_all")
                        .border(theme::hairline())
                        .cursor_pointer()
                        .danger()
                        .outline()
                        .icon(Icon::empty().path("icons/trash.svg"))
                        .label("清空")
                        .on_click(cx.listener(|this, _, _, cx| this.clear_all(cx))),
                ),
        )
}

fn render_empty() -> impl IntoElement {
    div()
        .w_full()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(14.))
        .child(
            div()
                .size(px(64.))
                .rounded_full()
                .bg(theme::accent().alpha(0.08))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::empty()
                        .path("icons/image-empty.svg")
                        .size(px(34.))
                        .text_color(theme::accent().alpha(0.65)),
                ),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(theme::text_muted())
                .child("点击“选择图片”或拖拽文件到此处"),
        )
}

fn render_file_row(
    index: usize,
    path: &str,
    status: FileStatus,
    info: Option<&FileInfo>,
) -> impl IntoElement {
    let (badge_bg, badge_fg) = status_colors(status);
    let source_size = format_opt(info.and_then(|info| info.source_size));
    let target_size = info.and_then(|info| info.target_size);
    let target_name = if status == FileStatus::Success {
        info.and_then(|info| info.target_name.clone())
    } else {
        None
    };

    div()
        .id(("file_row", index))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .p(px(12.))
        .rounded(px(10.))
        .border(theme::hairline())
        .border_color(theme::border().alpha(0.75))
        .bg(theme::card())
        .hover(|style| {
            style
                .bg(theme::card_hover())
                .border_color(theme::accent().alpha(0.35))
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .min_w_0()
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(px(14.))
                                .text_color(theme::text_secondary())
                                .child(short_name(path)),
                        )
                        .when_some(target_name, |this, name| {
                            this.child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::success())
                                    .child("→"),
                            )
                            .child(
                                div()
                                    .max_w(px(200.))
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(14.))
                                    .text_color(theme::success())
                                    .child(name),
                            )
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(12.))
                        .text_color(theme::text_muted())
                        .child(source_size)
                        .when_some(target_size, |this, target| {
                            this.child(
                                div()
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::success())
                                    .child("→"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme::success())
                                    .child(format_bytes_u64(target)),
                            )
                        }),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .min_w(px(54.))
                .flex()
                .justify_center()
                .px(px(8.))
                .py(px(2.))
                .rounded_full()
                .bg(badge_bg)
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(badge_fg)
                .child(status.label()),
        )
}

pub(crate) fn render_main(
    app: &mut ImageToolApp,
    cx: &mut Context<ImageToolApp>,
) -> impl IntoElement {
    if app.mode == ModeKey::IconGen {
        return crate::ui::icon_gen::render_icon_gen(app, cx).into_any_element();
    }

    let is_empty = app.paths.is_empty();
    let rows: Vec<_> = app
        .paths
        .iter()
        .enumerate()
        .map(|(index, path)| {
            let status = app
                .file_status
                .get(path)
                .copied()
                .unwrap_or(FileStatus::Pending);
            let info = app.file_info.get(path);
            render_file_row(index, path, status, info).into_any_element()
        })
        .collect();

    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .bg(theme::main_bg())
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .gap(px(12.))
                .p(px(16.))
                .child(render_header(app, cx))
                .child(
                    div()
                        .id("file_list")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .p(px(10.))
                        .rounded(px(12.))
                        .border(theme::hairline())
                        .border_color(theme::border().alpha(0.9))
                        .bg(theme::surface())
                        .on_drop::<ExternalPaths>(cx.listener(
                            |this, paths: &ExternalPaths, _, cx| {
                                let dropped = paths
                                    .paths()
                                    .iter()
                                    .map(|path| path.to_string_lossy().into_owned())
                                    .collect();
                                this.add_paths(dropped, cx);
                            },
                        ))
                        .child(if is_empty {
                            render_empty().into_any_element()
                        } else {
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(10.))
                                .w_full()
                                .children(rows)
                                .into_any_element()
                        }),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .h(px(34.))
                .px(px(16.))
                .flex()
                .items_center()
                .gap(px(10.))
                .bg(theme::surface_alt())
                .border_t(theme::hairline())
                .border_color(theme::border())
                .text_size(px(12.))
                .text_color(theme::text_muted())
                .child(div().size(px(6.)).rounded_full().bg(if app.is_processing {
                    theme::success()
                } else {
                    theme::text_muted().alpha(0.45)
                }))
                .child(div().child(app.status_text.clone()))
                .child(div().opacity(0.3).child("|"))
                .child(div().flex_1())
                .child(format!("{} 个文件", app.paths.len())),
        )
        .into_any_element()
}
