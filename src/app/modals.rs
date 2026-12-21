use std::collections::HashMap;
use std::path::PathBuf;
use gpui::{Context, MouseMoveEvent};

use crate::config::{save_password_to_keychain, save_sites_to_disk};
use crate::model::{
    default_saved_sites, ActiveModal, ActivePane, BottomPanelTab, FileEntry, HostKeyVerifyState,
    Protocol, RemoteSession, ServerLogKind, SiteEditField, SyncAction, SyncItem,
    TransferDirection, TransferQueueItem, TransferStatus,
};
use crate::network::{
    list_remote_directory, sanitize_host_and_path,
};

use super::transfers::{TransferKind, TransferTask};
use super::RusterView;

impl RusterView {
    pub(crate) fn open_go_to_folder_modal(&mut self) {
        self.modal_input_text = match self.active_pane {
            ActivePane::Local => self.local_dir.to_string_lossy().to_string(),
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    self.right_dir.to_string_lossy().to_string()
                } else {
                    self.sessions
                        .get(self.active_session_idx)
                        .map(|s| s.current_path.clone())
                        .unwrap_or_else(|| "/".to_string())
                }
            }
        };
        self.modal_cursor_pos = self.modal_input_text.chars().count();
        self.active_modal = ActiveModal::GoToFolder;
    }

    pub(crate) fn confirm_go_to_folder(&mut self) {
        let text = self.modal_input_text.trim().to_string();
        if !text.is_empty() {
            match self.active_pane {
                ActivePane::Local => {
                    self.navigate_local(PathBuf::from(text));
                }
                ActivePane::Remote => {
                    if self.sessions.is_empty() {
                        self.navigate_right_local(PathBuf::from(text));
                    } else {
                        self.navigate_remote(text);
                    }
                }
            }
        }
        self.active_modal = ActiveModal::None;
    }


    pub(crate) fn open_sync_modal(&mut self, cx: &mut Context<Self>) {
        self.sync_state.items.clear();
        self.sync_state.has_compared = false;
        self.sync_state.is_comparing = false;
        self.sync_state.progress_msg = None;
        self.sync_state.error_message = None;
        self.active_modal = ActiveModal::Synchronize;
        self.run_sync_comparison(cx);
        cx.notify();
    }

    pub(crate) fn run_sync_comparison(&mut self, cx: &mut Context<Self>) {
        self.sync_state.is_comparing = true;
        self.sync_state.progress_msg = None;
        self.sync_state.error_message = None;
        self.sync_state.has_compared = false;
        self.sync_state.items.clear();
        cx.notify();

        let local_dir = self.local_dir.clone();
        let is_remote_session = !self.sessions.is_empty();
        let session_info = self.sessions.get(self.active_session_idx).map(|s| {
            (
                s.protocol,
                s.host.clone(),
                s.port,
                s.username.clone(),
                s.password.clone(),
                s.current_path.clone(),
            )
        });
        let right_dir = self.right_dir.clone();
        let recursive = self.sync_state.recursive;
        let direction = self.sync_state.direction;
        let criterion = self.sync_state.criterion;
        let mirror_delete = self.sync_state.mirror_delete;
        let show_hidden = self.show_hidden;

        enum SyncCompareMsg {
            Progress(String),
            Finished(Result<Vec<SyncItem>, String>),
        }

        let (tx, rx) = std::sync::mpsc::channel::<SyncCompareMsg>();

        let tx_thread = tx.clone();
        std::thread::spawn(move || {
            let tx1 = tx_thread.clone();
            let _ = tx_thread.send(SyncCompareMsg::Progress("Scanning local files...".to_string()));
            let local_map = match crate::sync::scan_local_dir_with_progress(
                &local_dir,
                recursive,
                show_hidden,
                move |rel, count| {
                    let disp = if rel.is_empty() { "root" } else { rel };
                    let _ = tx1.send(SyncCompareMsg::Progress(format!(
                        "Scanning local: {} ({} items)",
                        disp, count
                    )));
                },
            ) {
                Ok(m) => m,
                Err(e) => {
                    let _ = tx_thread.send(SyncCompareMsg::Finished(Err(e)));
                    return;
                }
            };

            let tx2 = tx_thread.clone();
            let remote_map = if is_remote_session {
                if let Some((proto, host, port, user, pass, rem_path)) = session_info {
                    let _ = tx_thread.send(SyncCompareMsg::Progress(format!(
                        "Connecting & scanning remote: {}...",
                        rem_path
                    )));
                    match crate::sync::scan_remote_dir_with_progress(
                        proto,
                        &host,
                        port,
                        &user,
                        pass.as_deref(),
                        &rem_path,
                        recursive,
                        show_hidden,
                        move |curr, count| {
                            let _ = tx2.send(SyncCompareMsg::Progress(format!(
                                "Scanning remote: {} ({} items)",
                                curr, count
                            )));
                        },
                    ) {
                        Ok(m) => m,
                        Err(e) => {
                            let _ = tx_thread.send(SyncCompareMsg::Finished(Err(e)));
                            return;
                        }
                    }
                } else {
                    HashMap::new()
                }
            } else {
                let tx3 = tx_thread.clone();
                let _ = tx_thread.send(SyncCompareMsg::Progress("Scanning target folder...".to_string()));
                match crate::sync::scan_local_dir_with_progress(
                    &right_dir,
                    recursive,
                    show_hidden,
                    move |rel, count| {
                        let disp = if rel.is_empty() { "root" } else { rel };
                        let _ = tx3.send(SyncCompareMsg::Progress(format!(
                            "Scanning target: {} ({} items)",
                            disp, count
                        )));
                    },
                ) {
                    Ok(m) => m,
                    Err(e) => {
                        let _ = tx_thread.send(SyncCompareMsg::Finished(Err(e)));
                        return;
                    }
                }
            };

            let _ = tx_thread.send(SyncCompareMsg::Progress("Comparing file lists...".to_string()));
            let items = crate::sync::compare_directories(
                &local_map,
                &remote_map,
                direction,
                criterion,
                mirror_delete,
            );

            let _ = tx_thread.send(SyncCompareMsg::Finished(Ok(items)));
        });

        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                loop {
                    let mut got_msg = false;
                    while let Ok(msg) = rx.try_recv() {
                        got_msg = true;
                        match msg {
                            SyncCompareMsg::Progress(status) => {
                                let _ = this.update(&mut cx, |view, cx| {
                                    view.sync_state.progress_msg = Some(status);
                                    cx.notify();
                                });
                            }
                            SyncCompareMsg::Finished(res) => {
                                let _ = this.update(&mut cx, |view, cx| {
                                    view.sync_state.is_comparing = false;
                                    view.sync_state.progress_msg = None;
                                    view.sync_state.has_compared = true;
                                    match res {
                                        Ok(items) => {
                                            view.sync_state.items = items;
                                            view.sync_state.error_message = None;
                                        }
                                        Err(err) => {
                                            view.sync_state.error_message = Some(err);
                                        }
                                    }
                                    cx.notify();
                                });
                                return;
                            }
                        }
                    }

                    if !got_msg {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(40))
                            .await;
                    }
                }
            }
        })
        .detach();
    }

    pub(crate) fn execute_synchronization(&mut self, cx: &mut Context<Self>) {
        let selected_items: Vec<SyncItem> = self
            .sync_state
            .items
            .iter()
            .filter(|i| i.selected)
            .cloned()
            .collect();

        if selected_items.is_empty() {
            self.active_modal = ActiveModal::None;
            cx.notify();
            return;
        }

        let is_remote_session = !self.sessions.is_empty();
        let session_info = self.sessions.get(self.active_session_idx).map(|s| {
            (
                s.protocol,
                s.host.clone(),
                s.port,
                s.username.clone(),
                s.password.clone(),
                s.current_path.clone(),
            )
        });
        let local_root = self.local_dir.clone();
        let right_root = self.right_dir.clone();

        let batch_id = self.next_batch_id;
        self.next_batch_id += 1;

        let mut tasks = Vec::new();
        let mut deletes_remote = Vec::new();
        let mut deletes_local = Vec::new();

        for item in selected_items {
            let rel_path = item.rel_path;
            match item.action {
                SyncAction::DeleteRemote => {
                    if is_remote_session {
                        if let Some((_, _, _, _, _, rem_root)) = &session_info {
                            let rem_full = format!("{}/{}", rem_root.trim_end_matches('/'), rel_path);
                            deletes_remote.push((rem_full, item.is_dir));
                        }
                    } else {
                        let target_path = right_root.join(&rel_path);
                        deletes_local.push((target_path, item.is_dir));
                    }
                }
                SyncAction::DeleteLocal => {
                    let local_path = local_root.join(&rel_path);
                    deletes_local.push((local_path, item.is_dir));
                }
                SyncAction::Upload => {
                    let qid = self.next_transfer_id;
                    self.next_transfer_id += 1;
                    let local_path = local_root.join(&rel_path);

                    if is_remote_session {
                        if let Some((proto, host, port, user, pass, rem_root)) = &session_info {
                            let rem_full = format!("{}/{}", rem_root.trim_end_matches('/'), rel_path);
                            self.transfer_queue.push(TransferQueueItem {
                                id: qid,
                                batch_id,
                                filename: item.filename.clone(),
                                source_path: local_path.to_string_lossy().to_string(),
                                target_path: rem_full.clone(),
                                direction: TransferDirection::Upload,
                                protocol: *proto,
                                size_bytes: item.local_size,
                                transferred_bytes: 0,
                                speed_mbps: 0.0,
                                status: TransferStatus::Queued,
                                is_dir: item.is_dir,
                                parent_id: None,
                            });
                            tasks.push(TransferTask {
                                queue_id: qid,
                                filename: item.filename.clone(),
                                source_display: local_path.to_string_lossy().to_string(),
                                target_display: rem_full.clone(),
                                size_bytes: item.local_size,
                                kind: TransferKind::Upload {
                                    protocol: *proto,
                                    host: host.clone(),
                                    port: *port,
                                    username: user.clone(),
                                    password: pass.clone(),
                                    local_path,
                                    remote_path: rem_full,
                                    is_dir: item.is_dir,
                                    remove_source: false,
                                },
                            });
                        }
                    } else {
                        let right_path = right_root.join(&rel_path);
                        self.transfer_queue.push(TransferQueueItem {
                            id: qid,
                            batch_id,
                            filename: item.filename.clone(),
                            source_path: local_path.to_string_lossy().to_string(),
                            target_path: right_path.to_string_lossy().to_string(),
                            direction: TransferDirection::Upload,
                            protocol: Protocol::Sftp,
                            size_bytes: item.local_size,
                            transferred_bytes: 0,
                            speed_mbps: 0.0,
                            status: TransferStatus::Queued,
                            is_dir: item.is_dir,
                            parent_id: None,
                        });
                        tasks.push(TransferTask {
                            queue_id: qid,
                            filename: item.filename.clone(),
                            source_display: local_path.to_string_lossy().to_string(),
                            target_display: right_path.to_string_lossy().to_string(),
                            size_bytes: item.local_size,
                            kind: TransferKind::Local {
                                src: local_path,
                                dest: right_path,
                                remove_source: false,
                            },
                        });
                    }
                }
                SyncAction::Download => {
                    let qid = self.next_transfer_id;
                    self.next_transfer_id += 1;
                    let local_path = local_root.join(&rel_path);

                    if is_remote_session {
                        if let Some((proto, host, port, user, pass, rem_root)) = &session_info {
                            let rem_full = format!("{}/{}", rem_root.trim_end_matches('/'), rel_path);
                            self.transfer_queue.push(TransferQueueItem {
                                id: qid,
                                batch_id,
                                filename: item.filename.clone(),
                                source_path: rem_full.clone(),
                                target_path: local_path.to_string_lossy().to_string(),
                                direction: TransferDirection::Download,
                                protocol: *proto,
                                size_bytes: item.remote_size,
                                transferred_bytes: 0,
                                speed_mbps: 0.0,
                                status: TransferStatus::Queued,
                                is_dir: item.is_dir,
                                parent_id: None,
                            });
                            tasks.push(TransferTask {
                                queue_id: qid,
                                filename: item.filename.clone(),
                                source_display: rem_full.clone(),
                                target_display: local_path.to_string_lossy().to_string(),
                                size_bytes: item.remote_size,
                                kind: TransferKind::Download {
                                    protocol: *proto,
                                    host: host.clone(),
                                    port: *port,
                                    username: user.clone(),
                                    password: pass.clone(),
                                    remote_path: rem_full,
                                    local_path,
                                    is_dir: item.is_dir,
                                    remove_source: false,
                                },
                            });
                        }
                    } else {
                        let right_path = right_root.join(&rel_path);
                        self.transfer_queue.push(TransferQueueItem {
                            id: qid,
                            batch_id,
                            filename: item.filename.clone(),
                            source_path: right_path.to_string_lossy().to_string(),
                            target_path: local_path.to_string_lossy().to_string(),
                            direction: TransferDirection::Download,
                            protocol: Protocol::Sftp,
                            size_bytes: item.remote_size,
                            transferred_bytes: 0,
                            speed_mbps: 0.0,
                            status: TransferStatus::Queued,
                            is_dir: item.is_dir,
                            parent_id: None,
                        });
                        tasks.push(TransferTask {
                            queue_id: qid,
                            filename: item.filename.clone(),
                            source_display: right_path.to_string_lossy().to_string(),
                            target_display: local_path.to_string_lossy().to_string(),
                            size_bytes: item.remote_size,
                            kind: TransferKind::Local {
                                src: right_path,
                                dest: local_path,
                                remove_source: false,
                            },
                        });
                    }
                }
            }
        }

        // Execute deletions if any
        if !deletes_local.is_empty() {
            for (p, is_dir) in deletes_local {
                let _ = crate::model::delete_local_item(&p, is_dir);
            }
        }
        if !deletes_remote.is_empty() {
            if let Some((proto, host, port, user, pass, _)) = session_info {
                std::thread::spawn(move || {
                    for (rem_path, _is_dir) in deletes_remote {
                        let _ = crate::network::remote_delete(proto, &host, port, &user, pass.as_deref(), &rem_path);
                    }
                });
            }
        }

        self.active_modal = ActiveModal::None;
        if !tasks.is_empty() {
            let dir = tasks.first().map(|t| match t.kind {
                TransferKind::Upload { .. } => TransferDirection::Upload,
                TransferKind::Download { .. } => TransferDirection::Download,
                TransferKind::Local { .. } => TransferDirection::Upload,
            }).unwrap_or(TransferDirection::Upload);
            self.dispatch_transfer_tasks(tasks, dir, batch_id, cx);
        } else {
            self.reload_local();
            self.reload_right();
            cx.notify();
        }
    }


    pub(crate) fn get_clipboard_text(&self, cx: &mut Context<Self>) -> Option<String> {
        if let Some(item) = cx.read_from_clipboard() {
            if let Some(t) = item.text() {
                if !t.is_empty() {
                    return Some(t);
                }
            }
        }
        if let Ok(output) = std::process::Command::new("/usr/bin/pbpaste").output() {
            if output.status.success() {
                let s = String::from_utf8_lossy(&output.stdout).to_string();
                if !s.is_empty() {
                    return Some(s);
                }
            }
        }
        None
    }

    pub(crate) fn current_site_field_val(&self) -> String {
        match self.active_site_field {
            SiteEditField::Search => self.site_search_query.clone(),
            SiteEditField::NewFolder => self.new_site_folder_name.clone(),
            _ => {
                if let Some(site) = self.saved_sites.get(self.selected_site_idx) {
                    match self.active_site_field {
                        SiteEditField::Search | SiteEditField::NewFolder => unreachable!(),
                        SiteEditField::Name => site.name.clone(),
                        SiteEditField::Group => site.group.clone(),
                        SiteEditField::Host => site.host.clone(),
                        SiteEditField::Port => {
                            if site.port == 0 {
                                String::new()
                            } else {
                                site.port.to_string()
                            }
                        }
                        SiteEditField::Username => site.username.clone(),
                        SiteEditField::Password => self.site_password_input.clone(),
                        SiteEditField::RemotePath => site.folder.clone(),
                        SiteEditField::MaxConnections => site.max_connections.to_string(),
                        SiteEditField::ProxyJump => site.proxy_jump.clone(),
                        SiteEditField::SshKeyPath => site.ssh_key_path.clone(),
                        SiteEditField::S3Region => site.s3_region.clone(),
                        SiteEditField::S3Bucket => site.s3_bucket.clone(),
                        SiteEditField::None => String::new(),
                    }
                } else {
                    String::new()
                }
            }
        }
    }

    pub(crate) fn set_current_site_field_val(&mut self, new_val: String) {
        if self.active_site_field == SiteEditField::Search {
            self.site_search_query = new_val;
            return;
        }
        if self.active_site_field == SiteEditField::NewFolder {
            self.new_site_folder_name = new_val;
            return;
        }
        if let Some(site) = self.saved_sites.get_mut(self.selected_site_idx) {
            match self.active_site_field {
                SiteEditField::Search | SiteEditField::NewFolder => {}
                SiteEditField::Name => site.name = new_val,
                SiteEditField::Group => site.group = new_val,
                SiteEditField::Host => site.host = new_val,
                SiteEditField::Port => {
                    let digits: String = new_val.chars().filter(|c| c.is_ascii_digit()).collect();
                    if digits.is_empty() {
                        site.port = 0;
                    } else if let Ok(p) = digits.parse::<u16>() {
                        site.port = p;
                    }
                }
                SiteEditField::Username => site.username = new_val,
                SiteEditField::Password => self.site_password_input = new_val,
                SiteEditField::RemotePath => site.folder = new_val,
                SiteEditField::MaxConnections => {
                    let digits: String = new_val.chars().filter(|c| c.is_ascii_digit()).collect();
                    site.max_connections = digits.parse::<usize>().unwrap_or(1).clamp(1, 10);
                }
                SiteEditField::ProxyJump => site.proxy_jump = new_val,
                SiteEditField::SshKeyPath => site.ssh_key_path = new_val,
                SiteEditField::S3Region => site.s3_region = new_val,
                SiteEditField::S3Bucket => site.s3_bucket = new_val,
                SiteEditField::None => {}
            }
        }
    }

    pub(crate) fn site_ensure_password_loaded(&mut self) {
        if self.active_site_field == SiteEditField::Password && self.site_password_input.is_empty() {
            if let Some(site) = self.saved_sites.get(self.selected_site_idx) {
                if let Some(ref p) = site.password {
                    self.site_password_input = p.clone();
                }
            }
        }
    }

    pub(crate) fn site_selection_range(&self) -> Option<(usize, usize)> {
        let anchor = self.site_selection_anchor?;
        let len = self.current_site_field_val().chars().count();
        let a = anchor.min(len);
        let b = self.site_cursor_pos.min(len);
        if a == b {
            None
        } else {
            Some((a.min(b), a.max(b)))
        }
    }

    pub(crate) fn site_select_all(&mut self) {
        self.site_ensure_password_loaded();
        let len = self.current_site_field_val().chars().count();
        self.site_selection_anchor = Some(0);
        self.site_cursor_pos = len;
    }

    pub(crate) fn site_selected_text(&self) -> Option<String> {
        let (lo, hi) = self.site_selection_range()?;
        let val = self.current_site_field_val();
        Some(val.chars().skip(lo).take(hi - lo).collect())
    }

    pub(crate) fn site_replace_selection_or_insert(&mut self, insert: &str) {
        self.site_ensure_password_loaded();
        let val = self.current_site_field_val();
        let mut chars: Vec<char> = val.chars().collect();
        let (start, end) = self
            .site_selection_range()
            .unwrap_or_else(|| {
                let pos = self.site_cursor_pos.min(chars.len());
                (pos, pos)
            });
        let insert_chars: Vec<char> = insert.chars().collect();
        let insert_len = insert_chars.len();
        chars.splice(start..end, insert_chars);
        let new_val: String = chars.into_iter().collect();
        self.set_current_site_field_val(new_val);
        let final_len = self.current_site_field_val().chars().count();
        self.site_cursor_pos = (start + insert_len).min(final_len);
        self.site_selection_anchor = None;
    }

    pub(crate) fn site_delete_selection(&mut self) -> bool {
        if let Some((lo, hi)) = self.site_selection_range() {
            let val = self.current_site_field_val();
            let mut chars: Vec<char> = val.chars().collect();
            chars.drain(lo..hi);
            self.set_current_site_field_val(chars.into_iter().collect());
            let final_len = self.current_site_field_val().chars().count();
            self.site_cursor_pos = lo.min(final_len);
            self.site_selection_anchor = None;
            true
        } else {
            false
        }
    }

    pub(crate) fn site_copy_selection(&self, cx: &mut Context<Self>) {
        if self.active_site_field == SiteEditField::Password && !self.site_password_revealed {
            return;
        }
        if let Some(text) = self.site_selected_text() {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        }
    }

    pub(crate) fn site_cut_selection(&mut self, cx: &mut Context<Self>) {
        self.site_copy_selection(cx);
        self.site_delete_selection();
    }

    pub(crate) fn site_move_cursor(&mut self, new_pos: usize, extend_selection: bool) {
        let len = self.current_site_field_val().chars().count();
        let clamped = new_pos.min(len);
        if extend_selection {
            if self.site_selection_anchor.is_none() {
                self.site_selection_anchor = Some(self.site_cursor_pos.min(len));
            }
        } else {
            self.site_selection_anchor = None;
        }
        self.site_cursor_pos = clamped;
    }

    pub(crate) fn site_prev_word_boundary(&self, pos: usize) -> usize {
        let chars: Vec<char> = self.current_site_field_val().chars().collect();
        let mut i = pos.min(chars.len());
        while i > 0 && !chars[i - 1].is_alphanumeric() && chars[i - 1] != '_' {
            i -= 1;
        }
        while i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_') {
            i -= 1;
        }
        i
    }

    pub(crate) fn site_next_word_boundary(&self, pos: usize) -> usize {
        let chars: Vec<char> = self.current_site_field_val().chars().collect();
        let mut i = pos.min(chars.len());
        while i < chars.len() && !chars[i].is_alphanumeric() && chars[i] != '_' {
            i += 1;
        }
        while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
            i += 1;
        }
        i
    }

    pub(crate) fn site_mouse_down(&mut self, field: SiteEditField, event: &gpui::MouseDownEvent) {
        self.reset_cursor_blink();
        self.site_proto_dropdown_open = false;
        let same_field = self.active_site_field == field;
        self.active_site_field = field;
        self.site_ensure_password_loaded();
        let val = self.current_site_field_val();
        let len = val.chars().count();
        let clicked_idx = self
            .site_field_layouts
            .borrow()
            .get(&field)
            .map(|layout| layout.char_index_for_x(f32::from(event.position.x)))
            .unwrap_or(len)
            .min(len);

        if event.click_count >= 3 {
            self.site_selection_anchor = Some(0);
            self.site_cursor_pos = len;
            self.site_mouse_selecting = false;
        } else if event.click_count == 2 {
            let chars: Vec<char> = val.chars().collect();
            let is_word = |c: char| c.is_alphanumeric() || c == '_';
            if chars.is_empty() {
                self.site_selection_anchor = None;
                self.site_cursor_pos = 0;
            } else {
                let idx = clicked_idx.min(chars.len().saturating_sub(1));
                let target_is_word = is_word(chars[idx]);
                let mut start = idx;
                while start > 0 && is_word(chars[start - 1]) == target_is_word {
                    start -= 1;
                }
                let mut end = idx + 1;
                while end < chars.len() && is_word(chars[end]) == target_is_word {
                    end += 1;
                }
                self.site_selection_anchor = Some(start);
                self.site_cursor_pos = end;
            }
            self.site_mouse_selecting = false;
        } else if event.modifiers.shift && same_field {
            if self.site_selection_anchor.is_none() {
                self.site_selection_anchor = Some(self.site_cursor_pos.min(len));
            }
            self.site_cursor_pos = clicked_idx;
            self.site_mouse_selecting = true;
        } else {
            self.site_selection_anchor = Some(clicked_idx);
            self.site_cursor_pos = clicked_idx;
            self.site_mouse_selecting = true;
        }
    }

    pub(crate) fn site_mouse_move(&mut self, event: &MouseMoveEvent) -> bool {
        if !self.site_mouse_selecting
            || self.active_modal != ActiveModal::SiteManager
            || self.active_site_field == SiteEditField::None
        {
            return false;
        }
        let len = self.current_site_field_val().chars().count();
        let idx = self
            .site_field_layouts
            .borrow()
            .get(&self.active_site_field)
            .map(|layout| layout.char_index_for_x(f32::from(event.position.x)))
            .unwrap_or(self.site_cursor_pos)
            .min(len);
        if self.site_selection_anchor.is_none() {
            self.site_selection_anchor = Some(self.site_cursor_pos.min(len));
        }
        if self.site_cursor_pos != idx {
            self.site_cursor_pos = idx;
            return true;
        }
        false
    }

    pub(crate) fn sort_saved_sites(&mut self) {
        let current_id = self.saved_sites.get(self.selected_site_idx).map(|s| {
            (s.name.clone(), s.host.clone(), s.username.clone(), s.port)
        });

        self.saved_sites.sort_by(|a, b| {
            a.display_name()
                .to_lowercase()
                .cmp(&b.display_name().to_lowercase())
                .then_with(|| a.host.to_lowercase().cmp(&b.host.to_lowercase()))
                .then_with(|| a.username.to_lowercase().cmp(&b.username.to_lowercase()))
                .then_with(|| a.port.cmp(&b.port))
        });

        if let Some((name, host, username, port)) = current_id {
            if let Some(pos) = self.saved_sites.iter().position(|s| {
                s.name == name && s.host == host && s.username == username && s.port == port
            }) {
                self.selected_site_idx = pos;
            }
        }
    }

    pub(crate) fn open_site_manager(&mut self) {
        if self.saved_sites.is_empty() {
            self.saved_sites = default_saved_sites();
        }
        self.sort_saved_sites();
        if self.selected_site_idx >= self.saved_sites.len() {
            self.selected_site_idx = 0;
        }
        if let Some(site) = self.saved_sites.get(self.selected_site_idx) {
            self.draft_protocol = site.protocol;
        }
        self.session_dropdown_open = false;
        self.context_menu = None;
        self.active_modal = ActiveModal::SiteManager;
        self.active_site_field = SiteEditField::Search;
        self.site_search_query.clear();
        self.site_proto_dropdown_open = false;
        self.site_password_revealed = false;
        self.site_cursor_pos = self.current_site_field_val().chars().count();
        self.site_selection_anchor = None;
        self.site_mouse_selecting = false;
        self.site_password_input.clear();
        self.site_error_message = None;
        self.site_notice = None;
        self.site_is_connecting = false;
        self.reset_cursor_blink();
    }

    pub(crate) fn connect_selected_site(&mut self, cx: &mut Context<Self>) {
        if self.site_is_connecting {
            return;
        }
        self.sort_saved_sites();
        let _ = save_sites_to_disk(&self.saved_sites);
        if let Some(mut site) = self.saved_sites.get(self.selected_site_idx).cloned() {
            let (detected_proto, clean_host, parsed_port, initial_path) =
                sanitize_host_and_path(&site.host);

            if clean_host.trim().is_empty() {
                self.site_error_message = Some("Please enter a Host / IP address".to_string());
                self.active_site_field = SiteEditField::Host;
                self.site_cursor_pos = 0;
                return;
            }

            if let Some(p) = detected_proto {
                self.draft_protocol = p;
                site.protocol = p;
            }
            site.host = clean_host.clone();
            if let Some(p) = parsed_port {
                site.port = p;
            }
            if let Some(stored) = self.saved_sites.get_mut(self.selected_site_idx) {
                stored.host = clean_host.clone();
                stored.port = site.port;
                stored.protocol = site.protocol;
            }

            let pwd = if !self.site_password_input.is_empty() {
                let p = self.site_password_input.clone();
                let _ = save_password_to_keychain(&site.host, &site.username, &p);
                site.password = Some(p.clone());
                if let Some(stored) = self.saved_sites.get_mut(self.selected_site_idx) {
                    stored.password = Some(p.clone());
                }
                Some(p)
            } else {
                site.password.clone()
            };

            let new_id = self.sessions.len() + 1;
            let protocol = self.draft_protocol;
            let remote_dir = if !site.folder.trim().is_empty() {
                site.folder.trim().to_string()
            } else if !initial_path.is_empty() {
                initial_path
            } else {
                "/".to_string()
            };

            let site_idx = self.selected_site_idx;
            crate::network::set_session_ssh_opts(
                &site.host,
                site.port,
                &site.username,
                &site.proxy_jump,
                &site.ssh_key_path,
            );
            crate::network::set_session_cloud_opts(
                &site.host,
                &site.s3_region,
                &site.s3_bucket,
                site.s3_path_style,
            );

            self.show_queue = true;
            self.bottom_tab = BottomPanelTab::Split;
            self.log_server(ServerLogKind::Status, format!("Připojování k {}:{} ({})...", site.host, site.port, site.protocol.label()));
            self.log_server(ServerLogKind::Command, format!("USER {}", site.username));

            self.site_is_connecting = true;
            self.site_error_message = None;
            self.site_notice = None;
            cx.notify();

            let host_clone = site.host.clone();
            let port = site.port;
            let user_clone = site.username.clone();
            let pwd_clone = pwd.clone();
            let remote_dir_clone = remote_dir.clone();
            let show_hidden = self.show_hidden;

            enum ConnectOutcome {
                HostKeyUnknown {
                    host: String,
                    port: u16,
                    key_type: String,
                    fingerprint: String,
                    raw_key: String,
                },
                HostKeyChanged {
                    host: String,
                    port: u16,
                    key_type: String,
                    old_fingerprint: String,
                    new_fingerprint: String,
                    raw_key: String,
                },
                Listed(Result<Vec<FileEntry>, String>),
            }

            let (tx, rx) = std::sync::mpsc::channel::<ConnectOutcome>();

            std::thread::spawn(move || {
                if matches!(protocol, Protocol::Sftp | Protocol::Scp) {
                    match crate::ssh_control::check_host_key(&host_clone, port) {
                        Ok(crate::ssh_control::HostKeyStatus::Unknown {
                            host,
                            port,
                            key_type,
                            fingerprint,
                            raw_key,
                        }) => {
                            let _ = tx.send(ConnectOutcome::HostKeyUnknown {
                                host,
                                port,
                                key_type,
                                fingerprint,
                                raw_key,
                            });
                            return;
                        }
                        Ok(crate::ssh_control::HostKeyStatus::Changed {
                            host,
                            port,
                            key_type,
                            old_fingerprint,
                            new_fingerprint,
                            raw_key,
                        }) => {
                            let _ = tx.send(ConnectOutcome::HostKeyChanged {
                                host,
                                port,
                                key_type,
                                old_fingerprint,
                                new_fingerprint,
                                raw_key,
                            });
                            return;
                        }
                        Ok(crate::ssh_control::HostKeyStatus::Known) | Err(_) => {}
                    }
                }
                let res = list_remote_directory(
                    protocol,
                    &host_clone,
                    port,
                    &user_clone,
                    pwd_clone.as_deref(),
                    &remote_dir_clone,
                    show_hidden,
                );
                let _ = tx.send(ConnectOutcome::Listed(res));
            });

            let site_clone = site.clone();
            cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                let mut cx = cx.clone();
                async move {
                    loop {
                        match rx.try_recv() {
                            Ok(outcome) => {
                                let _ = this.update(&mut cx, |view, cx| {
                                    view.site_is_connecting = false;
                                    match outcome {
                                        ConnectOutcome::HostKeyUnknown {
                                            host,
                                            port,
                                            key_type,
                                            fingerprint,
                                            raw_key,
                                        } => {
                                            view.log_server(
                                                ServerLogKind::Status,
                                                format!(
                                                    "Unknown SSH host key for {}:{} ({})",
                                                    host, port, fingerprint
                                                ),
                                            );
                                            view.host_key_state = Some(HostKeyVerifyState {
                                                host,
                                                port,
                                                key_type,
                                                fingerprint,
                                                old_fingerprint: None,
                                                raw_key,
                                                is_changed: false,
                                                site_index: Some(site_idx),
                                            });
                                            view.active_modal = ActiveModal::HostKeyVerify;
                                        }
                                        ConnectOutcome::HostKeyChanged {
                                            host,
                                            port,
                                            key_type,
                                            old_fingerprint,
                                            new_fingerprint,
                                            raw_key,
                                        } => {
                                            view.log_server(
                                                ServerLogKind::Error,
                                                format!(
                                                    "WARNING: SSH host key CHANGED for {}:{} ({})",
                                                    host, port, new_fingerprint
                                                ),
                                            );
                                            view.host_key_state = Some(HostKeyVerifyState {
                                                host,
                                                port,
                                                key_type,
                                                fingerprint: new_fingerprint,
                                                old_fingerprint: Some(old_fingerprint),
                                                raw_key,
                                                is_changed: true,
                                                site_index: Some(site_idx),
                                            });
                                            view.active_modal = ActiveModal::HostKeyVerify;
                                        }
                                        ConnectOutcome::Listed(Ok(entries)) => {
                                            view.log_server(ServerLogKind::Response, "230 Uživatel úspěšně přihlášen.".to_string());
                                            view.log_server(ServerLogKind::Command, format!("CWD {}", remote_dir));
                                            view.log_server(ServerLogKind::Response, format!("226 Přenos adresáře dokončen ({} položek)", entries.len()));
                                            view.sessions.push(RemoteSession {
                                                id: new_id,
                                                title: site_clone.host.clone(),
                                                protocol,
                                                host: site_clone.host.clone(),
                                                port: site_clone.port,
                                                username: site_clone.username.clone(),
                                                password: pwd,
                                                env_color: site_clone.env_color,
                                                current_path: remote_dir,
                                                entries,
                                                selected_index: 0,
                                                max_connections: site_clone.max_connections,
                                                proxy_jump: site_clone.proxy_jump.clone(),
                                                ssh_key_path: site_clone.ssh_key_path.clone(),
                                                s3_region: site_clone.s3_region.clone(),
                                                s3_bucket: site_clone.s3_bucket.clone(),
                                                s3_path_style: site_clone.s3_path_style,
                                            });
                                            view.active_session_idx = view.sessions.len() - 1;
                                            view.active_pane = ActivePane::Remote;
                                            view.active_modal = ActiveModal::None;
                                            view.active_site_field = SiteEditField::None;
                                            view.session_dropdown_open = false;
                                            view.site_error_message = None;
                                            view.trigger_remote_flash(site_clone.env_color, false, cx);
                                        }
                                        ConnectOutcome::Listed(Err(err)) => {
                                            view.log_server(ServerLogKind::Error, format!("Chyba připojení: {}", err));
                                            view.site_error_message = Some(err);
                                        }
                                    }
                                    cx.notify();
                                });
                                break;
                            }
                            Err(std::sync::mpsc::TryRecvError::Empty) => {
                                cx.background_executor().timer(std::time::Duration::from_millis(50)).await;
                            }
                            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                                let _ = this.update(&mut cx, |view, cx| {
                                    view.site_is_connecting = false;
                                    view.site_error_message = Some("Connection thread disconnected".to_string());
                                    cx.notify();
                                });
                                break;
                            }
                        }
                    }
                }
            }).detach();
        }
    }

}
