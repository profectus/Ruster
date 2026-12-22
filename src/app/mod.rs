mod actions;
mod keyboard;
mod modals;
mod navigation;
mod remote_edit;
mod transfers;

#[allow(unused_imports)]
pub(crate) use transfers::TransferTask;

use std::path::PathBuf;
use gpui::{
    div, prelude::*, px, rgb, rgba, Context, FocusHandle, KeyDownEvent,
    MouseButton, MouseMoveEvent, Point, Render, ScrollHandle, UniformListScrollHandle, Window,
};

use crate::config::{cleanup_remote_edit_temp, load_app_state, load_saved_sites, save_app_state};
use crate::icons::render_icon;
use crate::i18n::{I18n, Locale};
use crate::model::{
    build_local_tree, default_saved_sites, read_local_directory, sort_entries,
    ActiveModal, ActivePane, ActiveTransferState, BatchScanState, BottomPanelTab,
    CreateSymlinkState, DateFormat, EncryptedBackupState, FileEntry, FilePreviewState,
    HostKeyVerifyState, LiveTailState, PaneFlash, PaneTab, Protocol, RemoteSession,
    SavedSiteProfile, ServerLogEntry, ServerLogKind, SiteEditField, SortColumn, SyncState,
    TransferErrorPromptState, TransferOverwritePromptState, TransferQueueItem, TreeNode,
    WatchedRemoteFile,
};
use crate::ui::menus::install_app_menus;
use crate::{
    CheckForUpdates, CompressModal, CopySelected, DeleteModal, DiskUsageModal, EditSelected, ExtractModal,
    FileCompareModal, FindFilesModal, GoToFolderModal, MoveSelected, MultiRenameModal,
    NewFolderModal, OpenInTerminal, OpenSelected, OpenSiteManager, PermissionsModal, RefreshPanes, RenameModal,
    RevealInFinder, SelectAllItems, SwapPanes, SwitchLanguage, SynchronizeModal, ToggleDualPane,
    ToggleFunctionBar, ToggleHiddenFiles, ToggleLocalTree, ToggleQuickFilter, ToggleRemoteTree, ToggleTheme,
    ToggleTransferQueue,
};

#[derive(Clone, Debug)]
pub struct ContextMenuState {
    pub pane: ActivePane,
    pub position: Point<gpui::Pixels>,
    pub on_empty_space: bool,
}

#[derive(Clone, Debug)]
pub struct DraggedFileItem {
    pub source_pane: ActivePane,
    pub entries: Vec<FileEntry>,
    pub position: Point<gpui::Pixels>,
    pub hidden: bool,
}

impl DraggedFileItem {
    pub fn new(source_pane: ActivePane, entries: Vec<FileEntry>) -> Self {
        Self {
            source_pane,
            entries,
            position: Point::default(),
            hidden: false,
        }
    }

    pub fn position(mut self, pos: Point<gpui::Pixels>) -> Self {
        self.position = pos;
        self
    }

    pub fn hidden_pill(mut self) -> Self {
        self.hidden = true;
        self
    }
}

impl Render for DraggedFileItem {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        if self.hidden {
            return div().into_any_element();
        }
        let label = if self.entries.len() == 1 {
            self.entries.first().map(|e| e.name.clone()).unwrap_or_default()
        } else {
            format!("{} items", self.entries.len())
        };

        div()
            .pl(self.position.x)
            .pt(self.position.y)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .px_2p5()
                    .py_1()
                    .rounded(px(6.0))
                    .bg(rgba(0x2563ebdd))
                    .text_xs()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(rgb(0xffffff))
                    .shadow_lg()
                    .child(render_icon("icons/file.svg", 13.0, 0xffffff))
                    .child(label),
            )
            .into_any_element()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ResizeColumnState {
    pub col_index: usize,
    pub start_mouse_x: f32,
    pub initial_size_w: f32,
    pub initial_modified_w: f32,
    pub initial_permissions_w: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ResizeQueuePanelState {
    pub start_mouse_y: f32,
    pub initial_height: f32,
}

pub struct RusterView {
    pub(crate) focus_handle: FocusHandle,
    pub(crate) locale: Locale,
    pub(crate) theme: crate::theme::ThemeMode,
    pub(crate) active_pane: ActivePane,
    pub(crate) show_local_pane: bool,
    pub(crate) swap_panes: bool,
    pub(crate) show_local_tree: bool,
    pub(crate) show_remote_tree: bool,
    pub(crate) show_hidden: bool,
    pub(crate) show_function_bar: bool,
    pub(crate) show_permissions: bool,
    pub(crate) date_format: DateFormat,
    pub(crate) show_queue: bool,
    pub(crate) show_local_filter: bool,
    pub(crate) local_filter_query: String,
    pub(crate) show_remote_filter: bool,
    pub(crate) remote_filter_query: String,
    pub(crate) session_dropdown_open: bool,
    pub(crate) context_menu: Option<ContextMenuState>,
    pub(crate) favorite_paths: Vec<PathBuf>,
    pub(crate) favorites_menu_pane: Option<ActivePane>,

    pub(crate) local_scroll: UniformListScrollHandle,
    pub(crate) remote_scroll: UniformListScrollHandle,
    pub(crate) console_scroll: ScrollHandle,

    pub(crate) local_dir: PathBuf,
    pub(crate) local_entries: Vec<FileEntry>,
    pub(crate) local_tree: Vec<TreeNode>,
    pub(crate) local_selected: usize,
    pub(crate) shift_anchor_local: Option<usize>,
    pub(crate) local_sort_col: SortColumn,
    pub(crate) local_sort_asc: bool,

    pub(crate) right_dir: PathBuf,
    pub(crate) right_entries: Vec<FileEntry>,
    pub(crate) right_tree: Vec<TreeNode>,
    pub(crate) right_selected: usize,
    pub(crate) shift_anchor_remote: Option<usize>,

    pub(crate) remote_flash: Option<PaneFlash>,
    pub(crate) remote_flash_id: usize,

    pub(crate) sessions: Vec<RemoteSession>,
    pub(crate) active_session_idx: usize,
    pub(crate) remote_sort_col: SortColumn,
    pub(crate) remote_sort_asc: bool,

    pub(crate) transfer_queue: Vec<TransferQueueItem>,
    pub(crate) batch_scan_state: std::collections::HashMap<usize, BatchScanState>,
    pub(crate) max_concurrent_transfers: usize,
    pub(crate) next_transfer_id: usize,
    pub(crate) next_batch_id: usize,
    pub(crate) expanded_batches: std::collections::HashSet<usize>,
    pub(crate) expanded_folders: std::collections::HashSet<usize>,

    pub(crate) col_size_width: f32,
    pub(crate) col_modified_width: f32,
    pub(crate) col_permissions_width: f32,
    pub(crate) resizing_column: Option<ResizeColumnState>,
    pub(crate) queue_panel_height: f32,
    pub(crate) resizing_queue_panel: Option<ResizeQueuePanelState>,

    pub(crate) active_modal: ActiveModal,
    pub(crate) modal_input_text: String,
    pub(crate) saved_sites: Vec<SavedSiteProfile>,
    pub(crate) selected_site_idx: usize,
    pub(crate) draft_protocol: Protocol,
    pub(crate) active_site_field: SiteEditField,
    pub(crate) site_password_input: String,
    pub(crate) site_password_revealed: bool,
    pub(crate) site_search_query: String,
    pub(crate) site_proto_dropdown_open: bool,
    pub(crate) site_cursor_pos: usize,
    pub(crate) site_selection_anchor: Option<usize>,
    pub(crate) site_mouse_selecting: bool,
    pub(crate) site_field_layouts: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<SiteEditField, crate::ui::helpers::TextFieldLayout>>>,
    pub(crate) collapsed_site_groups: std::collections::HashSet<String>,
    pub(crate) selected_site_group: Option<String>,
    pub(crate) custom_site_groups: Vec<String>,
    pub(crate) creating_site_folder: bool,
    pub(crate) new_site_folder_name: String,
    pub(crate) modal_cursor_pos: usize,
    pub(crate) cursor_blink_visible: bool,
    pub(crate) last_cursor_activity: std::time::Instant,
    pub(crate) site_error_message: Option<String>,
    pub(crate) site_notice: Option<(String, SiteNoticeKind)>,
    pub(crate) site_is_connecting: bool,
    pub(crate) remote_error_banner: Option<String>,
    pub(crate) active_transfer: Option<ActiveTransferState>,
    pub(crate) transfer_cancel_signal: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,

    pub(crate) server_log: Vec<ServerLogEntry>,
    pub(crate) bottom_tab: BottomPanelTab,
    pub(crate) show_transfer_log: bool,
    pub(crate) transfer_error_prompt: Option<TransferErrorPromptState>,
    pub(crate) transfer_overwrite_prompt: Option<TransferOverwritePromptState>,

    pub(crate) chmod_mode: u32,
    pub(crate) chmod_recursive: bool,
    pub(crate) compress_format: crate::archive::ArchiveFormat,

    pub(crate) watched_remote_files: Vec<WatchedRemoteFile>,
    pub(crate) editable_extensions: String,
    pub(crate) settings_editing_exts: bool,
    pub(crate) settings_cursor_pos: usize,
    pub(crate) settings_lang_dropdown_open: bool,

    pub(crate) update_status: Option<crate::update::UpdateStatus>,
    pub(crate) update_copied_notice: bool,
    pub(crate) sync_state: SyncState,

    // MultiRename
    pub(crate) multirename_items: Vec<(PathBuf, String, bool)>,
    pub(crate) multirename_config: crate::rename::MultiRenameConfig,
    pub(crate) multirename_previews: Vec<crate::rename::RenamePreview>,
    pub(crate) multirename_active_field: usize,
    pub(crate) multirename_cursor_pos: usize,

    // Find Files
    pub(crate) find_query: crate::search::SearchQuery,
    pub(crate) find_results: Vec<crate::search::SearchResult>,
    pub(crate) find_is_searching: bool,
    pub(crate) find_cancel_flag: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    pub(crate) find_selected_idx: usize,
    pub(crate) find_active_field: usize,
    pub(crate) find_cursor_pos: usize,

    // File Compare
    pub(crate) file_compare: Option<crate::diff::FileComparison>,

    // Disk Usage Analyzer
    pub(crate) disk_usage_root: PathBuf,
    pub(crate) disk_usage_tab: crate::disk_usage::DiskUsageTab,
    pub(crate) disk_usage_scanning: bool,
    pub(crate) disk_usage_cancel_flag: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    pub(crate) disk_usage_tree: Option<crate::disk_usage::DiskUsageNode>,
    pub(crate) disk_usage_rows: Vec<crate::disk_usage::FlatTreeRow>,
    pub(crate) disk_usage_extensions: Vec<crate::disk_usage::ExtensionUsage>,
    pub(crate) disk_usage_top_files: Vec<crate::disk_usage::TopFileUsage>,
    pub(crate) disk_usage_categories: crate::disk_usage::CategoryBreakdown,
    pub(crate) disk_usage_total_size: u64,
    pub(crate) disk_usage_total_files: usize,
    pub(crate) disk_usage_total_dirs: usize,
    pub(crate) disk_usage_selected_path: Option<PathBuf>,
    pub(crate) disk_usage_selected_size: u64,
    pub(crate) disk_usage_selected_is_dir: bool,
    pub(crate) disk_usage_selected_row_idx: usize,
    pub(crate) disk_usage_scanned_files_live: usize,
    pub(crate) disk_usage_scanned_dirs_live: usize,
    pub(crate) disk_usage_scanned_bytes_live: u64,
    pub(crate) disk_usage_scanned_current_dir: String,

    // Archive Password
    pub(crate) modal_sub_field: usize,
    pub(crate) archive_password_input: String,
    pub(crate) archive_password_cursor_pos: usize,
    pub(crate) archive_password_visible: bool,

    // Import / Export
    pub(crate) import_source: crate::importer::ImportSourceType,
    pub(crate) import_file_path: String,
    pub(crate) import_options: crate::importer::ImportOptions,
    pub(crate) import_summary: Option<crate::importer::ImportSummary>,
    pub(crate) export_options: crate::importer::ExportOptions,
    pub(crate) export_status: Option<String>,

    // v0.5.0 features
    pub(crate) left_tabs: Vec<PaneTab>,
    pub(crate) active_left_tab: usize,
    pub(crate) right_tabs: Vec<PaneTab>,
    pub(crate) active_right_tab: usize,
    pub(crate) next_tab_id: usize,
    pub(crate) bandwidth_limit_kbps: u64,
    pub(crate) notifications_enabled: bool,
    pub(crate) touch_id_lock_sites: bool,
    pub(crate) sites_unlocked: bool,
    pub(crate) preferred_terminal: String,
    pub(crate) draft_proxy_jump: String,
    pub(crate) draft_ssh_key_path: String,
    pub(crate) draft_s3_region: String,
    pub(crate) draft_s3_bucket: String,
    pub(crate) draft_s3_path_style: bool,
    pub(crate) agent_keys: Vec<crate::ssh_control::AgentKey>,
    pub(crate) key_perm_warning: Option<u32>,
    pub(crate) preview_state: Option<FilePreviewState>,
    pub(crate) symlink_state: Option<CreateSymlinkState>,
    pub(crate) host_key_state: Option<HostKeyVerifyState>,
    pub(crate) live_tail_state: LiveTailState,
    pub(crate) backup_state: Option<EncryptedBackupState>,

    pub(crate) window_width: f32,
    pub(crate) window_height: f32,
    pub(crate) last_window_size_saved: std::time::Instant,
}


#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SiteNoticeKind {
    Success,
    Info,
    Error,
}


impl RusterView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let saved_state = load_app_state();
        let local_dir = saved_state.local_dir;
        let right_dir = saved_state.right_dir;
        let show_local_pane = saved_state.show_local_pane;
        let show_hidden = saved_state.show_hidden;
        let mut local_entries = read_local_directory(&local_dir, show_hidden);
        sort_entries(&mut local_entries, SortColumn::Name, true);
        let local_initial_idx = if local_entries.get(0).map(|e| e.name == "..").unwrap_or(false) && local_entries.len() > 1 { 1 } else { 0 };
        if let Some(first) = local_entries.get_mut(local_initial_idx) {
            if first.name != ".." {
                first.selected = true;
            }
        }
        let local_tree = build_local_tree(&local_dir, show_hidden);
        let mut right_entries = read_local_directory(&right_dir, show_hidden);
        sort_entries(&mut right_entries, SortColumn::Name, true);
        let right_initial_idx = if right_entries.get(0).map(|e| e.name == "..").unwrap_or(false) && right_entries.len() > 1 { 1 } else { 0 };
        if let Some(first) = right_entries.get_mut(right_initial_idx) {
            if first.name != ".." {
                first.selected = true;
            }
        }
        let right_tree = build_local_tree(&right_dir, show_hidden);

        let mut saved_sites = load_saved_sites().unwrap_or_else(default_saved_sites);
        saved_sites.sort_by(|a, b| {
            a.display_name()
                .to_lowercase()
                .cmp(&b.display_name().to_lowercase())
                .then_with(|| a.host.to_lowercase().cmp(&b.host.to_lowercase()))
                .then_with(|| a.username.to_lowercase().cmp(&b.username.to_lowercase()))
                .then_with(|| a.port.cmp(&b.port))
        });
        let draft_protocol = saved_sites
            .first()
            .map(|s| s.protocol)
            .unwrap_or(Protocol::Sftp);
        let draft_proxy_jump = saved_sites
            .first()
            .map(|s| s.proxy_jump.clone())
            .unwrap_or_default();
        let draft_ssh_key_path = saved_sites
            .first()
            .map(|s| s.ssh_key_path.clone())
            .unwrap_or_default();
        let draft_s3_region = saved_sites
            .first()
            .map(|s| s.s3_region.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "us-east-1".to_string());
        let draft_s3_bucket = saved_sites
            .first()
            .map(|s| s.s3_bucket.clone())
            .unwrap_or_default();
        let draft_s3_path_style = saved_sites
            .first()
            .map(|s| s.s3_path_style)
            .unwrap_or(false);
        let left_tab_title = local_dir
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "/".to_string());
        let right_tab_title = right_dir
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "/".to_string());
        let left_tabs = vec![PaneTab {
            id: 1,
            title: left_tab_title,
            local_dir: local_dir.clone(),
            remote_session_id: None,
        }];
        let right_tabs = vec![PaneTab {
            id: 2,
            title: right_tab_title,
            local_dir: right_dir.clone(),
            remote_session_id: None,
        }];
        let sites_unlocked = !saved_state.touch_id_lock_sites;
        crate::network::set_bandwidth_limit_kbps(saved_state.bandwidth_limit_kbps);

        let view = Self {
            focus_handle: cx.focus_handle(),
            locale: saved_state.locale,
            theme: saved_state.theme,
            active_pane: ActivePane::Local,
            show_local_pane,
            swap_panes: false,
            show_local_tree: false,
            show_remote_tree: false,
            show_hidden,
            show_function_bar: saved_state.show_function_bar,
            show_permissions: saved_state.show_permissions,
            date_format: saved_state.date_format,
            show_queue: false,
            show_local_filter: false,
            local_filter_query: String::new(),
            show_remote_filter: false,
            remote_filter_query: String::new(),
            session_dropdown_open: false,
            context_menu: None,
            favorite_paths: crate::config::load_favorite_paths(),
            favorites_menu_pane: None,

            local_scroll: UniformListScrollHandle::new(),
            remote_scroll: UniformListScrollHandle::new(),
            console_scroll: ScrollHandle::new(),

            local_dir,
            local_entries,
            local_tree,
            local_selected: local_initial_idx,
            shift_anchor_local: None,
            local_sort_col: SortColumn::Name,
            local_sort_asc: true,

            right_dir,
            right_entries,
            right_tree,
            right_selected: right_initial_idx,
            shift_anchor_remote: None,

            remote_flash: None,
            remote_flash_id: 0,

            sessions: Vec::new(),
            active_session_idx: 0,
            remote_sort_col: SortColumn::Name,
            remote_sort_asc: true,

            transfer_queue: Vec::new(),
            batch_scan_state: std::collections::HashMap::new(),
            max_concurrent_transfers: saved_state.max_concurrent_transfers,
            next_transfer_id: 1,
            next_batch_id: 1,
            expanded_batches: std::collections::HashSet::new(),
            expanded_folders: std::collections::HashSet::new(),

            col_size_width: 95.0,
            col_modified_width: if saved_state.date_format == DateFormat::Date { 85.0 } else { 145.0 },
            col_permissions_width: 85.0,
            resizing_column: None,
            queue_panel_height: saved_state.queue_panel_height,
            resizing_queue_panel: None,

            active_modal: ActiveModal::None,
            modal_input_text: String::new(),
            saved_sites,
            selected_site_idx: 0,
            draft_protocol,
            active_site_field: SiteEditField::None,
            site_password_input: String::new(),
            site_password_revealed: false,
            site_search_query: String::new(),
            site_proto_dropdown_open: false,
            site_cursor_pos: 0,
            site_selection_anchor: None,
            site_mouse_selecting: false,
            site_field_layouts: std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new())),
            collapsed_site_groups: std::collections::HashSet::new(),
            selected_site_group: None,
            custom_site_groups: Vec::new(),
            creating_site_folder: false,
            new_site_folder_name: String::new(),
            modal_cursor_pos: 0,
            site_error_message: None,
            site_notice: None,
            site_is_connecting: false,
            remote_error_banner: None,
            active_transfer: None,
            transfer_cancel_signal: None,

            server_log: Vec::new(),
            bottom_tab: BottomPanelTab::Transfers,
            show_transfer_log: false,
            transfer_error_prompt: None,
            transfer_overwrite_prompt: None,

            chmod_mode: 0o755,
            chmod_recursive: false,
            compress_format: crate::archive::ArchiveFormat::Zip,

            watched_remote_files: Vec::new(),
            editable_extensions: saved_state.editable_extensions,
            settings_editing_exts: false,
            settings_cursor_pos: 0,
            settings_lang_dropdown_open: false,

            update_status: None,
            update_copied_notice: false,
            sync_state: SyncState::default(),

            multirename_items: Vec::new(),
            multirename_config: crate::rename::MultiRenameConfig::default(),
            multirename_previews: Vec::new(),
            multirename_active_field: 0,
            multirename_cursor_pos: 0,

            find_query: crate::search::SearchQuery::default(),
            find_results: Vec::new(),
            find_is_searching: false,
            find_cancel_flag: None,
            find_selected_idx: 0,
            find_active_field: 0,
            find_cursor_pos: 0,

            file_compare: None,

            disk_usage_root: PathBuf::from("."),
            disk_usage_tab: crate::disk_usage::DiskUsageTab::Tree,
            disk_usage_scanning: false,
            disk_usage_cancel_flag: None,
            disk_usage_tree: None,
            disk_usage_rows: Vec::new(),
            disk_usage_extensions: Vec::new(),
            disk_usage_top_files: Vec::new(),
            disk_usage_categories: crate::disk_usage::CategoryBreakdown::default(),
            disk_usage_total_size: 0,
            disk_usage_total_files: 0,
            disk_usage_total_dirs: 0,
            disk_usage_selected_path: None,
            disk_usage_selected_size: 0,
            disk_usage_selected_is_dir: false,
            disk_usage_selected_row_idx: 0,
            disk_usage_scanned_files_live: 0,
            disk_usage_scanned_dirs_live: 0,
            disk_usage_scanned_bytes_live: 0,
            disk_usage_scanned_current_dir: String::new(),

            modal_sub_field: 0,
            archive_password_input: String::new(),
            archive_password_cursor_pos: 0,
            archive_password_visible: false,

            import_source: crate::importer::ImportSourceType::WinScp,
            import_file_path: String::new(),
            import_options: crate::importer::ImportOptions::default(),
            import_summary: None,
            export_options: crate::importer::ExportOptions::default(),
            export_status: None,

            left_tabs,
            active_left_tab: 0,
            right_tabs,
            active_right_tab: 0,
            next_tab_id: 3,
            bandwidth_limit_kbps: saved_state.bandwidth_limit_kbps,
            notifications_enabled: saved_state.notifications_enabled,
            touch_id_lock_sites: saved_state.touch_id_lock_sites,
            sites_unlocked,
            preferred_terminal: saved_state.preferred_terminal,
            draft_proxy_jump,
            draft_ssh_key_path,
            draft_s3_region,
            draft_s3_bucket,
            draft_s3_path_style,
            agent_keys: Vec::new(),
            key_perm_warning: None,
            preview_state: None,
            symlink_state: None,
            host_key_state: None,
            live_tail_state: LiveTailState::default(),
            backup_state: None,

            window_width: saved_state.window_width,
            window_height: saved_state.window_height,
            last_window_size_saved: std::time::Instant::now(),
            cursor_blink_visible: true,
            last_cursor_activity: std::time::Instant::now(),
        };

        cleanup_remote_edit_temp();
        Self::start_remote_edit_watcher(cx);
        Self::start_cursor_blink_timer(cx);
        view.apply_theme_to_window();
        view.trigger_background_update_check(cx);

        view
    }

    pub(crate) fn has_active_text_input(&self) -> bool {
        match self.active_modal {
            ActiveModal::SiteManager => self.active_site_field != SiteEditField::None,
            ActiveModal::NewFolder
            | ActiveModal::Rename
            | ActiveModal::GoToFolder
            | ActiveModal::Compress
            | ActiveModal::Extract
            | ActiveModal::MultiRename
            | ActiveModal::FindFiles
            | ActiveModal::CreateSymlink
            | ActiveModal::EncryptedBackup => true,
            ActiveModal::Settings => self.settings_editing_exts,
            ActiveModal::None => {
                (self.active_pane == ActivePane::Local && self.show_local_filter)
                    || (self.active_pane == ActivePane::Remote && self.show_remote_filter)
            }
            _ => false,
        }
    }

    pub(crate) fn reset_cursor_blink(&mut self) {
        self.cursor_blink_visible = true;
        self.last_cursor_activity = std::time::Instant::now();
    }

    fn start_cursor_blink_timer(cx: &mut Context<Self>) {
        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                loop {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(530))
                        .await;
                    let Ok(keep_running) = this.update(&mut cx, |view, cx| {
                        if view.has_active_text_input() {
                            if view.last_cursor_activity.elapsed()
                                >= std::time::Duration::from_millis(500)
                            {
                                view.cursor_blink_visible = !view.cursor_blink_visible;
                                cx.notify();
                            } else if !view.cursor_blink_visible {
                                view.cursor_blink_visible = true;
                                cx.notify();
                            }
                        } else if !view.cursor_blink_visible {
                            view.cursor_blink_visible = true;
                        }
                        true
                    }) else {
                        break;
                    };
                    if !keep_running {
                        break;
                    }
                }
            }
        })
        .detach();
    }

    pub(crate) fn log_server(&mut self, kind: ServerLogKind, msg: impl Into<String>) {
        let time_str = unsafe {
            let t = libc::time(std::ptr::null_mut());
            let mut tm: libc::tm = std::mem::zeroed();
            libc::localtime_r(&t, &mut tm);
            format!("{:02}:{:02}:{:02}", tm.tm_hour, tm.tm_min, tm.tm_sec)
        };
        self.server_log.push(ServerLogEntry {
            time: time_str,
            kind,
            message: msg.into(),
        });
        while self.server_log.len() > 200 {
            self.server_log.remove(0);
        }
        let last_idx = self.server_log.len().saturating_sub(1);
        self.console_scroll.scroll_to_item(last_idx);
    }

    pub fn i18n(&self) -> I18n {
        I18n::new(self.locale)
    }


    pub fn theme(&self) -> crate::theme::Theme {
        crate::theme::Theme::new(self.theme)
    }


    pub fn set_theme(&mut self, theme: crate::theme::ThemeMode, cx: &mut Context<Self>) {
        self.theme = theme;
        self.apply_theme_to_window();
        self.persist_app_state();
        cx.notify();
    }

    pub fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        let next = self.theme.toggle();
        self.set_theme(next, cx);
    }

    pub fn set_locale(&mut self, locale: crate::i18n::Locale, cx: &mut Context<Self>) {
        self.locale = locale;
        install_app_menus(cx, self.locale);
        self.persist_app_state();
        cx.notify();
    }

    pub fn apply_theme_to_window(&self) {
        crate::set_macos_window_appearance(self.theme.is_dark());
    }

    pub fn trigger_background_update_check(&self, cx: &mut Context<Self>) {
        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let res = std::thread::spawn(|| crate::update::fetch_latest_release()).join();
                if let Ok(Ok(Some(info))) = res {
                    let _ = this.update(&mut cx, |view, cx| {
                        view.update_status = Some(crate::update::UpdateStatus::Available(info));
                        view.active_modal = ActiveModal::Update;
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }

    pub fn check_for_updates(&mut self, user_initiated: bool, cx: &mut Context<Self>) {
        self.update_copied_notice = false;
        if user_initiated {
            self.active_modal = ActiveModal::Update;
            self.update_status = Some(crate::update::UpdateStatus::Checking);
            cx.notify();
        }

        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let res = std::thread::spawn(|| crate::update::fetch_latest_release()).join();
                let _ = this.update(&mut cx, |view, cx| {
                    match res {
                        Ok(Ok(Some(info))) => {
                            view.update_status = Some(crate::update::UpdateStatus::Available(info));
                            view.active_modal = ActiveModal::Update;
                        }
                        Ok(Ok(None)) => {
                            if user_initiated {
                                view.update_status = Some(crate::update::UpdateStatus::UpToDate(
                                    env!("CARGO_PKG_VERSION").to_string(),
                                ));
                                view.active_modal = ActiveModal::Update;
                            }
                        }
                        Ok(Err(err)) => {
                            if user_initiated {
                                view.update_status = Some(crate::update::UpdateStatus::Error(err));
                                view.active_modal = ActiveModal::Update;
                            }
                        }
                        Err(_) => {
                            if user_initiated {
                                view.update_status = Some(crate::update::UpdateStatus::Error(
                                    "Failed to check for updates".to_string(),
                                ));
                                view.active_modal = ActiveModal::Update;
                            }
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn copy_brew_command(&mut self) {
        self.update_copied_notice = true;
        let cmd = std::process::Command::new("pbcopy")
            .stdin(std::process::Stdio::piped())
            .spawn();
        if let Ok(mut child) = cmd {
            if let Some(mut stdin) = child.stdin.take() {
                use std::io::Write;
                let _ = stdin.write_all(b"brew update && brew upgrade --cask ruster");
            }
            let _ = child.wait();
        }
    }

    pub fn start_in_app_update(&mut self, version: String, cx: &mut Context<Self>) {
        self.update_status = Some(crate::update::UpdateStatus::Updating {
            version: version.clone(),
            message: "Příprava aktualizace...".to_string(),
        });
        cx.notify();

        let (tx, rx) = std::sync::mpsc::channel::<Result<String, String>>();
        let ver = version.clone();

        std::thread::spawn(move || {
            let res = crate::update::perform_in_app_update(&ver, |msg| {
                let _ = tx.send(Ok(msg));
            });
            match res {
                Ok(()) => {
                    let _ = tx.send(Ok("__DONE__".to_string()));
                }
                Err(e) => {
                    let _ = tx.send(Err(e));
                }
            }
        });

        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                loop {
                    let mut got_msg = false;
                    while let Ok(msg) = rx.try_recv() {
                        got_msg = true;
                        match msg {
                            Ok(text) if text == "__DONE__" => {
                                let _ = this.update(&mut cx, |view, cx| {
                                    view.update_status = Some(crate::update::UpdateStatus::ReadyToRestart {
                                        version: version.clone(),
                                    });
                                    cx.notify();
                                });
                                return;
                            }
                            Ok(progress_text) => {
                                let _ = this.update(&mut cx, |view, cx| {
                                    view.update_status = Some(crate::update::UpdateStatus::Updating {
                                        version: version.clone(),
                                        message: progress_text,
                                    });
                                    cx.notify();
                                });
                            }
                            Err(err) => {
                                let _ = this.update(&mut cx, |view, cx| {
                                    view.update_status = Some(crate::update::UpdateStatus::Error(err));
                                    cx.notify();
                                });
                                return;
                            }
                        }
                    }

                    if !got_msg {
                        cx.background_executor().timer(std::time::Duration::from_millis(50)).await;
                    }
                }
            }
        }).detach();
    }

    pub(crate) fn persist_app_state(&self) {
        let _ = save_app_state(
            self.show_local_pane,
            self.show_hidden,
            self.show_function_bar,
            self.show_permissions,
            self.date_format,
            &self.local_dir,
            &self.right_dir,
            self.max_concurrent_transfers,
            &self.editable_extensions,
            self.window_width,
            self.window_height,
            self.queue_panel_height,
            self.theme,
            self.locale,
            self.bandwidth_limit_kbps,
            self.notifications_enabled,
            self.touch_id_lock_sites,
            &self.preferred_terminal,
        );
    }

}

impl Render for RusterView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if crate::drag_macos::take_needs_refresh_after_drag() {
            self.reload_local();
            if self.sessions.is_empty() {
                self.reload_right();
            }
        }
        if !window.is_fullscreen() {
            let cur_size = window.viewport_size();
            let cur_w: f32 = cur_size.width.into();
            let cur_h: f32 = cur_size.height.into();
            if cur_w >= 600.0 && cur_h >= 400.0 {
                if (cur_w - self.window_width).abs() > 2.0 || (cur_h - self.window_height).abs() > 2.0 {
                    self.window_width = cur_w;
                    self.window_height = cur_h;
                    if self.last_window_size_saved.elapsed() > std::time::Duration::from_millis(400) {
                        self.last_window_size_saved = std::time::Instant::now();
                        self.persist_app_state();
                    }
                }
            }
        }

        if !self.focus_handle.is_focused(window) {
            window.focus(&self.focus_handle);
        }
        let t = self.i18n();
        let theme = self.theme();

        div()
            .id("ruster-root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                this.handle_key_down(event, cx);
            }))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if let Some(state) = this.resizing_column {
                    let current_x = f32::from(event.position.x);
                    let delta = current_x - state.start_mouse_x;
                    match state.col_index {
                        0 => {
                            this.col_size_width = (state.initial_size_w - delta).clamp(45.0, 300.0);
                        }
                        1 => {
                            let new_size = (state.initial_size_w + delta).clamp(45.0, 300.0);
                            let actual_delta = new_size - state.initial_size_w;
                            this.col_size_width = new_size;
                            let min_mod = if this.date_format == DateFormat::Date { 45.0 } else { 55.0 };
                            this.col_modified_width = (state.initial_modified_w - actual_delta).clamp(min_mod, 300.0);
                        }
                        2 => {
                            let min_mod = if this.date_format == DateFormat::Date { 45.0 } else { 55.0 };
                            let new_mod = (state.initial_modified_w + delta).clamp(min_mod, 300.0);
                            let actual_delta = new_mod - state.initial_modified_w;
                            this.col_modified_width = new_mod;
                            this.col_permissions_width = (state.initial_permissions_w - actual_delta).clamp(40.0, 200.0);
                        }
                        _ => {}
                    }
                    cx.notify();
                }
                if let Some(state) = this.resizing_queue_panel {
                    let current_y = f32::from(event.position.y);
                    let delta = current_y - state.start_mouse_y;
                    let max_h = (this.window_height - 180.0).max(120.0);
                    this.queue_panel_height = (state.initial_height - delta).clamp(60.0, max_h);
                    cx.notify();
                }
                if this.site_mouse_move(event) {
                    cx.notify();
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                let mut changed = false;
                if this.site_mouse_selecting {
                    this.site_mouse_selecting = false;
                    changed = true;
                }
                if this.resizing_column.is_some() {
                    this.resizing_column = None;
                    changed = true;
                }
                if this.resizing_queue_panel.is_some() {
                    this.resizing_queue_panel = None;
                    this.persist_app_state();
                    changed = true;
                }
                if changed {
                    cx.notify();
                }
            }))
            // Native macOS Menu & Shortcut Action Handlers
            .on_action(cx.listener(|this, _: &OpenSiteManager, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_site_manager();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleDualPane, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.show_local_pane = !this.show_local_pane;
                if !this.show_local_pane {
                    this.active_pane = ActivePane::Remote;
                }
                this.persist_app_state();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SwapPanes, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.swap_panes = !this.swap_panes;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleLocalTree, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.show_local_tree = !this.show_local_tree;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleRemoteTree, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.show_remote_tree = !this.show_remote_tree;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleHiddenFiles, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.show_hidden = !this.show_hidden;
                this.reload_local();
                this.persist_app_state();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleTransferQueue, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                if this.is_transfer_in_progress() {
                    return;
                }
                this.show_queue = !this.show_queue;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleFunctionBar, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.show_function_bar = !this.show_function_bar;
                this.persist_app_state();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleQuickFilter, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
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
            }))
            .on_action(cx.listener(|this, _: &RefreshPanes, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.reload_local();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SwitchLanguage, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.active_modal = ActiveModal::Settings;
                this.settings_lang_dropdown_open = true;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleTheme, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.toggle_theme(cx);
            }))
            .on_action(cx.listener(|this, _: &OpenSelected, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_selected_item(cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &EditSelected, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_selected_item(cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &CopySelected, _, cx| {
                if this.active_modal == ActiveModal::SiteManager && this.active_site_field != SiteEditField::None {
                    this.site_copy_selection(cx);
                    cx.notify();
                    return;
                }
                if this.active_modal != ActiveModal::None { return; }
                this.copy_selected_item(false, cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &MoveSelected, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.copy_selected_item(true, cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &NewFolderModal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_new_folder_modal();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &RenameModal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_rename_modal();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &DeleteModal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_delete_modal();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &PermissionsModal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_chmod_modal();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SynchronizeModal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_sync_modal(cx);
            }))
            .on_action(cx.listener(|this, _: &RevealInFinder, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.reveal_selected_in_finder(cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &OpenInTerminal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_selected_in_terminal(cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SelectAllItems, _, cx| {
                if this.active_modal == ActiveModal::SiteManager && this.active_site_field != SiteEditField::None {
                    this.site_select_all();
                    cx.notify();
                    return;
                }
                if this.active_modal != ActiveModal::None { return; }
                this.select_all_in_active_pane();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &GoToFolderModal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_go_to_folder_modal();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &CompressModal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_compress_modal();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ExtractModal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_extract_modal();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &MultiRenameModal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_multirename_modal();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &FindFilesModal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_find_files_modal();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &FileCompareModal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_file_compare_modal();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &DiskUsageModal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_disk_usage_modal(cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &CheckForUpdates, _, cx| {
                this.check_for_updates(true, cx);
            }))
            .on_action(cx.listener(|this, _: &crate::ImportModal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_import_modal();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &crate::ExportModal, _, cx| {
                if this.active_modal != ActiveModal::None { return; }
                this.open_export_modal();
                cx.notify();
            }))
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.root_bg())
            .text_color(theme.text_primary())
            // 1. Minimalist Top Bar
            .child(self.render_top_bar(cx))
            // 2. Dual or Single Pane Workspace
            .child(
                div()
                    .flex_1()
                    .flex()
                    .w_full()
                    .overflow_hidden()
                    .when(!self.show_local_pane, |el| {
                        el.child(
                            div()
                                .size_full()
                                .flex()
                                .flex_col()
                                .overflow_hidden()
                                .child(self.render_remote_pane(cx)),
                        )
                    })
                    .when(self.show_local_pane && !self.swap_panes, |el| {
                        el.child(
                            div()
                                .w_1_2()
                                .h_full()
                                .flex()
                                .flex_col()
                                .overflow_hidden()
                                .child(self.render_local_pane(cx)),
                        )
                        .child(div().w(px(1.0)).h_full().bg(theme.border()))
                        .child(
                            div()
                                .w_1_2()
                                .h_full()
                                .flex()
                                .flex_col()
                                .overflow_hidden()
                                .child(self.render_remote_pane(cx)),
                        )
                    })
                    .when(self.show_local_pane && self.swap_panes, |el| {
                        el.child(
                            div()
                                .w_1_2()
                                .h_full()
                                .flex()
                                .flex_col()
                                .overflow_hidden()
                                .child(self.render_remote_pane(cx)),
                        )
                        .child(div().w(px(1.0)).h_full().bg(theme.border()))
                        .child(
                            div()
                                .w_1_2()
                                .h_full()
                                .flex()
                                .flex_col()
                                .overflow_hidden()
                                .child(self.render_local_pane(cx)),
                        )
                    }),
            )
            // 4. Transfer Queue & Server Console Dock (auto-shown on server activity/transfer)
            .when(self.show_queue || self.is_transfer_in_progress(), |el| {
                el.child(self.render_queue_resize_handle(cx))
                    .child(self.render_transfer_queue_panel(cx))
            })
            // 5. Bottom Function Bar (Total Commander F3..F8 buttons)
            .when(self.show_function_bar, |el| {
                el.child(self.render_bottom_function_bar(cx))
            })
            // 5. Connection Dropdown Popover
            .when(self.session_dropdown_open, |el| {
                el.child(self.render_session_dropdown_popover(cx))
            })
            // 6. Right-Click Context Menu
            .when_some(self.context_menu.clone(), |el, menu| {
                el.child(self.render_context_menu(&menu, cx))
            })
            // 7. Modals
            .when(self.active_modal == ActiveModal::SiteManager, |el| {
                el.child(self.render_site_manager_modal(cx))
            })
            .when(self.active_modal == ActiveModal::Permissions, |el| {
                el.child(self.render_chmod_modal(cx))
            })
            .when(self.active_modal == ActiveModal::Synchronize, |el| {
                el.child(self.render_sync_modal(cx))
            })
            .when(self.active_modal == ActiveModal::NewFolder, |el| {
                el.child(self.render_text_input_modal(
                    t.modal_new_folder_title(),
                    t.btn_create(),
                    true,
                    cx,
                ))
            })
            .when(self.active_modal == ActiveModal::Rename, |el| {
                el.child(self.render_text_input_modal(
                    t.modal_rename_title(),
                    t.btn_save(),
                    false,
                    cx,
                ))
            })
            .when(self.active_modal == ActiveModal::DeleteConfirm, |el| {
                el.child(self.render_delete_modal(cx))
            })
            .when(self.active_modal == ActiveModal::GoToFolder, |el| {
                el.child(self.render_text_input_modal(
                    t.modal_go_to_folder_title(),
                    t.btn_go(),
                    false,
                    cx,
                ))
            })
            .when(self.active_modal == ActiveModal::Compress, |el| {
                el.child(self.render_compress_modal(cx))
            })
            .when(self.active_modal == ActiveModal::Extract, |el| {
                el.child(self.render_extract_modal(cx))
            })
            .when(self.active_modal == ActiveModal::TransferProgress, |el| {
                el.child(self.render_transfer_modal(cx))
            })
            .when(self.active_modal == ActiveModal::TransferError, |el| {
                if let Some(prompt) = self.transfer_error_prompt.clone() {
                    el.child(self.render_transfer_error_modal(prompt, cx))
                } else {
                    el
                }
            })
            .when(self.active_modal == ActiveModal::TransferOverwrite, |el| {
                if let Some(prompt) = self.transfer_overwrite_prompt.clone() {
                    el.child(self.render_transfer_overwrite_modal(prompt, cx))
                } else {
                    el
                }
            })
            .when(self.active_modal == ActiveModal::DisconnectConfirm, |el| {
                el.child(self.render_disconnect_confirm_modal(cx))
            })
            .when(self.active_modal == ActiveModal::Settings, |el| {
                el.child(self.render_settings_modal(cx))
            })
            .when(self.active_modal == ActiveModal::Update, |el| {
                el.child(self.render_update_modal(cx))
            })
            .when(self.active_modal == ActiveModal::MultiRename, |el| {
                el.child(self.render_multirename_modal(cx))
            })
            .when(self.active_modal == ActiveModal::FindFiles, |el| {
                el.child(self.render_find_files_modal(cx))
            })
            .when(self.active_modal == ActiveModal::FileCompare, |el| {
                el.child(self.render_file_compare_modal(cx))
            })
            .when(self.active_modal == ActiveModal::DiskUsage, |el| {
                el.child(self.render_disk_usage_modal(cx))
            })
            .when(self.active_modal == ActiveModal::ImportConfig, |el| {
                el.child(self.render_import_modal(cx))
            })
            .when(self.active_modal == ActiveModal::ExportConfig, |el| {
                el.child(self.render_export_modal(cx))
            })
            .when(self.active_modal == ActiveModal::FilePreview, |el| {
                el.child(self.render_file_preview_modal(cx))
            })
            .when(self.active_modal == ActiveModal::CreateSymlink, |el| {
                el.child(self.render_create_symlink_modal(cx))
            })
            .when(self.active_modal == ActiveModal::HostKeyVerify, |el| {
                el.child(self.render_host_key_verify_modal(cx))
            })
            .when(self.active_modal == ActiveModal::EncryptedBackup, |el| {
                el.child(self.render_encrypted_backup_modal(cx))
            })
    }
}

impl Drop for RusterView {
    fn drop(&mut self) {
        if let Some(ref flag) = self.live_tail_state.stop_flag {
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.persist_app_state();
    }
}
