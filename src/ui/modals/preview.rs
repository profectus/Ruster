use std::path::Path;

use gpui::{div, prelude::*, px, rgb, rgba, AnyElement, Context, FontWeight, MouseButton};

use crate::app::RusterView;
use crate::icons::{get_file_icon, render_icon};
use crate::model::{format_bytes, ActiveModal};

impl RusterView {
    pub(crate) fn render_file_preview_modal(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = self.i18n();
        let theme = self.theme();
        let is_dark = theme.is_dark();

        let Some(preview) = self.preview_state.clone() else {
            return div().into_any_element();
        };

        let (icon_path, icon_color) = get_file_icon(&preview.title, false, false);
        let quick_look_target = if !preview.is_remote {
            Some(preview.path.clone())
        } else {
            preview
                .image_path
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
        };
        let is_binary_empty =
            !preview.loading && preview.error.is_none() && !preview.is_image && preview.text_content.is_empty() && preview.total_size > 0;
        let lines: Vec<String> = if preview.text_content.is_empty() {
            Vec::new()
        } else {
            preview.text_content.lines().map(|l| l.to_string()).collect()
        };
        let line_num_width = if lines.len() >= 10000 {
            54.0
        } else if lines.len() >= 1000 {
            46.0
        } else {
            38.0
        };

        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .bg(theme.modal_backdrop())
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.preview_state = None;
                this.active_modal = ActiveModal::None;
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(|_, _, _, cx| cx.stop_propagation()))
            .child(
                div()
                    .w(px(820.0))
                    .h(px(600.0))
                    .rounded(px(10.0))
                    .bg(theme.modal_bg())
                    .border_1()
                    .border_color(theme.border_strong())
                    .shadow_xl()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                    .on_mouse_down(MouseButton::Right, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                    // Header
                    .child(
                        div()
                            .flex_shrink_0()
                            .px_4()
                            .py_2p5()
                            .rounded_t(px(10.0))
                            .border_b_1()
                            .border_color(theme.border())
                            .bg(theme.modal_header_bg())
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .items_center()
                                    .gap_2p5()
                                    .child(render_icon(icon_path, 18.0, icon_color))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(theme.text_primary())
                                                    .overflow_hidden()
                                                    .text_ellipsis()
                                                    .whitespace_nowrap()
                                                    .child(preview.title.clone()),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme.text_muted())
                                                    .overflow_hidden()
                                                    .text_ellipsis()
                                                    .whitespace_nowrap()
                                                    .child(format!(
                                                        "{} • {}",
                                                        preview.path,
                                                        format_bytes(preview.total_size)
                                                    )),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .when_some(quick_look_target, |el, ql_path| {
                                        el.child(
                                            div()
                                                .id("preview-btn-quick-look")
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .gap_1p5()
                                                .px_2p5()
                                                .py_1()
                                                .rounded(px(5.0))
                                                .bg(theme.button_bg())
                                                .border_1()
                                                .border_color(theme.border())
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(theme.text_primary())
                                                .hover(|s| s.bg(theme.button_hover_bg()))
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(move |_, _, _, _| {
                                                        let _ = crate::macos_ext::open_quick_look(
                                                            Path::new(&ql_path),
                                                        );
                                                    }),
                                                )
                                                .child(render_icon(
                                                    "icons/eye.svg",
                                                    13.0,
                                                    theme.c_icon_active(),
                                                ))
                                                .child(t.quick_look()),
                                        )
                                    })
                                    .child(
                                        div()
                                            .id("preview-close-x")
                                            .cursor_pointer()
                                            .w(px(24.0))
                                            .h(px(24.0))
                                            .rounded(px(5.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .hover(|s| s.bg(theme.button_hover_bg()))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _, cx| {
                                                    this.preview_state = None;
                                                    this.active_modal = ActiveModal::None;
                                                    cx.notify();
                                                }),
                                            )
                                            .child(render_icon(
                                                "icons/close.svg",
                                                14.0,
                                                theme.c_icon_default(),
                                            )),
                                    ),
                            ),
                    )
                    // Truncated banner
                    .when(preview.truncated, |el| {
                        el.child(
                            div()
                                .flex_shrink_0()
                                .px_4()
                                .py_1p5()
                                .bg(if is_dark {
                                    rgba(0xf59e0b22)
                                } else {
                                    rgb(0xfffbeb)
                                })
                                .border_b_1()
                                .border_color(if is_dark {
                                    rgb(0x92400e)
                                } else {
                                    rgb(0xfde68a)
                                })
                                .flex()
                                .items_center()
                                .gap_2()
                                .text_xs()
                                .text_color(if is_dark {
                                    rgb(0xfcd34d)
                                } else {
                                    rgb(0x92400e)
                                })
                                .child(render_icon(
                                    "icons/info.svg",
                                    13.0,
                                    if is_dark { 0xfcd34d } else { 0xd97706 },
                                ))
                                .child(t.preview_truncated()),
                        )
                    })
                    // Body
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .bg(theme.console_bg())
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .when(preview.loading, |el| {
                                el.child(
                                    div()
                                        .size_full()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .gap_2p5()
                                        .child(render_icon(
                                            "icons/sync.svg",
                                            24.0,
                                            theme.c_icon_active(),
                                        ))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(theme.text_secondary())
                                                .child(t.preview_loading()),
                                        ),
                                )
                            })
                            .when(!preview.loading && preview.error.is_some(), |el| {
                                let err = preview.error.clone().unwrap_or_default();
                                el.child(
                                    div()
                                        .size_full()
                                        .p_6()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .gap_2p5()
                                        .child(render_icon(
                                            "icons/alert-circle.svg",
                                            26.0,
                                            0xef4444,
                                        ))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(if is_dark {
                                                    rgb(0xfca5a5)
                                                } else {
                                                    rgb(0xdc2626)
                                                })
                                                .whitespace_normal()
                                                .child(err),
                                        ),
                                )
                            })
                            .when(!preview.loading && preview.error.is_none() && preview.is_image, |el| {
                                let ql_img = preview
                                    .image_path
                                    .as_ref()
                                    .map(|p| p.to_string_lossy().to_string())
                                    .or_else(|| {
                                        if !preview.is_remote {
                                            Some(preview.path.clone())
                                        } else {
                                            None
                                        }
                                    });
                                el.child(
                                    div()
                                        .size_full()
                                        .p_6()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .gap_3()
                                        .child(render_icon(
                                            "icons/file-image.svg",
                                            42.0,
                                            0x8b5cf6,
                                        ))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(theme.text_primary())
                                                .child(preview.title.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.text_muted())
                                                .child(format_bytes(preview.total_size)),
                                        )
                                        .when_some(ql_img, |btn_el, img_path| {
                                            btn_el.child(
                                                div()
                                                    .id("preview-image-quick-look")
                                                    .cursor_pointer()
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .px_3p5()
                                                    .py_1p5()
                                                    .rounded(px(6.0))
                                                    .bg(rgb(0x2563eb))
                                                    .hover(|s| s.bg(rgb(0x1d4ed8)))
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(0xffffff))
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(move |_, _, _, _| {
                                                            let _ = crate::macos_ext::open_quick_look(
                                                                Path::new(&img_path),
                                                            );
                                                        }),
                                                    )
                                                    .child(render_icon(
                                                        "icons/eye.svg",
                                                        13.0,
                                                        0xffffff,
                                                    ))
                                                    .child(t.quick_look()),
                                            )
                                        }),
                                )
                            })
                            .when(is_binary_empty, |el| {
                                el.child(
                                    div()
                                        .size_full()
                                        .p_6()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .gap_2p5()
                                        .child(render_icon(
                                            "icons/file.svg",
                                            30.0,
                                            theme.c_icon_default(),
                                        ))
                                        .child(
                                            div()
                                                .max_w(px(420.0))
                                                .text_center()
                                                .text_xs()
                                                .text_color(theme.text_secondary())
                                                .whitespace_normal()
                                                .child(t.preview_binary_hint()),
                                        ),
                                )
                            })
                            .when(
                                !preview.loading
                                    && preview.error.is_none()
                                    && !preview.is_image
                                    && !is_binary_empty,
                                |el| {
                                    el.child(
                                        div()
                                            .id("preview-text-scroll")
                                            .flex_1()
                                            .min_h_0()
                                            .overflow_y_scroll()
                                            .py_2()
                                            .font_family("Menlo")
                                            .text_xs()
                                            .flex()
                                            .flex_col()
                                            .children(lines.into_iter().enumerate().map(
                                                |(idx, line)| {
                                                    div()
                                                        .flex()
                                                        .items_start()
                                                        .w_full()
                                                        .px_2()
                                                        .py(px(1.0))
                                                        .hover(|s| s.bg(theme.button_hover_bg()))
                                                        .child(
                                                            div()
                                                                .flex_shrink_0()
                                                                .w(px(line_num_width))
                                                                .pr_2p5()
                                                                .mr_2p5()
                                                                .border_r_1()
                                                                .border_color(theme.border_subtle())
                                                                .text_right()
                                                                .text_color(theme.text_muted())
                                                                .child(format!("{}", idx + 1)),
                                                        )
                                                        .child(
                                                            div()
                                                                .flex_1()
                                                                .min_w_0()
                                                                .text_color(theme.text_primary())
                                                                .whitespace_normal()
                                                                .child(if line.is_empty() {
                                                                    " ".to_string()
                                                                } else {
                                                                    line
                                                                }),
                                                        )
                                                },
                                            )),
                                    )
                                },
                            ),
                    )
                    // Footer
                    .child(
                        div()
                            .flex_shrink_0()
                            .px_4()
                            .py_2p5()
                            .rounded_b(px(10.0))
                            .border_t_1()
                            .border_color(theme.border())
                            .bg(theme.modal_header_bg())
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.text_muted())
                                    .child(if preview.is_remote {
                                        "Remote"
                                    } else {
                                        "Local"
                                    }),
                            )
                            .child(
                                div()
                                    .id("preview-btn-close")
                                    .cursor_pointer()
                                    .px_3p5()
                                    .py_1()
                                    .rounded(px(5.0))
                                    .bg(theme.button_bg())
                                    .border_1()
                                    .border_color(theme.border())
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.text_primary())
                                    .hover(|s| s.bg(theme.button_hover_bg()))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.preview_state = None;
                                            this.active_modal = ActiveModal::None;
                                            cx.notify();
                                        }),
                                    )
                                    .child(t.btn_cancel()),
                            ),
                    ),
            )
            .into_any_element()
    }
}
