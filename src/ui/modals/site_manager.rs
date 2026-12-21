use gpui::{div, prelude::*, px, rgb, rgba, Context, IntoElement, MouseButton, MouseDownEvent};
use crate::app::{RusterView, SiteNoticeKind};
use crate::config::{save_password_to_keychain, save_sites_to_disk};
use crate::icons::render_icon;
use crate::model::{ActiveModal, Protocol, SavedSiteProfile, SiteEditField, ENV_COLORS};
use crate::ui::helpers::{render_selectable_field_value, FileTooltip};

impl RusterView {
    fn sync_drafts_from_site(&mut self, idx: usize) {
        if let Some(site) = self.saved_sites.get(idx) {
            self.draft_protocol = site.protocol;
            self.draft_proxy_jump = site.proxy_jump.clone();
            self.draft_ssh_key_path = site.ssh_key_path.clone();
            self.draft_s3_region = if site.s3_region.is_empty() {
                "us-east-1".to_string()
            } else {
                site.s3_region.clone()
            };
            self.draft_s3_bucket = site.s3_bucket.clone();
            self.draft_s3_path_style = site.s3_path_style;
            let key_path = site.ssh_key_path.clone();
            self.refresh_key_perm_warning(&key_path);
        }
    }

    fn refresh_key_perm_warning(&mut self, key_path: &str) {
        let trimmed = key_path.trim();
        if trimmed.is_empty() {
            self.key_perm_warning = None;
            return;
        }
        let expanded = if let Some(rest) = trimmed.strip_prefix("~/") {
            let home = std::env::var("HOME").unwrap_or_default();
            std::path::PathBuf::from(home).join(rest)
        } else {
            std::path::PathBuf::from(trimmed)
        };
        match crate::ssh_control::check_key_permissions(&expanded) {
            Ok(crate::ssh_control::KeyPermStatus::TooOpen { mode }) => {
                self.key_perm_warning = Some(mode);
            }
            _ => {
                self.key_perm_warning = None;
            }
        }
    }

    pub fn render_site_manager_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.i18n();
        let fallback_site = SavedSiteProfile {
            name: String::new(),
            group: String::new(),
            folder: String::new(),
            protocol: Protocol::Sftp,
            host: String::new(),
            port: 22,
            username: String::new(),
            password: None,
            auth_type: String::new(),
            env_color: 0x2563eb,
            max_connections: 2,
            proxy_jump: String::new(),
            ssh_key_path: String::new(),
            s3_region: "us-east-1".to_string(),
            s3_bucket: String::new(),
            s3_path_style: false,
        };
        let selected_site = self
            .saved_sites
            .get(self.selected_site_idx)
            .unwrap_or(&fallback_site);
        let active_field = self.active_site_field;
        let selection_range = self.site_selection_range();
        let field_layouts = self.site_field_layouts.clone();
        let theme = self.theme();
        let is_dark = theme.is_dark();

        let search_query = self.site_search_query.trim().to_lowercase();
        let filtered_indices: Vec<usize> = self
            .saved_sites
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                if search_query.is_empty() {
                    true
                } else {
                    s.name.to_lowercase().contains(&search_query)
                        || s.group.to_lowercase().contains(&search_query)
                        || s.host.to_lowercase().contains(&search_query)
                        || s.username.to_lowercase().contains(&search_query)
                        || s.folder.to_lowercase().contains(&search_query)
                }
            })
            .map(|(i, _)| i)
            .collect();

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
                if this.site_proto_dropdown_open {
                    this.site_proto_dropdown_open = false;
                    cx.notify();
                }
                cx.stop_propagation();
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(|_, _, _, cx| cx.stop_propagation()))
            .child(
                div()
                    .w(px(780.0))
                    .h(px(520.0))
                    .rounded(px(10.0))
                    .bg(theme.modal_bg())
                    .border_1()
                    .border_color(theme.border_strong())
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                    .on_mouse_down(MouseButton::Right, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                    // --- MODAL HEADER ---
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px_4()
                            .py_2p5()
                            .rounded_t(px(10.0))
                            .bg(theme.modal_header_bg())
                            .border_b_1()
                            .border_color(theme.border())
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2p5()
                                    .child(
                                        div()
                                            .w(px(26.0))
                                            .h(px(26.0))
                                            .rounded(px(6.0))
                                            .bg(if is_dark { rgb(0x1e3a8a) } else { rgb(0xdbeafe) })
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child(render_icon("icons/server.svg", 14.0, if is_dark { 0x60a5fa } else { 0x2563eb })),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(theme.text_primary())
                                                    .child(t.modal_site_manager_title()),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme.text_muted())
                                                    .child(t.modal_site_manager_subtitle()),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id("close-site-modal")
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(24.0))
                                    .h(px(24.0))
                                    .rounded(px(5.0))
                                    .hover(|s| s.bg(theme.button_hover_bg()))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.sort_saved_sites();
                                            let _ = save_sites_to_disk(&this.saved_sites);
                                            this.active_modal = ActiveModal::None;
                                            this.active_site_field = SiteEditField::None;
                                            this.site_selection_anchor = None;
                                            this.site_mouse_selecting = false;
                                            this.site_search_query.clear();
                                            this.site_proto_dropdown_open = false;
                                            this.site_notice = None;
                                            cx.notify();
                                        }),
                                    )
                                    .child(render_icon("icons/close.svg", 14.0, theme.c_icon_default())),
                            ),
                    )
                    // --- BODY WORKSPACE (Touch ID lock OR Sidebar + Right Form) ---
                    .when(self.touch_id_lock_sites && !self.sites_unlocked, |el| {
                        el.child(
                            div()
                                .flex_1()
                                .w_full()
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap_4()
                                .p_8()
                                .child(
                                    div()
                                        .w(px(56.0))
                                        .h(px(56.0))
                                        .rounded(px(28.0))
                                        .bg(if is_dark { rgb(0x1e3a8a) } else { rgb(0xdbeafe) })
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(render_icon(
                                            "icons/shield.svg",
                                            26.0,
                                            if is_dark { 0x60a5fa } else { 0x2563eb },
                                        )),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap_1()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(theme.text_primary())
                                                .child(t.touch_id_lock_label()),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.text_secondary())
                                                .child("Authenticate to access your saved server connections"),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("btn-unlock-sites-touch-id")
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .px_5()
                                        .py_2()
                                        .rounded(px(6.0))
                                        .bg(rgb(0x2563eb))
                                        .hover(|s| s.bg(rgb(0x1d4ed8)))
                                        .text_xs()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(rgb(0xffffff))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                let (tx, rx) = std::sync::mpsc::channel::<Result<bool, String>>();
                                                std::thread::spawn(move || {
                                                    let res = crate::macos_ext::authenticate_touch_id(
                                                        "Unlock Ruster Site Manager",
                                                    );
                                                    let _ = tx.send(res);
                                                });
                                                cx.spawn(move |weak: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                                                    let mut cx = cx.clone();
                                                    async move {
                                                        loop {
                                                            match rx.try_recv() {
                                                                Ok(res) => {
                                                                    let _ = weak.update(&mut cx, |view, cx| {
                                                                        match res {
                                                                            Ok(true) => {
                                                                                view.sites_unlocked = true;
                                                                                view.site_error_message = None;
                                                                            }
                                                                            Ok(false) => {
                                                                                view.site_error_message = Some("Touch ID authentication was cancelled or unavailable.".to_string());
                                                                            }
                                                                            Err(err) => {
                                                                                view.site_error_message = Some(err);
                                                                            }
                                                                        }
                                                                        cx.notify();
                                                                    });
                                                                    break;
                                                                }
                                                                Err(std::sync::mpsc::TryRecvError::Empty) => {
                                                                    cx.background_executor()
                                                                        .timer(std::time::Duration::from_millis(50))
                                                                        .await;
                                                                }
                                                                Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                                                            }
                                                        }
                                                    }
                                                })
                                                .detach();
                                                this.site_error_message = None;
                                                cx.notify();
                                            }),
                                        )
                                        .child(render_icon("icons/shield.svg", 14.0, 0xffffff))
                                        .child(t.unlock_with_touch_id()),
                                )
                                .when_some(self.site_error_message.clone(), |err_el, err| {
                                    err_el.child(
                                        div()
                                            .px_3()
                                            .py_1p5()
                                            .rounded(px(6.0))
                                            .bg(if is_dark { rgb(0x451a1a) } else { rgb(0xfef2f2) })
                                            .border_1()
                                            .border_color(if is_dark { rgb(0x7f1d1d) } else { rgb(0xfecaca) })
                                            .text_xs()
                                            .text_color(if is_dark { rgb(0xfca5a5) } else { rgb(0xdc2626) })
                                            .child(err),
                                    )
                                }),
                        )
                    })
                    .when(!(self.touch_id_lock_sites && !self.sites_unlocked), |el| {
                        el.child(
                        div()
                            .flex_1()
                            .flex()
                            .overflow_hidden()
                            // LEFT SIDEBAR
                            .child(
                                div()
                                    .w(px(260.0))
                                    .h_full()
                                    .bg(theme.modal_sidebar_bg())
                                    .border_r_1()
                                    .border_color(theme.border())
                                    .flex()
                                    .flex_col()
                                    .justify_between()
                                    // Search bar at top of sidebar
                                    .child(
                                        div()
                                            .p_2p5()
                                            .border_b_1()
                                            .border_color(theme.border())
                                            .child(
                                                div()
                                                    .id("site-search-box")
                                                    .cursor_text()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .px_2p5()
                                                    .py_1p5()
                                                    .rounded(px(6.0))
                                                    .bg(theme.modal_card_bg())
                                                    .border_1()
                                                    .border_color(if active_field == SiteEditField::Search {
                                                        theme.button_active_border()
                                                    } else {
                                                        theme.border()
                                                    })
                                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                        this.site_mouse_down(SiteEditField::Search, event);
                                                        cx.notify();
                                                    }))
                                                    .child(render_icon("icons/search.svg", 13.0, theme.c_icon_default()))
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .min_w_0()
                                                            .overflow_hidden()
                                                            .child(render_selectable_field_value(
                                                                SiteEditField::Search,
                                                                &self.site_search_query,
                                                                active_field == SiteEditField::Search,
                                                                self.cursor_blink_visible,
                                                                self.site_cursor_pos,
                                                                selection_range,
                                                                t.placeholder_search_sites(),
                                                                false,
                                                                is_dark,
                                                                field_layouts.clone(),
                                                            )),
                                                    )
                                                    .when(!self.site_search_query.is_empty(), |el| {
                                                        el.child(
                                                            div()
                                                                .id("clear-site-search")
                                                                .cursor_pointer()
                                                                .w(px(16.0))
                                                                .h(px(16.0))
                                                                .rounded(px(3.0))
                                                                .flex()
                                                                .items_center()
                                                                .justify_center()
                                                                .hover(|s| s.bg(theme.button_hover_bg()))
                                                                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                                                    this.site_search_query.clear();
                                                                    this.site_cursor_pos = 0;
                                                                    cx.notify();
                                                                }))
                                                                .child(render_icon("icons/close.svg", 10.0, theme.c_icon_default())),
                                                        )
                                                    }),
                                            ),
                                    )
                                    // Scrollable list of sites grouped by folder
                                    .child({
                                        let mut group_names: Vec<String> = Vec::new();
                                        for &idx in &filtered_indices {
                                            let g = self.saved_sites[idx].group.trim();
                                            if !g.is_empty() && !group_names.iter().any(|existing| existing == g) {
                                                group_names.push(g.to_string());
                                            }
                                        }
                                        if search_query.is_empty() {
                                            for cg in &self.custom_site_groups {
                                                let g = cg.trim();
                                                if !g.is_empty() && !group_names.iter().any(|existing| existing == g) {
                                                    group_names.push(g.to_string());
                                                }
                                            }
                                        }
                                        group_names.sort_by_key(|g| g.to_lowercase());

                                        let ungrouped_indices: Vec<usize> = filtered_indices
                                            .iter()
                                            .copied()
                                            .filter(|&idx| self.saved_sites[idx].group.trim().is_empty())
                                            .collect();

                                        let render_site_item = |idx: usize, indented: bool, cx: &mut Context<Self>| {
                                            let is_sel = idx == self.selected_site_idx;
                                            let site = &self.saved_sites[idx];
                                            let proto = site.protocol;
                                            let env_col = site.env_color;
                                            let site_group = site.group.trim().to_string();
                                            let display_name = site.display_name().to_string();
                                            let path_subtext = if !site.folder.trim().is_empty() {
                                                let folder = site.folder.trim();
                                                if !site.host.trim().is_empty() {
                                                    if !site.username.trim().is_empty() {
                                                        format!("{}@{}:{}", site.username, site.host, folder)
                                                    } else {
                                                        format!("{}:{}", site.host, folder)
                                                    }
                                                } else {
                                                    folder.to_string()
                                                }
                                            } else if !site.host.trim().is_empty() {
                                                if !site.username.trim().is_empty() {
                                                    format!("{}@{}", site.username, site.host)
                                                } else {
                                                    site.host.clone()
                                                }
                                            } else {
                                                "/".to_string()
                                            };

                                            div()
                                                .id(("site-item", idx))
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .justify_start()
                                                .when(indented, |el| el.ml_3())
                                                .px_2p5()
                                                .py_1p5()
                                                .rounded(px(6.0))
                                                .bg(if is_sel {
                                                    theme.row_bg_selected()
                                                } else {
                                                    theme.modal_sidebar_bg()
                                                })
                                                .hover(|s| {
                                                    if !is_sel {
                                                        s.bg(theme.button_hover_bg())
                                                    } else {
                                                        s
                                                    }
                                                })
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                                        this.selected_site_idx = idx;
                                                        this.selected_site_group = if site_group.is_empty() {
                                                            None
                                                        } else {
                                                            Some(site_group.clone())
                                                        };
                                                        this.draft_protocol = proto;
                                                        this.sync_drafts_from_site(idx);
                                                        this.active_site_field = SiteEditField::Name;
                                                        this.site_password_input = this
                                                            .saved_sites
                                                            .get(idx)
                                                            .and_then(|s| s.password.clone())
                                                            .unwrap_or_default();
                                                        this.site_cursor_pos = this.current_site_field_val().chars().count();
                                                        this.site_error_message = None;
                                                        this.site_notice = None;
                                                        this.site_proto_dropdown_open = false;
                                                        if event.click_count >= 2 {
                                                            this.connect_selected_site(cx);
                                                        }
                                                        cx.notify();
                                                    }),
                                                )
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap_2()
                                                        .overflow_hidden()
                                                        .child(
                                                            div()
                                                                .w(px(8.0))
                                                                .h(px(8.0))
                                                                .rounded(px(4.0))
                                                                .flex_shrink_0()
                                                                .bg(rgb(env_col)),
                                                        )
                                                        .child(
                                                            div()
                                                                .flex()
                                                                .flex_col()
                                                                .overflow_hidden()
                                                                .child(
                                                                    div()
                                                                        .text_xs()
                                                                        .overflow_hidden()
                                                                        .text_ellipsis()
                                                                        .whitespace_nowrap()
                                                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                                                        .text_color(if is_sel {
                                                                            theme.row_text_selected()
                                                                        } else {
                                                                            theme.text_primary()
                                                                        })
                                                                        .child(display_name),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .text_xs()
                                                                        .overflow_hidden()
                                                                        .text_ellipsis()
                                                                        .whitespace_nowrap()
                                                                        .text_color(if is_sel {
                                                                            if is_dark { rgb(0x93c5fd) } else { rgb(0xdbeafe) }
                                                                        } else {
                                                                            theme.text_muted()
                                                                        })
                                                                        .child(path_subtext),
                                                                ),
                                                        ),
                                                )
                                        };

                                        div()
                                            .id("site-list-scroll")
                                            .flex_1()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .p_2()
                                            .overflow_y_scroll()
                                            .when(self.creating_site_folder, |el| {
                                                el.child(
                                                    div()
                                                        .cursor_text()
                                                        .flex()
                                                        .items_center()
                                                        .gap_1p5()
                                                        .px_2()
                                                        .py_1()
                                                        .rounded(px(6.0))
                                                        .bg(theme.modal_card_bg())
                                                        .border_1()
                                                        .border_color(theme.button_active_border())
                                                        .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                            this.site_mouse_down(SiteEditField::NewFolder, event);
                                                            cx.notify();
                                                        }))
                                                        .child(render_icon("icons/folder.svg", 13.0, 0xf59e0b))
                                                        .child(
                                                            div()
                                                                .flex_1()
                                                                .min_w_0()
                                                                .overflow_hidden()
                                                                .child(render_selectable_field_value(
                                                                    SiteEditField::NewFolder,
                                                                    &self.new_site_folder_name,
                                                                    active_field == SiteEditField::NewFolder,
                                                                    self.cursor_blink_visible,
                                                                self.site_cursor_pos,
                                                                    selection_range,
                                                                    "Název složky (Enter)...",
                                                                    false,
                                                                    is_dark,
                                                                    field_layouts.clone(),
                                                                )),
                                                        ),
                                                )
                                            })
                                            .when(filtered_indices.is_empty() && group_names.is_empty() && !self.creating_site_folder, |el| {
                                                el.child(
                                                    div()
                                                        .py_8()
                                                        .text_center()
                                                        .text_xs()
                                                        .text_color(theme.text_muted())
                                                        .child(t.no_matching_sites()),
                                                )
                                            })
                                            .children(group_names.into_iter().enumerate().map(|(gi, group_name)| {
                                                let is_collapsed = search_query.is_empty() && self.collapsed_site_groups.contains(&group_name);
                                                let is_group_selected = self.selected_site_group.as_deref() == Some(group_name.as_str());
                                                let group_indices: Vec<usize> = filtered_indices
                                                    .iter()
                                                    .copied()
                                                    .filter(|&idx| self.saved_sites[idx].group.trim() == group_name)
                                                    .collect();
                                                let count = group_indices.len();
                                                let group_click = group_name.clone();

                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_0p5()
                                                    .child(
                                                        div()
                                                            .id(("site-group-hdr", gi))
                                                            .cursor_pointer()
                                                            .flex()
                                                            .items_center()
                                                            .justify_between()
                                                            .px_2()
                                                            .py_1()
                                                            .rounded(px(6.0))
                                                            .bg(if is_group_selected {
                                                                theme.button_active_bg()
                                                            } else {
                                                                rgba(0x00000000)
                                                            })
                                                            .hover(|s| s.bg(theme.button_hover_bg()))
                                                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                                                if this.collapsed_site_groups.contains(&group_click) {
                                                                    this.collapsed_site_groups.remove(&group_click);
                                                                } else {
                                                                    this.collapsed_site_groups.insert(group_click.clone());
                                                                }
                                                                this.selected_site_group = Some(group_click.clone());
                                                                cx.notify();
                                                            }))
                                                            .child(
                                                                div()
                                                                    .flex()
                                                                    .items_center()
                                                                    .gap_1p5()
                                                                    .overflow_hidden()
                                                                    .child(render_icon(
                                                                        if is_collapsed { "icons/chevron-right.svg" } else { "icons/chevron-down.svg" },
                                                                        11.0,
                                                                        theme.c_icon_default(),
                                                                    ))
                                                                    .child(render_icon("icons/folder.svg", 13.0, 0xf59e0b))
                                                                    .child(
                                                                        div()
                                                                            .text_xs()
                                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                                            .text_color(theme.text_primary())
                                                                            .overflow_hidden()
                                                                            .text_ellipsis()
                                                                            .whitespace_nowrap()
                                                                            .child(group_name),
                                                                    ),
                                                            )
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .text_color(theme.text_muted())
                                                                    .child(count.to_string()),
                                                            ),
                                                    )
                                                    .when(!is_collapsed, |el| {
                                                        el.children(group_indices.into_iter().map(|idx| render_site_item(idx, true, cx)))
                                                    })
                                            }))
                                            .children(ungrouped_indices.into_iter().map(|idx| render_site_item(idx, false, cx)))
                                    })
                                    // Bottom actions (+ Nový server, Import SSH, Del)
                                    .child(
                                        div()
                                            .p_2p5()
                                            .border_t_1()
                                            .border_color(theme.border())
                                            .bg(theme.modal_header_bg())
                                            .flex()
                                            .items_center()
                                            .justify_start()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .id("btn-new-site")
                                                    .cursor_pointer()
                                                    .w(px(28.0))
                                                    .h(px(28.0))
                                                    .rounded(px(6.0))
                                                    .bg(rgb(0x2563eb))
                                                    .hover(|s| s.bg(rgb(0x1d4ed8)))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .tooltip({
                                                        let tt = t.tooltip_new_server().to_string();
                                                        let is_dark = theme.is_dark();
                                                        move |_, cx| {
                                                            cx.new(|_| FileTooltip::simple(tt.clone(), is_dark)).into()
                                                        }
                                                    })
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _, _, cx| {
                                                            this.saved_sites.push(SavedSiteProfile {
                                                                name: String::new(),
                                                                group: this.selected_site_group.clone().unwrap_or_default(),
                                                                folder: String::new(),
                                                                protocol: Protocol::Sftp,
                                                                host: String::new(),
                                                                port: 22,
                                                                username: String::new(),
                                                                password: None,
                                                                auth_type: String::new(),
                                                                env_color: 0x3b82f6,
                                                                max_connections: 2,
                                                                proxy_jump: String::new(),
                                                                ssh_key_path: String::new(),
                                                                s3_region: "us-east-1".to_string(),
                                                                s3_bucket: String::new(),
                                                                s3_path_style: false,
                                                            });
                                                            this.selected_site_idx = this.saved_sites.len() - 1;
                                                            this.draft_protocol = Protocol::Sftp;
                                                            this.draft_proxy_jump.clear();
                                                            this.draft_ssh_key_path.clear();
                                                            this.draft_s3_region = "us-east-1".to_string();
                                                            this.draft_s3_bucket.clear();
                                                            this.draft_s3_path_style = false;
                                                            this.key_perm_warning = None;
                                                            this.active_site_field = SiteEditField::Name;
                                                            this.site_cursor_pos = 0;
                                                            this.site_password_input.clear();
                                                            this.site_error_message = None;
                                                            this.site_notice = None;
                                                            this.site_proto_dropdown_open = false;
                                                            this.sort_saved_sites();
                                                            let _ = save_sites_to_disk(&this.saved_sites);
                                                            cx.notify();
                                                        }),
                                                    )
                                                    .child(render_icon("icons/plus.svg", 14.0, 0xffffff)),
                                            )
                                            .child(
                                                div()
                                                    .id("btn-new-folder")
                                                    .cursor_pointer()
                                                    .w(px(28.0))
                                                    .h(px(28.0))
                                                    .rounded(px(6.0))
                                                    .bg(theme.button_bg())
                                                    .border_1()
                                                    .border_color(theme.border())
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .hover(|s| s.bg(theme.button_hover_bg()))
                                                    .tooltip({
                                                        let tt = t.tooltip_new_folder().to_string();
                                                        let is_dark = theme.is_dark();
                                                        move |_, cx| {
                                                            cx.new(|_| FileTooltip::simple(tt.clone(), is_dark)).into()
                                                        }
                                                    })
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _, _, cx| {
                                                            this.creating_site_folder = true;
                                                            this.new_site_folder_name.clear();
                                                            this.active_site_field = SiteEditField::NewFolder;
                                                            this.site_cursor_pos = 0;
                                                            this.site_proto_dropdown_open = false;
                                                            cx.notify();
                                                        }),
                                                    )
                                                    .child(render_icon("icons/folder.svg", 14.0, 0xf59e0b)),
                                            )
                                            .child(
                                                div()
                                                    .id("btn-import-modal")
                                                    .cursor_pointer()
                                                    .w(px(28.0))
                                                    .h(px(28.0))
                                                    .rounded(px(6.0))
                                                    .bg(theme.button_bg())
                                                    .border_1()
                                                    .border_color(theme.border())
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .hover(|s| s.bg(theme.button_hover_bg()))
                                                    .tooltip({
                                                        let tt = t.menu_import_config().to_string();
                                                        let is_dark = theme.is_dark();
                                                        move |_, cx| {
                                                            cx.new(|_| FileTooltip::simple(tt.clone(), is_dark)).into()
                                                        }
                                                    })
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _, _, cx| {
                                                            this.open_import_modal();
                                                            cx.notify();
                                                        }),
                                                    )
                                                    .child(render_icon("icons/folder-input.svg", 14.0, theme.c_icon_default())),
                                            )
                                            .child(
                                                div()
                                                    .id("btn-del-site")
                                                    .when(self.saved_sites.len() > 1, |el| el.cursor_pointer().hover(|s| s.bg(rgba(0xef444420))))
                                                    .when(self.saved_sites.len() <= 1, |el| el.opacity(0.4).cursor_default())
                                                    .w(px(28.0))
                                                    .h(px(28.0))
                                                    .rounded(px(6.0))
                                                    .bg(theme.button_bg())
                                                    .border_1()
                                                    .border_color(theme.border())
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .tooltip({
                                                        let tt = t.tooltip_delete_site().to_string();
                                                        let is_dark = theme.is_dark();
                                                        move |_, cx| {
                                                            cx.new(|_| FileTooltip::simple(tt.clone(), is_dark)).into()
                                                        }
                                                    })
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _, _, cx| {
                                                            if this.saved_sites.len() > 1 {
                                                                this.saved_sites.remove(this.selected_site_idx);
                                                                if this.selected_site_idx >= this.saved_sites.len() {
                                                                    this.selected_site_idx = this.saved_sites.len() - 1;
                                                                }
                                                                let _ = save_sites_to_disk(&this.saved_sites);
                                                                cx.notify();
                                                            }
                                                        }),
                                                    )
                                                    .child(render_icon("icons/trash.svg", 13.0, 0xef4444)),
                                            ),
                                    ),
                            )
                            // RIGHT FORM PANEL
                            .child(
                                div()
                                    .flex_1()
                                    .bg(theme.modal_bg())
                                    .flex()
                                    .flex_col()
                                    .justify_between()
                                    .overflow_hidden()
                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                        if this.site_proto_dropdown_open {
                                            this.site_proto_dropdown_open = false;
                                            cx.notify();
                                        }
                                    }))
                                    // Form Content Area
                                    .child(
                                        div()
                                            .id("site-form-scroll")
                                            .flex_1()
                                            .p_4()
                                            .overflow_y_scroll()
                                            .flex()
                                            .flex_col()
                                            .gap_4()
                                            // 1. Server Header (Color dot, Name, Subtitle, Env Swatches)
                                            .child(
                                                div()
                                                    .pb_3()
                                                    .border_b_1()
                                                    .border_color(theme.border())
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap_3()
                                                    .min_w_0()
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .min_w_0()
                                                            .overflow_hidden()
                                                            .flex()
                                                            .items_center()
                                                            .gap_3()
                                                            .child(
                                                                div()
                                                                    .flex_shrink_0()
                                                                    .w(px(20.0))
                                                                    .h(px(20.0))
                                                                    .rounded(px(10.0))
                                                                    .bg(rgb(selected_site.env_color))
                                                                    .shadow_sm(),
                                                            )
                                                            .child(
                                                                div()
                                                                    .flex_1()
                                                                    .min_w_0()
                                                                    .overflow_hidden()
                                                                    .flex()
                                                                    .flex_col()
                                                                    .gap_1()
                                                                    .child(
                                                                        div()
                                                                            .id("edit-site-name")
                                                                            .w_full()
                                                                            .min_w_0()
                                                                            .overflow_hidden()
                                                                            .cursor_text()
                                                                            .px_1p5()
                                                                            .py_0p5()
                                                                            .rounded(px(4.0))
                                                                            .bg(if active_field == SiteEditField::Name {
                                                                                theme.button_active_bg()
                                                                            } else {
                                                                                theme.modal_bg()
                                                                            })
                                                                            .border_1()
                                                                            .border_color(if active_field == SiteEditField::Name {
                                                                                theme.button_active_border()
                                                                            } else {
                                                                                rgba(0x00000000)
                                                                            })
                                                                            .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                                                this.site_mouse_down(SiteEditField::Name, event);
                                                                                cx.notify();
                                                                            }))
                                                                            .child(
                                                                                div()
                                                                                    .min_w_0()
                                                                                    .overflow_hidden()
                                                                                    .font_weight(gpui::FontWeight::BOLD)
                                                                                    .child(render_selectable_field_value(
                                                                                        SiteEditField::Name,
                                                                                        &selected_site.name,
                                                                                        active_field == SiteEditField::Name,
                                                                                        self.cursor_blink_visible,
                                                                self.site_cursor_pos,
                                                                                        selection_range,
                                                                                        "Název připojení...",
                                                                                        false,
                                                                                        is_dark,
                                                                                        field_layouts.clone(),
                                                                                    )),
                                                                            ),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .min_w_0()
                                                                            .overflow_hidden()
                                                                            .flex()
                                                                            .items_center()
                                                                            .gap_2()
                                                                            .child(
                                                                                div()
                                                                                    .flex_1()
                                                                                    .min_w_0()
                                                                                    .overflow_hidden()
                                                                                    .text_ellipsis()
                                                                                    .whitespace_nowrap()
                                                                                    .px_1p5()
                                                                                    .text_xs()
                                                                                    .text_color(theme.text_muted())
                                                                                    .child(format!(
                                                                                        "{} • {}@{}:{}",
                                                                                        selected_site.protocol.label(),
                                                                                        if selected_site.username.is_empty() { "user" } else { &selected_site.username },
                                                                                        if selected_site.host.is_empty() { "host" } else { &selected_site.host },
                                                                                        selected_site.port
                                                                                    )),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .id("edit-site-group")
                                                                                    .flex_shrink_0()
                                                                                    .min_w(px(80.0))
                                                                                    .max_w(px(140.0))
                                                                                    .overflow_hidden()
                                                                                    .cursor_text()
                                                                                    .flex()
                                                                                    .items_center()
                                                                                    .gap_1()
                                                                                    .px_1p5()
                                                                                    .py_0p5()
                                                                                    .rounded(px(4.0))
                                                                                    .bg(if active_field == SiteEditField::Group {
                                                                                        theme.button_active_bg()
                                                                                    } else {
                                                                                        theme.modal_card_bg()
                                                                                    })
                                                                                    .border_1()
                                                                                    .border_color(if active_field == SiteEditField::Group {
                                                                                        theme.button_active_border()
                                                                                    } else {
                                                                                        theme.border()
                                                                                    })
                                                                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                                                        this.site_mouse_down(SiteEditField::Group, event);
                                                                                        cx.notify();
                                                                                    }))
                                                                                    .child(render_icon("icons/folder.svg", 11.0, 0xf59e0b))
                                                                                    .child(
                                                                                        div()
                                                                                            .flex_1()
                                                                                            .min_w_0()
                                                                                            .overflow_hidden()
                                                                                            .child(render_selectable_field_value(
                                                                                                SiteEditField::Group,
                                                                                                &selected_site.group,
                                                                                                active_field == SiteEditField::Group,
                                                                                                self.cursor_blink_visible,
                                                                self.site_cursor_pos,
                                                                                                selection_range,
                                                                                                t.label_site_folder(),
                                                                                                false,
                                                                                                is_dark,
                                                                                                field_layouts.clone(),
                                                                                            )),
                                                                                    ),
                                                                            ),
                                                                    ),
                                                            ),
                                                    )
                                                    // Env color swatches on the right
                                                    .child(
                                                        div()
                                                            .flex_shrink_0()
                                                            .flex()
                                                            .items_center()
                                                            .gap_1p5()
                                                            .p_1()
                                                            .rounded(px(8.0))
                                                            .bg(theme.modal_sidebar_bg())
                                                            .border_1()
                                                            .border_color(theme.border())
                                                            .children(ENV_COLORS.iter().enumerate().map(|(ci, env_opt)| {
                                                                let color_val = env_opt.color;
                                                                let is_chosen = selected_site.env_color == color_val
                                                                    || (color_val == 0x2563eb && selected_site.env_color == 0x3b82f6)
                                                                    || (color_val == 0x10b981 && selected_site.env_color == 0x059669);

                                                                div()
                                                                    .id(("env-color-swatch", ci))
                                                                    .cursor_pointer()
                                                                    .w(px(20.0))
                                                                    .h(px(20.0))
                                                                    .rounded(px(10.0))
                                                                    .bg(rgb(color_val))
                                                                    .flex()
                                                                    .items_center()
                                                                    .justify_center()
                                                                    .border_2()
                                                                    .border_color(if is_chosen {
                                                                        if is_dark { rgb(0xffffff) } else { rgb(0x18181b) }
                                                                    } else {
                                                                        rgba(0x00000015)
                                                                    })
                                                                    .opacity(if is_chosen { 1.0 } else { 0.7 })
                                                                    .hover(|s| s.opacity(1.0))
                                                                    .on_mouse_down(
                                                                        MouseButton::Left,
                                                                        cx.listener(move |this, _, _, cx| {
                                                                            if let Some(s) = this.saved_sites.get_mut(this.selected_site_idx) {
                                                                                s.env_color = color_val;
                                                                                let _ = save_sites_to_disk(&this.saved_sites);
                                                                                cx.notify();
                                                                            }
                                                                        }),
                                                                    )
                                                                    .when(is_chosen, |el| {
                                                                        el.child(
                                                                            div()
                                                                                .w(px(6.0))
                                                                                .h(px(6.0))
                                                                                .rounded(px(3.0))
                                                                                .bg(rgb(0xffffff)),
                                                                        )
                                                                    })
                                                            })),
                                                    ),
                                            )
                                            // 2. Row 1: Protocol Dropdown, Host Input, Port Input
                                            .child(
                                                div()
                                                    .flex()
                                                    .gap_3()
                                                    // Protocol dropdown
                                                    .child(
                                                        div()
                                                            .w(px(170.0))
                                                            .flex()
                                                            .flex_col()
                                                            .gap_1()
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                                    .text_color(theme.text_secondary())
                                                                    .child(t.label_protocol()),
                                                            )
                                                            .child(
                                                                div()
                                                                    .id("site-proto-dropdown-btn")
                                                                    .cursor_pointer()
                                                                    .flex()
                                                                    .items_center()
                                                                    .justify_between()
                                                                    .px_2p5()
                                                                    .py_1p5()
                                                                    .rounded(px(6.0))
                                                                    .bg(theme.modal_card_bg())
                                                                    .border_1()
                                                                    .border_color(if self.site_proto_dropdown_open {
                                                                        theme.button_active_border()
                                                                    } else {
                                                                        theme.border()
                                                                    })
                                                                    .hover(|s| s.bg(theme.button_hover_bg()))
                                                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                                                        this.site_proto_dropdown_open = !this.site_proto_dropdown_open;
                                                                        cx.notify();
                                                                    }))
                                                                    .child(
                                                                        div()
                                                                            .text_xs()
                                                                            .font_weight(gpui::FontWeight::MEDIUM)
                                                                            .text_color(theme.text_primary())
                                                                            .child(selected_site.protocol.label()),
                                                                    )
                                                                    .child(render_icon("icons/chevron-down.svg", 12.0, theme.c_icon_default())),
                                                            )
                                                            .when(self.site_proto_dropdown_open, |el| {
                                                                el.child(
                                                                    div()
                                                                        .id("site-proto-options-menu")
                                                                        .flex()
                                                                        .flex_col()
                                                                        .rounded(px(6.0))
                                                                        .bg(theme.modal_card_bg())
                                                                        .border_1()
                                                                        .border_color(theme.border_strong())
                                                                        .shadow_lg()
                                                                        .p_1()
                                                                        .gap_0p5()
                                                                        .children([
                                                                            Protocol::Sftp,
                                                                            Protocol::Scp,
                                                                            Protocol::FtpsExplicit,
                                                                            Protocol::FtpsImplicit,
                                                                            Protocol::Ftp,
                                                                            Protocol::S3,
                                                                            Protocol::WebDav,
                                                                        ].into_iter().enumerate().map(|(p_i, proto)| {
                                                                            let is_active = selected_site.protocol == proto;
                                                                            div()
                                                                                .id(("proto-opt", p_i))
                                                                                .cursor_pointer()
                                                                                .flex()
                                                                                .items_center()
                                                                                .justify_between()
                                                                                .px_2()
                                                                                .py_1()
                                                                                .rounded(px(4.0))
                                                                                .bg(if is_active {
                                                                                    theme.button_active_bg()
                                                                                } else {
                                                                                    theme.modal_card_bg()
                                                                                })
                                                                                .hover(|s| s.bg(theme.button_hover_bg()))
                                                                                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                                                                    this.draft_protocol = proto;
                                                                                    if let Some(s) = this.saved_sites.get_mut(this.selected_site_idx) {
                                                                                        s.protocol = proto;
                                                                                        s.port = proto.default_port();
                                                                                    }
                                                                                    this.site_proto_dropdown_open = false;
                                                                                    cx.notify();
                                                                                }))
                                                                                .child(
                                                                                    div()
                                                                                        .text_xs()
                                                                                        .font_weight(gpui::FontWeight::MEDIUM)
                                                                                        .text_color(if is_active {
                                                                                            theme.text_accent()
                                                                                        } else {
                                                                                            theme.text_primary()
                                                                                        })
                                                                                        .child(proto.label()),
                                                                                )
                                                                                .when(is_active, |opt| {
                                                                                    opt.child(render_icon("icons/check.svg", 12.0, theme.c_icon_active()))
                                                                                })
                                                                        })),
                                                                )
                                                            }),
                                                    )
                                                    // Host input
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .flex()
                                                            .flex_col()
                                                            .gap_1()
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                                    .text_color(theme.text_secondary())
                                                                    .child(t.label_host()),
                                                            )
                                                            .child(
                                                                div()
                                                                    .id("edit-site-host")
                                                                    .min_w_0()
                                                                    .overflow_hidden()
                                                                    .cursor_text()
                                                                    .px_2p5()
                                                                    .py_1p5()
                                                                    .rounded(px(6.0))
                                                                    .bg(theme.modal_card_bg())
                                                                    .border_1()
                                                                    .border_color(if active_field == SiteEditField::Host {
                                                                        theme.button_active_border()
                                                                    } else {
                                                                        theme.border()
                                                                    })
                                                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                                        this.site_mouse_down(SiteEditField::Host, event);
                                                                        cx.notify();
                                                                    }))
                                                                    .child(render_selectable_field_value(
                                                                        SiteEditField::Host,
                                                                        &selected_site.host,
                                                                        active_field == SiteEditField::Host,
                                                                        self.cursor_blink_visible,
                                                                self.site_cursor_pos,
                                                                        selection_range,
                                                                        "prod.cloud.cz",
                                                                        false,
                                                                        is_dark,
                                                                        field_layouts.clone(),
                                                                    )),
                                                            ),
                                                    )
                                                    // Port input
                                                    .child(
                                                        div()
                                                            .w(px(74.0))
                                                            .flex()
                                                            .flex_col()
                                                            .gap_1()
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                                    .text_color(theme.text_secondary())
                                                                    .child(t.label_port()),
                                                            )
                                                            .child(
                                                                div()
                                                                    .id("edit-site-port")
                                                                    .min_w_0()
                                                                    .overflow_hidden()
                                                                    .cursor_text()
                                                                    .px_2p5()
                                                                    .py_1p5()
                                                                    .rounded(px(6.0))
                                                                    .bg(theme.modal_card_bg())
                                                                    .border_1()
                                                                    .border_color(if active_field == SiteEditField::Port {
                                                                        theme.button_active_border()
                                                                    } else {
                                                                        theme.border()
                                                                    })
                                                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                                        this.site_mouse_down(SiteEditField::Port, event);
                                                                        cx.notify();
                                                                    }))
                                                                    .child(render_selectable_field_value(
                                                                        SiteEditField::Port,
                                                                        &if selected_site.port == 0 {
                                                                            String::new()
                                                                        } else {
                                                                            selected_site.port.to_string()
                                                                        },
                                                                        active_field == SiteEditField::Port,
                                                                        self.cursor_blink_visible,
                                                                self.site_cursor_pos,
                                                                        selection_range,
                                                                        "22",
                                                                        false,
                                                                        is_dark,
                                                                        field_layouts.clone(),
                                                                    )),
                                                            ),
                                                    ),
                                            )
                                            // 3. Row 2: Username & Password
                                            .child(
                                                div()
                                                    .flex()
                                                    .gap_3()
                                                    // Username
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .flex()
                                                            .flex_col()
                                                            .gap_1()
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                                    .text_color(theme.text_secondary())
                                                                    .child(t.label_user()),
                                                            )
                                                            .child(
                                                                div()
                                                                    .id("edit-site-user")
                                                                    .min_w_0()
                                                                    .overflow_hidden()
                                                                    .cursor_text()
                                                                    .px_2p5()
                                                                    .py_1p5()
                                                                    .rounded(px(6.0))
                                                                    .bg(theme.modal_card_bg())
                                                                    .border_1()
                                                                    .border_color(if active_field == SiteEditField::Username {
                                                                        theme.button_active_border()
                                                                    } else {
                                                                        theme.border()
                                                                    })
                                                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                                        this.site_mouse_down(SiteEditField::Username, event);
                                                                        cx.notify();
                                                                    }))
                                                                    .child(render_selectable_field_value(
                                                                        SiteEditField::Username,
                                                                        &selected_site.username,
                                                                        active_field == SiteEditField::Username,
                                                                        self.cursor_blink_visible,
                                                                self.site_cursor_pos,
                                                                        selection_range,
                                                                        "root",
                                                                        false,
                                                                        is_dark,
                                                                        field_layouts.clone(),
                                                                    )),
                                                            ),
                                                    )
                                                    // Password
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .flex()
                                                            .flex_col()
                                                            .gap_1()
                                                            .child(
                                                                div()
                                                                    .flex()
                                                                    .items_center()
                                                                    .justify_between()
                                                                    .child(
                                                                        div()
                                                                            .text_xs()
                                                                            .font_weight(gpui::FontWeight::MEDIUM)
                                                                            .text_color(theme.text_secondary())
                                                                            .child(t.label_password()),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .id("toggle-pass-visibility")
                                                                            .cursor_pointer()
                                                                            .text_xs()
                                                                            .text_color(theme.text_accent())
                                                                            .hover(|s| s.underline())
                                                                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                                                                this.site_password_revealed = !this.site_password_revealed;
                                                                                cx.notify();
                                                                            }))
                                                                            .child(if self.site_password_revealed {
                                                                                t.btn_toggle_hide_pass()
                                                                            } else {
                                                                                t.btn_toggle_show_pass()
                                                                            }),
                                                                    ),
                                                            )
                                                            .child(
                                                                div()
                                                                    .id("edit-site-pass")
                                                                    .min_w_0()
                                                                    .overflow_hidden()
                                                                    .cursor_text()
                                                                    .px_2p5()
                                                                    .py_1p5()
                                                                    .rounded(px(6.0))
                                                                    .bg(theme.modal_card_bg())
                                                                    .border_1()
                                                                    .border_color(if active_field == SiteEditField::Password {
                                                                        theme.button_active_border()
                                                                    } else {
                                                                        theme.border()
                                                                    })
                                                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                                        this.site_mouse_down(SiteEditField::Password, event);
                                                                        cx.notify();
                                                                    }))
                                                                    .child(render_selectable_field_value(
                                                                        SiteEditField::Password,
                                                                        if !self.site_password_input.is_empty() {
                                                                            &self.site_password_input
                                                                        } else if let Some(ref p) = selected_site.password {
                                                                            p.as_str()
                                                                        } else {
                                                                            ""
                                                                        },
                                                                        active_field == SiteEditField::Password,
                                                                        self.cursor_blink_visible,
                                                                self.site_cursor_pos,
                                                                        selection_range,
                                                                        "••••••••",
                                                                        !self.site_password_revealed,
                                                                        is_dark,
                                                                        field_layouts.clone(),
                                                                    )),
                                                            ),
                                                    ),
                                            )
                                            // 4. Row 3: Initial Remote Directory & Max Concurrent Transfers
                                            .child(
                                                div()
                                                    .flex()
                                                    .gap_3()
                                                    // Initial remote directory
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .flex()
                                                            .flex_col()
                                                            .gap_1()
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                                    .text_color(theme.text_secondary())
                                                                    .child(t.label_initial_remote_path()),
                                                            )
                                                            .child(
                                                                div()
                                                                    .id("edit-site-folder")
                                                                    .min_w_0()
                                                                    .overflow_hidden()
                                                                    .cursor_text()
                                                                    .px_2p5()
                                                                    .py_1p5()
                                                                    .rounded(px(6.0))
                                                                    .bg(theme.modal_card_bg())
                                                                    .border_1()
                                                                    .border_color(if active_field == SiteEditField::RemotePath {
                                                                        theme.button_active_border()
                                                                    } else {
                                                                        theme.border()
                                                                    })
                                                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                                        this.site_mouse_down(SiteEditField::RemotePath, event);
                                                                        cx.notify();
                                                                    }))
                                                                    .child(render_selectable_field_value(
                                                                        SiteEditField::RemotePath,
                                                                        &selected_site.folder,
                                                                        active_field == SiteEditField::RemotePath,
                                                                        self.cursor_blink_visible,
                                                                self.site_cursor_pos,
                                                                        selection_range,
                                                                        "/var/www/html nebo ~",
                                                                        false,
                                                                        is_dark,
                                                                        field_layouts.clone(),
                                                                    )),
                                                            ),
                                                    )
                                                    // Max concurrent connections (Number input with stepper buttons)
                                                    .child(
                                                        div()
                                                            .w(px(130.0))
                                                            .flex()
                                                            .flex_col()
                                                            .gap_1()
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                                    .text_color(theme.text_secondary())
                                                                    .child(t.label_max_connections_short()),
                                                            )
                                                            .child(
                                                                div()
                                                                    .id("edit-site-connections")
                                                                    .flex()
                                                                    .items_center()
                                                                    .justify_between()
                                                                    .px_2()
                                                                    .py_1()
                                                                    .rounded(px(6.0))
                                                                    .bg(theme.modal_card_bg())
                                                                    .border_1()
                                                                    .border_color(if active_field == SiteEditField::MaxConnections {
                                                                        theme.button_active_border()
                                                                    } else {
                                                                        theme.border()
                                                                    })
                                                                    .child(
                                                                        div()
                                                                            .id("site-conn-minus")
                                                                            .cursor_pointer()
                                                                            .w(px(20.0))
                                                                            .h(px(20.0))
                                                                            .rounded(px(4.0))
                                                                            .bg(theme.button_bg())
                                                                            .border_1()
                                                                            .border_color(theme.border())
                                                                            .flex()
                                                                            .items_center()
                                                                            .justify_center()
                                                                            .text_xs()
                                                                            .font_weight(gpui::FontWeight::BOLD)
                                                                            .text_color(theme.text_primary())
                                                                            .hover(|s| s.bg(theme.button_hover_bg()))
                                                                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                                                                if let Some(s) = this.saved_sites.get_mut(this.selected_site_idx) {
                                                                                    if s.max_connections > 1 {
                                                                                        s.max_connections -= 1;
                                                                                        let _ = save_sites_to_disk(&this.saved_sites);
                                                                                        cx.notify();
                                                                                    }
                                                                                }
                                                                            }))
                                                                            .child("-"),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .flex_1()
                                                                            .min_w_0()
                                                                            .overflow_hidden()
                                                                            .cursor_text()
                                                                            .px_1()
                                                                            .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                                                this.site_mouse_down(SiteEditField::MaxConnections, event);
                                                                                cx.notify();
                                                                            }))
                                                                            .child(render_selectable_field_value(
                                                                                SiteEditField::MaxConnections,
                                                                                &selected_site.max_connections.to_string(),
                                                                                active_field == SiteEditField::MaxConnections,
                                                                                self.cursor_blink_visible,
                                                                self.site_cursor_pos,
                                                                                selection_range,
                                                                                "2",
                                                                                false,
                                                                                is_dark,
                                                                                field_layouts.clone(),
                                                                            )),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .id("site-conn-plus")
                                                                            .cursor_pointer()
                                                                            .w(px(20.0))
                                                                            .h(px(20.0))
                                                                            .rounded(px(4.0))
                                                                            .bg(theme.button_bg())
                                                                            .border_1()
                                                                            .border_color(theme.border())
                                                                            .flex()
                                                                            .items_center()
                                                                            .justify_center()
                                                                            .text_xs()
                                                                            .font_weight(gpui::FontWeight::BOLD)
                                                                            .text_color(theme.text_primary())
                                                                            .hover(|s| s.bg(theme.button_hover_bg()))
                                                                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                                                                if let Some(s) = this.saved_sites.get_mut(this.selected_site_idx) {
                                                                                    if s.max_connections < 10 {
                                                                                        s.max_connections += 1;
                                                                                        let _ = save_sites_to_disk(&this.saved_sites);
                                                                                        cx.notify();
                                                                                    }
                                                                                }
                                                                            }))
                                                                            .child("+"),
                                                                    ),
                                                            ),
                                                    ),
                                            )
                                            // 5. Protocol-specific options: SSH (SFTP/SCP)
                                            .when(
                                                matches!(selected_site.protocol, Protocol::Sftp | Protocol::Scp),
                                                |el| {
                                                    let ssh_key_for_fix = selected_site.ssh_key_path.clone();
                                                    el.child(
                                                        div()
                                                            .p_3()
                                                            .rounded(px(8.0))
                                                            .bg(theme.modal_sidebar_bg())
                                                            .border_1()
                                                            .border_color(theme.border())
                                                            .flex()
                                                            .flex_col()
                                                            .gap_2p5()
                                                            // ProxyJump
                                                            .child(
                                                                div()
                                                                    .flex()
                                                                    .flex_col()
                                                                    .gap_1()
                                                                    .child(
                                                                        div()
                                                                            .text_xs()
                                                                            .font_weight(gpui::FontWeight::MEDIUM)
                                                                            .text_color(theme.text_secondary())
                                                                            .child(t.proxy_jump()),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .id("edit-site-proxy-jump")
                                                                            .min_w_0()
                                                                            .overflow_hidden()
                                                                            .cursor_text()
                                                                            .px_2p5()
                                                                            .py_1p5()
                                                                            .rounded(px(6.0))
                                                                            .bg(theme.modal_card_bg())
                                                                            .border_1()
                                                                            .border_color(if active_field == SiteEditField::ProxyJump {
                                                                                theme.button_active_border()
                                                                            } else {
                                                                                theme.border()
                                                                            })
                                                                            .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                                                this.site_mouse_down(SiteEditField::ProxyJump, event);
                                                                                cx.notify();
                                                                            }))
                                                                            .child(render_selectable_field_value(
                                                                                SiteEditField::ProxyJump,
                                                                                &selected_site.proxy_jump,
                                                                                active_field == SiteEditField::ProxyJump,
                                                                                self.cursor_blink_visible,
                                                                                self.site_cursor_pos,
                                                                                selection_range,
                                                                                "bastion@jump.example.com",
                                                                                false,
                                                                                is_dark,
                                                                                field_layouts.clone(),
                                                                            )),
                                                                    ),
                                                            )
                                                            // SSH Key File + Browse
                                                            .child(
                                                                div()
                                                                    .flex()
                                                                    .flex_col()
                                                                    .gap_1()
                                                                    .child(
                                                                        div()
                                                                            .text_xs()
                                                                            .font_weight(gpui::FontWeight::MEDIUM)
                                                                            .text_color(theme.text_secondary())
                                                                            .child(t.ssh_key_file()),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .flex()
                                                                            .items_center()
                                                                            .gap_2()
                                                                            .child(
                                                                                div()
                                                                                    .id("edit-site-ssh-key")
                                                                                    .flex_1()
                                                                                    .min_w_0()
                                                                                    .overflow_hidden()
                                                                                    .cursor_text()
                                                                                    .px_2p5()
                                                                                    .py_1p5()
                                                                                    .rounded(px(6.0))
                                                                                    .bg(theme.modal_card_bg())
                                                                                    .border_1()
                                                                                    .border_color(if active_field == SiteEditField::SshKeyPath {
                                                                                        theme.button_active_border()
                                                                                    } else {
                                                                                        theme.border()
                                                                                    })
                                                                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                                                        this.site_mouse_down(SiteEditField::SshKeyPath, event);
                                                                                        cx.notify();
                                                                                    }))
                                                                                    .child(render_selectable_field_value(
                                                                                        SiteEditField::SshKeyPath,
                                                                                        &selected_site.ssh_key_path,
                                                                                        active_field == SiteEditField::SshKeyPath,
                                                                                        self.cursor_blink_visible,
                                                                                        self.site_cursor_pos,
                                                                                        selection_range,
                                                                                        "~/.ssh/id_ed25519",
                                                                                        false,
                                                                                        is_dark,
                                                                                        field_layouts.clone(),
                                                                                    )),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .id("btn-browse-ssh-key")
                                                                                    .flex_shrink_0()
                                                                                    .cursor_pointer()
                                                                                    .px_2p5()
                                                                                    .py_1p5()
                                                                                    .rounded(px(6.0))
                                                                                    .bg(theme.button_bg())
                                                                                    .border_1()
                                                                                    .border_color(theme.border())
                                                                                    .text_xs()
                                                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                                                    .text_color(theme.text_primary())
                                                                                    .hover(|s| s.bg(theme.button_hover_bg()))
                                                                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                                                                        if let Some(path) = crate::macos_ext::pick_ssh_key_file() {
                                                                                            let path_str = path.to_string_lossy().to_string();
                                                                                            this.draft_ssh_key_path = path_str.clone();
                                                                                            if let Some(s) = this.saved_sites.get_mut(this.selected_site_idx) {
                                                                                                s.ssh_key_path = path_str.clone();
                                                                                            }
                                                                                            this.refresh_key_perm_warning(&path_str);
                                                                                            cx.notify();
                                                                                        }
                                                                                    }))
                                                                                    .child(t.browse_key()),
                                                                            ),
                                                                    ),
                                                            )
                                                            // Key permission warning banner
                                                            .when_some(self.key_perm_warning, |warn_el, mode| {
                                                                warn_el.child(
                                                                    div()
                                                                        .px_2p5()
                                                                        .py_2()
                                                                        .rounded(px(6.0))
                                                                        .bg(if is_dark { rgba(0xf59e0b22) } else { rgb(0xfffbeb) })
                                                                        .border_1()
                                                                        .border_color(if is_dark { rgb(0x92400e) } else { rgb(0xfcd34d) })
                                                                        .flex()
                                                                        .items_center()
                                                                        .justify_between()
                                                                        .gap_2()
                                                                        .child(
                                                                            div()
                                                                                .flex_1()
                                                                                .min_w_0()
                                                                                .flex()
                                                                                .items_center()
                                                                                .gap_1p5()
                                                                                .text_xs()
                                                                                .text_color(if is_dark { rgb(0xfcd34d) } else { rgb(0x92400e) })
                                                                                .child(render_icon("icons/alert-circle.svg", 13.0, if is_dark { 0xfcd34d } else { 0xd97706 }))
                                                                                .child(format!("{} (0{:o})", t.key_perm_warning(), mode)),
                                                                        )
                                                                        .child(
                                                                            div()
                                                                                .id("btn-fix-ssh-key-perms")
                                                                                .flex_shrink_0()
                                                                                .cursor_pointer()
                                                                                .px_2()
                                                                                .py_1()
                                                                                .rounded(px(4.0))
                                                                                .bg(rgb(0xd97706))
                                                                                .hover(|s| s.bg(rgb(0xb45309)))
                                                                                .text_xs()
                                                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                                                .text_color(rgb(0xffffff))
                                                                                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                                                                    let trimmed = ssh_key_for_fix.trim();
                                                                                    let expanded = if let Some(rest) = trimmed.strip_prefix("~/") {
                                                                                        let home = std::env::var("HOME").unwrap_or_default();
                                                                                        std::path::PathBuf::from(home).join(rest)
                                                                                    } else {
                                                                                        std::path::PathBuf::from(trimmed)
                                                                                    };
                                                                                    if let Ok(()) = crate::ssh_control::fix_key_permissions(&expanded) {
                                                                                        this.key_perm_warning = None;
                                                                                        this.site_notice = Some((
                                                                                            "SSH key permissions updated to 0600.".to_string(),
                                                                                            SiteNoticeKind::Success,
                                                                                        ));
                                                                                    } else {
                                                                                        this.site_notice = Some((
                                                                                            "Failed to update SSH key permissions.".to_string(),
                                                                                            SiteNoticeKind::Error,
                                                                                        ));
                                                                                    }
                                                                                    cx.notify();
                                                                                }))
                                                                                .child("Fix (0600)"),
                                                                        ),
                                                                )
                                                            })
                                                            // SSH Agent row
                                                            .child(
                                                                div()
                                                                    .flex()
                                                                    .flex_col()
                                                                    .gap_1p5()
                                                                    .child(
                                                                        div()
                                                                            .flex()
                                                                            .items_center()
                                                                            .justify_between()
                                                                            .child(
                                                                                div()
                                                                                    .text_xs()
                                                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                                                    .text_color(theme.text_secondary())
                                                                                    .child(t.ssh_agent_keys()),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .id("btn-refresh-ssh-agent")
                                                                                    .cursor_pointer()
                                                                                    .flex()
                                                                                    .items_center()
                                                                                    .gap_1()
                                                                                    .px_2()
                                                                                    .py_0p5()
                                                                                    .rounded(px(4.0))
                                                                                    .bg(theme.button_bg())
                                                                                    .border_1()
                                                                                    .border_color(theme.border())
                                                                                    .text_xs()
                                                                                    .text_color(theme.text_primary())
                                                                                    .hover(|s| s.bg(theme.button_hover_bg()))
                                                                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                                                                        this.agent_keys = crate::ssh_control::list_agent_keys();
                                                                                        cx.notify();
                                                                                    }))
                                                                                    .child(render_icon("icons/sync.svg", 11.0, theme.c_icon_default()))
                                                                                    .child("SSH Agent"),
                                                                            ),
                                                                    )
                                                                    .when(!self.agent_keys.is_empty(), |ak_el| {
                                                                        ak_el.child(
                                                                            div()
                                                                                .flex()
                                                                                .flex_col()
                                                                                .gap_1()
                                                                                .children(self.agent_keys.iter().map(|k| {
                                                                                    div()
                                                                                        .px_2()
                                                                                        .py_1()
                                                                                        .rounded(px(4.0))
                                                                                        .bg(theme.modal_card_bg())
                                                                                        .border_1()
                                                                                        .border_color(theme.border_subtle())
                                                                                        .flex()
                                                                                        .items_center()
                                                                                        .justify_between()
                                                                                        .gap_2()
                                                                                        .text_xs()
                                                                                        .child(
                                                                                            div()
                                                                                                .flex_1()
                                                                                                .min_w_0()
                                                                                                .overflow_hidden()
                                                                                                .text_ellipsis()
                                                                                                .whitespace_nowrap()
                                                                                                .text_color(theme.text_primary())
                                                                                                .child(if k.comment.is_empty() {
                                                                                                    k.fingerprint.clone()
                                                                                                } else {
                                                                                                    format!("{} ({})", k.comment, k.key_type)
                                                                                                }),
                                                                                        )
                                                                                        .child(
                                                                                            div()
                                                                                                .flex_shrink_0()
                                                                                                .text_color(theme.text_muted())
                                                                                                .child(format!("{}b", k.bits)),
                                                                                        )
                                                                                })),
                                                                        )
                                                                    }),
                                                            ),
                                                    )
                                                },
                                            )
                                            // 5b. Protocol-specific options: S3
                                            .when(selected_site.protocol == Protocol::S3, |el| {
                                                let path_style = selected_site.s3_path_style;
                                                el.child(
                                                    div()
                                                        .p_3()
                                                        .rounded(px(8.0))
                                                        .bg(theme.modal_sidebar_bg())
                                                        .border_1()
                                                        .border_color(theme.border())
                                                        .flex()
                                                        .flex_col()
                                                        .gap_2p5()
                                                        .child(
                                                            div()
                                                                .flex()
                                                                .gap_3()
                                                                .child(
                                                                    div()
                                                                        .flex_1()
                                                                        .flex()
                                                                        .flex_col()
                                                                        .gap_1()
                                                                        .child(
                                                                            div()
                                                                                .text_xs()
                                                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                                                .text_color(theme.text_secondary())
                                                                                .child(t.s3_region()),
                                                                        )
                                                                        .child(
                                                                            div()
                                                                                .id("edit-site-s3-region")
                                                                                .min_w_0()
                                                                                .overflow_hidden()
                                                                                .cursor_text()
                                                                                .px_2p5()
                                                                                .py_1p5()
                                                                                .rounded(px(6.0))
                                                                                .bg(theme.modal_card_bg())
                                                                                .border_1()
                                                                                .border_color(if active_field == SiteEditField::S3Region {
                                                                                    theme.button_active_border()
                                                                                } else {
                                                                                    theme.border()
                                                                                })
                                                                                .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                                                    this.site_mouse_down(SiteEditField::S3Region, event);
                                                                                    cx.notify();
                                                                                }))
                                                                                .child(render_selectable_field_value(
                                                                                    SiteEditField::S3Region,
                                                                                    &selected_site.s3_region,
                                                                                    active_field == SiteEditField::S3Region,
                                                                                    self.cursor_blink_visible,
                                                                                    self.site_cursor_pos,
                                                                                    selection_range,
                                                                                    "us-east-1",
                                                                                    false,
                                                                                    is_dark,
                                                                                    field_layouts.clone(),
                                                                                )),
                                                                        ),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .flex_1()
                                                                        .flex()
                                                                        .flex_col()
                                                                        .gap_1()
                                                                        .child(
                                                                            div()
                                                                                .text_xs()
                                                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                                                .text_color(theme.text_secondary())
                                                                                .child(t.s3_bucket()),
                                                                        )
                                                                        .child(
                                                                            div()
                                                                                .id("edit-site-s3-bucket")
                                                                                .min_w_0()
                                                                                .overflow_hidden()
                                                                                .cursor_text()
                                                                                .px_2p5()
                                                                                .py_1p5()
                                                                                .rounded(px(6.0))
                                                                                .bg(theme.modal_card_bg())
                                                                                .border_1()
                                                                                .border_color(if active_field == SiteEditField::S3Bucket {
                                                                                    theme.button_active_border()
                                                                                } else {
                                                                                    theme.border()
                                                                                })
                                                                                .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                                                    this.site_mouse_down(SiteEditField::S3Bucket, event);
                                                                                    cx.notify();
                                                                                }))
                                                                                .child(render_selectable_field_value(
                                                                                    SiteEditField::S3Bucket,
                                                                                    &selected_site.s3_bucket,
                                                                                    active_field == SiteEditField::S3Bucket,
                                                                                    self.cursor_blink_visible,
                                                                                    self.site_cursor_pos,
                                                                                    selection_range,
                                                                                    "my-bucket",
                                                                                    false,
                                                                                    is_dark,
                                                                                    field_layouts.clone(),
                                                                                )),
                                                                        ),
                                                                ),
                                                        )
                                                        .child(
                                                            div()
                                                                .id("btn-toggle-s3-path-style")
                                                                .cursor_pointer()
                                                                .flex()
                                                                .items_center()
                                                                .gap_2()
                                                                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                                                    if let Some(s) = this.saved_sites.get_mut(this.selected_site_idx) {
                                                                        s.s3_path_style = !s.s3_path_style;
                                                                        this.draft_s3_path_style = s.s3_path_style;
                                                                    }
                                                                    cx.notify();
                                                                }))
                                                                .child(
                                                                    div()
                                                                        .w(px(15.0))
                                                                        .h(px(15.0))
                                                                        .rounded(px(4.0))
                                                                        .border_1()
                                                                        .border_color(if path_style { rgb(0x2563eb) } else { theme.border_strong() })
                                                                        .bg(if path_style { rgb(0x2563eb) } else { theme.input_bg() })
                                                                        .flex()
                                                                        .items_center()
                                                                        .justify_center()
                                                                        .when(path_style, |chk| {
                                                                            chk.child(render_icon("icons/check.svg", 10.0, 0xffffff))
                                                                        }),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .text_xs()
                                                                        .text_color(theme.text_primary())
                                                                        .child(t.s3_path_style()),
                                                                ),
                                                        ),
                                                )
                                            })
                                            // Status / Notice / Error Alerts
                                            .when_some(self.site_notice.clone(), |el, (msg, kind)| {
                                                let (bg, border, text_color, icon_str) = match kind {
                                                    SiteNoticeKind::Success => (
                                                        if theme.is_dark() { rgb(0x064e3b) } else { rgb(0xecfdf5) },
                                                        if theme.is_dark() { rgb(0x047857) } else { rgb(0xa7f3d0) },
                                                        if theme.is_dark() { rgb(0x6ee7b7) } else { rgb(0x047857) },
                                                        "✅ ",
                                                    ),
                                                    SiteNoticeKind::Info => (
                                                        if theme.is_dark() { rgb(0x1e293b) } else { rgb(0xf0fdf4) },
                                                        if theme.is_dark() { rgb(0x334155) } else { rgb(0xcfdfe8) },
                                                        if theme.is_dark() { rgb(0x93c5fd) } else { rgb(0x0369a1) },
                                                        "ℹ️ ",
                                                    ),
                                                    SiteNoticeKind::Error => (
                                                        if theme.is_dark() { rgb(0x451a1a) } else { rgb(0xfef2f2) },
                                                        if theme.is_dark() { rgb(0x7f1d1d) } else { rgb(0xfecaca) },
                                                        if theme.is_dark() { rgb(0xfca5a5) } else { rgb(0xdc2626) },
                                                        "⚠️ ",
                                                    ),
                                                };
                                                el.child(
                                                    div()
                                                        .px_3()
                                                        .py_2()
                                                        .rounded(px(6.0))
                                                        .bg(bg)
                                                        .border_1()
                                                        .border_color(border)
                                                        .text_xs()
                                                        .text_color(text_color)
                                                        .child(format!("{}{}", icon_str, msg)),
                                                )
                                            })
                                            .when(self.site_is_connecting, |el| {
                                                let host = selected_site.host.as_str();
                                                let port = selected_site.port;
                                                el.child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap_2()
                                                        .px_3()
                                                        .py_2()
                                                        .rounded(px(6.0))
                                                        .bg(if theme.is_dark() { rgb(0x172554) } else { rgb(0xeff6ff) })
                                                        .border_1()
                                                        .border_color(if theme.is_dark() { rgb(0x1e40af) } else { rgb(0xbfdbfe) })
                                                        .text_xs()
                                                        .text_color(if theme.is_dark() { rgb(0x93c5fd) } else { rgb(0x1d4ed8) })
                                                        .child(render_icon("icons/sync.svg", 14.0, theme.c_icon_active()))
                                                        .child(t.site_connecting_status(host, port)),
                                                )
                                            })
                                            .when_some(self.site_error_message.clone(), |el, err| {
                                                el.child(
                                                    div()
                                                        .px_3()
                                                        .py_2()
                                                        .rounded(px(6.0))
                                                        .bg(if theme.is_dark() { rgb(0x451a1a) } else { rgb(0xfef2f2) })
                                                        .border_1()
                                                        .border_color(if theme.is_dark() { rgb(0x7f1d1d) } else { rgb(0xfecaca) })
                                                        .text_xs()
                                                        .text_color(if theme.is_dark() { rgb(0xfca5a5) } else { rgb(0xdc2626) })
                                                        .child(format!("⚠️ {}", err)),
                                                )
                                            }),
                                    )
                                    // BOTTOM ACTION FOOTER (Uložit změny s disketou + Připojit se)
                                    .child(
                                        div()
                                            .h(px(48.0))
                                            .px_4()
                                            .border_t_1()
                                            .border_color(theme.border())
                                            .bg(theme.modal_header_bg())
                                            .flex()
                                            .items_center()
                                            .justify_end()
                                            .gap_2()
                                            // Save button with Floppy Disk icon
                                            .child(
                                                div()
                                                    .id("btn-save-site")
                                                    .cursor_pointer()
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .px_3p5()
                                                    .py_1p5()
                                                    .rounded(px(6.0))
                                                    .bg(theme.button_bg())
                                                    .border_1()
                                                    .border_color(theme.border())
                                                    .text_xs()
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .text_color(theme.text_primary())
                                                    .hover(|s| s.bg(theme.button_hover_bg()))
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _, _, cx| {
                                                            let sel = this.selected_site_idx;
                                                            this.sync_drafts_from_site(sel);
                                                            this.sort_saved_sites();
                                                            let _ = save_sites_to_disk(&this.saved_sites);
                                                            if let Some(site) = this.saved_sites.get(this.selected_site_idx) {
                                                                if !this.site_password_input.is_empty() {
                                                                    let _ = save_password_to_keychain(
                                                                        &site.host,
                                                                        &site.username,
                                                                        &this.site_password_input,
                                                                    );
                                                                }
                                                            }
                                                            this.active_site_field = SiteEditField::None;
                                            this.site_selection_anchor = None;
                                            this.site_mouse_selecting = false;
                                                            this.site_proto_dropdown_open = false;
                                                            cx.notify();
                                                        }),
                                                    )
                                                    .child(render_icon("icons/save.svg", 13.0, theme.c_icon_default()))
                                                    .child(t.btn_save()),
                                            )
                                            // Connect button
                                            .child(
                                                div()
                                                    .id("btn-connect-now")
                                                    .when(!self.site_is_connecting, |el| el.cursor_pointer().hover(|s| s.bg(rgb(0x1d4ed8))))
                                                    .when(self.site_is_connecting, |el| el.cursor_default().opacity(0.8))
                                                    .px_4()
                                                    .py_1p5()
                                                    .rounded(px(6.0))
                                                    .bg(rgb(0x2563eb))
                                                    .text_xs()
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(rgb(0xffffff))
                                                    .shadow_sm()
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _, _, cx| {
                                                            if !this.site_is_connecting {
                                                                this.connect_selected_site(cx);
                                                            }
                                                        }),
                                                    )
                                                    .when(self.site_is_connecting, |el| {
                                                        el.child(render_icon("icons/sync.svg", 12.0, 0xffffff))
                                                    })
                                                    .child(if self.site_is_connecting {
                                                        t.btn_connecting()
                                                    } else {
                                                        t.btn_connect()
                                                    })
                                                    .when(!self.site_is_connecting, |el| {
                                                        el.child(
                                                            div()
                                                                .px_1()
                                                                .rounded(px(3.0))
                                                                .bg(rgba(0xffffff30))
                                                                .text_xs()
                                                                .text_color(rgb(0xffffff))
                                                                .child("↵"),
                                                        )
                                                    }),
                                            ),
                                    ),
                            ),
                    )
                    }),
            )
    }
}
