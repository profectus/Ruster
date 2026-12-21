use gpui::{div, prelude::*, px, rgb, rgba, AnyElement, Context, FontWeight, MouseButton};

use crate::app::RusterView;
use crate::icons::render_icon;
use crate::model::{ActiveModal, ServerLogKind};

impl RusterView {
    pub(crate) fn render_host_key_verify_modal(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = self.i18n();
        let theme = self.theme();
        let is_dark = theme.is_dark();

        let Some(state) = self.host_key_state.clone() else {
            return div().into_any_element();
        };

        let is_changed = state.is_changed;
        let host_for_trust = state.host.clone();
        let port_for_trust = state.port;
        let raw_key_for_trust = state.raw_key.clone();
        let site_idx_for_trust = state.site_index;

        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .bg(theme.modal_backdrop())
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
            .on_mouse_down(MouseButton::Right, cx.listener(|_, _, _, cx| cx.stop_propagation()))
            .child(
                div()
                    .w(px(500.0))
                    .rounded(px(10.0))
                    .bg(theme.modal_bg())
                    .border_1()
                    .border_color(if is_changed {
                        rgb(0xdc2626)
                    } else {
                        theme.border_strong()
                    })
                    .shadow_xl()
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                    .on_mouse_down(MouseButton::Right, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                    // Header
                    .child(
                        div()
                            .px_4()
                            .py_3()
                            .bg(theme.modal_header_bg())
                            .border_b_1()
                            .border_color(theme.border())
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(render_icon(
                                        if is_changed {
                                            "icons/alert-circle.svg"
                                        } else {
                                            "icons/shield.svg"
                                        },
                                        17.0,
                                        if is_changed {
                                            0xdc2626
                                        } else {
                                            theme.c_icon_active()
                                        },
                                    ))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.text_primary())
                                            .child(t.host_key_title()),
                                    ),
                            )
                            .child(
                                div()
                                    .id("host-key-close-x")
                                    .cursor_pointer()
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(|s| s.bg(theme.button_hover_bg()))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.host_key_state = None;
                                            this.active_modal = ActiveModal::None;
                                            cx.notify();
                                        }),
                                    )
                                    .child(render_icon("icons/close.svg", 13.0, theme.c_icon_default())),
                            ),
                    )
                    // Body
                    .child(
                        div()
                            .p_4()
                            .flex()
                            .flex_col()
                            .gap_3()
                            // Status banner
                            .child(if is_changed {
                                div()
                                    .px_3()
                                    .py_2p5()
                                    .rounded(px(6.0))
                                    .bg(if is_dark { rgb(0x451a1a) } else { rgb(0xfef2f2) })
                                    .border_1()
                                    .border_color(if is_dark { rgb(0x991b1b) } else { rgb(0xfecaca) })
                                    .flex()
                                    .items_start()
                                    .gap_2()
                                    .child(render_icon("icons/alert-circle.svg", 15.0, 0xef4444))
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(if is_dark {
                                                rgb(0xfca5a5)
                                            } else {
                                                rgb(0x991b1b)
                                            })
                                            .whitespace_normal()
                                            .child(t.host_key_changed_warning()),
                                    )
                            } else {
                                div()
                                    .px_3()
                                    .py_2p5()
                                    .rounded(px(6.0))
                                    .bg(if is_dark { rgba(0x2563eb22) } else { rgb(0xeff6ff) })
                                    .border_1()
                                    .border_color(if is_dark { rgb(0x1e40af) } else { rgb(0xbfdbfe) })
                                    .flex()
                                    .items_start()
                                    .gap_2()
                                    .child(render_icon(
                                        "icons/info.svg",
                                        15.0,
                                        if is_dark { 0x60a5fa } else { 0x2563eb },
                                    ))
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_xs()
                                            .text_color(if is_dark {
                                                rgb(0x93c5fd)
                                            } else {
                                                rgb(0x1e40af)
                                            })
                                            .whitespace_normal()
                                            .child(t.host_key_unknown_desc()),
                                    )
                            })
                            // Host details card
                            .child(
                                div()
                                    .p_3()
                                    .rounded(px(6.0))
                                    .bg(theme.modal_card_bg())
                                    .border_1()
                                    .border_color(theme.border())
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .text_xs()
                                            .child(
                                                div()
                                                    .text_color(theme.text_muted())
                                                    .child(t.label_host()),
                                            )
                                            .child(
                                                div()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(theme.text_primary())
                                                    .child(format!("{}:{}", state.host, state.port)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .text_xs()
                                            .child(
                                                div()
                                                    .text_color(theme.text_muted())
                                                    .child("Key Type"),
                                            )
                                            .child(
                                                div()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(theme.text_primary())
                                                    .child(state.key_type.clone()),
                                            ),
                                    )
                                    .child(div().h(px(1.0)).bg(theme.border_subtle()))
                                    .when(is_changed && state.old_fingerprint.is_some(), |el| {
                                        let old_fp = state.old_fingerprint.clone().unwrap_or_default();
                                        el.child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap_0p5()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(if is_dark {
                                                            rgb(0xfca5a5)
                                                        } else {
                                                            rgb(0xdc2626)
                                                        })
                                                        .child(format!("Old {}:", t.fingerprint())),
                                                )
                                                .child(
                                                    div()
                                                        .px_2()
                                                        .py_1()
                                                        .rounded(px(4.0))
                                                        .bg(theme.input_bg())
                                                        .border_1()
                                                        .border_color(if is_dark {
                                                            rgb(0x7f1d1d)
                                                        } else {
                                                            rgb(0xfecaca)
                                                        })
                                                        .font_family("Menlo")
                                                        .text_xs()
                                                        .text_color(theme.text_primary())
                                                        .whitespace_normal()
                                                        .child(old_fp),
                                                ),
                                        )
                                    })
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_0p5()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(theme.text_secondary())
                                                    .child(if is_changed {
                                                        format!("New {}:", t.fingerprint())
                                                    } else {
                                                        format!("{}:", t.fingerprint())
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .px_2()
                                                    .py_1()
                                                    .rounded(px(4.0))
                                                    .bg(theme.input_bg())
                                                    .border_1()
                                                    .border_color(theme.border())
                                                    .font_family("Menlo")
                                                    .text_xs()
                                                    .text_color(theme.text_primary())
                                                    .whitespace_normal()
                                                    .child(state.fingerprint.clone()),
                                            ),
                                    ),
                            ),
                    )
                    // Footer
                    .child(
                        div()
                            .px_4()
                            .py_3()
                            .bg(theme.modal_header_bg())
                            .border_t_1()
                            .border_color(theme.border())
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(
                                div()
                                    .id("host-key-btn-cancel")
                                    .cursor_pointer()
                                    .px_3()
                                    .py_1p5()
                                    .rounded(px(5.0))
                                    .bg(theme.button_bg())
                                    .border_1()
                                    .border_color(theme.border())
                                    .text_xs()
                                    .text_color(theme.text_primary())
                                    .hover(|s| s.bg(theme.button_hover_bg()))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.host_key_state = None;
                                            this.active_modal = ActiveModal::None;
                                            cx.notify();
                                        }),
                                    )
                                    .child(t.btn_cancel()),
                            )
                            .child(
                                div()
                                    .id("host-key-btn-trust")
                                    .cursor_pointer()
                                    .px_3p5()
                                    .py_1p5()
                                    .rounded(px(5.0))
                                    .bg(if is_changed {
                                        rgb(0xdc2626)
                                    } else {
                                        rgb(0x2563eb)
                                    })
                                    .hover(|s| {
                                        if is_changed {
                                            s.bg(rgb(0xb91c1c))
                                        } else {
                                            s.bg(rgb(0x1d4ed8))
                                        }
                                    })
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xffffff))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, _, cx| {
                                            match crate::ssh_control::trust_host_key(
                                                &host_for_trust,
                                                port_for_trust,
                                                &raw_key_for_trust,
                                            ) {
                                                Ok(()) => {
                                                    this.log_server(
                                                        ServerLogKind::Status,
                                                        format!(
                                                            "Trusted host key for {}:{}",
                                                            host_for_trust, port_for_trust
                                                        ),
                                                    );
                                                    this.host_key_state = None;
                                                    this.active_modal = ActiveModal::None;
                                                    if let Some(idx) = site_idx_for_trust {
                                                        if idx < this.saved_sites.len() {
                                                            this.selected_site_idx = idx;
                                                            this.draft_protocol =
                                                                this.saved_sites[idx].protocol;
                                                        }
                                                    }
                                                    if this.selected_site_idx
                                                        < this.saved_sites.len()
                                                    {
                                                        this.connect_selected_site(cx);
                                                    }
                                                }
                                                Err(err) => {
                                                    this.log_server(
                                                        ServerLogKind::Error,
                                                        format!(
                                                            "Failed to trust host key: {}",
                                                            err
                                                        ),
                                                    );
                                                    this.site_error_message = Some(err);
                                                    this.host_key_state = None;
                                                    this.active_modal = ActiveModal::None;
                                                }
                                            }
                                            cx.notify();
                                        }),
                                    )
                                    .child(t.host_key_trust_and_connect()),
                            ),
                    ),
            )
            .into_any_element()
    }
}
