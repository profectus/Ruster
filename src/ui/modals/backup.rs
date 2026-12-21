use std::path::PathBuf;

use gpui::{div, prelude::*, px, rgb, AnyElement, Context, FontWeight, MouseButton};

use crate::app::RusterView;
use crate::config::{
    config_dir, load_app_state, load_favorite_paths, load_saved_sites,
    read_password_from_keychain, save_password_to_keychain,
};
use crate::icons::render_icon;
use crate::model::{ActiveModal, EncryptedBackupState};
use crate::ui::helpers::render_field_value_with_cursor;

fn json_escape_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn build_secrets_json(sites: &[crate::model::SavedSiteProfile]) -> Option<String> {
    let mut entries = Vec::new();
    for site in sites {
        if site.host.trim().is_empty() {
            continue;
        }
        let pass = site
            .password
            .clone()
            .filter(|p| !p.is_empty())
            .or_else(|| read_password_from_keychain(&site.host, &site.username));
        if let Some(pwd) = pass {
            let key = format!("{}\t{}", site.host.trim(), site.username.trim());
            entries.push(format!("{}:{}", json_escape_str(&key), json_escape_str(&pwd)));
        }
    }
    if entries.is_empty() {
        None
    } else {
        Some(format!("{{{}}}", entries.join(",")))
    }
}

fn restore_secrets_from_json(secrets_json: &str) {
    let trimmed = secrets_json.trim().trim_start_matches('{').trim_end_matches('}');
    if trimmed.is_empty() {
        return;
    }
    let bytes = trimmed.as_bytes();
    let mut pos = 0;

    let parse_str = |pos: &mut usize| -> Option<String> {
        while *pos < bytes.len() && bytes[*pos].is_ascii_whitespace() {
            *pos += 1;
        }
        if *pos >= bytes.len() || bytes[*pos] != b'"' {
            return None;
        }
        *pos += 1;
        let mut s = String::new();
        while *pos < bytes.len() {
            let b = bytes[*pos];
            *pos += 1;
            match b {
                b'"' => return Some(s),
                b'\\' => {
                    if *pos >= bytes.len() {
                        return None;
                    }
                    let esc = bytes[*pos];
                    *pos += 1;
                    match esc {
                        b'"' => s.push('"'),
                        b'\\' => s.push('\\'),
                        b'n' => s.push('\n'),
                        b'r' => s.push('\r'),
                        b't' => s.push('\t'),
                        other => s.push(other as char),
                    }
                }
                _ => {
                    *pos -= 1;
                    let rest = std::str::from_utf8(&bytes[*pos..]).ok()?;
                    let ch = rest.chars().next()?;
                    s.push(ch);
                    *pos += ch.len_utf8();
                }
            }
        }
        None
    };

    while pos < bytes.len() {
        let Some(key) = parse_str(&mut pos) else {
            break;
        };
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= bytes.len() || bytes[pos] != b':' {
            break;
        }
        pos += 1;
        let Some(val) = parse_str(&mut pos) else {
            break;
        };
        if let Some((host, user)) = key.split_once('\t') {
            let _ = save_password_to_keychain(host, user, &val);
        }
        while pos < bytes.len() && (bytes[pos].is_ascii_whitespace() || bytes[pos] == b',') {
            pos += 1;
        }
    }
}

impl RusterView {
    pub(crate) fn open_encrypted_backup_modal(&mut self, is_import: bool) {
        self.backup_state = Some(EncryptedBackupState {
            is_import,
            password: String::new(),
            include_passwords: false,
            status_msg: None,
            is_error: false,
        });
        self.active_modal = ActiveModal::EncryptedBackup;
        self.reset_cursor_blink();
    }

    pub(crate) fn render_encrypted_backup_modal(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = self.i18n();
        let theme = self.theme();
        let is_dark = theme.is_dark();

        let Some(state) = self.backup_state.clone() else {
            return div().into_any_element();
        };

        let is_import = state.is_import;
        let cursor_pos = state.password.chars().count();
        let title = if is_import {
            t.import_backup()
        } else {
            t.export_backup()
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
                                    .child(render_icon(
                                        "icons/shield.svg",
                                        16.0,
                                        theme.c_icon_active(),
                                    ))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.text_primary())
                                            .child(format!("{} — {}", t.encrypted_backup(), title)),
                                    ),
                            )
                            .child(
                                div()
                                    .id("backup-close-x")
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
                                            this.backup_state = None;
                                            this.active_modal = ActiveModal::None;
                                            cx.notify();
                                        }),
                                    )
                                    .child(render_icon(
                                        "icons/close.svg",
                                        13.0,
                                        theme.c_icon_default(),
                                    )),
                            ),
                    )
                    // Body
                    .child(
                        div()
                            .p_4()
                            .flex()
                            .flex_col()
                            .gap_3()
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
                                            .child(t.backup_password()),
                                    )
                                    .child(
                                        div()
                                            .id("backup-field-password")
                                            .cursor_text()
                                            .px_3()
                                            .py_1p5()
                                            .rounded(px(5.0))
                                            .bg(theme.input_bg())
                                            .border_1()
                                            .border_color(theme.input_border_focus())
                                            .child(render_field_value_with_cursor(
                                                &state.password,
                                                true,
                                                self.cursor_blink_visible,
                                                cursor_pos,
                                                "••••••••",
                                                true,
                                                is_dark,
                                            )),
                                    ),
                            )
                            .when(!is_import, |el| {
                                let checked = state.include_passwords;
                                el.child(
                                    div()
                                        .id("backup-chk-include-passwords")
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                if let Some(ref mut s) = this.backup_state {
                                                    s.include_passwords = !s.include_passwords;
                                                    cx.notify();
                                                }
                                            }),
                                        )
                                        .child(
                                            div()
                                                .w(px(15.0))
                                                .h(px(15.0))
                                                .rounded(px(4.0))
                                                .border_1()
                                                .border_color(if checked {
                                                    rgb(0x2563eb)
                                                } else {
                                                    theme.border_strong()
                                                })
                                                .bg(if checked {
                                                    rgb(0x2563eb)
                                                } else {
                                                    theme.input_bg()
                                                })
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .when(checked, |chk| {
                                                    chk.child(render_icon(
                                                        "icons/check.svg",
                                                        10.0,
                                                        0xffffff,
                                                    ))
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.text_primary())
                                                .child(t.include_passwords()),
                                        ),
                                )
                            })
                            .when(!is_import, |el| {
                                el.child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.text_muted())
                                        .child("AES-256-CBC (PBKDF2) • ~/Desktop/ruster-backup.enc"),
                                )
                            })
                            .when_some(state.status_msg, |el, msg| {
                                let is_err = state.is_error;
                                el.child(
                                    div()
                                        .px_3()
                                        .py_2()
                                        .rounded(px(6.0))
                                        .bg(if is_err {
                                            if is_dark { rgb(0x451a1a) } else { rgb(0xfef2f2) }
                                        } else {
                                            if is_dark { rgb(0x064e3b) } else { rgb(0xecfdf5) }
                                        })
                                        .border_1()
                                        .border_color(if is_err {
                                            if is_dark { rgb(0x7f1d1d) } else { rgb(0xfecaca) }
                                        } else {
                                            if is_dark { rgb(0x047857) } else { rgb(0xa7f3d0) }
                                        })
                                        .text_xs()
                                        .text_color(if is_err {
                                            if is_dark { rgb(0xfca5a5) } else { rgb(0xdc2626) }
                                        } else {
                                            if is_dark { rgb(0x6ee7b7) } else { rgb(0x047857) }
                                        })
                                        .whitespace_normal()
                                        .child(msg),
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
                                    .id("backup-btn-cancel")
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
                                            this.backup_state = None;
                                            this.active_modal = ActiveModal::None;
                                            cx.notify();
                                        }),
                                    )
                                    .child(t.btn_cancel()),
                            )
                            .child(
                                div()
                                    .id("backup-btn-submit")
                                    .cursor_pointer()
                                    .px_3p5()
                                    .py_1p5()
                                    .rounded(px(5.0))
                                    .bg(rgb(0x2563eb))
                                    .hover(|s| s.bg(rgb(0x1d4ed8)))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0xffffff))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, _, cx| {
                                            if is_import {
                                                this.execute_import_backup(cx);
                                            } else {
                                                this.execute_export_backup(cx);
                                            }
                                        }),
                                    )
                                    .child(title),
                            ),
                    ),
            )
            .into_any_element()
    }

    pub(crate) fn execute_export_backup(&mut self, cx: &mut Context<Self>) {
        let Some(state) = self.backup_state.clone() else {
            return;
        };
        if state.password.is_empty() {
            if let Some(ref mut s) = self.backup_state {
                s.status_msg = Some("Backup password cannot be empty.".to_string());
                s.is_error = true;
            }
            cx.notify();
            return;
        }

        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
        let dest = PathBuf::from(&home).join("Desktop").join("ruster-backup.enc");
        let cfg_dir = config_dir();
        let secrets = if state.include_passwords {
            build_secrets_json(&self.saved_sites)
        } else {
            None
        };

        match crate::backup::export_encrypted_backup(
            &dest,
            &state.password,
            &cfg_dir,
            state.include_passwords,
            secrets.as_deref(),
        ) {
            Ok(summary) => {
                if let Some(ref mut s) = self.backup_state {
                    s.status_msg = Some(format!(
                        "Saved encrypted backup to {} ({} bytes).",
                        summary.dest_path.display(),
                        summary.encrypted_bytes
                    ));
                    s.is_error = false;
                }
            }
            Err(err) => {
                if let Some(ref mut s) = self.backup_state {
                    s.status_msg = Some(err);
                    s.is_error = true;
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn execute_import_backup(&mut self, cx: &mut Context<Self>) {
        let Some(state) = self.backup_state.clone() else {
            return;
        };
        if state.password.is_empty() {
            if let Some(ref mut s) = self.backup_state {
                s.status_msg = Some("Backup password cannot be empty.".to_string());
                s.is_error = true;
            }
            cx.notify();
            return;
        }

        let password = state.password.clone();
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });

        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let Ok(Ok(Some(paths))) = rx.await else {
                    return;
                };
                let Some(src_path) = paths.into_iter().next() else {
                    return;
                };
                let cfg_dir = config_dir();
                let res = crate::backup::import_encrypted_backup(&src_path, &password, &cfg_dir);
                let _ = this.update(&mut cx, |view, cx| {
                    match res {
                        Ok(restored) => {
                            if let Some(ref secrets_json) = restored.secrets_json {
                                restore_secrets_from_json(secrets_json);
                            }
                            if let Some(sites) = load_saved_sites() {
                                view.saved_sites = sites;
                                view.selected_site_idx = 0;
                            }
                            view.favorite_paths = load_favorite_paths();
                            let loaded_state = load_app_state();
                            view.bandwidth_limit_kbps = loaded_state.bandwidth_limit_kbps;
                            view.notifications_enabled = loaded_state.notifications_enabled;
                            view.touch_id_lock_sites = loaded_state.touch_id_lock_sites;
                            view.preferred_terminal = loaded_state.preferred_terminal;
                            view.show_hidden = loaded_state.show_hidden;
                            view.show_function_bar = loaded_state.show_function_bar;
                            view.show_permissions = loaded_state.show_permissions;
                            view.date_format = loaded_state.date_format;
                            view.editable_extensions = loaded_state.editable_extensions;
                            view.theme = loaded_state.theme;
                            view.locale = loaded_state.locale;
                            view.reload_local();
                            view.reload_right();
                            if let Some(ref mut s) = view.backup_state {
                                s.status_msg = Some(format!(
                                    "Restored {} file(s) from backup.",
                                    restored.files_restored.len()
                                ));
                                s.is_error = false;
                            }
                        }
                        Err(err) => {
                            if let Some(ref mut s) = view.backup_state {
                                s.status_msg = Some(err);
                                s.is_error = true;
                            }
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
