use std::path::PathBuf;
use gpui::{Context, ScrollStrategy};

use crate::model::{
    build_local_tree, calculate_local_dir_size, read_local_directory, sort_entries,
    ActivePane, FileEntry, ServerLogKind,
};
use crate::network::{calculate_remote_dir_size, list_remote_directory};

use super::RusterView;

impl RusterView {
    pub(crate) fn reload_local(&mut self) {
        self.local_entries = read_local_directory(&self.local_dir, self.show_hidden);
        self.local_tree = build_local_tree(&self.local_dir, self.show_hidden);
        sort_entries(
            &mut self.local_entries,
            self.local_sort_col,
            self.local_sort_asc,
        );
        if self.local_selected >= self.local_entries.len() {
            self.local_selected = self.local_entries.len().saturating_sub(1);
        }
        if !self.local_entries.iter().any(|e| e.selected) {
            if let Some(e) = self.local_entries.get_mut(self.local_selected) {
                if e.name != ".." {
                    e.selected = true;
                }
            }
        }
    }

    pub(crate) fn filtered_local_indices(&self) -> Vec<usize> {
        let q = if self.show_local_filter {
            self.local_filter_query.trim().to_lowercase()
        } else {
            String::new()
        };
        self.local_entries
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                q.is_empty() || e.name == ".." || e.name.to_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub(crate) fn filtered_remote_indices(&self) -> Vec<usize> {
        let q = if self.show_remote_filter {
            self.remote_filter_query.trim().to_lowercase()
        } else {
            String::new()
        };
        if self.sessions.is_empty() {
            self.right_entries
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    q.is_empty() || e.name == ".." || e.name.to_lowercase().contains(&q)
                })
                .map(|(i, _)| i)
                .collect()
        } else if let Some(session) = self.sessions.get(self.active_session_idx) {
            session
                .entries
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    q.is_empty() || e.name == ".." || e.name.to_lowercase().contains(&q)
                })
                .map(|(i, _)| i)
                .collect()
        } else {
            Vec::new()
        }
    }

    pub(crate) fn ensure_local_selection(&mut self) {
        let visible = self.filtered_local_indices();
        if visible.is_empty() {
            return;
        }
        if !visible.contains(&self.local_selected) {
            let first_non_parent = visible.iter().copied().find(|&idx| {
                self.local_entries.get(idx).map(|e| e.name != "..").unwrap_or(false)
            });
            self.local_selected = first_non_parent.unwrap_or(visible[0]);
        }
        for (i, e) in self.local_entries.iter_mut().enumerate() {
            e.selected = (i == self.local_selected) && e.name != "..";
        }
    }

    pub(crate) fn ensure_remote_selection(&mut self) {
        let visible = self.filtered_remote_indices();
        if visible.is_empty() {
            return;
        }
        if !visible.contains(&self.right_selected) {
            if self.sessions.is_empty() {
                let first_non_parent = visible.iter().copied().find(|&idx| {
                    self.right_entries.get(idx).map(|e| e.name != "..").unwrap_or(false)
                });
                self.right_selected = first_non_parent.unwrap_or(visible[0]);
            } else if let Some(session) = self.sessions.get(self.active_session_idx) {
                let first_non_parent = visible.iter().copied().find(|&idx| {
                    session.entries.get(idx).map(|e| e.name != "..").unwrap_or(false)
                });
                self.right_selected = first_non_parent.unwrap_or(visible[0]);
            }
        }
        if self.sessions.is_empty() {
            for (i, e) in self.right_entries.iter_mut().enumerate() {
                e.selected = (i == self.right_selected) && e.name != "..";
            }
        } else if let Some(session) = self.sessions.get_mut(self.active_session_idx) {
            for (i, e) in session.entries.iter_mut().enumerate() {
                e.selected = (i == self.right_selected) && e.name != "..";
            }
        }
    }

    pub(crate) fn reload_right(&mut self) {
        if self.sessions.is_empty() {
            self.right_entries = read_local_directory(&self.right_dir, self.show_hidden);
            self.right_tree = build_local_tree(&self.right_dir, self.show_hidden);
            sort_entries(
                &mut self.right_entries,
                self.remote_sort_col,
                self.remote_sort_asc,
            );
            if self.right_selected >= self.right_entries.len() {
                self.right_selected = self.right_entries.len().saturating_sub(1);
            }
            if !self.right_entries.iter().any(|e| e.selected) {
                if let Some(e) = self.right_entries.get_mut(self.right_selected) {
                    if e.name != ".." {
                        e.selected = true;
                    }
                }
            }
        } else if let Some(session) = self.sessions.get_mut(self.active_session_idx) {
            let path = session.current_path.clone();
            let show_hidden = self.show_hidden;
            if let Ok(real_entries) = list_remote_directory(
                session.protocol,
                &session.host,
                session.port,
                &session.username,
                session.password.as_deref(),
                &path,
                show_hidden,
            ) {
                session.entries = real_entries;
                sort_entries(
                    &mut session.entries,
                    self.remote_sort_col,
                    self.remote_sort_asc,
                );
                if !session.entries.iter().any(|e| e.selected) {
                    if let Some(e) = session.entries.get_mut(session.selected_index) {
                        if e.name != ".." {
                            e.selected = true;
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn navigate_local(&mut self, path: PathBuf) {
        let expanded = if path.to_string_lossy().starts_with('~') {
            if let Ok(home) = std::env::var("HOME") {
                let s = path.to_string_lossy();
                let sub = s.trim_start_matches('~').trim_start_matches('/');
                PathBuf::from(home).join(sub)
            } else {
                path
            }
        } else {
            path
        };
        if (expanded.exists() && expanded.is_dir()) || crate::archive::is_valid_archive_path(&expanded) {
            self.local_dir = expanded;
            self.local_selected = 0;
            self.reload_local();
            self.local_scroll.scroll_to_item(0, ScrollStrategy::Top);
            self.persist_app_state();
        }
    }

    pub(crate) fn navigate_right_local(&mut self, path: PathBuf) {
        let expanded = if path.to_string_lossy().starts_with('~') {
            if let Ok(home) = std::env::var("HOME") {
                let s = path.to_string_lossy();
                let sub = s.trim_start_matches('~').trim_start_matches('/');
                PathBuf::from(home).join(sub)
            } else {
                path
            }
        } else {
            path
        };
        if (expanded.exists() && expanded.is_dir()) || crate::archive::is_valid_archive_path(&expanded) {
            self.right_dir = expanded;
            self.right_selected = 0;
            self.reload_right();
            self.remote_scroll.scroll_to_item(0, ScrollStrategy::Top);
            self.persist_app_state();
        }
    }


    pub(crate) fn add_favorite_path(&mut self, path: PathBuf) {
        if !self.favorite_paths.contains(&path) {
            self.favorite_paths.push(path);
            let _ = crate::config::save_favorite_paths(&self.favorite_paths);
        }
    }

    pub(crate) fn remove_favorite_path_by_value(&mut self, path: &std::path::Path) {
        self.favorite_paths.retain(|p| p != path);
        let _ = crate::config::save_favorite_paths(&self.favorite_paths);
    }


    pub(crate) fn navigate_remote(&mut self, path: String) {
        if self.sessions.is_empty() {
            self.navigate_right_local(PathBuf::from(path));
            return;
        }
        self.log_server(ServerLogKind::Command, format!("CWD {}", path));
        self.log_server(ServerLogKind::Command, "PASV".to_string());
        self.log_server(ServerLogKind::Command, "LIST".to_string());

        let show_hidden = self.show_hidden;
        let session_info = self.sessions.get(self.active_session_idx).map(|s| {
            (s.protocol, s.host.clone(), s.port, s.username.clone(), s.password.clone())
        });

        if let Some((proto, host, port, user, pwd)) = session_info {
            match list_remote_directory(
                proto,
                &host,
                port,
                &user,
                pwd.as_deref(),
                &path,
                show_hidden,
            ) {
                Ok(real_entries) => {
                    self.log_server(ServerLogKind::Response, format!("226 Přenos adresáře dokončen ({} položek)", real_entries.len()));
                    if let Some(session) = self.sessions.get_mut(self.active_session_idx) {
                        session.current_path = path;
                        session.entries = real_entries;
                        sort_entries(
                            &mut session.entries,
                            self.remote_sort_col,
                            self.remote_sort_asc,
                        );
                        session.selected_index = 0;
                    }
                    self.remote_scroll.scroll_to_item(0, ScrollStrategy::Top);
                    self.remote_error_banner = None;
                }
                Err(err) => {
                    self.log_server(ServerLogKind::Error, format!("Chyba při načítání složky: {}", err));
                    self.remote_error_banner = Some(format!("Nelze otevřít složku {}: {}", path, err));
                }
            }
        }
    }

    pub(crate) fn move_selection(&mut self, delta: isize) {
        match self.active_pane {
            ActivePane::Local => {
                self.shift_anchor_local = None;
                for e in &mut self.local_entries {
                    e.selected = false;
                }
                let visible = self.filtered_local_indices();
                if visible.is_empty() {
                    return;
                }
                let current_pos = visible.iter().position(|&idx| idx == self.local_selected);
                let next_pos = match current_pos {
                    Some(pos) => (pos as isize + delta).clamp(0, visible.len() as isize - 1) as usize,
                    None => if delta > 0 { 0 } else { visible.len() - 1 },
                };
                let next_idx = visible[next_pos];
                self.local_selected = next_idx;
                if let Some(e) = self.local_entries.get_mut(next_idx) {
                    if e.name != ".." {
                        e.selected = true;
                    }
                }
                self.local_scroll.scroll_to_item(next_pos, ScrollStrategy::Top);
            }
            ActivePane::Remote => {
                self.shift_anchor_remote = None;
                let visible = self.filtered_remote_indices();
                if visible.is_empty() {
                    return;
                }
                if self.sessions.is_empty() {
                    for e in &mut self.right_entries {
                        e.selected = false;
                    }
                    let current_pos = visible.iter().position(|&idx| idx == self.right_selected);
                    let next_pos = match current_pos {
                        Some(pos) => (pos as isize + delta).clamp(0, visible.len() as isize - 1) as usize,
                        None => if delta > 0 { 0 } else { visible.len() - 1 },
                    };
                    let next_idx = visible[next_pos];
                    self.right_selected = next_idx;
                    if let Some(e) = self.right_entries.get_mut(next_idx) {
                        if e.name != ".." {
                            e.selected = true;
                        }
                    }
                    self.remote_scroll.scroll_to_item(next_pos, ScrollStrategy::Top);
                } else if let Some(s) = self.sessions.get_mut(self.active_session_idx) {
                    for e in &mut s.entries {
                        e.selected = false;
                    }
                    let current_pos = visible.iter().position(|&idx| idx == s.selected_index);
                    let next_pos = match current_pos {
                        Some(pos) => (pos as isize + delta).clamp(0, visible.len() as isize - 1) as usize,
                        None => if delta > 0 { 0 } else { visible.len() - 1 },
                    };
                    let next_idx = visible[next_pos];
                    s.selected_index = next_idx;
                    if let Some(e) = s.entries.get_mut(next_idx) {
                        if e.name != ".." {
                            e.selected = true;
                        }
                    }
                    self.remote_scroll.scroll_to_item(next_pos, ScrollStrategy::Top);
                }
            }
        }
    }

    pub(crate) fn toggle_space_mark(&mut self, direction: isize, cx: &mut Context<Self>) {
        match self.active_pane {
            ActivePane::Local => {
                let idx = self.local_selected;
                if let Some(entry) = self.local_entries.get_mut(idx) {
                    if entry.name != ".." {
                        entry.space_marked = !entry.space_marked;
                        if entry.is_dir && entry.space_marked {
                            entry.calculating_size = true;
                            entry.calculated_dir_size = None;
                            let path = PathBuf::from(&entry.path);
                            let target_path = entry.path.clone();
                            let (tx, rx) = std::sync::mpsc::channel::<u64>();
                            std::thread::spawn(move || {
                                let size = calculate_local_dir_size(&path);
                                let _ = tx.send(size);
                            });
                            cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                                let mut cx = cx.clone();
                                async move {
                                    loop {
                                        match rx.try_recv() {
                                            Ok(size) => {
                                                let _ = this.update(&mut cx, |view, cx| {
                                                    if let Some(e) = view.local_entries.iter_mut().find(|e| e.path == target_path) {
                                                        e.calculating_size = false;
                                                        if e.space_marked {
                                                            e.calculated_dir_size = Some(size);
                                                        }
                                                    }
                                                    cx.notify();
                                                });
                                                break;
                                            }
                                            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                                                let _ = this.update(&mut cx, |view, cx| {
                                                    if let Some(e) = view.local_entries.iter_mut().find(|e| e.path == target_path) {
                                                        e.calculating_size = false;
                                                    }
                                                    cx.notify();
                                                });
                                                break;
                                            }
                                            Err(std::sync::mpsc::TryRecvError::Empty) => {}
                                        }
                                        cx.background_executor().timer(std::time::Duration::from_millis(60)).await;
                                    }
                                }
                            }).detach();
                        } else if entry.is_dir && !entry.space_marked {
                            entry.calculating_size = false;
                            entry.calculated_dir_size = None;
                        }
                    }
                }
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    let idx = self.right_selected;
                    if let Some(entry) = self.right_entries.get_mut(idx) {
                        if entry.name != ".." {
                            entry.space_marked = !entry.space_marked;
                            if entry.is_dir && entry.space_marked {
                                entry.calculating_size = true;
                                entry.calculated_dir_size = None;
                                let path = PathBuf::from(&entry.path);
                                let target_path = entry.path.clone();
                                let (tx, rx) = std::sync::mpsc::channel::<u64>();
                                std::thread::spawn(move || {
                                    let size = calculate_local_dir_size(&path);
                                    let _ = tx.send(size);
                                });
                                cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                                    let mut cx = cx.clone();
                                    async move {
                                        loop {
                                            match rx.try_recv() {
                                                Ok(size) => {
                                                    let _ = this.update(&mut cx, |view, cx| {
                                                        if let Some(e) = view.right_entries.iter_mut().find(|e| e.path == target_path) {
                                                            e.calculating_size = false;
                                                            if e.space_marked {
                                                                e.calculated_dir_size = Some(size);
                                                            }
                                                        }
                                                        cx.notify();
                                                    });
                                                    break;
                                                }
                                                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                                                    let _ = this.update(&mut cx, |view, cx| {
                                                        if let Some(e) = view.right_entries.iter_mut().find(|e| e.path == target_path) {
                                                            e.calculating_size = false;
                                                        }
                                                        cx.notify();
                                                    });
                                                    break;
                                                }
                                                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                                            }
                                            cx.background_executor().timer(std::time::Duration::from_millis(60)).await;
                                        }
                                    }
                                }).detach();
                            } else if entry.is_dir && !entry.space_marked {
                                entry.calculating_size = false;
                                entry.calculated_dir_size = None;
                            }
                        }
                    }
                } else if let Some(s) = self.sessions.get_mut(self.active_session_idx) {
                    let idx = s.selected_index;
                    let session_idx = self.active_session_idx;
                    let proto = s.protocol;
                    let host = s.host.clone();
                    let port = s.port;
                    let user = s.username.clone();
                    let pass = s.password.clone();
                    if let Some(entry) = s.entries.get_mut(idx) {
                        if entry.name != ".." {
                            entry.space_marked = !entry.space_marked;
                            if entry.is_dir && entry.space_marked {
                                entry.calculating_size = true;
                                entry.calculated_dir_size = None;
                                let target_path = entry.path.clone();
                                let (tx, rx) = std::sync::mpsc::channel::<Option<u64>>();
                                let p = target_path.clone();
                                std::thread::spawn(move || {
                                    let res = calculate_remote_dir_size(
                                        proto,
                                        &host,
                                        port,
                                        &user,
                                        pass.as_deref(),
                                        &p,
                                    ).ok();
                                    let _ = tx.send(res);
                                });
                                cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                                    let mut cx = cx.clone();
                                    async move {
                                        loop {
                                            match rx.try_recv() {
                                                Ok(maybe_size) => {
                                                    let _ = this.update(&mut cx, |view, cx| {
                                                        if let Some(session) = view.sessions.get_mut(session_idx) {
                                                            if let Some(e) = session.entries.iter_mut().find(|e| e.path == target_path) {
                                                                e.calculating_size = false;
                                                                if e.space_marked {
                                                                    e.calculated_dir_size = maybe_size;
                                                                }
                                                            }
                                                        }
                                                        cx.notify();
                                                    });
                                                    break;
                                                }
                                                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                                                    let _ = this.update(&mut cx, |view, cx| {
                                                        if let Some(session) = view.sessions.get_mut(session_idx) {
                                                            if let Some(e) = session.entries.iter_mut().find(|e| e.path == target_path) {
                                                                e.calculating_size = false;
                                                            }
                                                        }
                                                        cx.notify();
                                                    });
                                                    break;
                                                }
                                                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                                            }
                                            cx.background_executor().timer(std::time::Duration::from_millis(60)).await;
                                        }
                                    }
                                }).detach();
                            } else if entry.is_dir && !entry.space_marked {
                                entry.calculating_size = false;
                                entry.calculated_dir_size = None;
                            }
                        }
                    }
                }
            }
        }
        self.move_selection(direction);
    }

    pub(crate) fn select_range_keyboard(&mut self, direction: isize) {
        match self.active_pane {
            ActivePane::Local => {
                let visible = self.filtered_local_indices();
                if let Some(next_pos) = apply_shift_range_step(
                    &mut self.local_entries,
                    &visible,
                    &mut self.local_selected,
                    &mut self.shift_anchor_local,
                    direction,
                ) {
                    self.local_scroll.scroll_to_item(next_pos, ScrollStrategy::Top);
                }
            }
            ActivePane::Remote => {
                self.shift_anchor_remote = None;
                let visible = self.filtered_remote_indices();
                if self.sessions.is_empty() {
                    if let Some(next_pos) = apply_shift_range_step(
                        &mut self.right_entries,
                        &visible,
                        &mut self.right_selected,
                        &mut self.shift_anchor_remote,
                        direction,
                    ) {
                        self.remote_scroll.scroll_to_item(next_pos, ScrollStrategy::Top);
                    }
                } else if let Some(s) = self.sessions.get_mut(self.active_session_idx) {
                    if let Some(next_pos) = apply_shift_range_step(
                        &mut s.entries,
                        &visible,
                        &mut s.selected_index,
                        &mut self.shift_anchor_remote,
                        direction,
                    ) {
                        self.remote_scroll.scroll_to_item(next_pos, ScrollStrategy::Top);
                    }
                }
            }
        }
    }

    pub(crate) fn select_range_local(&mut self, target_idx: usize) {
        let anchor = *self.shift_anchor_local.get_or_insert(self.local_selected);
        let start = anchor.min(target_idx);
        let end = anchor.max(target_idx);
        for (i, e) in self.local_entries.iter_mut().enumerate() {
            if i >= start && i <= end && e.name != ".." {
                e.selected = true;
            } else {
                e.selected = false;
            }
        }
        self.local_selected = target_idx;
    }

    pub(crate) fn select_range_remote(&mut self, target_idx: usize) {
        if self.sessions.is_empty() {
            let anchor = *self.shift_anchor_remote.get_or_insert(self.right_selected);
            let start = anchor.min(target_idx);
            let end = anchor.max(target_idx);
            for (i, e) in self.right_entries.iter_mut().enumerate() {
                if i >= start && i <= end && e.name != ".." {
                    e.selected = true;
                } else {
                    e.selected = false;
                }
            }
            self.right_selected = target_idx;
        } else if let Some(s) = self.sessions.get_mut(self.active_session_idx) {
            let start = s.selected_index.min(target_idx);
            let end = s.selected_index.max(target_idx);
            for (i, e) in s.entries.iter_mut().enumerate() {
                if i >= start && i <= end && e.name != ".." {
                    e.selected = true;
                } else {
                    e.selected = false;
                }
            }
            s.selected_index = target_idx;
        }
    }

    pub(crate) fn select_all_in_active_pane(&mut self) {
        match self.active_pane {
            ActivePane::Local => {
                for entry in &mut self.local_entries {
                    if entry.name != ".." {
                        entry.selected = true;
                    }
                }
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    for entry in &mut self.right_entries {
                        if entry.name != ".." {
                            entry.selected = true;
                        }
                    }
                } else if let Some(s) = self.sessions.get_mut(self.active_session_idx) {
                    for entry in &mut s.entries {
                        if entry.name != ".." {
                            entry.selected = true;
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn open_selected_item(&mut self, cx: &mut Context<Self>) {
        match self.active_pane {
            ActivePane::Local => {
                if let Some(entry) = self.local_entries.get(self.local_selected).cloned() {
                    let p = PathBuf::from(&entry.path);
                    if entry.is_dir {
                        self.navigate_local(p);
                    } else if crate::archive::is_archive_file(&entry.name) && p.is_file() {
                        self.navigate_local(p);
                    } else if let Some((archive_path, inner_path)) = crate::archive::split_archive_path(&p) {
                        if let Ok(temp_file) = crate::archive::extract_single_file_to_temp(&archive_path, &inner_path) {
                            cx.open_with_system(&temp_file);
                        }
                    } else {
                        cx.open_with_system(&p);
                    }
                }
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    if let Some(entry) = self.right_entries.get(self.right_selected).cloned() {
                        let p = PathBuf::from(&entry.path);
                        if entry.is_dir {
                            self.navigate_right_local(p);
                        } else if crate::archive::is_archive_file(&entry.name) && p.is_file() {
                            self.navigate_right_local(p);
                        } else if let Some((archive_path, inner_path)) = crate::archive::split_archive_path(&p) {
                            if let Ok(temp_file) = crate::archive::extract_single_file_to_temp(&archive_path, &inner_path) {
                                cx.open_with_system(&temp_file);
                            }
                        } else {
                            cx.open_with_system(&p);
                        }
                    }
                } else if let Some(s) = self.sessions.get(self.active_session_idx) {
                    if let Some(entry) = s.entries.get(s.selected_index).cloned() {
                        if entry.is_dir || entry.is_symlink {
                            self.navigate_remote(entry.path);
                        } else {
                            self.open_remote_file_for_editing(entry, None, cx);
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn open_selected_item_with_app(&mut self, cx: &mut Context<Self>) {
        enum OpenTarget {
            Local(PathBuf),
            Remote(FileEntry),
        }

        let target = match self.active_pane {
            ActivePane::Local => self
                .local_entries
                .get(self.local_selected)
                .map(|entry| OpenTarget::Local(PathBuf::from(&entry.path))),
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    self.right_entries
                        .get(self.right_selected)
                        .map(|entry| OpenTarget::Local(PathBuf::from(&entry.path)))
                } else {
                    self.sessions
                        .get(self.active_session_idx)
                        .and_then(|s| s.entries.get(s.selected_index))
                        .filter(|entry| !entry.is_dir)
                        .cloned()
                        .map(OpenTarget::Remote)
                }
            }
        };

        let Some(target) = target else {
            return;
        };

        // Run NSOpenPanel outside cx.listener() so App/RusterView borrows are released
        // before AppKit pumps a nested modal event loop.
        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(1))
                    .await;

                let Some(app_path) = Self::pick_application_prompt() else {
                    return;
                };

                match target {
                    OpenTarget::Local(p) => {
                        let _ = std::process::Command::new("open")
                            .arg("-a")
                            .arg(&app_path)
                            .arg(&p)
                            .spawn();
                    }
                    OpenTarget::Remote(entry) => {
                        let _ = this.update(&mut cx, |view, cx| {
                            view.open_remote_file_for_editing(entry, Some(app_path), cx);
                        });
                    }
                }
            }
        })
        .detach();
    }

    pub(crate) fn navigate_up(&mut self) {
        match self.active_pane {
            ActivePane::Local => {
                if let Some(parent) = self.local_dir.parent().map(|p| p.to_path_buf()) {
                    self.navigate_local(parent);
                }
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    if let Some(parent) = self.right_dir.parent().map(|p| p.to_path_buf()) {
                        self.navigate_right_local(parent);
                    }
                } else {
                    let parent = self
                        .sessions
                        .get(self.active_session_idx)
                        .and_then(|s| s.entries.first())
                        .filter(|e| e.name == "..")
                        .map(|e| e.path.clone());
                    if let Some(p) = parent {
                        self.navigate_remote(p);
                    }
                }
            }
        }
    }

    pub(crate) fn reveal_selected_in_finder(&self, cx: &mut Context<Self>) {
        let entry = match self.active_pane {
            ActivePane::Local => self.local_entries.get(self.local_selected),
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    self.right_entries.get(self.right_selected)
                } else {
                    None
                }
            }
        };
        if let Some(entry) = entry {
            cx.reveal_path(std::path::Path::new(&entry.path));
        } else {
            self.reveal_current_pane_in_finder(cx);
        }
    }

    pub(crate) fn reveal_current_pane_in_finder(&self, cx: &mut Context<Self>) {
        let dir = match self.active_pane {
            ActivePane::Local => Some(&self.local_dir),
            ActivePane::Remote if self.sessions.is_empty() => Some(&self.right_dir),
            _ => None,
        };
        if let Some(dir) = dir {
            cx.reveal_path(dir);
        }
    }

    pub(crate) fn refresh_active_pane(&mut self) {
        match self.active_pane {
            ActivePane::Local => self.reload_local(),
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    self.reload_right();
                } else if let Some(cur) = self
                    .sessions
                    .get(self.active_session_idx)
                    .map(|s| s.current_path.clone())
                {
                    self.navigate_remote(cur);
                }
            }
        }
    }

    pub(crate) fn open_selected_in_terminal(&self, _cx: &mut Context<Self>) {
        let target_dir: Option<PathBuf> = match self.active_pane {
            ActivePane::Local => {
                if let Some(entry) = self.local_entries.get(self.local_selected) {
                    let p = std::path::Path::new(&entry.path);
                    if entry.is_dir {
                        Some(p.to_path_buf())
                    } else {
                        p.parent().map(|p| p.to_path_buf()).or_else(|| Some(self.local_dir.clone()))
                    }
                } else {
                    Some(self.local_dir.clone())
                }
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    if let Some(entry) = self.right_entries.get(self.right_selected) {
                        let p = std::path::Path::new(&entry.path);
                        if entry.is_dir {
                            Some(p.to_path_buf())
                        } else {
                            p.parent().map(|p| p.to_path_buf()).or_else(|| Some(self.right_dir.clone()))
                        }
                    } else {
                        Some(self.right_dir.clone())
                    }
                } else {
                    None
                }
            }
        };

        if let Some(dir) = target_dir {
            #[cfg(target_os = "macos")]
            {
                let _ = std::process::Command::new("open")
                    .arg("-a")
                    .arg("Terminal")
                    .arg(&dir)
                    .spawn();
            }
            #[cfg(not(target_os = "macos"))]
            {
                let _ = std::process::Command::new("x-terminal-emulator")
                    .arg("--working-directory")
                    .arg(&dir)
                    .spawn();
            }
        }
    }

}

/// Extends or shrinks a Shift+Arrow selection range relative to `anchor`,
/// deselecting items when stepping back toward the anchor.
fn apply_shift_range_step(
    entries: &mut [FileEntry],
    visible: &[usize],
    selected: &mut usize,
    anchor: &mut Option<usize>,
    direction: isize,
) -> Option<usize> {
    if visible.is_empty() {
        return None;
    }
    let prev_idx = *selected;
    let current_pos = visible.iter().position(|&idx| idx == prev_idx);
    let anchor_idx = *anchor.get_or_insert(prev_idx);
    let anchor_pos = visible
        .iter()
        .position(|&idx| idx == anchor_idx)
        .unwrap_or_else(|| current_pos.unwrap_or(0));

    let next_pos = match current_pos {
        Some(pos) => (pos as isize + direction).clamp(0, visible.len() as isize - 1) as usize,
        None => {
            if direction > 0 {
                0
            } else {
                visible.len() - 1
            }
        }
    };
    let next_idx = visible[next_pos];

    if let Some(prev_pos) = current_pos {
        let prev_dist = prev_pos.abs_diff(anchor_pos);
        let next_dist = next_pos.abs_diff(anchor_pos);
        if next_dist < prev_dist {
            if let Some(e) = entries.get_mut(prev_idx) {
                e.selected = false;
            }
        } else {
            if let Some(e) = entries.get_mut(prev_idx) {
                if e.name != ".." {
                    e.selected = true;
                }
            }
        }
    }

    if let Some(e) = entries.get_mut(next_idx) {
        if e.name != ".." {
            e.selected = true;
        }
    }

    *selected = next_idx;
    Some(next_pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_entry(name: &str) -> FileEntry {
        FileEntry {
            name: name.to_string(),
            path: format!("/tmp/{}", name),
            is_dir: false,
            is_symlink: false,
            symlink_target: None,
            size: 0,
            modified: String::new(),
            modified_ts: 0,
            created: None,
            permissions_str: String::new(),
            octal_mode: 0,
            owner: String::new(),
            selected: false,
            space_marked: false,
            calculating_size: false,
            calculated_dir_size: None,
        }
    }

    #[test]
    fn test_shift_range_step_selects_and_deselects_on_reverse() {
        let mut entries = vec![
            make_entry(".."),
            make_entry("a"),
            make_entry("b"),
            make_entry("c"),
            make_entry("d"),
        ];
        let visible = vec![0, 1, 2, 3, 4];
        let mut selected = 1;
        let mut anchor = None;
        entries[1].selected = true;

        // Shift+Down twice: selects 1, 2, 3
        apply_shift_range_step(&mut entries, &visible, &mut selected, &mut anchor, 1);
        apply_shift_range_step(&mut entries, &visible, &mut selected, &mut anchor, 1);
        assert_eq!(selected, 3);
        assert!(entries[1].selected && entries[2].selected && entries[3].selected);

        // Shift+Up once: moves back to 2 and deselects 3
        apply_shift_range_step(&mut entries, &visible, &mut selected, &mut anchor, -1);
        assert_eq!(selected, 2);
        assert!(entries[1].selected && entries[2].selected && !entries[3].selected);

        // Shift+Up once more: moves back to anchor 1 and deselects 2
        apply_shift_range_step(&mut entries, &visible, &mut selected, &mut anchor, -1);
        assert_eq!(selected, 1);
        assert!(entries[1].selected && !entries[2].selected && !entries[3].selected);
    }
}

