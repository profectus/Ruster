use std::path::PathBuf;
use gpui::{Context, ScrollStrategy};

use crate::model::{
    apply_local_chmod, create_local_folder, delete_local_item, rename_local_item, sort_entries,
    ActiveModal, ActivePane, FileEntry, Protocol, ServerLogKind,
};
use crate::network::{
    list_remote_directory, remote_chmod, remote_delete, remote_mkdir, remote_rename,
};

use super::RusterView;

impl RusterView {
    pub(crate) fn open_new_folder_modal(&mut self) {
        self.modal_input_text.clear();
        self.modal_cursor_pos = 0;
        self.active_modal = ActiveModal::NewFolder;
    }

    pub(crate) fn confirm_new_folder(&mut self) {
        let name = self.modal_input_text.trim().to_string();
        if name.is_empty() {
            return;
        }
        match self.active_pane {
            ActivePane::Local => {
                if create_local_folder(&self.local_dir, &name).is_ok() {
                    self.reload_local();
                    if let Some(pos) = self.local_entries.iter().position(|e| e.name == name) {
                        self.local_selected = pos;
                        self.local_scroll.scroll_to_item(pos, ScrollStrategy::Top);
                    }
                }
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    if create_local_folder(&self.right_dir, &name).is_ok() {
                        self.reload_right();
                        if let Some(pos) = self.right_entries.iter().position(|e| e.name == name) {
                            self.right_selected = pos;
                            self.remote_scroll.scroll_to_item(pos, ScrollStrategy::Top);
                        }
                    }
                } else if let Some(session) = self.sessions.get_mut(self.active_session_idx) {
                    let full_path =
                        format!("{}/{}", session.current_path.trim_end_matches('/'), name);
                    let _ = remote_mkdir(
                        session.protocol,
                        &session.host,
                        session.port,
                        &session.username,
                        session.password.as_deref(),
                        &full_path,
                    );
                    self.reload_right();
                }
            }
        }
        self.active_modal = ActiveModal::None;
    }

    pub(crate) fn set_compress_format(&mut self, fmt: crate::archive::ArchiveFormat) {
        self.compress_format = fmt;
        let s = self.modal_input_text.trim();
        let base = if s.to_lowercase().ends_with(".tar.gz") {
            &s[..s.len() - 7]
        } else if let Some((b, _)) = s.rsplit_once('.') {
            b
        } else {
            s
        };
        if !base.is_empty() {
            self.modal_input_text = format!("{}.{}", base, fmt.extension());
            self.modal_cursor_pos = self.modal_input_text.chars().count();
        }
    }

    pub(crate) fn open_compress_modal(&mut self) {
        let (items, default_base) = match self.active_pane {
            ActivePane::Local => {
                let marked: Vec<FileEntry> = self
                    .local_entries
                    .iter()
                    .filter(|e| e.is_any_selected() && e.name != "..")
                    .cloned()
                    .collect();
                if marked.is_empty() {
                    let sel = self.local_entries.get(self.local_selected).filter(|e| e.name != "..").cloned();
                    let name = sel.as_ref().map(|e| e.name.clone()).unwrap_or_else(|| "archive".to_string());
                    (sel.into_iter().collect(), name)
                } else {
                    let name = if marked.len() == 1 {
                        marked[0].name.clone()
                    } else {
                        self.local_dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "archive".to_string())
                    };
                    (marked, name)
                }
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    let marked: Vec<FileEntry> = self
                        .right_entries
                        .iter()
                        .filter(|e| e.is_any_selected() && e.name != "..")
                        .cloned()
                        .collect();
                    if marked.is_empty() {
                        let sel = self.right_entries.get(self.right_selected).filter(|e| e.name != "..").cloned();
                        let name = sel.as_ref().map(|e| e.name.clone()).unwrap_or_else(|| "archive".to_string());
                        (sel.into_iter().collect(), name)
                    } else {
                        let name = if marked.len() == 1 {
                            marked[0].name.clone()
                        } else {
                            self.right_dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "archive".to_string())
                        };
                        (marked, name)
                    }
                } else if let Some(session) = self.sessions.get(self.active_session_idx) {
                    let marked: Vec<FileEntry> = session
                        .entries
                        .iter()
                        .filter(|e| e.is_any_selected() && e.name != "..")
                        .cloned()
                        .collect();
                    if marked.is_empty() {
                        let sel = session.entries.get(session.selected_index).filter(|e| e.name != "..").cloned();
                        let name = sel.as_ref().map(|e| e.name.clone()).unwrap_or_else(|| "archive".to_string());
                        (sel.into_iter().collect(), name)
                    } else {
                        let name = if marked.len() == 1 {
                            marked[0].name.clone()
                        } else {
                            "archive".to_string()
                        };
                        (marked, name)
                    }
                } else {
                    (Vec::new(), "archive".to_string())
                }
            }
        };

        if items.is_empty() {
            return;
        }

        let clean_base = default_base.trim_end_matches('/').to_string();
        self.modal_input_text = format!("{}.{}", clean_base, self.compress_format.extension());
        self.modal_cursor_pos = clean_base.chars().count();
        self.modal_sub_field = 0;
        self.archive_password_input.clear();
        self.archive_password_cursor_pos = 0;
        self.archive_password_visible = false;
        self.active_modal = ActiveModal::Compress;
    }

    pub(crate) fn confirm_compress(&mut self, cx: &mut Context<Self>) {
        let archive_name = self.modal_input_text.trim().to_string();
        if archive_name.is_empty() {
            return;
        }
        let pass = if self.archive_password_input.trim().is_empty() {
            None
        } else {
            Some(self.archive_password_input.trim().to_string())
        };
        self.active_modal = ActiveModal::None;
        cx.notify();

        let format = self.compress_format;
        match self.active_pane {
            ActivePane::Local => {
                let items: Vec<FileEntry> = {
                    let marked: Vec<FileEntry> = self
                        .local_entries
                        .iter()
                        .filter(|e| e.is_any_selected() && e.name != "..")
                        .cloned()
                        .collect();
                    if marked.is_empty() {
                        self.local_entries.get(self.local_selected).filter(|e| e.name != "..").cloned().into_iter().collect()
                    } else {
                        marked
                    }
                };
                if items.is_empty() { return; }
                let sources: Vec<PathBuf> = items.iter().map(|e| PathBuf::from(&e.path)).collect();
                let target = if archive_name.starts_with('/') {
                    PathBuf::from(archive_name)
                } else {
                    self.local_dir.join(archive_name)
                };

                let pass_local = pass.clone();
                cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        let _ = std::thread::spawn(move || {
                            crate::archive::compress_local(&sources, &target, format, pass_local.as_deref())
                        }).join();
                        let _ = this.update(&mut cx, |view, _| {
                            view.reload_local();
                        });
                    }
                }).detach();
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    let items: Vec<FileEntry> = {
                        let marked: Vec<FileEntry> = self
                            .right_entries
                            .iter()
                            .filter(|e| e.is_any_selected() && e.name != "..")
                            .cloned()
                            .collect();
                        if marked.is_empty() {
                            self.right_entries.get(self.right_selected).filter(|e| e.name != "..").cloned().into_iter().collect()
                        } else {
                            marked
                        }
                    };
                    if items.is_empty() { return; }
                    let sources: Vec<PathBuf> = items.iter().map(|e| PathBuf::from(&e.path)).collect();
                    let target = if archive_name.starts_with('/') {
                        PathBuf::from(archive_name)
                    } else {
                        self.right_dir.join(archive_name)
                    };

                    let pass_local = pass.clone();
                    cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                        let mut cx = cx.clone();
                        async move {
                            let _ = std::thread::spawn(move || {
                                crate::archive::compress_local(&sources, &target, format, pass_local.as_deref())
                            }).join();
                            let _ = this.update(&mut cx, |view, _| {
                                view.reload_right();
                            });
                        }
                    }).detach();
                } else if let Some(session) = self.sessions.get(self.active_session_idx) {
                    if matches!(session.protocol, Protocol::Sftp | Protocol::Scp) {
                        let items: Vec<FileEntry> = {
                            let marked: Vec<FileEntry> = session
                                .entries
                                .iter()
                                .filter(|e| e.is_any_selected() && e.name != "..")
                                .cloned()
                                .collect();
                            if marked.is_empty() {
                                session.entries.get(session.selected_index).filter(|e| e.name != "..").cloned().into_iter().collect()
                            } else {
                                marked
                            }
                        };
                        if items.is_empty() { return; }
                        let host = session.host.clone();
                        let port = session.port;
                        let username = session.username.clone();
                        let current_path = session.current_path.clone();
                        let file_args: Vec<String> = items.iter().map(|e| format!("\"{}\"", e.name)).collect();
                        let remote_cmd = match format {
                            crate::archive::ArchiveFormat::Zip => {
                                if let Some(p) = &pass {
                                    format!("cd \"{}\" && zip -P \"{}\" -r \"{}\" {}", current_path, p, archive_name, file_args.join(" "))
                                } else {
                                    format!("cd \"{}\" && zip -r \"{}\" {}", current_path, archive_name, file_args.join(" "))
                                }
                            }
                            crate::archive::ArchiveFormat::TarGz => {
                                format!("cd \"{}\" && tar -czf \"{}\" {}", current_path, archive_name, file_args.join(" "))
                            }
                            crate::archive::ArchiveFormat::SevenZip => {
                                if let Some(p) = &pass {
                                    format!("cd \"{}\" && 7z a -p\"{}\" \"{}\" {}", current_path, p, archive_name, file_args.join(" "))
                                } else {
                                    format!("cd \"{}\" && 7z a \"{}\" {}", current_path, archive_name, file_args.join(" "))
                                }
                            }
                        };

                        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                            let mut cx = cx.clone();
                            async move {
                                let _ = std::thread::spawn(move || {
                                    crate::network::run_remote_ssh_cmd(&host, port, &username, &remote_cmd)
                                }).join();
                                let _ = this.update(&mut cx, |view, _| {
                                    view.navigate_remote(current_path);
                                });
                            }
                        }).detach();
                    }
                }
            }
        }
    }

    pub(crate) fn open_extract_modal(&mut self) {
        let entry = match self.active_pane {
            ActivePane::Local => {
                self.local_entries.get(self.local_selected).filter(|e| e.name != "..").cloned()
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    self.right_entries.get(self.right_selected).filter(|e| e.name != "..").cloned()
                } else if let Some(s) = self.sessions.get(self.active_session_idx) {
                    s.entries.get(s.selected_index).filter(|e| e.name != "..").cloned()
                } else {
                    None
                }
            }
        };

        let Some(entry) = entry else { return; };
        if !crate::archive::is_archive_file(&entry.name) {
            return;
        }

        let default_target = match self.active_pane {
            ActivePane::Local => self.local_dir.to_string_lossy().to_string(),
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    self.right_dir.to_string_lossy().to_string()
                } else if let Some(s) = self.sessions.get(self.active_session_idx) {
                    s.current_path.clone()
                } else {
                    "/".to_string()
                }
            }
        };

        self.modal_input_text = default_target;
        self.modal_cursor_pos = self.modal_input_text.chars().count();
        self.modal_sub_field = 0;
        self.archive_password_input.clear();
        self.archive_password_cursor_pos = 0;
        self.archive_password_visible = false;
        self.active_modal = ActiveModal::Extract;
    }

    pub(crate) fn confirm_extract(&mut self, cx: &mut Context<Self>) {
        let dest_str = self.modal_input_text.trim().to_string();
        if dest_str.is_empty() {
            return;
        }
        let pass = if self.archive_password_input.trim().is_empty() {
            None
        } else {
            Some(self.archive_password_input.trim().to_string())
        };
        self.active_modal = ActiveModal::None;
        cx.notify();

        match self.active_pane {
            ActivePane::Local => {
                let entry = self.local_entries.get(self.local_selected).filter(|e| e.name != "..").cloned();
                let Some(entry) = entry else { return; };
                let src_archive = PathBuf::from(&entry.path);
                let dest = PathBuf::from(&dest_str);

                let pass_local = pass.clone();
                cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        let _ = std::thread::spawn(move || {
                            crate::archive::extract_local_with_password(&src_archive, &dest, pass_local.as_deref())
                        }).join();
                        let _ = this.update(&mut cx, |view, _| {
                            view.reload_local();
                        });
                    }
                }).detach();
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    let entry = self.right_entries.get(self.right_selected).filter(|e| e.name != "..").cloned();
                    let Some(entry) = entry else { return; };
                    let src_archive = PathBuf::from(&entry.path);
                    let dest = PathBuf::from(&dest_str);

                    let pass_local = pass.clone();
                    cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                        let mut cx = cx.clone();
                        async move {
                            let _ = std::thread::spawn(move || {
                                crate::archive::extract_local_with_password(&src_archive, &dest, pass_local.as_deref())
                            }).join();
                            let _ = this.update(&mut cx, |view, _| {
                                view.reload_right();
                            });
                        }
                    }).detach();
                } else if let Some(session) = self.sessions.get(self.active_session_idx) {
                    if matches!(session.protocol, Protocol::Sftp | Protocol::Scp) {
                        let entry = session.entries.get(session.selected_index).filter(|e| e.name != "..").cloned();
                        let Some(entry) = entry else { return; };
                        let host = session.host.clone();
                        let port = session.port;
                        let username = session.username.clone();
                        let current_path = session.current_path.clone();

                        let lower = entry.name.to_lowercase();
                        let remote_cmd = if lower.ends_with(".zip") {
                            if let Some(p) = &pass {
                                format!("cd \"{}\" && unzip -q -o -P \"{}\" \"{}\" -d \"{}\"", current_path, p, entry.name, dest_str)
                            } else {
                                format!("cd \"{}\" && unzip -q -o \"{}\" -d \"{}\"", current_path, entry.name, dest_str)
                            }
                        } else if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
                            format!("cd \"{}\" && mkdir -p \"{}\" && tar -xzf \"{}\" -C \"{}\"", current_path, dest_str, entry.name, dest_str)
                        } else if lower.ends_with(".tar") {
                            format!("cd \"{}\" && mkdir -p \"{}\" && tar -xf \"{}\" -C \"{}\"", current_path, dest_str, entry.name, dest_str)
                        } else if lower.ends_with(".7z") {
                            if let Some(p) = &pass {
                                format!("cd \"{}\" && 7z x -y -p\"{}\" \"{}\" -o\"{}\"", current_path, p, entry.name, dest_str)
                            } else {
                                format!("cd \"{}\" && 7z x -y \"{}\" -o\"{}\"", current_path, entry.name, dest_str)
                            }
                        } else if lower.ends_with(".rar") {
                            if let Some(p) = &pass {
                                format!("cd \"{}\" && mkdir -p \"{}\" && unrar x -o+ -p\"{}\" \"{}\" \"{}/\"", current_path, dest_str, p, entry.name, dest_str)
                            } else {
                                format!("cd \"{}\" && mkdir -p \"{}\" && unrar x -o+ \"{}\" \"{}/\"", current_path, dest_str, entry.name, dest_str)
                            }
                        } else if lower.ends_with(".gz") {
                            format!("cd \"{}\" && gunzip -k \"{}\"", current_path, entry.name)
                        } else {
                            return;
                        };

                        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                            let mut cx = cx.clone();
                            async move {
                                let _ = std::thread::spawn(move || {
                                    crate::network::run_remote_ssh_cmd(&host, port, &username, &remote_cmd)
                                }).join();
                                let _ = this.update(&mut cx, |view, _| {
                                    view.navigate_remote(current_path);
                                });
                            }
                        }).detach();
                    }
                }
            }
        }
    }

    pub(crate) fn open_rename_modal(&mut self) {
        let current_name = match self.active_pane {
            ActivePane::Local => self
                .local_entries
                .get(self.local_selected)
                .map(|e| e.name.clone()),
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    self.right_entries
                        .get(self.right_selected)
                        .map(|e| e.name.clone())
                } else {
                    self.sessions
                        .get(self.active_session_idx)
                        .and_then(|s| s.entries.get(s.selected_index))
                        .map(|e| e.name.clone())
                }
            }
        };
        if let Some(name) = current_name {
            if name != ".." {
                self.modal_input_text = name;
                self.modal_cursor_pos = self.modal_input_text.chars().count();
                self.active_modal = ActiveModal::Rename;
            }
        }
    }

    pub(crate) fn confirm_rename(&mut self) {
        let new_name = self.modal_input_text.trim().to_string();
        if new_name.is_empty() {
            return;
        }
        match self.active_pane {
            ActivePane::Local => {
                if let Some(entry) = self.local_entries.get(self.local_selected).cloned() {
                    if entry.name != ".."
                        && rename_local_item(&self.local_dir, &entry.name, &new_name).is_ok()
                    {
                        self.reload_local();
                        if let Some(pos) =
                            self.local_entries.iter().position(|e| e.name == new_name)
                        {
                            self.local_selected = pos;
                        }
                    }
                }
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    if let Some(entry) = self.right_entries.get(self.right_selected).cloned() {
                        if entry.name != ".."
                            && rename_local_item(&self.right_dir, &entry.name, &new_name).is_ok()
                        {
                            self.reload_right();
                            if let Some(pos) =
                                self.right_entries.iter().position(|e| e.name == new_name)
                            {
                                self.right_selected = pos;
                            }
                        }
                    }
                } else if let Some(session) = self.sessions.get_mut(self.active_session_idx) {
                    let cur_dir = session.current_path.trim_end_matches('/').to_string();
                    let proto = session.protocol;
                    let host = session.host.clone();
                    let port = session.port;
                    let user = session.username.clone();
                    let pwd = session.password.clone();
                    if let Some(entry) = session.entries.get_mut(session.selected_index) {
                        if entry.name != ".." {
                            let new_path = format!("{}/{}", cur_dir, new_name);
                            let _ = remote_rename(proto, &host, port, &user, pwd.as_deref(), &entry.path, &new_path);
                            self.reload_right();
                        }
                    }
                }
            }
        }
        self.active_modal = ActiveModal::None;
    }

    pub(crate) fn open_multirename_modal(&mut self) {
        let items: Vec<FileEntry> = match self.active_pane {
            ActivePane::Local => {
                let marked: Vec<FileEntry> = self
                    .local_entries
                    .iter()
                    .filter(|e| e.is_any_selected() && e.name != "..")
                    .cloned()
                    .collect();
                if marked.is_empty() {
                    self.local_entries.get(self.local_selected).filter(|e| e.name != "..").cloned().into_iter().collect()
                } else {
                    marked
                }
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    let marked: Vec<FileEntry> = self
                        .right_entries
                        .iter()
                        .filter(|e| e.is_any_selected() && e.name != "..")
                        .cloned()
                        .collect();
                    if marked.is_empty() {
                        self.right_entries.get(self.right_selected).filter(|e| e.name != "..").cloned().into_iter().collect()
                    } else {
                        marked
                    }
                } else if let Some(session) = self.sessions.get(self.active_session_idx) {
                    let marked: Vec<FileEntry> = session
                        .entries
                        .iter()
                        .filter(|e| e.is_any_selected() && e.name != "..")
                        .cloned()
                        .collect();
                    if marked.is_empty() {
                        session.entries.get(session.selected_index).filter(|e| e.name != "..").cloned().into_iter().collect()
                    } else {
                        marked
                    }
                } else {
                    Vec::new()
                }
            }
        };

        if items.is_empty() {
            return;
        }

        self.multirename_items = items
            .into_iter()
            .map(|e| (PathBuf::from(&e.path), e.name, e.is_dir))
            .collect();
        self.multirename_config = crate::rename::MultiRenameConfig::default();
        self.multirename_active_field = 0;
        self.multirename_cursor_pos = 0;
        self.recompute_multirename_previews();
        self.active_modal = ActiveModal::MultiRename;
    }

    pub(crate) fn recompute_multirename_previews(&mut self) {
        self.multirename_previews = crate::rename::compute_rename_previews(
            &self.multirename_items,
            &self.multirename_config,
        );
    }

    pub(super) fn apply_multirename_field_val(&mut self, val: String) {
        match self.multirename_active_field {
            0 => self.multirename_config.find_pattern = val,
            1 => self.multirename_config.replace_pattern = val,
            2 => self.multirename_config.counter_start = val.parse::<u32>().unwrap_or(1),
            3 => self.multirename_config.counter_step = val.parse::<u32>().unwrap_or(1),
            4 => self.multirename_config.counter_digits = val.parse::<usize>().unwrap_or(2),
            _ => {}
        }
        self.recompute_multirename_previews();
    }

    pub(super) fn apply_find_field_val(&mut self, val: String) {
        match self.find_active_field {
            0 => self.find_query.root_dir = PathBuf::from(val),
            1 => self.find_query.name_pattern = val,
            2 => self.find_query.containing_text = val,
            _ => {}
        }
    }

    pub(crate) fn confirm_multirename(&mut self, cx: &mut Context<Self>) {
        if self.multirename_previews.iter().any(|p| p.has_collision) {
            return;
        }
        let previews = self.multirename_previews.clone();
        self.active_modal = ActiveModal::None;
        cx.notify();

        match self.active_pane {
            ActivePane::Local => {
                let _ = crate::rename::execute_local_renames(&previews);
                self.reload_local();
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    let _ = crate::rename::execute_local_renames(&previews);
                    self.reload_right();
                } else if let Some(session) = self.sessions.get(self.active_session_idx) {
                    let protocol = session.protocol;
                    let host = session.host.clone();
                    let port = session.port;
                    let username = session.username.clone();
                    let password = session.password.clone();
                    let current_path = session.current_path.clone();

                    cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                        let mut cx = cx.clone();
                        async move {
                            for item in previews {
                                if item.has_change && !item.has_collision {
                                    let old_path = format!("{}/{}", current_path.trim_end_matches('/'), item.original_name);
                                    let new_path = format!("{}/{}", current_path.trim_end_matches('/'), item.new_name);
                                    let _ = crate::network::remote_rename(
                                        protocol,
                                        &host,
                                        port,
                                        &username,
                                        password.as_deref(),
                                        &old_path,
                                        &new_path,
                                    );
                                }
                            }
                            let _ = this.update(&mut cx, |view, _| {
                                view.navigate_remote(current_path);
                            });
                        }
                    }).detach();
                }
            }
        }
    }

    pub(crate) fn open_find_files_modal(&mut self) {
        let initial_dir = match self.active_pane {
            ActivePane::Local => self.local_dir.clone(),
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    self.right_dir.clone()
                } else {
                    self.local_dir.clone()
                }
            }
        };

        self.find_query = crate::search::SearchQuery {
            root_dir: initial_dir,
            name_pattern: "*".to_string(),
            containing_text: String::new(),
            case_sensitive: false,
            use_regex: false,
            recursive: true,
            min_size_bytes: None,
            max_size_bytes: None,
            modified_within_days: None,
        };
        self.find_results.clear();
        self.find_is_searching = false;
        self.find_cancel_flag = None;
        self.find_selected_idx = 0;
        self.find_active_field = 1;
        self.find_cursor_pos = self.find_query.name_pattern.chars().count();
        self.active_modal = ActiveModal::FindFiles;
    }

    pub(crate) fn start_find_files(&mut self, cx: &mut Context<Self>) {
        if self.find_is_searching {
            return;
        }
        self.find_is_searching = true;
        self.find_results.clear();
        self.find_selected_idx = 0;

        let query = self.find_query.clone();
        let cancel_flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.find_cancel_flag = Some(cancel_flag.clone());
        cx.notify();

        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let (tx, rx) = std::sync::mpsc::channel();
                let flag_thread = cancel_flag.clone();
                let search_thread = std::thread::spawn(move || {
                    crate::search::execute_search(query, flag_thread, move |res| {
                        let _ = tx.send(res);
                    });
                });

                let mut batch = Vec::new();
                let mut last_update = std::time::Instant::now();

                while let Ok(res) = rx.recv() {
                    batch.push(res);
                    if batch.len() >= 50 || last_update.elapsed() > std::time::Duration::from_millis(150) {
                        let to_send = std::mem::take(&mut batch);
                        let update_res = this.update(&mut cx, |view, _| {
                            view.find_results.extend(to_send);
                        });
                        if update_res.is_err() {
                            cancel_flag.store(true, std::sync::atomic::Ordering::Relaxed);
                            break;
                        }
                        last_update = std::time::Instant::now();
                    }
                }

                if !batch.is_empty() {
                    let to_send = batch;
                    let _ = this.update(&mut cx, |view, _| {
                        view.find_results.extend(to_send);
                    });
                }

                let _ = search_thread.join();
                let _ = this.update(&mut cx, |view, _| {
                    view.find_is_searching = false;
                    view.find_cancel_flag = None;
                });
            }
        }).detach();
    }

    pub(crate) fn stop_find_files(&mut self) {
        if let Some(flag) = &self.find_cancel_flag {
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.find_is_searching = false;
        self.find_cancel_flag = None;
    }

    pub(crate) fn feed_search_to_listbox(&mut self, cx: &mut Context<Self>) {
        self.stop_find_files();
        if self.find_results.is_empty() {
            return;
        }

        let entries: Vec<FileEntry> = self.find_results.iter().map(|r| {
            FileEntry {
                name: r.name.clone(),
                path: r.path.to_string_lossy().to_string(),
                is_dir: r.is_dir,
                is_symlink: false,
                symlink_target: None,
                size: r.size,
                modified: r.modified_str.clone(),
                modified_ts: r.modified_ts,
                created: None,
                permissions_str: String::new(),
                octal_mode: 0,
                owner: String::new(),
                selected: false,
                space_marked: false,
                calculating_size: false,
                calculated_dir_size: None,
            }
        }).collect();

        match self.active_pane {
            ActivePane::Local => {
                self.local_entries = entries;
                self.local_selected = 0;
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    self.right_entries = entries;
                    self.right_selected = 0;
                } else if let Some(session) = self.sessions.get_mut(self.active_session_idx) {
                    session.entries = entries;
                    session.selected_index = 0;
                }
            }
        }

        self.active_modal = ActiveModal::None;
        cx.notify();
    }

    pub(crate) fn open_file_compare_modal(&mut self) {
        let (file_a, file_b) = self.determine_compare_targets();
        let (Some(path_a), Some(path_b)) = (file_a, file_b) else {
            return;
        };

        match crate::diff::compare_files(&path_a, &path_b) {
            Ok(comp) => {
                self.file_compare = Some(comp);
                self.active_modal = ActiveModal::FileCompare;
            }
            Err(e) => {
                self.log_server(ServerLogKind::Error, format!("Porovnání souborů selhalo: {}", e));
            }
        }
    }

    fn determine_compare_targets(&self) -> (Option<PathBuf>, Option<PathBuf>) {
        let marked: Vec<PathBuf> = self
            .local_entries
            .iter()
            .filter(|e| e.is_any_selected() && e.name != ".." && !e.is_dir)
            .map(|e| PathBuf::from(&e.path))
            .collect();
        if marked.len() == 2 {
            return (Some(marked[0].clone()), Some(marked[1].clone()));
        }

        let curr_local = self.local_entries.get(self.local_selected).filter(|e| !e.is_dir && e.name != "..");
        let right_target = if self.sessions.is_empty() {
            if let Some(cl) = curr_local {
                let matching = self.right_entries.iter().find(|e| e.name == cl.name && !e.is_dir);
                matching.map(|e| PathBuf::from(&e.path)).or_else(|| {
                    self.right_entries.get(self.right_selected).filter(|e| !e.is_dir && e.name != "..").map(|e| PathBuf::from(&e.path))
                })
            } else {
                None
            }
        } else {
            None
        };

        if let (Some(cl), Some(rt)) = (curr_local, right_target) {
            return (Some(PathBuf::from(&cl.path)), Some(rt));
        }

        (None, None)
    }

    pub(crate) fn open_external_diff(&mut self) {
        let Some(comp) = &self.file_compare else { return; };
        let path_a = comp.file_a_path.to_string_lossy().to_string();
        let path_b = comp.file_b_path.to_string_lossy().to_string();

        let vscode_bin = "/usr/local/bin/code";
        let opendiff_bin = "/usr/bin/opendiff";

        if std::path::Path::new(vscode_bin).exists() {
            let _ = std::process::Command::new(vscode_bin)
                .args(["--diff", &path_a, &path_b])
                .spawn();
        } else if std::path::Path::new(opendiff_bin).exists() {
            let _ = std::process::Command::new(opendiff_bin)
                .args([&path_a, &path_b])
                .spawn();
        }
    }

    pub(crate) fn open_disk_usage_modal(&mut self, cx: &mut Context<Self>) {
        let initial_dir = match self.active_pane {
            ActivePane::Local => {
                if let Some(entry) = self.local_entries.get(self.local_selected) {
                    if entry.is_dir && entry.name != ".." {
                        PathBuf::from(&entry.path)
                    } else {
                        self.local_dir.clone()
                    }
                } else {
                    self.local_dir.clone()
                }
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    if let Some(entry) = self.right_entries.get(self.right_selected) {
                        if entry.is_dir && entry.name != ".." {
                            PathBuf::from(&entry.path)
                        } else {
                            self.right_dir.clone()
                        }
                    } else {
                        self.right_dir.clone()
                    }
                } else {
                    self.local_dir.clone()
                }
            }
        };

        self.disk_usage_root = initial_dir;
        self.disk_usage_tab = crate::disk_usage::DiskUsageTab::Tree;
        self.active_modal = ActiveModal::DiskUsage;
        self.start_disk_usage_scan(cx);
    }

    pub(crate) fn open_disk_usage_modal_for_current_dir(&mut self, cx: &mut Context<Self>) {
        let initial_dir = match self.active_pane {
            ActivePane::Local => self.local_dir.clone(),
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    self.right_dir.clone()
                } else {
                    self.local_dir.clone()
                }
            }
        };

        self.disk_usage_root = initial_dir;
        self.disk_usage_tab = crate::disk_usage::DiskUsageTab::Tree;
        self.active_modal = ActiveModal::DiskUsage;
        self.start_disk_usage_scan(cx);
    }

    pub(crate) fn start_disk_usage_scan(&mut self, cx: &mut Context<Self>) {
        self.stop_disk_usage_scan();
        self.disk_usage_scanning = true;
        self.disk_usage_scanned_files_live = 0;
        self.disk_usage_scanned_dirs_live = 0;
        self.disk_usage_scanned_bytes_live = 0;
        self.disk_usage_scanned_current_dir = self.disk_usage_root.to_string_lossy().to_string();
        self.disk_usage_rows.clear();
        self.disk_usage_extensions.clear();
        self.disk_usage_top_files.clear();
        self.disk_usage_categories = crate::disk_usage::CategoryBreakdown::default();
        self.disk_usage_total_size = 0;
        self.disk_usage_total_files = 0;
        self.disk_usage_total_dirs = 0;
        self.disk_usage_selected_path = None;
        self.disk_usage_selected_size = 0;
        self.disk_usage_selected_row_idx = 0;

        let root = self.disk_usage_root.clone();
        let cancel_flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.disk_usage_cancel_flag = Some(cancel_flag.clone());
        cx.notify();

        enum ScanMsg {
            Progress(crate::disk_usage::DiskUsageProgress),
            Done(Option<crate::disk_usage::DiskUsageScanResult>),
        }

        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let (tx, rx) = std::sync::mpsc::channel();
                let thread_flag = cancel_flag.clone();
                let tx_prog = tx.clone();

                let scan_thread = std::thread::spawn(move || {
                    let res = crate::disk_usage::scan_directory_usage(
                        &root,
                        thread_flag,
                        move |prog| {
                            let _ = tx_prog.send(ScanMsg::Progress(prog));
                        },
                    );
                    let _ = tx.send(ScanMsg::Done(res));
                });

                loop {
                    let mut got_msg = false;
                    while let Ok(msg) = rx.try_recv() {
                        got_msg = true;
                        match msg {
                            ScanMsg::Progress(prog) => {
                                let _ = this.update(&mut cx, |view, cx| {
                                    view.disk_usage_scanned_files_live = prog.files;
                                    view.disk_usage_scanned_dirs_live = prog.dirs;
                                    view.disk_usage_scanned_bytes_live = prog.bytes;
                                    view.disk_usage_scanned_current_dir = prog.current_dir;
                                    cx.notify();
                                });
                            }
                            ScanMsg::Done(res) => {
                                let _ = this.update(&mut cx, |view, cx| {
                                    view.disk_usage_scanning = false;
                                    view.disk_usage_cancel_flag = None;
                                    if let Some(mut scan_result) = res {
                                        scan_result.root_node.is_expanded = true;
                                        for child in &mut scan_result.root_node.children {
                                            child.is_expanded = false;
                                        }
                                        let mut rows = Vec::new();
                                        crate::disk_usage::flatten_tree(&scan_result.root_node, &mut rows);

                                        view.disk_usage_total_size = scan_result.total_size;
                                        view.disk_usage_total_files = scan_result.total_files;
                                        view.disk_usage_total_dirs = scan_result.total_dirs;
                                        view.disk_usage_extensions = scan_result.extensions;
                                        view.disk_usage_top_files = scan_result.top_files;
                                        view.disk_usage_categories = scan_result.categories;
                                        view.disk_usage_rows = rows;
                                        view.disk_usage_tree = Some(scan_result.root_node);

                                        if let Some(first_row) = view.disk_usage_rows.first() {
                                            view.disk_usage_selected_path = Some(first_row.path.clone());
                                            view.disk_usage_selected_size = first_row.size;
                                            view.disk_usage_selected_is_dir = first_row.is_dir;
                                            view.disk_usage_selected_row_idx = 0;
                                        }
                                    }
                                    cx.notify();
                                });
                                let _ = scan_thread.join();
                                return;
                            }
                        }
                    }

                    if !got_msg {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(50))
                            .await;
                    }
                }
            }
        }).detach();
    }

    pub(crate) fn stop_disk_usage_scan(&mut self) {
        if let Some(flag) = &self.disk_usage_cancel_flag {
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.disk_usage_scanning = false;
        self.disk_usage_cancel_flag = None;
    }

    pub(crate) fn toggle_disk_usage_row(&mut self, node_id: usize) {
        if let Some(tree) = &mut self.disk_usage_tree {
            if crate::disk_usage::toggle_node_expanded(tree, node_id) {
                let mut rows = Vec::new();
                crate::disk_usage::flatten_tree(tree, &mut rows);
                self.disk_usage_rows = rows;
            }
        }
    }

    pub(crate) fn expand_all_disk_usage(&mut self) {
        if let Some(tree) = &mut self.disk_usage_tree {
            crate::disk_usage::set_all_expanded(tree, true);
            let mut rows = Vec::new();
            crate::disk_usage::flatten_tree(tree, &mut rows);
            self.disk_usage_rows = rows;
        }
    }

    pub(crate) fn collapse_all_disk_usage(&mut self) {
        if let Some(tree) = &mut self.disk_usage_tree {
            crate::disk_usage::set_all_expanded(tree, false);
            tree.is_expanded = true;
            let mut rows = Vec::new();
            crate::disk_usage::flatten_tree(tree, &mut rows);
            self.disk_usage_rows = rows;
        }
    }

    pub(crate) fn navigate_to_disk_usage_selected(&mut self, cx: &mut Context<Self>) {
        if let Some(path) = &self.disk_usage_selected_path {
            let target_dir = if path.is_dir() {
                path.clone()
            } else {
                path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| path.clone())
            };
            if self.active_pane == ActivePane::Remote && self.sessions.is_empty() {
                self.navigate_right_local(target_dir);
            } else {
                self.navigate_local(target_dir);
            }
            self.stop_disk_usage_scan();
            self.active_modal = ActiveModal::None;
            cx.notify();
        }
    }

    pub(crate) fn delete_disk_usage_selected(&mut self, cx: &mut Context<Self>) {
        if let Some(path) = self.disk_usage_selected_path.clone() {
            let is_dir = self.disk_usage_selected_is_dir;
            let _ = crate::model::delete_local_item(&path, is_dir);
            self.start_disk_usage_scan(cx);
        }
    }

    pub(crate) fn open_delete_modal(&mut self) {
        let valid = match self.active_pane {
            ActivePane::Local => self
                .local_entries
                .get(self.local_selected)
                .map(|e| e.name != "..")
                .unwrap_or(false),
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    self.right_entries
                        .get(self.right_selected)
                        .map(|e| e.name != "..")
                        .unwrap_or(false)
                } else {
                    self.sessions
                        .get(self.active_session_idx)
                        .and_then(|s| s.entries.get(s.selected_index))
                        .map(|e| e.name != "..")
                        .unwrap_or(false)
                }
            }
        };
        if valid {
            self.active_modal = ActiveModal::DeleteConfirm;
        }
    }

    pub(crate) fn confirm_delete(&mut self, cx: &mut Context<Self>) {
        match self.active_pane {
            ActivePane::Local => {
                let items_to_delete: Vec<FileEntry> = {
                    let marked: Vec<FileEntry> = self
                        .local_entries
                        .iter()
                        .filter(|e| e.is_any_selected() && e.name != "..")
                        .cloned()
                        .collect();
                    if marked.is_empty() {
                        self.local_entries
                            .get(self.local_selected)
                            .filter(|e| e.name != "..")
                            .cloned()
                            .into_iter()
                            .collect()
                    } else {
                        marked
                    }
                };
                for entry in items_to_delete {
                    let _ = delete_local_item(std::path::Path::new(&entry.path), entry.is_dir);
                }
                self.reload_local();
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    let items_to_delete: Vec<FileEntry> = {
                        let marked: Vec<FileEntry> = self
                            .right_entries
                            .iter()
                            .filter(|e| e.is_any_selected() && e.name != "..")
                            .cloned()
                            .collect();
                        if marked.is_empty() {
                            self.right_entries
                                .get(self.right_selected)
                                .filter(|e| e.name != "..")
                                .cloned()
                                .into_iter()
                                .collect()
                        } else {
                            marked
                        }
                    };
                    for entry in items_to_delete {
                        let _ = delete_local_item(std::path::Path::new(&entry.path), entry.is_dir);
                    }
                    self.reload_right();
                } else if let Some(session) = self.sessions.get(self.active_session_idx) {
                    let marked: Vec<FileEntry> = session
                        .entries
                        .iter()
                        .filter(|e| e.is_any_selected() && e.name != "..")
                        .cloned()
                        .collect();
                    let items_to_delete: Vec<FileEntry> = if marked.is_empty() {
                        session
                            .entries
                            .get(session.selected_index)
                            .filter(|e| e.name != "..")
                            .cloned()
                            .into_iter()
                            .collect()
                    } else {
                        marked
                    };

                    if !items_to_delete.is_empty() {
                        let session_id = session.id;
                        let protocol = session.protocol;
                        let host = session.host.clone();
                        let port = session.port;
                        let username = session.username.clone();
                        let password = session.password.clone();
                        let current_path = session.current_path.clone();
                        let show_hidden = self.show_hidden;

                        enum DeleteMsg {
                            Log(ServerLogKind, String),
                            Done(Result<Vec<FileEntry>, String>, Option<String>),
                        }

                        let (tx, rx) = std::sync::mpsc::channel::<DeleteMsg>();
                        let thread_current_path = current_path.clone();

                        std::thread::spawn(move || {
                            let mut last_err: Option<String> = None;
                            for entry in items_to_delete {
                                let _ = tx.send(DeleteMsg::Log(
                                    ServerLogKind::Command,
                                    format!("DELETE {}", entry.path),
                                ));
                                match remote_delete(
                                    protocol,
                                    &host,
                                    port,
                                    &username,
                                    password.as_deref(),
                                    &entry.path,
                                ) {
                                    Ok(()) => {
                                        let _ = tx.send(DeleteMsg::Log(
                                            ServerLogKind::Response,
                                            format!("250 Smazáno {}", entry.name),
                                        ));
                                    }
                                    Err(e) => {
                                        let _ = tx.send(DeleteMsg::Log(
                                            ServerLogKind::Error,
                                            format!("Chyba mazání {}: {}", entry.path, e),
                                        ));
                                        last_err = Some(e);
                                    }
                                }
                            }
                            let list_res = list_remote_directory(
                                protocol,
                                &host,
                                port,
                                &username,
                                password.as_deref(),
                                &thread_current_path,
                                show_hidden,
                            );
                            let _ = tx.send(DeleteMsg::Done(list_res, last_err));
                        });

                        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                            let mut cx = cx.clone();
                            async move {
                                loop {
                                    let mut got_msg = false;
                                    let mut disconnected = false;
                                    loop {
                                        match rx.try_recv() {
                                            Ok(DeleteMsg::Log(kind, msg)) => {
                                                got_msg = true;
                                                let _ = this.update(&mut cx, |view, cx| {
                                                    view.log_server(kind, msg);
                                                    cx.notify();
                                                });
                                            }
                                            Ok(DeleteMsg::Done(list_res, last_err)) => {
                                                let _ = this.update(&mut cx, |view, cx| {
                                                    if let Some(err) = last_err {
                                                        view.remote_error_banner = Some(err);
                                                    } else {
                                                        view.remote_error_banner = None;
                                                    }
                                                    if let Ok(real_entries) = list_res {
                                                        let sort_col = view.remote_sort_col;
                                                        let sort_asc = view.remote_sort_asc;
                                                        if let Some(session) = view
                                                            .sessions
                                                            .iter_mut()
                                                            .find(|s| s.id == session_id && s.current_path == current_path)
                                                        {
                                                            session.entries = real_entries;
                                                            sort_entries(&mut session.entries, sort_col, sort_asc);
                                                            if session.selected_index >= session.entries.len() {
                                                                session.selected_index =
                                                                    session.entries.len().saturating_sub(1);
                                                            }
                                                            if !session.entries.iter().any(|e| e.selected) {
                                                                if let Some(e) =
                                                                    session.entries.get_mut(session.selected_index)
                                                                {
                                                                    if e.name != ".." {
                                                                        e.selected = true;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    cx.notify();
                                                });
                                                return;
                                            }
                                            Err(std::sync::mpsc::TryRecvError::Empty) => break,
                                            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                                                disconnected = true;
                                                break;
                                            }
                                        }
                                    }
                                    if disconnected {
                                        return;
                                    }
                                    if !got_msg {
                                        cx.background_executor()
                                            .timer(std::time::Duration::from_millis(50))
                                            .await;
                                    }
                                }
                            }
                        })
                        .detach();
                    }
                }
            }
        }
        self.active_modal = ActiveModal::None;
    }

    pub(crate) fn open_chmod_modal(&mut self) {
        let mode = match self.active_pane {
            ActivePane::Local => self
                .local_entries
                .get(self.local_selected)
                .map(|e| e.octal_mode)
                .unwrap_or(0o755),
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    self.right_entries
                        .get(self.right_selected)
                        .map(|e| e.octal_mode)
                        .unwrap_or(0o755)
                } else {
                    self.sessions
                        .get(self.active_session_idx)
                        .and_then(|s| s.entries.get(s.selected_index))
                        .map(|e| e.octal_mode)
                        .unwrap_or(0o755)
                }
            }
        };
        self.chmod_mode = mode;
        self.active_modal = ActiveModal::Permissions;
    }

    pub(crate) fn apply_chmod(&mut self) {
        let new_mode = self.chmod_mode;
        let recursive = self.chmod_recursive;
        match self.active_pane {
            ActivePane::Local => {
                if let Some(entry) = self.local_entries.get(self.local_selected).cloned() {
                    if entry.name != ".." {
                        let _ = apply_local_chmod(
                            std::path::Path::new(&entry.path),
                            new_mode,
                            recursive,
                        );
                        self.reload_local();
                    }
                }
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    if let Some(entry) = self.right_entries.get(self.right_selected).cloned() {
                        if entry.name != ".." {
                            let _ = apply_local_chmod(
                                std::path::Path::new(&entry.path),
                                new_mode,
                                recursive,
                            );
                            self.reload_right();
                        }
                    }
                } else if let Some(session) = self.sessions.get_mut(self.active_session_idx) {
                    let proto = session.protocol;
                    let host = session.host.clone();
                    let port = session.port;
                    let user = session.username.clone();
                    let pwd = session.password.clone();
                    if let Some(entry) = session.entries.get_mut(session.selected_index) {
                        let _ = remote_chmod(proto, &host, port, &user, pwd.as_deref(), &entry.path, new_mode, recursive);
                        self.reload_right();
                    }
                }
            }
        }
        self.active_modal = ActiveModal::None;
    }

    pub(crate) fn start_live_tail_for_selected_remote(&mut self, cx: &mut Context<Self>) {
        let Some(session) = self.sessions.get(self.active_session_idx) else {
            return;
        };
        if !matches!(session.protocol, Protocol::Sftp | Protocol::Scp) {
            return;
        }
        let Some(entry) = session.entries.get(session.selected_index) else {
            return;
        };
        if entry.is_dir || entry.name == ".." {
            return;
        }

        let host = session.host.clone();
        let port = session.port;
        let username = session.username.clone();
        let password = session.password.clone();
        let proxy_jump = session.proxy_jump.clone();
        let ssh_key_path = session.ssh_key_path.clone();
        let remote_path = entry.path.clone();

        if let Some(ref old_flag) = self.live_tail_state.stop_flag {
            old_flag.store(true, std::sync::atomic::Ordering::Relaxed);
        }

        crate::network::set_session_ssh_opts(&host, port, &username, &proxy_jump, &ssh_key_path);

        let stop_flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.live_tail_state.active = true;
        self.live_tail_state.file_path = remote_path.clone();
        self.live_tail_state.lines.clear();
        self.live_tail_state.paused = false;
        self.live_tail_state.error = None;
        self.live_tail_state.stop_flag = Some(std::sync::Arc::clone(&stop_flag));
        self.bottom_tab = crate::model::BottomPanelTab::LiveTail;
        self.show_queue = true;

        let (tx, rx) = std::sync::mpsc::channel::<String>();
        if let Err(err) = crate::network::spawn_remote_tail(
            &host,
            port,
            &username,
            password.as_deref(),
            &remote_path,
            std::sync::Arc::clone(&stop_flag),
            move |line| {
                let _ = tx.send(line);
            },
        ) {
            self.live_tail_state.active = false;
            self.live_tail_state.error = Some(err);
            self.live_tail_state.stop_flag = None;
            cx.notify();
            return;
        }

        cx.notify();

        let my_flag = stop_flag;
        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                loop {
                    let mut batch = Vec::new();
                    let mut disconnected = false;
                    loop {
                        match rx.try_recv() {
                            Ok(line) => batch.push(line),
                            Err(std::sync::mpsc::TryRecvError::Empty) => break,
                            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                                disconnected = true;
                                break;
                            }
                        }
                    }

                    if !batch.is_empty() || disconnected {
                        let Ok(keep_going) = this.update(&mut cx, |view, cx| {
                            let is_current = view
                                .live_tail_state
                                .stop_flag
                                .as_ref()
                                .map(|f| std::sync::Arc::ptr_eq(f, &my_flag))
                                .unwrap_or(false);
                            if !is_current {
                                return false;
                            }
                            if !batch.is_empty() && !view.live_tail_state.paused {
                                view.live_tail_state.lines.extend(batch);
                                if view.live_tail_state.lines.len() > 1000 {
                                    let excess = view.live_tail_state.lines.len() - 1000;
                                    view.live_tail_state.lines.drain(0..excess);
                                }
                            }
                            if disconnected {
                                view.live_tail_state.active = false;
                                view.live_tail_state.stop_flag = None;
                            }
                            cx.notify();
                            !disconnected
                        }) else {
                            break;
                        };
                        if !keep_going {
                            break;
                        }
                    }

                    if my_flag.load(std::sync::atomic::Ordering::Relaxed) {
                        break;
                    }

                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(80))
                        .await;
                }
            }
        })
        .detach();
    }

}
