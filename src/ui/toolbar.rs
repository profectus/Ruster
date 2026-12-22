use std::io::Read;
use std::path::{Path, PathBuf};
use gpui::{div, prelude::*, px, rgb, Context, IntoElement, MouseButton};
use crate::app::RusterView;
use crate::icons::render_icon;
use crate::macos_ext::TerminalApp;
use crate::model::{
    ActiveModal, ActivePane, CreateSymlinkState, FilePreviewState, ServerLogKind,
};
use crate::ui::helpers::FileTooltip;

const MAX_PREVIEW_BYTES: usize = 512 * 1024;

fn parse_preferred_terminal(raw: &str) -> Option<TerminalApp> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "terminal" | "terminal.app" => Some(TerminalApp::Terminal),
        "iterm" | "iterm2" | "iterm.app" => Some(TerminalApp::ITerm2),
        "ghostty" => Some(TerminalApp::Ghostty),
        "warp" => Some(TerminalApp::Warp),
        _ => None,
    }
}

fn is_preview_image_file(name: &str) -> bool {
    let ext = match name.rfind('.') {
        Some(pos) if pos + 1 < name.len() => &name[pos + 1..],
        _ => return false,
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "tiff" | "tif" | "ico" | "heic"
    )
}

fn is_likely_binary(bytes: &[u8]) -> bool {
    let check_len = bytes.len().min(8192);
    bytes[..check_len].iter().any(|&b| b == 0)
}

impl RusterView {
    pub(crate) fn open_current_pane_in_terminal(&mut self, cx: &mut Context<Self>) {
        let preferred = parse_preferred_terminal(&self.preferred_terminal);
        let is_remote = self.active_pane == ActivePane::Remote && !self.sessions.is_empty();

        if is_remote {
            let Some(session) = self.sessions.get(self.active_session_idx) else {
                return;
            };
            let host = session.host.clone();
            let port = session.port;
            let user = session.username.clone();
            let remote_dir = session.current_path.clone();
            let key_path = (!session.ssh_key_path.trim().is_empty())
                .then(|| session.ssh_key_path.clone());
            let proxy_jump = (!session.proxy_jump.trim().is_empty())
                .then(|| session.proxy_jump.clone());

            self.log_server(
                ServerLogKind::Status,
                format!("Opening SSH terminal for {}@{}:{}", user, host, remote_dir),
            );
            let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
            std::thread::spawn(move || {
                let res = crate::macos_ext::open_remote_ssh_in_terminal(
                    &host,
                    port,
                    &user,
                    &remote_dir,
                    key_path.as_deref(),
                    proxy_jump.as_deref(),
                    preferred,
                );
                let _ = tx.send(res);
            });
            cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                let mut cx = cx.clone();
                async move {
                    loop {
                        match rx.try_recv() {
                            Ok(Err(err)) => {
                                let _ = this.update(&mut cx, |view, cx| {
                                    view.log_server(ServerLogKind::Error, format!("Terminal error: {}", err));
                                    view.remote_error_banner = Some(err);
                                    cx.notify();
                                });
                                break;
                            }
                            Ok(Ok(())) | Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                            Err(std::sync::mpsc::TryRecvError::Empty) => {}
                        }
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(80))
                            .await;
                    }
                }
            })
            .detach();
        } else {
            let dir = match self.active_pane {
                ActivePane::Local => self.local_dir.clone(),
                ActivePane::Remote => self.right_dir.clone(),
            };
            std::thread::spawn(move || {
                let _ = crate::macos_ext::open_local_in_terminal(&dir, preferred);
            });
        }
    }

    #[allow(dead_code)]
    pub(crate) fn open_selected_quick_look(&mut self, _cx: &mut Context<Self>) {
        let entry = match self.active_pane {
            ActivePane::Local => self.local_entries.get(self.local_selected),
            ActivePane::Remote if self.sessions.is_empty() => {
                self.right_entries.get(self.right_selected)
            }
            ActivePane::Remote => None,
        };
        if let Some(entry) = entry {
            if entry.name != ".." {
                let p = Path::new(&entry.path).to_path_buf();
                std::thread::spawn(move || {
                    let _ = crate::macos_ext::open_quick_look(&p);
                });
            }
        }
    }

    pub(crate) fn open_selected_file_preview(&mut self, cx: &mut Context<Self>) {
        let (entry_opt, is_remote) = match self.active_pane {
            ActivePane::Local => (self.local_entries.get(self.local_selected).cloned(), false),
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    (self.right_entries.get(self.right_selected).cloned(), false)
                } else if let Some(s) = self.sessions.get(self.active_session_idx) {
                    (s.entries.get(s.selected_index).cloned(), true)
                } else {
                    (None, true)
                }
            }
        };

        let Some(entry) = entry_opt else {
            return;
        };
        if entry.name == ".." || entry.is_dir {
            return;
        }

        let is_image = is_preview_image_file(&entry.name);

        if !is_remote {
            let path_buf = PathBuf::from(&entry.path);
            if is_image {
                self.preview_state = Some(FilePreviewState {
                    title: entry.name,
                    path: entry.path,
                    is_remote: false,
                    is_image: true,
                    image_path: Some(path_buf),
                    text_content: String::new(),
                    total_size: entry.size,
                    truncated: false,
                    loading: false,
                    error: None,
                });
                self.active_modal = ActiveModal::FilePreview;
                cx.notify();
                return;
            }

            let state = match std::fs::File::open(&path_buf) {
                Ok(file) => {
                    let total_size = file.metadata().map(|m| m.len()).unwrap_or(entry.size);
                    let mut buf = Vec::new();
                    match file.take((MAX_PREVIEW_BYTES + 1) as u64).read_to_end(&mut buf) {
                        Ok(_) => {
                            let truncated = buf.len() > MAX_PREVIEW_BYTES;
                            if truncated {
                                buf.truncate(MAX_PREVIEW_BYTES);
                            }
                            if is_likely_binary(&buf) {
                                FilePreviewState {
                                    title: entry.name,
                                    path: entry.path,
                                    is_remote: false,
                                    is_image: false,
                                    image_path: None,
                                    text_content: String::new(),
                                    total_size,
                                    truncated,
                                    loading: false,
                                    error: Some(self.i18n().preview_binary_hint().to_string()),
                                }
                            } else {
                                FilePreviewState {
                                    title: entry.name,
                                    path: entry.path,
                                    is_remote: false,
                                    is_image: false,
                                    image_path: None,
                                    text_content: String::from_utf8_lossy(&buf).into_owned(),
                                    total_size,
                                    truncated,
                                    loading: false,
                                    error: None,
                                }
                            }
                        }
                        Err(e) => FilePreviewState {
                            title: entry.name,
                            path: entry.path,
                            is_remote: false,
                            is_image: false,
                            image_path: None,
                            text_content: String::new(),
                            total_size,
                            truncated: false,
                            loading: false,
                            error: Some(e.to_string()),
                        },
                    }
                }
                Err(e) => FilePreviewState {
                    title: entry.name,
                    path: entry.path,
                    is_remote: false,
                    is_image: false,
                    image_path: None,
                    text_content: String::new(),
                    total_size: entry.size,
                    truncated: false,
                    loading: false,
                    error: Some(e.to_string()),
                },
            };
            self.preview_state = Some(state);
            self.active_modal = ActiveModal::FilePreview;
            cx.notify();
            return;
        }

        // Remote preview: show loading state immediately
        let target_path = entry.path.clone();
        let binary_hint = self.i18n().preview_binary_hint().to_string();
        self.preview_state = Some(FilePreviewState {
            title: entry.name.clone(),
            path: target_path.clone(),
            is_remote: true,
            is_image,
            image_path: None,
            text_content: String::new(),
            total_size: entry.size,
            truncated: false,
            loading: true,
            error: None,
        });
        self.active_modal = ActiveModal::FilePreview;
        cx.notify();

        let Some(session) = self.sessions.get(self.active_session_idx) else {
            return;
        };

        let protocol = session.protocol;
        let host = session.host.clone();
        let port = session.port;
        let user = session.username.clone();
        let password = session.password.clone();
        let key_path = session.ssh_key_path.clone();
        let proxy_jump = session.proxy_jump.clone();
        let s3_region = session.s3_region.clone();
        let s3_bucket = session.s3_bucket.clone();
        let s3_path_style = session.s3_path_style;
        let remote_path_for_thread = target_path.clone();

        let (tx, rx) = std::sync::mpsc::channel::<Result<(Vec<u8>, bool), String>>();
        std::thread::spawn(move || {
            crate::network::set_session_ssh_opts(&host, port, &user, &proxy_jump, &key_path);
            crate::network::set_session_cloud_opts(&host, &s3_region, &s3_bucket, s3_path_style);
            let res = crate::network::fetch_remote_file_preview(
                protocol,
                &host,
                port,
                &user,
                password.as_deref(),
                &remote_path_for_thread,
                MAX_PREVIEW_BYTES,
            );
            let _ = tx.send(res);
        });

        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                loop {
                    match rx.try_recv() {
                        Ok(result) => {
                            let _ = this.update(&mut cx, |view, cx| {
                                if let Some(ref mut ps) = view.preview_state {
                                    if ps.path == target_path {
                                        ps.loading = false;
                                        match result {
                                            Ok((bytes, truncated)) => {
                                                ps.truncated = truncated;
                                                if ps.is_image || is_likely_binary(&bytes) {
                                                    ps.error = Some(binary_hint.clone());
                                                } else {
                                                    ps.text_content =
                                                        String::from_utf8_lossy(&bytes).into_owned();
                                                }
                                            }
                                            Err(err) => {
                                                ps.error = Some(err);
                                            }
                                        }
                                        cx.notify();
                                    }
                                }
                            });
                            break;
                        }
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                        Err(std::sync::mpsc::TryRecvError::Empty) => {}
                    }
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(60))
                        .await;
                }
            }
        })
        .detach();
    }

    pub(crate) fn open_create_symlink_modal(&mut self, _cx: &mut Context<Self>) {
        let (is_remote, entry_opt) = match self.active_pane {
            ActivePane::Local => (false, self.local_entries.get(self.local_selected).cloned()),
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    (false, self.right_entries.get(self.right_selected).cloned())
                } else if let Some(s) = self.sessions.get(self.active_session_idx) {
                    (true, s.entries.get(s.selected_index).cloned())
                } else {
                    (true, None)
                }
            }
        };

        let (target_input, link_name_input) = match entry_opt {
            Some(e) if e.name != ".." => (e.path, format!("{}_link", e.name)),
            _ => (String::new(), String::new()),
        };

        self.symlink_state = Some(CreateSymlinkState {
            target_input,
            link_name_input,
            active_field: 0,
            is_remote,
            error: None,
        });
        self.active_modal = ActiveModal::CreateSymlink;
    }

    pub(crate) fn open_create_symlink_modal_empty(&mut self) {
        let is_remote = self.active_pane == ActivePane::Remote && !self.sessions.is_empty();
        self.symlink_state = Some(CreateSymlinkState {
            target_input: String::new(),
            link_name_input: String::new(),
            active_field: 0,
            is_remote,
            error: None,
        });
        self.active_modal = ActiveModal::CreateSymlink;
    }

    pub fn render_top_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.i18n();
        let theme = self.theme();
        let both_trees_active = self.show_local_tree && self.show_remote_tree;
        let has_session = !self.sessions.is_empty();

        div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(38.0))
            .px_3()
            .bg(theme.top_bar_bg())
            .border_b_1()
            .border_color(theme.border())
            // Left: Connection dropdown / Connect button + Icon-only Connection Manager button + Theme toggle
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .when(has_session, |el| {
                        let active_session = match self.sessions.get(self.active_session_idx) {
                            Some(s) => s,
                            None => return el,
                        };
                        let active_label = format!("{}@{}", active_session.username, active_session.host);
                        let active_proto = active_session.protocol.short_badge();
                        let active_color = active_session.env_color;

                        el.child(
                            div()
                                .id("session-dropdown-btn")
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap_2()
                                .h(px(26.0))
                                .px_2p5()
                                .rounded(px(5.0))
                                .bg(theme.button_bg())
                                .border_1()
                                .border_color(if self.session_dropdown_open {
                                    theme.border_focused()
                                } else {
                                    theme.border_strong()
                                })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.session_dropdown_open = !this.session_dropdown_open;
                                        this.context_menu = None;
                                        cx.notify();
                                    }),
                                )
                                .child(
                                    div()
                                        .w(px(6.0))
                                        .h(px(6.0))
                                        .rounded(px(3.0))
                                        .bg(rgb(active_color)),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(theme.text_primary())
                                        .child(active_label),
                                )
                                .child(
                                    div()
                                        .px_1()
                                        .rounded(px(3.0))
                                        .bg(theme.button_secondary_bg())
                                        .text_xs()
                                        .text_color(theme.text_secondary())
                                        .child(active_proto),
                                )
                                .child(render_icon("icons/chevron-down.svg", 13.0, theme.c_icon_default())),
                        )
                        .child(
                            div()
                                .id("btn-disconnect-active")
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap_1()
                                .h(px(26.0))
                                .px_2()
                                .rounded(px(5.0))
                                .bg(if theme.is_dark() { rgb(0x451a1a) } else { rgb(0xfee2e2) })
                                .border_1()
                                .border_color(if theme.is_dark() { rgb(0x7f1d1d) } else { rgb(0xfca5a5) })
                                .text_xs()
                                .text_color(if theme.is_dark() { rgb(0xfca5a5) } else { rgb(0xb91c1c) })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.disconnect_active_session(cx);
                                        cx.notify();
                                    }),
                                )
                                .child(render_icon("icons/close.svg", 11.0, if theme.is_dark() { 0xfca5a5 } else { 0xb91c1c }))
                                .child(t.btn_disconnect()),
                        )
                        .child(
                            self.render_icon_btn(
                                "btn-open-sync",
                                "icons/sync.svg",
                                self.active_modal == ActiveModal::Synchronize,
                                cx,
                                |this, cx| {
                                    this.open_sync_modal(cx);
                                    cx.notify();
                                },
                            )
                            .tooltip({
                                let tooltip_text = t.act_synchronize().to_string();
                                let is_dark = theme.is_dark();
                                move |_, cx| {
                                    cx.new(|_| FileTooltip::simple(
                                        tooltip_text.clone(),
                                        is_dark,
                                    ))
                                    .into()
                                }
                            }),
                        )
                    })
                    .when(!has_session, |el| {
                        el.child(
                            div()
                                .id("btn-quick-connect")
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .h(px(26.0))
                                .px_2p5()
                                .rounded(px(5.0))
                                .bg(theme.button_bg())
                                .border_1()
                                .border_color(theme.border_strong())
                                .text_xs()
                                .text_color(theme.text_primary())
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .hover(|s| s.bg(theme.button_hover_bg()))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.open_site_manager();
                                        cx.notify();
                                    }),
                                )
                                .child(render_icon("icons/server.svg", 13.0, theme.c_icon_active()))
                                .child(t.btn_connect_server()),
                        )
                    })
                    .child(self.render_icon_btn(
                        "btn-open-site-manager",
                        "icons/server.svg",
                        self.active_modal == ActiveModal::SiteManager,
                        cx,
                        |this, cx| {
                            this.open_site_manager();
                            cx.notify();
                        },
                    ))
                    .child(self.render_icon_btn(
                        "btn-open-settings",
                        "icons/settings.svg",
                        self.active_modal == ActiveModal::Settings,
                        cx,
                        |this, cx| {
                            this.active_modal = ActiveModal::Settings;
                            cx.notify();
                        },
                    ))
                    .child(self.render_icon_btn(
                        "btn-toggle-theme",
                        if theme.is_dark() {
                            "icons/sun.svg"
                        } else {
                            "icons/moon.svg"
                        },
                        false,
                        cx,
                        |this, cx| {
                            this.toggle_theme(cx);
                        },
                    )),
            )
            // Right: Quick actions (Terminal, Quick Look, Symlink) + Layout & quick filter icon buttons
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .id("act-open-terminal")
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(26.0))
                            .h(px(26.0))
                            .rounded(px(5.0))
                            .bg(theme.button_bg())
                            .border_1()
                            .border_color(theme.border())
                            .hover(|s| s.bg(theme.button_hover_bg()))
                            .text_size(px(11.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .font_family(".AppleSystemUIFontMonospaced")
                            .text_color(theme.text_primary())
                            .tooltip({
                                let tooltip_text = t.open_in_terminal().to_string();
                                let is_dark = theme.is_dark();
                                move |_, cx| {
                                    cx.new(|_| FileTooltip::simple(tooltip_text.clone(), is_dark))
                                        .into()
                                }
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.open_current_pane_in_terminal(cx);
                                    cx.notify();
                                }),
                            )
                            .child(">_"),
                    )
                    .child(
                        self.render_icon_btn(
                            "act-quick-look",
                            "icons/eye.svg",
                            self.active_modal == ActiveModal::FilePreview,
                            cx,
                            |this, cx| {
                                this.open_selected_file_preview(cx);
                            },
                        )
                        .tooltip({
                            let tooltip_text = t.quick_look().to_string();
                            let is_dark = theme.is_dark();
                            move |_, cx| {
                                cx.new(|_| FileTooltip::simple(tooltip_text.clone(), is_dark))
                                    .into()
                            }
                        }),
                    )
                    .child(
                        self.render_icon_btn(
                            "act-create-symlink",
                            "icons/link.svg",
                            self.active_modal == ActiveModal::CreateSymlink,
                            cx,
                            |this, cx| {
                                this.open_create_symlink_modal(cx);
                                cx.notify();
                            },
                        )
                        .tooltip({
                            let tooltip_text = t.create_symlink().to_string();
                            let is_dark = theme.is_dark();
                            move |_, cx| {
                                cx.new(|_| FileTooltip::simple(tooltip_text.clone(), is_dark))
                                    .into()
                            }
                        }),
                    )
                    .child(div().w(px(1.0)).h(px(16.0)).mx_0p5().bg(theme.border()))
                    .child(self.render_icon_btn(
                        "act-quick-filter",
                        "icons/search.svg",
                        self.show_local_filter || self.show_remote_filter,
                        cx,
                        |this, cx| {
                            let should_show = !(this.show_local_filter && this.show_remote_filter);
                            this.show_local_filter = should_show;
                            this.show_remote_filter = should_show;
                            if !should_show {
                                this.local_filter_query.clear();
                                this.remote_filter_query.clear();
                            }
                            this.ensure_local_selection();
                            this.ensure_remote_selection();
                            cx.notify();
                        },
                    ))
                    .child(self.render_icon_btn(
                        "act-local-pane",
                        "icons/columns-2.svg",
                        self.show_local_pane,
                        cx,
                        |this, cx| {
                            this.show_local_pane = !this.show_local_pane;
                            if !this.show_local_pane {
                                this.active_pane = ActivePane::Remote;
                            }
                            this.persist_app_state();
                            cx.notify();
                        },
                    ))
                    .when(self.show_local_pane, |el| {
                        el.child(self.render_icon_btn(
                            "act-swap-panes",
                            "icons/arrow-left-right.svg",
                            self.swap_panes,
                            cx,
                            |this, cx| {
                                this.swap_panes = !this.swap_panes;
                                cx.notify();
                            },
                        ))
                    })
                    .child(self.render_icon_btn(
                        "act-tree-both",
                        "icons/folder-tree.svg",
                        both_trees_active,
                        cx,
                        |this, cx| {
                            let next = !(this.show_local_tree && this.show_remote_tree);
                            this.show_local_tree = next;
                            this.show_remote_tree = next;
                            cx.notify();
                        },
                    )),
            )
    }

    pub fn render_icon_btn(
        &self,
        id: &'static str,
        icon_path: &'static str,
        active: bool,
        cx: &mut Context<Self>,
        action: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> gpui::Stateful<gpui::Div> {
        let theme = self.theme();
        let icon_color = if active {
            theme.c_icon_active()
        } else {
            theme.c_icon_dark()
        };

        div()
            .id(id)
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_center()
            .w(px(26.0))
            .h(px(26.0))
            .rounded(px(5.0))
            .bg(if active {
                theme.button_active_bg()
            } else {
                theme.button_bg()
            })
            .border_1()
            .border_color(if active {
                theme.button_active_border()
            } else {
                theme.border()
            })
            .hover(|s| s.bg(theme.button_hover_bg()))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    action(this, cx);
                }),
            )
            .child(render_icon(icon_path, 14.0, icon_color))
    }

    pub fn render_pane_filter_bar(&self, pane: ActivePane, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.i18n();
        let theme = self.theme();
        let is_active_pane = self.active_pane == pane;
        let (query, visible_count, total_count, close_id) = match pane {
            ActivePane::Local => {
                let vc = self
                    .filtered_local_indices()
                    .iter()
                    .filter(|&&i| self.local_entries.get(i).map(|e| e.name != "..").unwrap_or(false))
                    .count();
                let tc = self.local_entries.iter().filter(|e| e.name != "..").count();
                (self.local_filter_query.clone(), vc, tc, "close-local-filter-bar")
            }
            ActivePane::Remote => {
                let (vc, tc) = if self.sessions.is_empty() {
                    let v = self
                        .filtered_remote_indices()
                        .iter()
                        .filter(|&&i| self.right_entries.get(i).map(|e| e.name != "..").unwrap_or(false))
                        .count();
                    let t = self.right_entries.iter().filter(|e| e.name != "..").count();
                    (v, t)
                } else if let Some(s) = self.sessions.get(self.active_session_idx) {
                    let v = self
                        .filtered_remote_indices()
                        .iter()
                        .filter(|&&i| s.entries.get(i).map(|e| e.name != "..").unwrap_or(false))
                        .count();
                    let t = s.entries.iter().filter(|e| e.name != "..").count();
                    (v, t)
                } else {
                    (0, 0)
                };
                (self.remote_filter_query.clone(), vc, tc, "close-remote-filter-bar")
            }
        };

        div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(30.0))
            .px_2p5()
            .bg(theme.filter_bar_bg())
            .border_b_1()
            .border_color(theme.border())
            .text_xs()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    if this.active_pane != pane {
                        this.active_pane = pane;
                        cx.notify();
                    }
                }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(render_icon(
                        "icons/filter.svg",
                        13.0,
                        if is_active_pane {
                            theme.c_icon_active()
                        } else {
                            theme.c_icon_secondary()
                        },
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .px_2()
                            .py_0p5()
                            .rounded(px(4.0))
                            .bg(theme.input_bg())
                            .border_1()
                            .border_color(if is_active_pane {
                                theme.border_focused()
                            } else {
                                theme.border()
                            })
                            .child(
                                if query.is_empty() {
                                    div()
                                        .text_color(theme.text_muted())
                                        .child(t.filter_placeholder())
                                } else {
                                    div()
                                        .text_color(theme.text_primary())
                                        .child(query.clone())
                                },
                            )
                            .when(is_active_pane, |el| {
                                el.child(
                                    div()
                                        .w(px(1.5))
                                        .h(px(12.0))
                                        .when(self.cursor_blink_visible, |el| el.bg(theme.text_accent()))
                                        .ml_0p5(),
                                )
                            }),
                    )
                    .child(
                        div()
                            .text_color(theme.text_muted())
                            .child(format!("{}/{}", visible_count, total_count)),
                    ),
            )
            .child(
                div()
                    .id(close_id)
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(20.0))
                    .h(px(20.0))
                    .rounded(px(4.0))
                    .hover(|s| s.bg(theme.button_hover_bg()))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            match pane {
                                ActivePane::Local => {
                                    this.show_local_filter = false;
                                    this.local_filter_query.clear();
                                    this.ensure_local_selection();
                                }
                                ActivePane::Remote => {
                                    this.show_remote_filter = false;
                                    this.remote_filter_query.clear();
                                    this.ensure_remote_selection();
                                }
                            }
                            cx.notify();
                        }),
                    )
                    .child(render_icon("icons/close.svg", 12.0, theme.c_icon_default())),
            )
    }
}
