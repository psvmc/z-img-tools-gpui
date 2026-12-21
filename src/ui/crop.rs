//! 交互式图片裁剪页面：加载图片、拖拽框选、裁剪输出。

use crate::app::{CropHandle, ImageToolApp};
use crate::ui::{file_queue, theme};
use gpui::{
    Context, DragMoveEvent, FontWeight, InteractiveElement, IntoElement, MouseButton, Render,
    StatefulInteractiveElement, StyledImage, Window, div, img, prelude::*, px,
};
use gpui_component::{
    Disableable, Icon,
    button::{Button, ButtonVariants as _},
};

/// 拖拽时使用的标记值（drag_move 靠类型识别）。
struct CropDrag;

/// 拖拽视图：一个不可见的占位实体。
struct CropDragView;
impl Render for CropDragView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

const MAX_W: f32 = 720.0;
const MAX_H: f32 = 460.0;

fn display_size(src_w: u32, src_h: u32) -> (f32, f32) {
    if src_w == 0 || src_h == 0 {
        return (MAX_W, MAX_H);
    }
    let scale = (MAX_W / src_w as f32).min(MAX_H / src_h as f32).min(1.0);
    // 取整到整像素：图片与遮罩边界若落在半像素上，抗锯齿会在选区下沿
    // 产生一条被压暗的像素行，肉眼看就是一条黑线。
    (
        (src_w as f32 * scale).round(),
        (src_h as f32 * scale).round(),
    )
}

/// 选区（原图坐标）换算为显示坐标，统一取整到整像素。
/// 遮罩与边框共用这份坐标，避免半像素缝隙造成的暗线/错边。
fn selection_display(
    selection: (u32, u32, u32, u32),
    scale: f32,
) -> (f32, f32, f32, f32) {
    let (x, y, w, h) = selection;
    (
        (x as f32 * scale).round(),
        (y as f32 * scale).round(),
        (w as f32 * scale).round(),
        (h as f32 * scale).round(),
    )
}

pub(crate) fn render_crop(app: &mut ImageToolApp, cx: &mut Context<ImageToolApp>) -> impl IntoElement {
    let entity = cx.entity().clone();
    let source = app.crop_source.clone();
    let src_w = app.crop_source_w;
    let src_h = app.crop_source_h;
    let output_dir = app.crop_output_dir.clone().unwrap_or_else(|| "未选择".to_string());
    let selection = app.crop_selection;
    let (disp_w, disp_h) = display_size(src_w, src_h);
    let scale = if src_w > 0 { disp_w / src_w as f32 } else { 1.0 };
    let message = app.crop_message.clone();

    let source_text = source
        .as_deref()
        .map(crate::utils::short_name)
        .unwrap_or_else(|| "未选择".to_string());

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
                                .child("图片裁剪"),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_size(px(12.))
                                .text_color(theme::text_muted())
                                .child("拖拽图片框选区域，确认后裁剪并保存到输出目录"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            Button::new("crop_source")
                                .border(theme::hairline())
                                .cursor_pointer()
                                .primary()
                                .icon(Icon::empty().path("icons/plus.svg"))
                                .label("图片")
                                .on_click(cx.listener(|this, _, _, cx| this.pick_crop_source(cx))),
                        )
                        .child(
                            Button::new("crop_output")
                                .border(theme::hairline())
                                .cursor_pointer()
                                .ghost()
                                .text_color(theme::success())
                                .icon(Icon::empty().path("icons/folder.svg"))
                                .label("输出目录")
                                .on_click(cx.listener(|this, _, _, cx| this.pick_crop_output_dir(cx))),
                        )
                        .child(div().flex_1())
                        .child(
                            Button::new("crop_reset")
                                .border(theme::hairline())
                                .cursor_pointer()
                                .label("重置选区")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if this.crop_source_w > 0 {
                                        let w = this.crop_source_w;
                                        let h = this.crop_source_h;
                                        this.crop_selection = Some((w / 10, h / 10, w * 4 / 5, h * 4 / 5));
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("crop_run")
                                .border(theme::hairline())
                                .cursor_pointer()
                                .success()
                                .disabled(source.is_none() || app.crop_output_dir.is_none() || selection.is_none())
                                .icon(Icon::empty().path("icons/check.svg"))
                                .label("裁剪")
                                .on_click(cx.listener(|this, _, _, cx| this.start_crop(cx))),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .p(px(12.))
                        .rounded(px(12.))
                        .border(theme::hairline())
                        .border_color(theme::border())
                        .bg(theme::card())
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(theme::text_secondary())
                                .child(format!("源文件：{source_text}   原图：{src_w}×{src_h}")),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(theme::text_secondary())
                                .child(format!("输出目录：{output_dir}")),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(12.))
                        .border(theme::hairline())
                        .border_color(theme::border())
                        .bg(theme::card())
                        .child(if let Some(path) = source.as_deref() {
                            let image_start_entity = entity.clone();
                            let move_entity = entity.clone();
                            let end_entity = entity.clone();
                            let end_out_entity = entity.clone();

                            // 手柄命中：由 image_layer 统一判定，避免子元素 hit test 竞争。
                            // 传入四角显示坐标（相对 image_layer），命中半径以显示像素计。
                            let handle_hit = selection.map(|sel| {
                                let (sx, sy, sw, sh) = selection_display(sel, scale);
                                (sx, sy, sx + sw, sy + sh)
                            });

                            let mut image_layer = div()
                                .id("crop_image")
                                .relative()
                                .w(px(disp_w))
                                .h(px(disp_h))
                                .on_drag(CropDrag, move |_, offset, _, cx| {
                                    let ox: f32 = offset.x.into();
                                    let oy: f32 = offset.y.into();
                                    const HIT: f32 = 22.0;
                                    // 选距离最近的角：选区缩小时四个命中区会重叠，
                                    // 若按固定顺序取第一个命中会抓错角，导致选区跳动/错乱。
                                    let handle = handle_hit.and_then(|(sx, sy, rx, by)| {
                                        let corners = [
                                            (CropHandle::NorthWest, sx, sy),
                                            (CropHandle::NorthEast, rx, sy),
                                            (CropHandle::SouthWest, sx, by),
                                            (CropHandle::SouthEast, rx, by),
                                        ];
                                        corners
                                            .into_iter()
                                            .map(|(h, hx, hy)| {
                                                (h, ((ox - hx).powi(2) + (oy - hy).powi(2)).sqrt())
                                            })
                                            .filter(|(_, dist)| *dist <= HIT)
                                            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
                                            .map(|(h, _)| h)
                                    });
                                    // 未命中角点时：若起点落在选区内部则整体平移选区，
                                    // 否则视为新建选区。
                                    let inside = handle_hit
                                        .map(|(sx, sy, rx, by)| {
                                            ox >= sx && ox <= rx && oy >= sy && oy <= by
                                        })
                                        .unwrap_or(false);
                                    image_start_entity.update(cx, |app, cx| {
                                        if let Some(handle) = handle {
                                            app.crop_handle_begin(handle, cx);
                                        } else if inside {
                                            app.crop_move_begin((ox / scale, oy / scale), cx);
                                        } else {
                                            app.crop_drag_begin((ox / scale, oy / scale), cx);
                                        }
                                    });
                                    cx.new(|_| CropDragView)
                                })
                                .on_drag_move::<CropDrag>(move |event: &DragMoveEvent<CropDrag>, _, cx| {
                                    let (local_x, local_y) = local_position(event);
                                    let point = (local_x / scale, local_y / scale);
                                    move_entity.update(cx, |app, cx| {
                                        if app.crop_drag_handle.is_some() {
                                            app.crop_handle_update(point, cx);
                                            return;
                                        }
                                        if app.crop_move_start.is_some() {
                                            app.crop_move_update(point, cx);
                                            return;
                                        }
                                        if app.crop_drag_start.is_none() {
                                            app.crop_drag_begin(point, cx);
                                        }
                                        app.crop_drag_update(point, cx);
                                    });
                                })
                                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                                    end_entity.update(cx, |app, cx| app.crop_drag_end(cx));
                                })
                                .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                                    end_out_entity.update(cx, |app, cx| app.crop_drag_end(cx));
                                })
                                .child(
                                    img(std::path::Path::new(path))
                                        .w(px(disp_w))
                                        .h(px(disp_h))
                                        .object_fit(gpui::ObjectFit::Fill),
                                );

                            if let Some(sel) = selection {
                                let (sx, sy, sw, sh) = selection_display(sel, scale);
                                let mask = theme::overlay().alpha(0.55);

                                image_layer = image_layer
                                    .child(
                                        div()
                                            .id("crop_mask_top")
                                            .absolute()
                                            .left(px(0.))
                                            .top(px(0.))
                                            .w(px(disp_w))
                                            .h(px(sy))
                                            .bg(mask),
                                    )
                                    .child(
                                        div()
                                            .id("crop_mask_left")
                                            .absolute()
                                            .left(px(0.))
                                            .top(px(sy))
                                            .w(px(sx))
                                            .h(px(sh))
                                            .bg(mask),
                                    )
                                    .child(
                                        div()
                                            .id("crop_mask_right")
                                            .absolute()
                                            .left(px(sx + sw))
                                            .top(px(sy))
                                            .w(px((disp_w - sx - sw).max(0.)))
                                            .h(px(sh))
                                            .bg(mask),
                                    )
                                    .child(
                                        div()
                                            .id("crop_mask_bottom")
                                            .absolute()
                                            .left(px(0.))
                                            .top(px(sy + sh))
                                            .w(px(disp_w))
                                            .h(px((disp_h - sy - sh).max(0.)))
                                            .bg(mask),
                                    )
                                    .child(
                                        div()
                                            .absolute()
                                            .left(px(sx))
                                            .top(px(sy))
                                            .w(px(sw))
                                            .h(px(sh))
                                            .border(px(2.))
                                            .border_color(theme::accent()),
                                    );

                                for handle in [
                                    CropHandle::NorthWest,
                                    CropHandle::NorthEast,
                                    CropHandle::SouthWest,
                                    CropHandle::SouthEast,
                                ] {
                                    let (hx, hy) = match handle {
                                        CropHandle::NorthWest => (sx, sy),
                                        CropHandle::NorthEast => (sx + sw, sy),
                                        CropHandle::SouthWest => (sx, sy + sh),
                                        CropHandle::SouthEast => (sx + sw, sy + sh),
                                    };
                                    // 纯视觉手柄：命中判定由 image_layer 统一处理，
                                    // 这里不注册交互监听，避免子元素争抢 hit test。
                                    const HANDLE_SIZE: f32 = 10.;
                                    image_layer = image_layer.child(
                                        div()
                                            .absolute()
                                            .left(px(hx - HANDLE_SIZE / 2.))
                                            .top(px(hy - HANDLE_SIZE / 2.))
                                            .w(px(HANDLE_SIZE))
                                            .h(px(HANDLE_SIZE))
                                            .rounded(px(2.))
                                            .border(px(2.))
                                            .border_color(theme::accent())
                                            .bg(theme::card()),
                                    );
                                }
                            }
                            image_layer.into_any_element()
                        } else {
                            file_queue::render_empty("点击「图片」加载一张图片开始裁剪")
                                .into_any_element()
                        }),
                )
                .when_some(message, |this, msg| {
                    this.child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(18.))
                            .text_color(theme::text_secondary())
                            .child(msg),
                    )
                }),
        )
        .child(file_queue::render_status_bar(
            app,
            false,
            selection
                .map(|(_, _, w, h)| format!("{w} × {h}"))
                .unwrap_or_else(|| "未框选".to_string()),
        ))
}

/// 从 DragMoveEvent 计算鼠标在元素内的局部坐标。
fn local_position<T: 'static>(event: &DragMoveEvent<T>) -> (f32, f32) {
    let origin = event.bounds.origin;
    let pos = event.event.position;
    (
        (pos.x - origin.x).into(),
        (pos.y - origin.y).into(),
    )
}
