use crate::app::{FileStatus, ImageToolApp};
use crate::ui::buttons::{btn_danger_solid, btn_primary, btn_slate_solid, btn_teal_solid};
use crate::utils::{format_bytes_u64, short_name};
use gpui::{div, prelude::*, px, rgb, Context};

pub(crate) fn render_file_queue(app: &mut ImageToolApp, cx: &mut Context<ImageToolApp>) -> impl IntoElement {
    div()
        .flex_1()
        .bg(rgb(0xf0f2f8))
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex_1()
                .min_h_0()
                .bg(rgb(0xffffff))
                .rounded_md()
                .p_3()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child("文件队列"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .child(btn_primary("pick_files", "+ 选择图片", cx, |this, cx| {
                                    this.pick_files(cx);
                                }))
                                .child(btn_teal_solid("pick_folder", "选择文件夹", cx, |this, cx| {
                                    this.pick_folder(cx);
                                }))
                                .child(
                                    div()
                                        .ml_4()
                                        .child(btn_slate_solid("pick_output", "输出目录", cx, |this, cx| {
                                            this.pick_output_dir(cx);
                                        })),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .id("run_or_stop")
                                        .px_3()
                                        .py_1p5()
                                        .bg(if app.is_processing {
                                            rgb(0xf59e0b)
                                        } else {
                                            rgb(0x10b981)
                                        })
                                        .text_color(rgb(0xffffff))
                                        .rounded_md()
                                        .cursor_pointer()
                                        .text_sm()
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .child(if app.is_processing {
                                            "停止处理"
                                        } else {
                                            "开始处理"
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if this.is_processing {
                                                this.stop_processing(cx);
                                            } else {
                                                this.start_processing(cx);
                                            }
                                        })),
                                )
                                .child(btn_danger_solid("clear_all", "清空", cx, |this, cx| {
                                    this.clear_all(cx);
                                })),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x8b90a5))
                        .child(match &app.output_dir {
                            Some(dir) => {
                                format!("输出目录：{}", dir)
                            }
                            None => {
                                "未指定输出目录时，结果保存在源文件同目录".to_string()
                            }
                        }),
                )
                .child(
                    div()
                        .id("file_list_scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .bg(rgb(0xffffff))
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(0xdde1ee))
                        .p_2()
                        .child(if app.paths.is_empty() {
                            div()
                                .w_full()
                                .min_h(px(120.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_sm()
                                .text_color(rgb(0x8b90a5))
                                .child("暂无文件")
                        } else {
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .children(app.paths.iter().enumerate().map(|(idx, path)| {
                                    let status = app
                                        .file_status
                                        .get(path)
                                        .copied()
                                        .unwrap_or(FileStatus::Pending);
                                    let badge_bg = match status {
                                        FileStatus::Pending => rgb(0xf4f6fc),
                                        FileStatus::Processing => rgb(0xeef1fb),
                                        FileStatus::Success => rgb(0xe7f7f3),
                                        FileStatus::Error => rgb(0xfbecea),
                                    };
                                    let badge_fg = match status {
                                        FileStatus::Pending => rgb(0x8b90a5),
                                        FileStatus::Processing => rgb(0x6366f1),
                                        FileStatus::Success => rgb(0x10b981),
                                        FileStatus::Error => rgb(0xef4444),
                                    };
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .bg(rgb(0xf9faff))
                                        .rounded_sm()
                                        .px_2()
                                        .py_1()
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .flex()
                                                .flex_col()
                                                .gap_0p5()
                                                .child(
                                                    div().text_sm().child({
                                                        let line = if status == FileStatus::Success {
                                                            if let Some(out) =
                                                                app.file_output_paths.get(path)
                                                            {
                                                                format!(
                                                                    "{}. {} → {}",
                                                                    idx + 1,
                                                                    short_name(path),
                                                                    short_name(out),
                                                                )
                                                            } else {
                                                                format!(
                                                                    "{}. {}",
                                                                    idx + 1,
                                                                    short_name(path),
                                                                )
                                                            }
                                                        } else {
                                                            format!(
                                                                "{}. {}",
                                                                idx + 1,
                                                                short_name(path),
                                                            )
                                                        };
                                                        line
                                                    }),
                                                )
                                                .child({
                                                    let orig = app
                                                        .file_original_bytes
                                                        .get(path)
                                                        .copied()
                                                        .flatten();
                                                    let out = app.file_output_bytes.get(path).copied();
                                                    let size_text = match (status, orig, out) {
                                                        (
                                                            FileStatus::Success,
                                                            Some(o),
                                                            Some(ot),
                                                        ) => format!(
                                                            "{} → {}",
                                                            format_bytes_u64(o),
                                                            format_bytes_u64(ot)
                                                        ),
                                                        (FileStatus::Success, Some(o), None) => {
                                                            format_bytes_u64(o)
                                                        }
                                                        (_, Some(o), _) => format_bytes_u64(o),
                                                        _ => "-".to_string(),
                                                    };
                                                    div()
                                                        .text_xs()
                                                        .text_color(rgb(0x8b90a5))
                                                        .child(size_text)
                                                }),
                                        )
                                        .child(
                                            div()
                                                .flex_shrink_0()
                                                .text_xs()
                                                .bg(badge_bg)
                                                .text_color(badge_fg)
                                                .px_2()
                                                .py_0p5()
                                                .rounded_full()
                                                .child(status.label()),
                                        )
                                }))
                        }),
                ),
        )
}
