use gpui::{Context, KeyDownEvent};

use crate::model::{
    ActiveModal, ActivePane, SiteEditField,
};

use super::RusterView;

impl RusterView {
    pub(crate) fn handle_key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        if self.has_active_text_input() {
            self.reset_cursor_blink();
        }
        let key = event.keystroke.key.as_str();
        let modifiers = &event.keystroke.modifiers;

        if self.active_modal == ActiveModal::Settings {
            if key == "escape" {
                self.settings_lang_dropdown_open = false;
                self.settings_editing_exts = false;
                self.persist_app_state();
                self.active_modal = ActiveModal::None;
                cx.notify();
                return;
            }
            if key == "enter" {
                self.settings_editing_exts = false;
                self.persist_app_state();
                self.active_modal = ActiveModal::None;
                cx.notify();
                return;
            }
            if self.settings_editing_exts {
                let is_paste = (modifiers.platform || modifiers.control) && (key == "v" || key == "V");
                if is_paste {
                    if let Some(pasted) = self.get_clipboard_text(cx) {
                        let clean = pasted.trim_matches(['\r', '\n']).to_string();
                        let mut chars: Vec<char> = self.editable_extensions.chars().collect();
                        let pos = self.settings_cursor_pos.min(chars.len());
                        let count = clean.chars().count();
                        for (i, ch) in clean.chars().enumerate() {
                            chars.insert(pos + i, ch);
                        }
                        self.settings_cursor_pos = pos + count;
                        self.editable_extensions = chars.into_iter().collect();
                        cx.notify();
                        return;
                    }
                }
                let is_clear_or_select_all = (modifiers.platform || modifiers.control)
                    && (key == "a" || key == "A" || key == "backspace");
                if is_clear_or_select_all && key == "backspace" {
                    self.editable_extensions.clear();
                    self.settings_cursor_pos = 0;
                    cx.notify();
                    return;
                }
                match key {
                    "backspace" => {
                        let mut chars: Vec<char> = self.editable_extensions.chars().collect();
                        if self.settings_cursor_pos > 0 && !chars.is_empty() {
                            self.settings_cursor_pos -= 1;
                            chars.remove(self.settings_cursor_pos);
                            self.editable_extensions = chars.into_iter().collect();
                            cx.notify();
                        }
                    }
                    "left" => {
                        self.settings_cursor_pos = self.settings_cursor_pos.saturating_sub(1);
                        cx.notify();
                    }
                    "right" => {
                        self.settings_cursor_pos = (self.settings_cursor_pos + 1).min(self.editable_extensions.chars().count());
                        cx.notify();
                    }
                    _ => {
                        if key.chars().count() == 1 {
                            let ch = key.chars().next().unwrap();
                            if !ch.is_control() {
                                let mut chars: Vec<char> = self.editable_extensions.chars().collect();
                                let pos = self.settings_cursor_pos.min(chars.len());
                                chars.insert(pos, ch);
                                self.settings_cursor_pos = pos + 1;
                                self.editable_extensions = chars.into_iter().collect();
                                cx.notify();
                            }
                        }
                    }
                }
                return;
            }
        }

        // If SiteManager is open and a field is focused, route typing to that field
        if self.active_modal == ActiveModal::SiteManager {
            if key == "escape" {
                if self.creating_site_folder {
                    self.creating_site_folder = false;
                    self.new_site_folder_name.clear();
                    self.active_site_field = SiteEditField::None;
                    cx.notify();
                    return;
                }
                if self.site_proto_dropdown_open {
                    self.site_proto_dropdown_open = false;
                    cx.notify();
                    return;
                }
                self.active_modal = ActiveModal::None;
                self.active_site_field = SiteEditField::None;
                self.site_search_query.clear();
                cx.notify();
                return;
            }
            if key == "enter" {
                if self.active_site_field == SiteEditField::NewFolder {
                    let folder_name = self.new_site_folder_name.trim().trim_matches('/').to_string();
                    if !folder_name.is_empty() {
                        if !self.custom_site_groups.iter().any(|g| g.eq_ignore_ascii_case(&folder_name)) {
                            self.custom_site_groups.push(folder_name.clone());
                        }
                        self.collapsed_site_groups.remove(&folder_name);
                        self.selected_site_group = Some(folder_name);
                    }
                    self.creating_site_folder = false;
                    self.new_site_folder_name.clear();
                    self.active_site_field = SiteEditField::None;
                    cx.notify();
                    return;
                }
                if self.site_proto_dropdown_open {
                    self.site_proto_dropdown_open = false;
                    cx.notify();
                    return;
                }
                self.connect_selected_site(cx);
                cx.notify();
                return;
            }
            if key == "tab" {
                if modifiers.shift {
                    self.active_site_field = match self.active_site_field {
                        SiteEditField::None | SiteEditField::Search | SiteEditField::NewFolder => SiteEditField::MaxConnections,
                        SiteEditField::Name => SiteEditField::Search,
                        SiteEditField::Group => SiteEditField::Name,
                        SiteEditField::Host => SiteEditField::Group,
                        SiteEditField::Port => SiteEditField::Host,
                        SiteEditField::Username => SiteEditField::Port,
                        SiteEditField::Password => SiteEditField::Username,
                        SiteEditField::RemotePath => SiteEditField::Password,
                        SiteEditField::MaxConnections => SiteEditField::RemotePath,
                        SiteEditField::ProxyJump => SiteEditField::MaxConnections,
                        SiteEditField::SshKeyPath => SiteEditField::ProxyJump,
                        SiteEditField::S3Region => SiteEditField::Username,
                        SiteEditField::S3Bucket => SiteEditField::S3Region,
                    };
                } else {
                    self.active_site_field = match self.active_site_field {
                        SiteEditField::None | SiteEditField::MaxConnections | SiteEditField::NewFolder => SiteEditField::Search,
                        SiteEditField::Search => SiteEditField::Name,
                        SiteEditField::Name => SiteEditField::Group,
                        SiteEditField::Group => SiteEditField::Host,
                        SiteEditField::Host => SiteEditField::Port,
                        SiteEditField::Port => SiteEditField::Username,
                        SiteEditField::Username => SiteEditField::Password,
                        SiteEditField::Password => SiteEditField::RemotePath,
                        SiteEditField::RemotePath => SiteEditField::MaxConnections,
                        SiteEditField::ProxyJump => SiteEditField::SshKeyPath,
                        SiteEditField::SshKeyPath => SiteEditField::Search,
                        SiteEditField::S3Region => SiteEditField::S3Bucket,
                        SiteEditField::S3Bucket => SiteEditField::Search,
                    };
                }
                self.site_ensure_password_loaded();
                self.site_cursor_pos = self.current_site_field_val().chars().count();
                self.site_selection_anchor = None;
                self.site_mouse_selecting = false;
                cx.notify();
                return;
            }
            if self.active_site_field != SiteEditField::None {
                let len = self.current_site_field_val().chars().count();

                // Left Arrow
                if key == "arrowleft" || key == "left" {
                    if !modifiers.shift && self.site_selection_range().is_some() {
                        if let Some((lo, _)) = self.site_selection_range() {
                            self.site_cursor_pos = lo;
                            self.site_selection_anchor = None;
                        }
                    } else {
                        let target = if modifiers.platform {
                            0
                        } else if modifiers.alt {
                            self.site_prev_word_boundary(self.site_cursor_pos)
                        } else {
                            self.site_cursor_pos.saturating_sub(1)
                        };
                        self.site_move_cursor(target, modifiers.shift);
                    }
                    cx.notify();
                    return;
                }

                // Right Arrow
                if key == "arrowright" || key == "right" {
                    if !modifiers.shift && self.site_selection_range().is_some() {
                        if let Some((_, hi)) = self.site_selection_range() {
                            self.site_cursor_pos = hi;
                            self.site_selection_anchor = None;
                        }
                    } else {
                        let target = if modifiers.platform {
                            len
                        } else if modifiers.alt {
                            self.site_next_word_boundary(self.site_cursor_pos)
                        } else {
                            (self.site_cursor_pos + 1).min(len)
                        };
                        self.site_move_cursor(target, modifiers.shift);
                    }
                    cx.notify();
                    return;
                }

                // Home / End
                if key == "home" {
                    self.site_move_cursor(0, modifiers.shift);
                    cx.notify();
                    return;
                }
                if key == "end" {
                    self.site_move_cursor(len, modifiers.shift);
                    cx.notify();
                    return;
                }

                // Select All (Cmd+A or Ctrl+A)
                if (modifiers.platform || modifiers.control) && (key == "a" || key == "A") {
                    self.site_select_all();
                    cx.notify();
                    return;
                }

                // Copy (Cmd+C or Ctrl+C)
                if (modifiers.platform || modifiers.control) && (key == "c" || key == "C") {
                    self.site_copy_selection(cx);
                    cx.notify();
                    return;
                }

                // Cut (Cmd+X or Ctrl+X)
                if (modifiers.platform || modifiers.control) && (key == "x" || key == "X") {
                    self.site_cut_selection(cx);
                    cx.notify();
                    return;
                }

                // Clipboard paste (Cmd+V or Ctrl+V)
                if (modifiers.platform || modifiers.control) && (key == "v" || key == "V") {
                    if let Some(pasted) = self.get_clipboard_text(cx) {
                        let clean = pasted.trim_matches(['\r', '\n']);
                        self.site_replace_selection_or_insert(clean);
                        cx.notify();
                    }
                    return;
                }

                // Backspace (with selection, Cmd+Backspace, Option+Backspace, or single char)
                if key == "backspace" {
                    if !self.site_delete_selection() {
                        self.site_ensure_password_loaded();
                        let val = self.current_site_field_val();
                        let mut chars: Vec<char> = val.chars().collect();
                        let pos = self.site_cursor_pos.min(chars.len());
                        if pos > 0 {
                            let del_start = if modifiers.platform {
                                0
                            } else if modifiers.alt || modifiers.control {
                                self.site_prev_word_boundary(pos)
                            } else {
                                pos - 1
                            };
                            chars.drain(del_start..pos);
                            self.site_cursor_pos = del_start;
                            self.set_current_site_field_val(chars.into_iter().collect());
                            let final_len = self.current_site_field_val().chars().count();
                            self.site_cursor_pos = self.site_cursor_pos.min(final_len);
                        }
                    }
                    cx.notify();
                    return;
                }

                // Delete (delete selection or char at cursor)
                if key == "delete" {
                    if !self.site_delete_selection() {
                        self.site_ensure_password_loaded();
                        let val = self.current_site_field_val();
                        let mut chars: Vec<char> = val.chars().collect();
                        let pos = self.site_cursor_pos.min(chars.len());
                        if pos < chars.len() {
                            let del_end = if modifiers.alt || modifiers.control {
                                self.site_next_word_boundary(pos)
                            } else {
                                pos + 1
                            };
                            chars.drain(pos..del_end);
                            self.set_current_site_field_val(chars.into_iter().collect());
                            let final_len = self.current_site_field_val().chars().count();
                            self.site_cursor_pos = pos.min(final_len);
                        }
                    }
                    cx.notify();
                    return;
                }

                // Normal character insertion (supports Shift, symbols, Czech/diacritics, Option+chars via key_char)
                if !modifiers.platform && !modifiers.control {
                    let typed: Option<String> = if let Some(ref kc) = event.keystroke.key_char {
                        if !kc.is_empty() && !kc.chars().any(|c| c.is_control()) {
                            Some(kc.clone())
                        } else {
                            None
                        }
                    } else if key == "space" {
                        Some(" ".to_string())
                    } else if key.chars().count() == 1 {
                        let ch = key.chars().next().unwrap();
                        if !ch.is_control() {
                            Some(key.to_string())
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    if let Some(text) = typed {
                        self.site_replace_selection_or_insert(&text);
                        cx.notify();
                        return;
                    }
                }
            }
            return;
        }

        // If a text-input modal (New Folder / Rename / GoToFolder / Compress / Extract) is open, route typing to modal_input_text
        if matches!(
            self.active_modal,
            ActiveModal::NewFolder | ActiveModal::Rename | ActiveModal::GoToFolder | ActiveModal::Compress | ActiveModal::Extract
        ) {
            let is_compress_or_extract = matches!(self.active_modal, ActiveModal::Compress | ActiveModal::Extract);

            if is_compress_or_extract && key == "tab" {
                self.modal_sub_field = if self.modal_sub_field == 0 { 1 } else { 0 };
                cx.notify();
                return;
            }

            // Route to password field if modal_sub_field == 1
            if is_compress_or_extract && self.modal_sub_field == 1 {
                let is_paste = (modifiers.platform || modifiers.control) && (key == "v" || key == "V");
                if is_paste {
                    if let Some(pasted) = self.get_clipboard_text(cx) {
                        let clean = pasted.trim_matches(['\r', '\n']).to_string();
                        let mut chars: Vec<char> = self.archive_password_input.chars().collect();
                        let pos = self.archive_password_cursor_pos.min(chars.len());
                        let count = clean.chars().count();
                        for (i, ch) in clean.chars().enumerate() {
                            chars.insert(pos + i, ch);
                        }
                        self.archive_password_cursor_pos = pos + count;
                        self.archive_password_input = chars.into_iter().collect();
                        cx.notify();
                        return;
                    }
                }
                let is_clear_or_select_all = (modifiers.platform || modifiers.control)
                    && (key == "a" || key == "A" || key == "backspace");
                if is_clear_or_select_all {
                    self.archive_password_input.clear();
                    self.archive_password_cursor_pos = 0;
                    cx.notify();
                    return;
                }
                if key == "left" {
                    self.archive_password_cursor_pos = self.archive_password_cursor_pos.saturating_sub(1);
                    cx.notify();
                    return;
                }
                if key == "right" {
                    self.archive_password_cursor_pos = (self.archive_password_cursor_pos + 1).min(self.archive_password_input.chars().count());
                    cx.notify();
                    return;
                }
                if key == "home" {
                    self.archive_password_cursor_pos = 0;
                    cx.notify();
                    return;
                }
                if key == "end" {
                    self.archive_password_cursor_pos = self.archive_password_input.chars().count();
                    cx.notify();
                    return;
                }
                match key {
                    "escape" => {
                        self.active_modal = ActiveModal::None;
                        cx.notify();
                    }
                    "enter" => {
                        if self.active_modal == ActiveModal::Compress {
                            self.confirm_compress(cx);
                        } else if self.active_modal == ActiveModal::Extract {
                            self.confirm_extract(cx);
                        }
                        cx.notify();
                    }
                    "backspace" => {
                        let mut chars: Vec<char> = self.archive_password_input.chars().collect();
                        if self.archive_password_cursor_pos > 0 && self.archive_password_cursor_pos <= chars.len() {
                            chars.remove(self.archive_password_cursor_pos - 1);
                            self.archive_password_cursor_pos -= 1;
                            self.archive_password_input = chars.into_iter().collect();
                        }
                        cx.notify();
                    }
                    "delete" => {
                        let mut chars: Vec<char> = self.archive_password_input.chars().collect();
                        if self.archive_password_cursor_pos < chars.len() {
                            chars.remove(self.archive_password_cursor_pos);
                            self.archive_password_input = chars.into_iter().collect();
                        }
                        cx.notify();
                    }
                    _ => {
                        if !modifiers.platform && !modifiers.control && key.chars().count() == 1 {
                            let mut chars: Vec<char> = self.archive_password_input.chars().collect();
                            let pos = self.archive_password_cursor_pos.min(chars.len());
                            let count = key.chars().count();
                            for (i, ch) in key.chars().enumerate() {
                                chars.insert(pos + i, ch);
                            }
                            self.archive_password_cursor_pos = pos + count;
                            self.archive_password_input = chars.into_iter().collect();
                            cx.notify();
                        }
                    }
                }
                return;
            }

            let is_paste = (modifiers.platform || modifiers.control) && (key == "v" || key == "V");
            if is_paste {
                if let Some(pasted) = self.get_clipboard_text(cx) {
                    let clean = pasted.trim_matches(['\r', '\n']).to_string();
                    let mut chars: Vec<char> = self.modal_input_text.chars().collect();
                    let pos = self.modal_cursor_pos.min(chars.len());
                    let count = clean.chars().count();
                    for (i, ch) in clean.chars().enumerate() {
                        chars.insert(pos + i, ch);
                    }
                    self.modal_cursor_pos = pos + count;
                    self.modal_input_text = chars.into_iter().collect();
                    cx.notify();
                    return;
                }
            }
            let is_clear_or_select_all = (modifiers.platform || modifiers.control)
                && (key == "a" || key == "A" || key == "backspace");
            if is_clear_or_select_all {
                self.modal_input_text.clear();
                self.modal_cursor_pos = 0;
                cx.notify();
                return;
            }
            if key == "left" {
                self.modal_cursor_pos = self.modal_cursor_pos.saturating_sub(1);
                cx.notify();
                return;
            }
            if key == "right" {
                self.modal_cursor_pos = (self.modal_cursor_pos + 1).min(self.modal_input_text.chars().count());
                cx.notify();
                return;
            }
            if key == "home" {
                self.modal_cursor_pos = 0;
                cx.notify();
                return;
            }
            if key == "end" {
                self.modal_cursor_pos = self.modal_input_text.chars().count();
                cx.notify();
                return;
            }
            match key {
                "escape" => {
                    self.active_modal = ActiveModal::None;
                    cx.notify();
                }
                "enter" => {
                    if self.active_modal == ActiveModal::NewFolder {
                        self.confirm_new_folder();
                    } else if self.active_modal == ActiveModal::Rename {
                        self.confirm_rename();
                    } else if self.active_modal == ActiveModal::GoToFolder {
                        self.confirm_go_to_folder();
                    } else if self.active_modal == ActiveModal::Compress {
                        self.confirm_compress(cx);
                    } else if self.active_modal == ActiveModal::Extract {
                        self.confirm_extract(cx);
                    }
                    cx.notify();
                }
                "backspace" => {
                    let mut chars: Vec<char> = self.modal_input_text.chars().collect();
                    if self.modal_cursor_pos > 0 && self.modal_cursor_pos <= chars.len() {
                        chars.remove(self.modal_cursor_pos - 1);
                        self.modal_cursor_pos -= 1;
                        self.modal_input_text = chars.into_iter().collect();
                    }
                    cx.notify();
                }
                "delete" => {
                    let mut chars: Vec<char> = self.modal_input_text.chars().collect();
                    if self.modal_cursor_pos < chars.len() {
                        chars.remove(self.modal_cursor_pos);
                        self.modal_input_text = chars.into_iter().collect();
                    }
                    cx.notify();
                }
                _ => {
                    if !modifiers.platform && !modifiers.control && key.chars().count() == 1 {
                        let mut chars: Vec<char> = self.modal_input_text.chars().collect();
                        let pos = self.modal_cursor_pos.min(chars.len());
                        let count = key.chars().count();
                        for (i, ch) in key.chars().enumerate() {
                            chars.insert(pos + i, ch);
                        }
                        self.modal_cursor_pos = pos + count;
                        self.modal_input_text = chars.into_iter().collect();
                        cx.notify();
                    }
                }
            }
            return;
        }

        // MultiRename modal key routing
        if self.active_modal == ActiveModal::MultiRename {
            if key == "escape" {
                self.active_modal = ActiveModal::None;
                cx.notify();
                return;
            }
            if key == "enter" {
                self.confirm_multirename(cx);
                return;
            }
            if key == "tab" {
                self.multirename_active_field = if modifiers.shift {
                    (self.multirename_active_field + 4) % 5
                } else {
                    (self.multirename_active_field + 1) % 5
                };
                let val = match self.multirename_active_field {
                    0 => self.multirename_config.find_pattern.clone(),
                    1 => self.multirename_config.replace_pattern.clone(),
                    2 => self.multirename_config.counter_start.to_string(),
                    3 => self.multirename_config.counter_step.to_string(),
                    4 => self.multirename_config.counter_digits.to_string(),
                    _ => String::new(),
                };
                self.multirename_cursor_pos = val.chars().count();
                cx.notify();
                return;
            }

            let mut current_val = match self.multirename_active_field {
                0 => self.multirename_config.find_pattern.clone(),
                1 => self.multirename_config.replace_pattern.clone(),
                2 => self.multirename_config.counter_start.to_string(),
                3 => self.multirename_config.counter_step.to_string(),
                4 => self.multirename_config.counter_digits.to_string(),
                _ => String::new(),
            };

            let is_paste = (modifiers.platform || modifiers.control) && (key == "v" || key == "V");
            if is_paste {
                if let Some(pasted) = self.get_clipboard_text(cx) {
                    let clean = pasted.trim_matches(['\r', '\n']).to_string();
                    let mut chars: Vec<char> = current_val.chars().collect();
                    let pos = self.multirename_cursor_pos.min(chars.len());
                    for (i, ch) in clean.chars().enumerate() {
                        chars.insert(pos + i, ch);
                    }
                    current_val = chars.into_iter().collect();
                    self.multirename_cursor_pos = pos + clean.chars().count();
                    self.apply_multirename_field_val(current_val);
                    cx.notify();
                    return;
                }
            }

            let is_clear = (modifiers.platform || modifiers.control) && (key == "a" || key == "A" || key == "backspace");
            if is_clear {
                self.multirename_cursor_pos = 0;
                self.apply_multirename_field_val(String::new());
                cx.notify();
                return;
            }

            if key == "left" {
                self.multirename_cursor_pos = self.multirename_cursor_pos.saturating_sub(1);
                cx.notify();
                return;
            }
            if key == "right" {
                self.multirename_cursor_pos = (self.multirename_cursor_pos + 1).min(current_val.chars().count());
                cx.notify();
                return;
            }
            if key == "home" {
                self.multirename_cursor_pos = 0;
                cx.notify();
                return;
            }
            if key == "end" {
                self.multirename_cursor_pos = current_val.chars().count();
                cx.notify();
                return;
            }
            if key == "backspace" {
                let mut chars: Vec<char> = current_val.chars().collect();
                if self.multirename_cursor_pos > 0 && self.multirename_cursor_pos <= chars.len() {
                    chars.remove(self.multirename_cursor_pos - 1);
                    self.multirename_cursor_pos -= 1;
                    self.apply_multirename_field_val(chars.into_iter().collect());
                    cx.notify();
                }
                return;
            }
            if key == "delete" {
                let mut chars: Vec<char> = current_val.chars().collect();
                if self.multirename_cursor_pos < chars.len() {
                    chars.remove(self.multirename_cursor_pos);
                    self.apply_multirename_field_val(chars.into_iter().collect());
                    cx.notify();
                }
                return;
            }
            if !modifiers.platform && !modifiers.control && key.chars().count() == 1 {
                let ch = key.chars().next().unwrap();
                if (self.multirename_active_field < 2) || ch.is_ascii_digit() {
                    let mut chars: Vec<char> = current_val.chars().collect();
                    let pos = self.multirename_cursor_pos.min(chars.len());
                    chars.insert(pos, ch);
                    self.multirename_cursor_pos = pos + 1;
                    self.apply_multirename_field_val(chars.into_iter().collect());
                    cx.notify();
                }
                return;
            }
            return;
        }

        // FindFiles modal key routing
        if self.active_modal == ActiveModal::FindFiles {
            if key == "escape" {
                if self.find_is_searching {
                    self.stop_find_files();
                } else {
                    self.active_modal = ActiveModal::None;
                }
                cx.notify();
                return;
            }
            if key == "enter" {
                if !self.find_is_searching {
                    self.start_find_files(cx);
                }
                return;
            }
            if key == "tab" {
                self.find_active_field = if modifiers.shift {
                    (self.find_active_field + 2) % 3
                } else {
                    (self.find_active_field + 1) % 3
                };
                let val = match self.find_active_field {
                    0 => self.find_query.root_dir.to_string_lossy().to_string(),
                    1 => self.find_query.name_pattern.clone(),
                    2 => self.find_query.containing_text.clone(),
                    _ => String::new(),
                };
                self.find_cursor_pos = val.chars().count();
                cx.notify();
                return;
            }
            if key == "up" || key == "arrowup" {
                if !self.find_results.is_empty() {
                    self.find_selected_idx = self.find_selected_idx.saturating_sub(1);
                    cx.notify();
                }
                return;
            }
            if key == "down" || key == "arrowdown" {
                if !self.find_results.is_empty() {
                    self.find_selected_idx = (self.find_selected_idx + 1).min(self.find_results.len().saturating_sub(1));
                    cx.notify();
                }
                return;
            }

            let mut current_val = match self.find_active_field {
                0 => self.find_query.root_dir.to_string_lossy().to_string(),
                1 => self.find_query.name_pattern.clone(),
                2 => self.find_query.containing_text.clone(),
                _ => String::new(),
            };

            let is_paste = (modifiers.platform || modifiers.control) && (key == "v" || key == "V");
            if is_paste {
                if let Some(pasted) = self.get_clipboard_text(cx) {
                    let clean = pasted.trim_matches(['\r', '\n']).to_string();
                    let mut chars: Vec<char> = current_val.chars().collect();
                    let pos = self.find_cursor_pos.min(chars.len());
                    for (i, ch) in clean.chars().enumerate() {
                        chars.insert(pos + i, ch);
                    }
                    current_val = chars.into_iter().collect();
                    self.find_cursor_pos = pos + clean.chars().count();
                    self.apply_find_field_val(current_val);
                    cx.notify();
                    return;
                }
            }

            let is_clear = (modifiers.platform || modifiers.control) && (key == "a" || key == "A" || key == "backspace");
            if is_clear {
                self.find_cursor_pos = 0;
                self.apply_find_field_val(String::new());
                cx.notify();
                return;
            }

            if key == "left" {
                self.find_cursor_pos = self.find_cursor_pos.saturating_sub(1);
                cx.notify();
                return;
            }
            if key == "right" {
                self.find_cursor_pos = (self.find_cursor_pos + 1).min(current_val.chars().count());
                cx.notify();
                return;
            }
            if key == "home" {
                self.find_cursor_pos = 0;
                cx.notify();
                return;
            }
            if key == "end" {
                self.find_cursor_pos = current_val.chars().count();
                cx.notify();
                return;
            }
            if key == "backspace" {
                let mut chars: Vec<char> = current_val.chars().collect();
                if self.find_cursor_pos > 0 && self.find_cursor_pos <= chars.len() {
                    chars.remove(self.find_cursor_pos - 1);
                    self.find_cursor_pos -= 1;
                    self.apply_find_field_val(chars.into_iter().collect());
                    cx.notify();
                }
                return;
            }
            if key == "delete" {
                let mut chars: Vec<char> = current_val.chars().collect();
                if self.find_cursor_pos < chars.len() {
                    chars.remove(self.find_cursor_pos);
                    self.apply_find_field_val(chars.into_iter().collect());
                    cx.notify();
                }
                return;
            }
            if !modifiers.platform && !modifiers.control && key.chars().count() == 1 {
                let ch = key.chars().next().unwrap();
                let mut chars: Vec<char> = current_val.chars().collect();
                let pos = self.find_cursor_pos.min(chars.len());
                chars.insert(pos, ch);
                self.find_cursor_pos = pos + 1;
                self.apply_find_field_val(chars.into_iter().collect());
                cx.notify();
                return;
            }
            return;
        }

        // FileCompare modal key routing
        if self.active_modal == ActiveModal::FileCompare {
            if key == "escape" {
                self.active_modal = ActiveModal::None;
                self.file_compare = None;
                cx.notify();
                return;
            }
            return;
        }

        // DiskUsage modal key routing
        if self.active_modal == ActiveModal::DiskUsage {
            if key == "escape" {
                if self.disk_usage_scanning {
                    self.stop_disk_usage_scan();
                } else {
                    self.active_modal = ActiveModal::None;
                }
                cx.notify();
                return;
            }
            if key == "up" || key == "arrowup" {
                if !self.disk_usage_rows.is_empty() {
                    self.disk_usage_selected_row_idx = self.disk_usage_selected_row_idx.saturating_sub(1);
                    if let Some(row) = self.disk_usage_rows.get(self.disk_usage_selected_row_idx) {
                        self.disk_usage_selected_path = Some(row.path.clone());
                        self.disk_usage_selected_size = row.size;
                        self.disk_usage_selected_is_dir = row.is_dir;
                    }
                    cx.notify();
                }
                return;
            }
            if key == "down" || key == "arrowdown" {
                if !self.disk_usage_rows.is_empty() {
                    self.disk_usage_selected_row_idx = (self.disk_usage_selected_row_idx + 1).min(self.disk_usage_rows.len().saturating_sub(1));
                    if let Some(row) = self.disk_usage_rows.get(self.disk_usage_selected_row_idx) {
                        self.disk_usage_selected_path = Some(row.path.clone());
                        self.disk_usage_selected_size = row.size;
                        self.disk_usage_selected_is_dir = row.is_dir;
                    }
                    cx.notify();
                }
                return;
            }
            if key == "right" || key == "arrowright" {
                if let Some(row) = self.disk_usage_rows.get(self.disk_usage_selected_row_idx) {
                    if row.is_dir && !row.is_expanded {
                        self.toggle_disk_usage_row(row.node_id);
                        cx.notify();
                    }
                }
                return;
            }
            if key == "left" || key == "arrowleft" {
                if let Some(row) = self.disk_usage_rows.get(self.disk_usage_selected_row_idx) {
                    if row.is_dir && row.is_expanded {
                        self.toggle_disk_usage_row(row.node_id);
                        cx.notify();
                    }
                }
                return;
            }
            if key == "enter" {
                if let Some(row) = self.disk_usage_rows.get(self.disk_usage_selected_row_idx) {
                    if row.is_dir {
                        self.toggle_disk_usage_row(row.node_id);
                    } else {
                        self.navigate_to_disk_usage_selected(cx);
                    }
                    cx.notify();
                }
                return;
            }
            return;
        }

        // FilePreview modal key routing
        if self.active_modal == ActiveModal::FilePreview {
            if key == "escape" {
                self.active_modal = ActiveModal::None;
                self.preview_state = None;
                cx.notify();
            }
            return;
        }

        // HostKeyVerify modal key routing
        if self.active_modal == ActiveModal::HostKeyVerify {
            if key == "escape" {
                self.active_modal = ActiveModal::None;
                self.host_key_state = None;
                cx.notify();
            }
            return;
        }

        // CreateSymlink modal key routing
        if self.active_modal == ActiveModal::CreateSymlink {
            if key == "escape" {
                self.active_modal = ActiveModal::None;
                self.symlink_state = None;
                cx.notify();
                return;
            }
            if key == "tab" {
                if let Some(ref mut state) = self.symlink_state {
                    state.active_field = if state.active_field == 0 { 1 } else { 0 };
                    cx.notify();
                }
                return;
            }
            if key == "enter" {
                self.execute_create_symlink(cx);
                return;
            }
            if key == "backspace" {
                if let Some(ref mut state) = self.symlink_state {
                    if state.active_field == 0 {
                        state.target_input.pop();
                    } else {
                        state.link_name_input.pop();
                    }
                    cx.notify();
                }
                return;
            }
            if !modifiers.platform && !modifiers.control {
                let typed: Option<String> = if let Some(ref kc) = event.keystroke.key_char {
                    if !kc.is_empty() && !kc.chars().any(|c| c.is_control()) {
                        Some(kc.clone())
                    } else {
                        None
                    }
                } else if key == "space" {
                    Some(" ".to_string())
                } else if key.chars().count() == 1 {
                    let ch = key.chars().next().unwrap();
                    if !ch.is_control() {
                        Some(key.to_string())
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let Some(text) = typed {
                    if let Some(ref mut state) = self.symlink_state {
                        if state.active_field == 0 {
                            state.target_input.push_str(&text);
                        } else {
                            state.link_name_input.push_str(&text);
                        }
                        cx.notify();
                    }
                }
            }
            return;
        }

        // EncryptedBackup modal key routing
        if self.active_modal == ActiveModal::EncryptedBackup {
            if key == "escape" {
                self.active_modal = ActiveModal::None;
                self.backup_state = None;
                cx.notify();
                return;
            }
            if key == "enter" {
                let is_import = self
                    .backup_state
                    .as_ref()
                    .map(|s| s.is_import)
                    .unwrap_or(false);
                if is_import {
                    self.execute_import_backup(cx);
                } else {
                    self.execute_export_backup(cx);
                }
                return;
            }
            if key == "backspace" {
                if let Some(ref mut state) = self.backup_state {
                    state.password.pop();
                    cx.notify();
                }
                return;
            }
            if !modifiers.platform && !modifiers.control {
                let typed: Option<String> = if let Some(ref kc) = event.keystroke.key_char {
                    if !kc.is_empty() && !kc.chars().any(|c| c.is_control()) {
                        Some(kc.clone())
                    } else {
                        None
                    }
                } else if key == "space" {
                    Some(" ".to_string())
                } else if key.chars().count() == 1 {
                    let ch = key.chars().next().unwrap();
                    if !ch.is_control() {
                        Some(key.to_string())
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let Some(text) = typed {
                    if let Some(ref mut state) = self.backup_state {
                        state.password.push_str(&text);
                        cx.notify();
                    }
                }
            }
            return;
        }

        // If any other modal is open, Escape closes it
        if self.active_modal != ActiveModal::None {
            if key == "escape" {
                self.active_modal = ActiveModal::None;
                cx.notify();
            } else if key == "enter" && self.active_modal == ActiveModal::DeleteConfirm {
                self.confirm_delete(cx);
                cx.notify();
            }
            return;
        }

        // Quick filter typing when filter bar is open on active pane
        let active_filter_open = match self.active_pane {
            ActivePane::Local => self.show_local_filter,
            ActivePane::Remote => self.show_remote_filter,
        };

        if active_filter_open {
            if key == "escape" {
                let has_active_query = match self.active_pane {
                    ActivePane::Local => !self.local_filter_query.is_empty(),
                    ActivePane::Remote => !self.remote_filter_query.is_empty(),
                };
                if has_active_query {
                    match self.active_pane {
                        ActivePane::Local => {
                            self.local_filter_query.clear();
                            self.ensure_local_selection();
                        }
                        ActivePane::Remote => {
                            self.remote_filter_query.clear();
                            self.ensure_remote_selection();
                        }
                    }
                } else {
                    self.show_local_filter = false;
                    self.show_remote_filter = false;
                    self.local_filter_query.clear();
                    self.remote_filter_query.clear();
                    self.ensure_local_selection();
                    self.ensure_remote_selection();
                }
                cx.notify();
                return;
            }

            // Cmd+A / Ctrl+A or Cmd+Backspace: Clear filter
            let is_clear = (modifiers.platform || modifiers.control)
                && (key == "a" || key == "A" || key == "backspace");
            if is_clear {
                match self.active_pane {
                    ActivePane::Local => {
                        self.local_filter_query.clear();
                        self.ensure_local_selection();
                    }
                    ActivePane::Remote => {
                        self.remote_filter_query.clear();
                        self.ensure_remote_selection();
                    }
                }
                cx.notify();
                return;
            }

            // Paste into filter (Cmd+V / Ctrl+V)
            let is_paste = (modifiers.platform || modifiers.control) && (key == "v" || key == "V");
            if is_paste {
                if let Some(pasted) = self.get_clipboard_text(cx) {
                    let clean = pasted.trim_matches(['\r', '\n']).to_string();
                    match self.active_pane {
                        ActivePane::Local => {
                            self.local_filter_query.push_str(&clean);
                            self.ensure_local_selection();
                        }
                        ActivePane::Remote => {
                            self.remote_filter_query.push_str(&clean);
                            self.ensure_remote_selection();
                        }
                    }
                    cx.notify();
                    return;
                }
            }

            // Backspace deletes last character of filter query
            if key == "backspace" {
                match self.active_pane {
                    ActivePane::Local => {
                        if !self.local_filter_query.is_empty() {
                            self.local_filter_query.pop();
                            self.ensure_local_selection();
                            cx.notify();
                        }
                    }
                    ActivePane::Remote => {
                        if !self.remote_filter_query.is_empty() {
                            self.remote_filter_query.pop();
                            self.ensure_remote_selection();
                            cx.notify();
                        }
                    }
                }
                return;
            }

            // If not holding platform/ctrl modifiers, check for character input
            if !modifiers.platform && !modifiers.control {
                let typed_char: Option<String> = if let Some(ref kc) = event.keystroke.key_char {
                    if !kc.is_empty() && !kc.chars().any(|c| c.is_control()) {
                        Some(kc.clone())
                    } else {
                        None
                    }
                } else if key.chars().count() == 1 {
                    let ch = key.chars().next().unwrap();
                    if !ch.is_control() {
                        Some(key.to_string())
                    } else {
                        None
                    }
                } else if key == "space" {
                    Some(" ".to_string())
                } else if key == "period" {
                    Some(".".to_string())
                } else if key == "minus" {
                    Some("-".to_string())
                } else if key == "underscore" {
                    Some("_".to_string())
                } else {
                    None
                };

                if let Some(text) = typed_char {
                    if key != "enter" && key != "tab" && key != "escape" && key != "up" && key != "down" && key != "left" && key != "right" {
                        match self.active_pane {
                            ActivePane::Local => {
                                self.local_filter_query.push_str(&text);
                                self.ensure_local_selection();
                            }
                            ActivePane::Remote => {
                                self.remote_filter_query.push_str(&text);
                                self.ensure_remote_selection();
                            }
                        }
                        cx.notify();
                        return;
                    }
                }
            }
        }

        // Global v0.5.0 shortcuts (when no modal is open and not typing in filter bar)
        if !active_filter_open {
            if modifiers.platform && !modifiers.control {
                if !modifiers.shift && key.eq_ignore_ascii_case("t") {
                    self.add_pane_tab(self.active_pane, cx);
                    return;
                }
                if !modifiers.shift && key.eq_ignore_ascii_case("w") {
                    match self.active_pane {
                        ActivePane::Local => {
                            if self.left_tabs.len() > 1 {
                                let idx = self.active_left_tab;
                                self.close_pane_tab(ActivePane::Local, idx, cx);
                            }
                        }
                        ActivePane::Remote => {
                            if self.right_tabs.len() > 1 {
                                let idx = self.active_right_tab;
                                self.close_pane_tab(ActivePane::Remote, idx, cx);
                            }
                        }
                    }
                    return;
                }
                if !modifiers.shift && key.eq_ignore_ascii_case("y") {
                    self.open_selected_file_preview(cx);
                    return;
                }
                if modifiers.shift && key.eq_ignore_ascii_case("t") {
                    self.open_current_pane_in_terminal(cx);
                    return;
                }
            }
            if key == "f3" {
                self.open_selected_file_preview(cx);
                return;
            }
        }

        match key {
            "up" => {
                self.context_menu = None;
                if modifiers.shift {
                    self.select_range_keyboard(-1);
                } else {
                    self.move_selection(-1);
                }
                cx.notify();
            }
            "down" => {
                self.context_menu = None;
                if modifiers.shift {
                    self.select_range_keyboard(1);
                } else {
                    self.move_selection(1);
                }
                cx.notify();
            }
            "enter" => {
                self.context_menu = None;
                self.open_selected_item(cx);
                cx.notify();
            }
            "backspace" => {
                self.context_menu = None;
                self.navigate_up();
                cx.notify();
            }
            "tab" => {
                self.context_menu = None;
                if self.show_local_pane {
                    self.active_pane = match self.active_pane {
                        ActivePane::Local => ActivePane::Remote,
                        ActivePane::Remote => ActivePane::Local,
                    };
                    cx.notify();
                }
            }
            " " | "space" => {
                self.context_menu = None;
                if modifiers.shift {
                    self.toggle_space_mark(-1, cx);
                } else {
                    self.toggle_space_mark(1, cx);
                }
                cx.notify();
            }
            "escape" => {
                self.context_menu = None;
                self.session_dropdown_open = false;
                self.favorites_menu_pane = None;
                if self.show_local_filter || self.show_remote_filter {
                    self.show_local_filter = false;
                    self.show_remote_filter = false;
                    self.local_filter_query.clear();
                    self.remote_filter_query.clear();
                    self.ensure_local_selection();
                    self.ensure_remote_selection();
                } else {
                    match self.active_pane {
                        ActivePane::Local => {
                            for e in self.local_entries.iter_mut() {
                                e.selected = false;
                                e.space_marked = false;
                            }
                        }
                        ActivePane::Remote => {
                            if self.sessions.is_empty() {
                                for e in self.right_entries.iter_mut() {
                                    e.selected = false;
                                    e.space_marked = false;
                                }
                            } else if let Some(s) = self.sessions.get_mut(self.active_session_idx) {
                                for e in s.entries.iter_mut() {
                                    e.selected = false;
                                    e.space_marked = false;
                                }
                            }
                        }
                    }
                }
                cx.notify();
            }
            "f2" => {
                self.open_rename_modal();
                cx.notify();
            }
            "f4" => {
                self.open_selected_item(cx);
                cx.notify();
            }
            "f5" => {
                self.copy_selected_item(false, cx);
                cx.notify();
            }
            "f6" => {
                self.copy_selected_item(true, cx);
                cx.notify();
            }
            "f7" => {
                self.open_new_folder_modal();
                cx.notify();
            }
            "f8" => {
                self.open_delete_modal();
                cx.notify();
            }
            "f9" => {
                self.open_chmod_modal();
                cx.notify();
            }
            _ => {}
        }
    }

}
