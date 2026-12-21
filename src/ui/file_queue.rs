use crate::app::{FileStatus, ImageToolApp, ModeKey};
use crate::ui::theme;
use crate::utils::{format_bytes_u64, short_name};
use gpui::{
    BoxShadow, Context, Entity, ExternalPaths, FontWeight, IntoElement, div, point, prelude::*,
    px, relative, uniform_list,
};
use gpui_component::{
    Disableable, Icon, Sizable,
    button::{Button, ButtonVariants as _},
};
use std::sync::Arc;

fn compact_path(path: &str, max_chars: usize) -> String {
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= max_chars {
        return path.to_string();
    }
    let head = max_chars / 3;
    let tail = max_chars - head - 1;
    let mut out: String = chars[..head].iter().collect();
    out.push('…');
    out.extend(&chars[chars.len() - tail..]);
    out
}

#[cfg(test)]
mod tests {
    use super::compact_path;

    #[test]
    fn compact_path_keeps_short_paths_intact() {
        assert_eq!(compact_path("D:\\out", 40), "D:\\out");
    }

    #[test]
    fn compact_path_keeps_head_and_tail() {
        let path = "D:\\Project\\z\\rust\\z-img-tools-gpui\\target\\debug\\deps\\very-long-directory-name-for-testing\\output\\final";
        let short = compact_path(path, 40);
        assert_eq!(short.chars().count(), 40);
        assert!(short.starts_with("D:\\Project\\"));
        assert!(short.ends_with("output\\final"));
        assert!(short.contains('…'));
    }
}

fn dir_label(app: &ImageToolApp) -> String {
    match &app.output_dir {
        Some(dir) => format!("输出目录：{}", compact_path(dir, 40)),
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
    div().w(theme::hairline()).h(px(24.)).bg(theme::border())
}

fn render_header(app: &mut ImageToolApp, cx: &mut Context<ImageToolApp>) -> impl IntoElement {
    let title = app.mode.title();
    let desc = app.mode.desc();
    let hint = dir_label(app);
    let has_output_dir = app.output_dir.is_some();
    let is_processing = app.is_processing;
    let is_stopping = app.is_stopping;
    let is_empty = app.paths.is_empty();
    let summary = app.last_summary;
    let progress = if app.total > 0 {
        (app.completed as f32 / app.total as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };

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
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .min_w_0()
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(17.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::text_primary())
                                .child(title),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .h(px(16.))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(theme::text_muted())
                                .child(desc),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .min_w_0()
                        .child(
                            div()
                                .min_w_0()
                                .h(px(16.))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(theme::text_muted())
                                .child(hint),
                        )
                        .when(has_output_dir, |this| {
                            this.child(
                                Button::new("reset_output")
                                    .flex_shrink_0()
                                    .cursor_pointer()
                                    .ghost()
                                    .text_color(theme::accent())
                                    .label("源目录")
                                    .on_click(cx.listener(|this, _, _, cx| this.clear_output_dir(cx))),
                            )
                        })
                        .when(!has_output_dir, |this| {
                            this.child(
                                Button::new("pick_output")
                                    .flex_shrink_0()
                                    .border(theme::hairline())
                                    .cursor_pointer()
                                    .ghost()
                                    .text_color(theme::success())
                                    .icon(Icon::empty().path("icons/folder.svg"))
                                    .label("输出目录")
                                    .on_click(cx.listener(|this, _, _, cx| this.pick_output_dir(cx))),
                            )
                        }),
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
                        .label("图片")
                        .on_click(cx.listener(|this, _, _, cx| this.pick_files(cx))),
                )
                .child(
                    Button::new("pick_folder")
                        .border(theme::hairline())
                        .cursor_pointer()
                        .icon(Icon::empty().path("icons/folder-plus.svg"))
                        .label("文件夹")
                        .on_click(cx.listener(|this, _, _, cx| this.pick_folder(cx))),
                )
                .child(div().flex_1())
                .child(action_divider())
                .child(
                    Button::new("run_or_stop")
                        .border(theme::hairline())
                        .cursor_pointer()
                        .when(is_processing, |this| this.danger())
                        .when(!is_processing, |this| this.success())
                        .disabled(is_stopping || (!is_processing && is_empty))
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
                            "生成"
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
                        .on_click(cx.listener(|this, _, _, cx| this.request_clear(cx))),
                ),
        )
        .when(is_processing, |this| {
            this.child(
                div()
                    .w_full()
                    .h(px(6.))
                    .rounded_full()
                    .bg(theme::input_bg())
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(relative(progress))
                            .rounded_full()
                            .bg(theme::accent()),
                    ),
            )
        })
        .when_some(summary, |this, (original, output, success)| {
            let saved = if original > 0 {
                ((1.0 - output as f64 / original as f64) * 100.0).max(0.0)
            } else {
                0.0
            };
            this.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .w_full()
                    .px(px(12.))
                    .py(px(8.))
                    .rounded(px(10.))
                    .border(theme::hairline())
                    .border_color(theme::success().alpha(0.35))
                    .bg(theme::success().alpha(0.08))
                    .text_size(px(12.))
                    .text_color(theme::text_secondary())
                    .child(
                        div()
                            .flex_shrink_0()
                            .size(px(22.))
                            .rounded_full()
                            .bg(theme::success().alpha(0.16))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                Icon::empty()
                                    .path("icons/check-circle.svg")
                                    .size(px(13.))
                                    .text_color(theme::success()),
                            ),
                    )
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::success())
                            .child(format!("处理完成：{success} 个成功")),
                    )
                    .child(format!(
                        "{} → {}（节省 {:.0}%）",
                        format_bytes_u64(original),
                        format_bytes_u64(output),
                        saved
                    ))
                    .child(div().flex_1())
                    .child(
                        Button::new("open_output_dir")
                            .border(theme::hairline())
                            .cursor_pointer()
                            .ghost()
                            .small()
                            .icon(Icon::empty().path("icons/folder.svg"))
                            .label("打开输出目录")
                            .on_click(cx.listener(|this, _, _, cx| this.open_output_dir(cx))),
                    ),
            )
        })
}

pub(crate) fn render_empty(message: &str) -> impl IntoElement {
    div()
        .w_full()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(14.))
        .p(px(16.))
        .child(
            div()
                .size(px(84.))
                .rounded_full()
                .bg(theme::accent().alpha(0.06))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .size(px(58.))
                        .rounded_full()
                        .border(theme::hairline())
                        .border_color(theme::accent().alpha(0.18))
                        .bg(theme::card())
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            Icon::empty()
                                .path("icons/image-empty.svg")
                                .size(px(28.))
                                .text_color(theme::accent().alpha(0.8)),
                        ),
                ),
        )
        .child(
            div()
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(theme::text_secondary())
                .child(message.to_string()),
        )
}

/// 文件列表为空时的拖拽引导：虚线投放区 + 主副文案与快捷按钮提示。
fn render_empty_dropzone() -> impl IntoElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .rounded(px(10.))
        .border(theme::hairline())
        .border_dashed()
        .border_color(theme::border_light())
        .bg(theme::surface().alpha(0.7))
        .child(
            div()
                .size(px(84.))
                .rounded_full()
                .bg(theme::accent().alpha(0.06))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .size(px(58.))
                        .rounded_full()
                        .border(theme::hairline())
                        .border_color(theme::accent().alpha(0.18))
                        .bg(theme::card())
                        .flex()
                        .items_center()
                        .justify_center()
                        .shadow(vec![BoxShadow {
                            color: theme::accent().alpha(0.14),
                            offset: point(px(0.), px(4.)),
                            blur_radius: px(12.),
                            spread_radius: px(0.),
                        }])
                        .child(
                            Icon::empty()
                                .path("icons/image-empty.svg")
                                .size(px(28.))
                                .text_color(theme::accent().alpha(0.8)),
                        ),
                ),
        )
        .child(
            div()
                .mt(px(6.))
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::text_primary())
                .child("拖拽图片到这里"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .text_size(px(12.))
                .text_color(theme::text_muted())
                .child("或点击上方")
                .child(
                    div()
                        .px(px(6.))
                        .py(px(1.))
                        .rounded(px(4.))
                        .bg(theme::accent().alpha(0.10))
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::accent())
                        .child("图片"),
                )
                .child("、")
                .child(
                    div()
                        .px(px(6.))
                        .py(px(1.))
                        .rounded(px(4.))
                        .border(theme::hairline())
                        .border_color(theme::border())
                        .bg(theme::card())
                        .text_size(px(11.))
                        .text_color(theme::text_secondary())
                        .child("文件夹"),
                )
                .child("添加文件"),
        )
}

/// 底部状态栏，各模式共用：左侧状态胶囊（状态点 + 文案），右侧统计胶囊。
pub(crate) fn render_status_bar(
    app: &ImageToolApp,
    active: bool,
    right_text: String,
) -> impl IntoElement {
    div()
        .flex_shrink_0()
        .h(px(38.))
        .px(px(16.))
        .flex()
        .items_center()
        .gap(px(10.))
        .bg(theme::card())
        .border_t(theme::hairline())
        .border_color(theme::border().alpha(0.9))
        .text_size(px(12.))
        .text_color(theme::text_muted())
        .child(
            div()
                .h(px(26.))
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(10.))
                .rounded_full()
                .border(theme::hairline())
                .border_color(if active {
                    theme::success().alpha(0.35)
                } else {
                    theme::border().alpha(0.9)
                })
                .bg(if active {
                    theme::success().alpha(0.12)
                } else {
                    theme::card()
                })
                .child(
                    div()
                        .size(px(6.))
                        .rounded_full()
                        .bg(if active {
                            theme::success()
                        } else {
                            theme::text_muted().alpha(0.6)
                        }),
                )
                .child(
                    div()
                        .when(active, |this| {
                            this.font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::success())
                        })
                        .when(!active, |this| this.text_color(theme::text_secondary()))
                        .child(app.status_text.clone()),
                ),
        )
        .child(div().flex_1())
        .child(
            div()
                .h(px(26.))
                .flex()
                .items_center()
                .px(px(10.))
                .rounded_full()
                .border(theme::hairline())
                .border_color(theme::border().alpha(0.9))
                .bg(theme::card())
                .text_color(theme::text_muted())
                .child(right_text),
        )
}

/// 队列中一行的展示数据快照，供虚拟列表按需渲染。
#[derive(Clone)]
struct QueueRow {
    path: String,
    name: String,
    status: FileStatus,
    source_size: Option<u64>,
    target_name: Option<String>,
    target_size: Option<u64>,
    error: Option<String>,
}

fn render_file_row(
    index: usize,
    row: QueueRow,
    processing: bool,
    entity: Entity<ImageToolApp>,
) -> impl IntoElement {
    let (badge_bg, badge_fg) = status_colors(row.status);
    let source_size = format_opt(row.source_size);
    let target_name = if row.status == FileStatus::Success {
        row.target_name
    } else {
        None
    };
    let target_size = row.target_size;
    let failure = if row.status == FileStatus::Error {
        Some(row.error.unwrap_or_else(|| "处理失败".to_string()))
    } else {
        None
    };

    let second_line = match failure {
        Some(message) => div()
            .flex()
            .items_center()
            .gap(px(6.))
            .min_w_0()
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_size(px(11.))
                    .text_color(theme::danger())
                    .child(message),
            )
            .into_any_element(),
        None => div()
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
            })
            .into_any_element(),
    };

    div()
        .id(("file_row", index))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .h(px(62.))
        .px(px(12.))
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
                                .child(row.name),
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
                .child(second_line),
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
                .child(row.status.label()),
        )
        .when(!processing, |this| {
            let remove_path = row.path.clone();
            let retry_path = row.path.clone();
            let retry_entity = entity.clone();
            let remove_entity = entity.clone();
            let failed = row.status == FileStatus::Error;
            this.child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(4.))
                    .when(failed, |this| {
                        this.child(
                            div()
                                .id(("retry", index))
                                .size(px(24.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(6.))
                                .cursor_pointer()
                                .hover(|style| style.bg(theme::accent_soft()))
                                .child(
                                    Icon::empty()
                                        .path("icons/bolt.svg")
                                        .size(px(14.))
                                        .text_color(theme::accent()),
                                )
                                .on_click(move |_, _, cx| {
                                    retry_entity.update(cx, |this, cx| {
                                        this.retry_path(retry_path.clone(), cx)
                                    });
                                }),
                        )
                    })
                    .child(
                        div()
                            .id(("remove", index))
                            .size(px(24.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(6.))
                            .cursor_pointer()
                            .hover(|style| style.bg(theme::danger_soft()))
                            .child(
                                Icon::empty()
                                    .path("icons/x.svg")
                                    .size(px(14.))
                                    .text_color(theme::text_muted()),
                            )
                            .on_click(move |_, _, cx| {
                                remove_entity.update(cx, |this, cx| {
                                    this.remove_path(remove_path.clone(), cx)
                                });
                            }),
                    ),
            )
        })
}

pub(crate) fn render_main(
    app: &mut ImageToolApp,
    cx: &mut Context<ImageToolApp>,
) -> impl IntoElement {
    if app.mode == ModeKey::IconGen {
        return crate::ui::icon_gen::render_icon_gen(app, cx).into_any_element();
    }
    if app.mode == ModeKey::Crop {
        return crate::ui::crop::render_crop(app, cx).into_any_element();
    }

    let is_empty = app.paths.is_empty();
    let rows: Arc<Vec<QueueRow>> = Arc::new(
        app.paths
            .iter()
            .map(|path| {
                let status = app
                    .file_status
                    .get(path)
                    .copied()
                    .unwrap_or(FileStatus::Pending);
                let info = app.file_info.get(path);
                QueueRow {
                    path: path.clone(),
                    name: short_name(path),
                    status,
                    source_size: info.and_then(|info| info.source_size),
                    target_name: info.and_then(|info| info.target_name.clone()),
                    target_size: info.and_then(|info| info.target_size),
                    error: info.and_then(|info| info.error.clone()),
                }
            })
            .collect(),
    );

    let file_list = div()
        .id("file_list")
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .p(px(10.))
        .rounded(px(12.))
        .border(theme::hairline())
        .border_color(theme::border().alpha(0.9))
        .bg(theme::card())
        .shadow(vec![BoxShadow {
            color: theme::card_shadow(),
            offset: point(px(0.), px(2.)),
            blur_radius: px(10.),
            spread_radius: px(0.),
        }])
        .drag_over::<ExternalPaths>(|style, _, _, _| {
            style
                .border_color(theme::accent())
                .bg(theme::accent().alpha(0.06))
        })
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
            render_empty_dropzone().into_any_element()
        } else {
            let list_rows = rows.clone();
            let count = rows.len();
            let processing = app.is_processing;
            let entity = cx.entity().clone();
            uniform_list("file_rows", count, move |range, _window, _cx| {
                range
                    .map(|index| {
                        div()
                            .h(px(72.))
                            .pb(px(10.))
                            .child(render_file_row(
                                index,
                                list_rows[index].clone(),
                                processing,
                                entity.clone(),
                            ))
                            .into_any_element()
                    })
                    .collect::<Vec<_>>()
            })
            .flex_1()
            .min_h_0()
            .into_any_element()
        });

    let list_row = div()
        .flex_1()
        .min_h_0()
        .flex()
        .gap(px(12.))
        .child(file_list)
        .when(app.mode.has_params(), |this| {
            this.child(crate::ui::sidebar::render_params_sidebar(app, cx))
        });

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
                .child(list_row),
        )
        .child(render_status_bar(app, app.is_processing, format!("{} 个文件", app.paths.len())))
        .into_any_element()
}
