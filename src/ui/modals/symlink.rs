use gpui::{div, prelude::*, px, rgb, AnyElement, Context, FontWeight, MouseButton};

use crate::app::RusterView;
use crate::icons::render_icon;
use crate::model::{ActiveModal, ActivePane, Protocol, ServerLogKind};
use crate::ui::helpers::render_field_value_with_cursor;

impl RusterView {
    pub(crate) fn render_create_symlink_modal(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = self.i18n();
        let theme = self.theme();
        let is_dark = theme.is_dark();

        let Some(state) = self.symlink_state.clone() else {
            return div().into_any_element();
        };

        let target_active = state.active_field == 0;
        let name_active = state.active_field == 1;
        let target_cursor = state.target_input.chars().count();
        let name_cursor = state.link_name_input.chars().count();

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
                    .w(px(440.0))
                    .rounded(px(10.0))
                    .bg(theme.modal_bg())
                    .border_1()
                    .border_color(theme.border_strong())
                    .shadow_lg()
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
                                    .child(render_icon("icons/link.svg", 16.0, theme.c_icon_active()))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.text_primary())
                                            .child(t.create_symlink()),
                                    ),
                            )
                            .child(
                                div()
                                    .id("symlink-close-x")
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
                                            this.symlink_state = None;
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
                            // Target field
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(theme.text_secondary())
                                            .child(t.symlink_target()),
                                    )
                                    .child(
                                        div()
                                            .id("symlink-field-target")
                                            .cursor_text()
                                            .px_3()
                                            .py_1p5()
                                            .rounded(px(5.0))
                                            .bg(theme.input_bg())
                                            .border_1()
                                            .border_color(if target_active {
                                                theme.input_border_focus()
                                            } else {
                                                theme.input_border()
                                            })
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _, cx| {
                                                    if let Some(ref mut s) = this.symlink_state {
                                                        s.active_field = 0;
                                                        this.reset_cursor_blink();
                                                        cx.notify();
                                                    }
                                                }),
                                            )
                                            .child(render_field_value_with_cursor(
                                                &state.target_input,
                                                target_active,
                                                self.cursor_blink_visible,
                                                target_cursor,
                                                "/path/to/target",
                                                false,
                                                is_dark,
                                            )),
                                    ),
                            )
                            // Link name field
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(theme.text_secondary())
                                            .child(t.symlink_name()),
                                    )
                                    .child(
                                        div()
                                            .id("symlink-field-name")
                                            .cursor_text()
                                            .px_3()
                                            .py_1p5()
                                            .rounded(px(5.0))
                                            .bg(theme.input_bg())
                                            .border_1()
                                            .border_color(if name_active {
                                                theme.input_border_focus()
                                            } else {
                                                theme.input_border()
                                            })
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _, cx| {
                                                    if let Some(ref mut s) = this.symlink_state {
                                                        s.active_field = 1;
                                                        this.reset_cursor_blink();
                                                        cx.notify();
                                                    }
                                                }),
                                            )
                                            .child(render_field_value_with_cursor(
                                                &state.link_name_input,
                                                name_active,
                                                self.cursor_blink_visible,
                                                name_cursor,
                                                "my-link",
                                                false,
                                                is_dark,
                                            )),
                                    ),
                            )
                            // Error message
                            .when_some(state.error, |el, err| {
                                el.child(
                                    div()
                                        .px_3()
                                        .py_2()
                                        .rounded(px(6.0))
                                        .bg(if is_dark { rgb(0x451a1a) } else { rgb(0xfef2f2) })
                                        .border_1()
                                        .border_color(if is_dark { rgb(0x7f1d1d) } else { rgb(0xfecaca) })
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .text_xs()
                                        .text_color(if is_dark { rgb(0xfca5a5) } else { rgb(0xdc2626) })
                                        .child(render_icon("icons/alert-circle.svg", 13.0, 0xef4444))
                                        .child(err),
                                )
                            }),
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
                                    .id("symlink-btn-cancel")
                                    .cursor_pointer()
                                    .px_3()
                                    .py_1()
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
                                            this.symlink_state = None;
                                            this.active_modal = ActiveModal::None;
                                            cx.notify();
                                        }),
                                    )
                                    .child(t.btn_cancel()),
                            )
                            .child(
                                div()
                                    .id("symlink-btn-create")
                                    .cursor_pointer()
                                    .px_3p5()
                                    .py_1()
                                    .rounded(px(5.0))
                                    .bg(rgb(0x2563eb))
                                    .hover(|s| s.bg(rgb(0x1d4ed8)))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0xffffff))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.execute_create_symlink(cx);
                                        }),
                                    )
                                    .child(t.btn_create()),
                            ),
                    ),
            )
            .into_any_element()
    }

    pub(crate) fn execute_create_symlink(&mut self, cx: &mut Context<Self>) {
        let Some(state) = self.symlink_state.clone() else {
            return;
        };

        let target = state.target_input.trim().to_string();
        let link_name = state.link_name_input.trim().to_string();

        if target.is_empty() || link_name.is_empty() {
            if let Some(ref mut s) = self.symlink_state {
                s.error = Some("Both target path and link name are required.".to_string());
            }
            cx.notify();
            return;
        }

        if !state.is_remote {
            let base_dir = match self.active_pane {
                ActivePane::Local => self.local_dir.clone(),
                ActivePane::Remote => self.right_dir.clone(),
            };
            let link_path = base_dir.join(&link_name);
            match std::os::unix::fs::symlink(&target, &link_path) {
                Ok(()) => {
                    self.symlink_state = None;
                    self.active_modal = ActiveModal::None;
                    match self.active_pane {
                        ActivePane::Local => self.reload_local(),
                        ActivePane::Remote => self.reload_right(),
                    }
                    cx.notify();
                }
                Err(e) => {
                    if let Some(ref mut s) = self.symlink_state {
                        s.error = Some(e.to_string());
                    }
                    cx.notify();
                }
            }
            return;
        }

        let Some(session) = self.sessions.get(self.active_session_idx) else {
            if let Some(ref mut s) = self.symlink_state {
                s.error = Some("No active remote session.".to_string());
            }
            cx.notify();
            return;
        };

        if !matches!(session.protocol, Protocol::Sftp | Protocol::Scp) {
            if let Some(ref mut s) = self.symlink_state {
                s.error = Some("Creating symlinks is only supported over SFTP/SCP.".to_string());
            }
            cx.notify();
            return;
        }

        let protocol = session.protocol;
        let host = session.host.clone();
        let port = session.port;
        let username = session.username.clone();
        let password = session.password.clone();
        let current_path = session.current_path.clone();
        let proxy_jump = session.proxy_jump.trim().to_string();
        let ssh_key_path = session.ssh_key_path.trim().to_string();
        let link_full = if link_name.starts_with('/') {
            link_name.clone()
        } else {
            format!("{}/{}", current_path.trim_end_matches('/'), link_name)
        };
        self.log_server(ServerLogKind::Command, format!("SYMLINK {} -> {}", link_full, target));

        let link_full_for_thread = link_full.clone();
        let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
        std::thread::spawn(move || {
            crate::network::set_session_ssh_opts(&host, port, &username, &proxy_jump, &ssh_key_path);
            let res = crate::network::remote_create_symlink(
                protocol,
                &host,
                port,
                &username,
                password.as_deref(),
                &target,
                &link_full_for_thread,
            );
            let _ = tx.send(res);
        });

        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                loop {
                    match rx.try_recv() {
                        Ok(res) => {
                            let _ = this.update(&mut cx, |view, cx| {
                                match res {
                                    Ok(()) => {
                                        view.log_server(
                                            ServerLogKind::Response,
                                            format!("Created symlink {}", link_full),
                                        );
                                        view.symlink_state = None;
                                        view.active_modal = ActiveModal::None;
                                        view.navigate_remote(current_path);
                                    }
                                    Err(err) => {
                                        view.log_server(
                                            ServerLogKind::Error,
                                            format!("Failed to create symlink: {}", err),
                                        );
                                        if let Some(ref mut s) = view.symlink_state {
                                            s.error = Some(err);
                                        }
                                    }
                                }
                                cx.notify();
                            });
                            break;
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => {
                            cx.background_executor()
                                .timer(std::time::Duration::from_millis(40))
                                .await;
                        }
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                    }
                }
            }
        })
        .detach();
    }
}
