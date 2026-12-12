use std::collections::HashMap;
use std::path::PathBuf;
use gpui::{
    div, prelude::*, px, rgb, rgba, Context, FocusHandle, KeyDownEvent,
    MouseButton, MouseMoveEvent, Point, Render, ScrollHandle, ScrollStrategy,
    UniformListScrollHandle, Window,
};

use crate::config::{
    cleanup_remote_edit_temp, load_app_state, load_saved_sites, save_app_state,
    save_password_to_keychain, save_sites_to_disk,
};
use crate::icons::render_icon;
use crate::i18n::{I18n, Locale};
use crate::model::{
    apply_local_chmod, build_local_tree, calculate_local_dir_size, copy_local_item_with_progress,
    create_local_folder, default_saved_sites, delete_local_item, is_editable_file,
    move_local_item_with_progress, read_local_directory, rename_local_item, sort_entries,
    ActiveModal, ActivePane, ActiveTransferState, BatchScanState, BottomPanelTab, DateFormat, FileEntry, OverwriteAction, PaneFlash, Protocol,
    RemoteSession, SavedSiteProfile, ServerLogEntry, ServerLogKind, SiteEditField, SortColumn,
    SyncAction, SyncItem, SyncState,
    TransferDirection, TransferErrorAction, TransferErrorPromptState, TransferOverwritePromptState, TransferQueueItem, TransferStatus, TreeNode, WatchedRemoteFile,
};
use crate::network::{
    calculate_remote_dir_size,
    download_from_remote_with_progress_and_log,
    list_remote_directory, remote_chmod, remote_delete, remote_mkdir, remote_rename,
    sanitize_host_and_path,
    upload_to_remote_with_progress_and_log,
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

    pub(crate) window_width: f32,
    pub(crate) window_height: f32,
    pub(crate) last_window_size_saved: std::time::Instant,
}

#[derive(Clone, Debug)]
enum TransferKind {
    Download {
        protocol: Protocol,
        host: String,
        port: u16,
        username: String,
        password: Option<String>,
        remote_path: String,
        local_path: PathBuf,
        is_dir: bool,
        remove_source: bool,
    },
    Upload {
        protocol: Protocol,
        host: String,
        port: u16,
        username: String,
        password: Option<String>,
        local_path: PathBuf,
        remote_path: String,
        is_dir: bool,
        remove_source: bool,
    },
    Local {
        src: PathBuf,
        dest: PathBuf,
        remove_source: bool,
    },
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SiteNoticeKind {
    Success,
    Info,
    Error,
}

#[derive(Clone, Debug)]
pub(crate) struct TransferTask {
    queue_id: usize,
    filename: String,
    source_display: String,
    target_display: String,
    size_bytes: u64,
    kind: TransferKind,
}

#[derive(Clone, Debug)]
enum TransferProgressUpdate {
    BatchInitialized {
        total_items: usize,
        total_bytes: u64,
    },
    ItemStarted {
        filename: String,
        src: String,
        target: String,
        size_bytes: u64,
        queue_id: usize,
    },
    Progress {
        queue_id: usize,
        bytes_transferred: u64,
        total_bytes: u64,
        speed_mbps: f64,
        eta_seconds: Option<u64>,
    },
    ItemDone {
        queue_id: usize,
        size_bytes: u64,
    },
    ItemFailed {
        queue_id: usize,
        error: String,
    },
    PromptError {
        queue_id: usize,
        filename: String,
        src: String,
        target: String,
        error: String,
        resp_tx: std::sync::mpsc::Sender<TransferErrorAction>,
    },
    PromptOverwrite {
        queue_id: usize,
        filename: String,
        src: String,
        target: String,
        remote_size: u64,
        local_size: u64,
        resp_tx: std::sync::mpsc::Sender<OverwriteAction>,
    },
    DiscoveredItems {
        items: Vec<TransferQueueItem>,
    },
    ScanProgress {
        batch_id: usize,
        is_scanning: bool,
        current_path: String,
        dirs_scanned: usize,
        files_found: usize,
        bytes_found: u64,
    },
    Log {
        kind: ServerLogKind,
        message: String,
    },
    AllFinished,
}

fn check_and_mark_completed_parents(queue: &mut [TransferQueueItem]) {
    for _ in 0..10 {
        let mut stats: std::collections::HashMap<usize, (usize, usize, u64)> = std::collections::HashMap::new();
        for c in queue.iter() {
            if let Some(pid) = c.parent_id {
                let entry = stats.entry(pid).or_insert((0, 0, 0));
                entry.0 += 1;
                if c.status == TransferStatus::Completed {
                    entry.1 += 1;
                }
                entry.2 += c.size_bytes;
            }
        }
        let mut changed = false;
        for item in queue.iter_mut() {
            if item.is_dir && item.status != TransferStatus::Completed {
                if let Some(&(child_count, completed_count, total_bytes)) = stats.get(&item.id) {
                    if child_count > 0 && child_count == completed_count {
                        item.status = TransferStatus::Completed;
                        item.size_bytes = total_bytes;
                        item.transferred_bytes = total_bytes;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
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
            | ActiveModal::FindFiles => true,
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

    pub fn theme(&self) -> crate::theme::Theme {
        crate::theme::Theme::new(self.theme)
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
        );
    }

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
            let dir = match self.active_pane {
                ActivePane::Local => Some(&self.local_dir),
                ActivePane::Remote if self.sessions.is_empty() => Some(&self.right_dir),
                _ => None,
            };
            if let Some(dir) = dir {
                cx.reveal_path(dir);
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

    pub(crate) fn copy_items(
        &mut self,
        items: Vec<FileEntry>,
        from_pane: ActivePane,
        remove_source: bool,
        cx: &mut Context<Self>,
    ) {
        if items.is_empty() {
            return;
        }

        let direction = match from_pane {
            ActivePane::Local => TransferDirection::Upload,
            ActivePane::Remote => TransferDirection::Download,
        };

        let batch_id = self.next_batch_id;
        self.next_batch_id += 1;

        let mut tasks = Vec::new();

        match from_pane {
            ActivePane::Local => {
                if self.sessions.is_empty() {
                    for entry in &items {
                        let qid = self.next_transfer_id;
                        self.next_transfer_id += 1;
                        let src = PathBuf::from(&entry.path);
                        let dest = self.right_dir.join(&entry.name);
                        let is_dir = entry.is_dir;
                        self.transfer_queue.push(TransferQueueItem {
                            id: qid,
                            batch_id,
                            filename: entry.name.clone(),
                            source_path: entry.path.clone(),
                            target_path: dest.to_string_lossy().to_string(),
                            direction: TransferDirection::Upload,
                            protocol: Protocol::Sftp,
                            size_bytes: if is_dir { 0 } else { entry.size },
                            transferred_bytes: 0,
                            speed_mbps: 0.0,
                            status: TransferStatus::Queued,
                            is_dir,
                            parent_id: None,
                        });
                        tasks.push(TransferTask {
                            queue_id: qid,
                            filename: entry.name.clone(),
                            source_display: entry.path.clone(),
                            target_display: dest.to_string_lossy().to_string(),
                            size_bytes: entry.size,
                            kind: TransferKind::Local {
                                src,
                                dest,
                                remove_source,
                            },
                        });
                    }
                } else if let Some(session) = self.sessions.get(self.active_session_idx) {
                    let protocol = session.protocol;
                    let host = session.host.clone();
                    let port = session.port;
                    let username = session.username.clone();
                    let target_dir = session.current_path.clone();
                    let password = session.password.clone();

                    for entry in &items {
                        let qid = self.next_transfer_id;
                        self.next_transfer_id += 1;
                        let target_path = format!("{}/{}", target_dir.trim_end_matches('/'), entry.name);
                        let is_dir = entry.is_dir;
                        self.transfer_queue.push(TransferQueueItem {
                            id: qid,
                            batch_id,
                            filename: entry.name.clone(),
                            source_path: entry.path.clone(),
                            target_path: target_path.clone(),
                            direction: TransferDirection::Upload,
                            protocol,
                            size_bytes: if is_dir { 0 } else { entry.size },
                            transferred_bytes: 0,
                            speed_mbps: 0.0,
                            status: TransferStatus::Queued,
                            is_dir,
                            parent_id: None,
                        });
                        tasks.push(TransferTask {
                            queue_id: qid,
                            filename: entry.name.clone(),
                            source_display: entry.path.clone(),
                            target_display: target_path.clone(),
                            size_bytes: entry.size,
                            kind: TransferKind::Upload {
                                protocol,
                                host: host.clone(),
                                port,
                                username: username.clone(),
                                password: password.clone(),
                                local_path: PathBuf::from(&entry.path),
                                remote_path: target_path,
                                is_dir: entry.is_dir,
                                remove_source,
                            },
                        });
                    }
                }
            }
            ActivePane::Remote => {
                if self.sessions.is_empty() {
                    for entry in &items {
                        let qid = self.next_transfer_id;
                        self.next_transfer_id += 1;
                        let src = PathBuf::from(&entry.path);
                        let dest = self.local_dir.join(&entry.name);
                        let is_dir = entry.is_dir;
                        self.transfer_queue.push(TransferQueueItem {
                            id: qid,
                            batch_id,
                            filename: entry.name.clone(),
                            source_path: entry.path.clone(),
                            target_path: dest.to_string_lossy().to_string(),
                            direction: TransferDirection::Download,
                            protocol: Protocol::Sftp,
                            size_bytes: if is_dir { 0 } else { entry.size },
                            transferred_bytes: 0,
                            speed_mbps: 0.0,
                            status: TransferStatus::Queued,
                            is_dir,
                            parent_id: None,
                        });
                        tasks.push(TransferTask {
                            queue_id: qid,
                            filename: entry.name.clone(),
                            source_display: entry.path.clone(),
                            target_display: dest.to_string_lossy().to_string(),
                            size_bytes: entry.size,
                            kind: TransferKind::Local {
                                src,
                                dest,
                                remove_source,
                            },
                        });
                    }
                } else if let Some(session) = self.sessions.get(self.active_session_idx) {
                    let protocol = session.protocol;
                    let host = session.host.clone();
                    let port = session.port;
                    let username = session.username.clone();
                    let password = session.password.clone();

                    for entry in &items {
                        let qid = self.next_transfer_id;
                        self.next_transfer_id += 1;
                        let target_path = self.local_dir.join(&entry.name);
                        let is_dir = entry.is_dir;
                        self.transfer_queue.push(TransferQueueItem {
                            id: qid,
                            batch_id,
                            filename: entry.name.clone(),
                            source_path: entry.path.clone(),
                            target_path: target_path.to_string_lossy().to_string(),
                            direction: TransferDirection::Download,
                            protocol,
                            size_bytes: if is_dir { 0 } else { entry.size },
                            transferred_bytes: 0,
                            speed_mbps: 0.0,
                            status: TransferStatus::Queued,
                            is_dir,
                            parent_id: None,
                        });
                        tasks.push(TransferTask {
                            queue_id: qid,
                            filename: entry.name.clone(),
                            source_display: entry.path.clone(),
                            target_display: target_path.to_string_lossy().to_string(),
                            size_bytes: entry.size,
                            kind: TransferKind::Download {
                                protocol,
                                host: host.clone(),
                                port,
                                username: username.clone(),
                                password: password.clone(),
                                remote_path: entry.path.clone(),
                                local_path: target_path,
                                is_dir: entry.is_dir,
                                remove_source,
                            },
                        });
                    }
                }
            }
        }

        self.dispatch_transfer_tasks(tasks, direction, batch_id, cx);
    }

    pub(crate) fn handle_external_paths_drop(
        &mut self,
        paths: &gpui::ExternalPaths,
        target_pane: ActivePane,
        cx: &mut Context<Self>,
    ) {
        if let Some((source_pane, entries)) = crate::drag_macos::take_active_internal_drag() {
            if source_pane != target_pane {
                self.copy_items(entries, source_pane, false, cx);
                cx.notify();
            }
            return;
        }

        let mut entries = Vec::new();
        for p in paths.paths() {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if name.is_empty() {
                continue;
            }
            let meta = std::fs::symlink_metadata(p).ok();
            let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            let is_symlink = meta
                .as_ref()
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false);
            let size = meta
                .as_ref()
                .map(|m| if m.is_dir() { 0 } else { m.len() })
                .unwrap_or(0);
            entries.push(FileEntry {
                name,
                path: p.to_string_lossy().to_string(),
                is_dir,
                is_symlink,
                size,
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
            });
        }

        if entries.is_empty() {
            return;
        }

        match target_pane {
            ActivePane::Remote => {
                self.copy_items(entries, ActivePane::Local, false, cx);
            }
            ActivePane::Local => {
                let batch_id = self.next_batch_id;
                self.next_batch_id += 1;
                let mut tasks = Vec::new();
                for entry in &entries {
                    let qid = self.next_transfer_id;
                    self.next_transfer_id += 1;
                    let src = PathBuf::from(&entry.path);
                    let dest = self.local_dir.join(&entry.name);
                    if src == dest {
                        continue;
                    }
                    self.transfer_queue.push(TransferQueueItem {
                        id: qid,
                        batch_id,
                        filename: entry.name.clone(),
                        source_path: entry.path.clone(),
                        target_path: dest.to_string_lossy().to_string(),
                        direction: TransferDirection::Download,
                        protocol: Protocol::Sftp,
                        size_bytes: if entry.is_dir { 0 } else { entry.size },
                        transferred_bytes: 0,
                        speed_mbps: 0.0,
                        status: TransferStatus::Queued,
                        is_dir: entry.is_dir,
                        parent_id: None,
                    });
                    tasks.push(TransferTask {
                        queue_id: qid,
                        filename: entry.name.clone(),
                        source_display: entry.path.clone(),
                        target_display: dest.to_string_lossy().to_string(),
                        size_bytes: entry.size,
                        kind: TransferKind::Local {
                            src,
                            dest,
                            remove_source: false,
                        },
                    });
                }
                self.dispatch_transfer_tasks(tasks, TransferDirection::Download, batch_id, cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn dispatch_transfer_tasks(
        &mut self,
        tasks: Vec<TransferTask>,
        direction: TransferDirection,
        batch_id: usize,
        cx: &mut Context<Self>,
    ) {
        if tasks.is_empty() {
            return;
        }

        let total_items = tasks.len();
        let total_bytes: u64 = tasks
            .iter()
            .filter(|t| !matches!(t.kind, TransferKind::Download { is_dir: true, .. } | TransferKind::Upload { is_dir: true, .. }))
            .map(|t| t.size_bytes)
            .sum();
        let has_dirs = tasks.iter().any(|t| match &t.kind {
            TransferKind::Download { is_dir, .. } | TransferKind::Upload { is_dir, .. } => *is_dir,
            TransferKind::Local { src, .. } => src.is_dir(),
        });
        let first_filename = tasks.first().map(|t| t.filename.clone()).unwrap_or_default();
        let first_src = tasks.first().map(|t| t.source_display.clone()).unwrap_or_default();
        let first_target = tasks.first().map(|t| t.target_display.clone()).unwrap_or_default();
        let first_size = tasks.first().map(|t| t.size_bytes).unwrap_or(0);

        self.active_transfer = Some(ActiveTransferState {
            direction,
            total_items,
            current_item_index: 1,
            current_filename: first_filename,
            source_path: first_src.clone(),
            target_path: first_target,
            file_bytes_transferred: 0,
            file_bytes_total: first_size,
            total_bytes_transferred: 0,
            total_bytes,
            speed_mbps: 0.0,
            eta_seconds: None,
            is_scanning: has_dirs,
            is_completed: false,
            error_message: None,
        });
        if has_dirs {
            self.batch_scan_state.insert(
                batch_id,
                BatchScanState {
                    is_scanning: true,
                    current_path: first_src,
                    dirs_scanned: 0,
                    files_found: 0,
                    bytes_found: total_bytes,
                },
            );
        }
        // Do not popup a blocking modal window - keep workflow smooth like FileZilla
        self.active_modal = ActiveModal::None;
        self.show_queue = true;
        self.bottom_tab = BottomPanelTab::Split;
        cx.notify();

        let (tx, rx) = std::sync::mpsc::channel::<TransferProgressUpdate>();
        let cancel_signal = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.transfer_cancel_signal = Some(std::sync::Arc::clone(&cancel_signal));
        let cancel_signal_bg = std::sync::Arc::clone(&cancel_signal);
        let cancel_signal_ui = std::sync::Arc::clone(&cancel_signal);

        let bg_tasks = tasks.clone();
        let max_workers = if let Some(session) = self.sessions.get(self.active_session_idx) {
            session.max_connections.max(self.max_concurrent_transfers).clamp(1, 10)
        } else {
            self.max_concurrent_transfers.clamp(1, 10)
        };

        // Spawn background coordinator + worker pool (concurrent directory discovery + file transfers)
        std::thread::spawn(move || {
            enum WorkItem {
                ScanRemoteDir {
                    queue_id: usize,
                    protocol: Protocol,
                    host: String,
                    port: u16,
                    username: String,
                    password: Option<String>,
                    remote_path: String,
                    local_path: PathBuf,
                    remove_source: bool,
                },
                ScanLocalDir {
                    queue_id: usize,
                    direction: TransferDirection,
                    protocol: Protocol,
                    host: String,
                    port: u16,
                    username: String,
                    password: Option<String>,
                    src_path: PathBuf,
                    dest_path: String,
                    is_remote_upload: bool,
                    remove_source: bool,
                },
                TransferFile(TransferTask),
            }

            struct WorkQueueState {
                queue: std::collections::VecDeque<WorkItem>,
                pending_scans: usize,
            }

            struct ScanCounters {
                dirs_scanned: usize,
                files_found: usize,
                bytes_found: u64,
            }

            let mut initial_queue = std::collections::VecDeque::new();
            let mut initial_pending_scans = 0usize;
            let mut initial_files = 0usize;
            let mut initial_bytes = 0u64;
            let mut first_scan_path = String::new();

            for t in &bg_tasks {
                if cancel_signal_bg.load(std::sync::atomic::Ordering::SeqCst) {
                    let _ = tx.send(TransferProgressUpdate::AllFinished);
                    return;
                }
                match &t.kind {
                    TransferKind::Download { protocol, host, port, username, password, remote_path, local_path, is_dir, remove_source } => {
                        if *is_dir {
                            let _ = std::fs::create_dir_all(local_path);
                            if first_scan_path.is_empty() {
                                first_scan_path = remote_path.clone();
                            }
                            initial_pending_scans += 1;
                            initial_queue.push_back(WorkItem::ScanRemoteDir {
                                queue_id: t.queue_id,
                                protocol: *protocol,
                                host: host.clone(),
                                port: *port,
                                username: username.clone(),
                                password: password.clone(),
                                remote_path: remote_path.clone(),
                                local_path: local_path.clone(),
                                remove_source: *remove_source,
                            });
                        } else {
                            initial_files += 1;
                            initial_bytes += t.size_bytes;
                            initial_queue.push_back(WorkItem::TransferFile(t.clone()));
                        }
                    }
                    TransferKind::Upload { protocol, host, port, username, password, local_path, remote_path, is_dir, remove_source } => {
                        if *is_dir {
                            let _ = remote_mkdir(*protocol, host, *port, username, password.as_deref(), remote_path);
                            if first_scan_path.is_empty() {
                                first_scan_path = local_path.to_string_lossy().to_string();
                            }
                            initial_pending_scans += 1;
                            initial_queue.push_back(WorkItem::ScanLocalDir {
                                queue_id: t.queue_id,
                                direction: TransferDirection::Upload,
                                protocol: *protocol,
                                host: host.clone(),
                                port: *port,
                                username: username.clone(),
                                password: password.clone(),
                                src_path: local_path.clone(),
                                dest_path: remote_path.clone(),
                                is_remote_upload: true,
                                remove_source: *remove_source,
                            });
                        } else {
                            initial_files += 1;
                            initial_bytes += t.size_bytes;
                            initial_queue.push_back(WorkItem::TransferFile(t.clone()));
                        }
                    }
                    TransferKind::Local { src, dest, remove_source } => {
                        if src.is_dir() && crate::archive::split_archive_path(src).is_none() {
                            let _ = std::fs::create_dir_all(dest);
                            if first_scan_path.is_empty() {
                                first_scan_path = src.to_string_lossy().to_string();
                            }
                            initial_pending_scans += 1;
                            initial_queue.push_back(WorkItem::ScanLocalDir {
                                queue_id: t.queue_id,
                                direction: TransferDirection::Download,
                                protocol: Protocol::Sftp,
                                host: String::new(),
                                port: 22,
                                username: String::new(),
                                password: None,
                                src_path: src.clone(),
                                dest_path: dest.to_string_lossy().to_string(),
                                is_remote_upload: false,
                                remove_source: *remove_source,
                            });
                        } else {
                            initial_files += 1;
                            initial_bytes += t.size_bytes;
                            initial_queue.push_back(WorkItem::TransferFile(t.clone()));
                        }
                    }
                }
            }

            if initial_queue.is_empty() {
                let _ = tx.send(TransferProgressUpdate::AllFinished);
                return;
            }

            if initial_pending_scans > 0 {
                let _ = tx.send(TransferProgressUpdate::ScanProgress {
                    batch_id,
                    is_scanning: true,
                    current_path: first_scan_path,
                    dirs_scanned: 0,
                    files_found: initial_files,
                    bytes_found: initial_bytes,
                });
            } else {
                let _ = tx.send(TransferProgressUpdate::BatchInitialized {
                    total_items: initial_files,
                    total_bytes: initial_bytes,
                });
            }

            let num_workers = if initial_pending_scans == 0 {
                max_workers.clamp(1, 8).min(initial_queue.len())
            } else {
                max_workers.clamp(1, 8)
            };

            let next_disc_id = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(
                1_000_000 + batch_id.saturating_mul(1_000_000),
            ));
            let scan_counters = std::sync::Arc::new(std::sync::Mutex::new(ScanCounters {
                dirs_scanned: 0,
                files_found: initial_files,
                bytes_found: initial_bytes,
            }));
            let work_state = std::sync::Arc::new(std::sync::Mutex::new(WorkQueueState {
                queue: initial_queue,
                pending_scans: initial_pending_scans,
            }));
            let work_cvar = std::sync::Arc::new(std::sync::Condvar::new());
            let pause_lock = std::sync::Arc::new(std::sync::Mutex::new(false));
            let pause_cvar = std::sync::Arc::new(std::sync::Condvar::new());
            let skip_all_errors = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            // 0 = Ask, 1 = OverwriteAll, 2 = SkipAll
            let overwrite_policy = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(0));
            let overwrite_prompt_lock = std::sync::Arc::new(std::sync::Mutex::new(()));
            let cancelled = cancel_signal_bg;
            let mut worker_handles = Vec::new();

            for _ in 0..num_workers {
                let work_state = std::sync::Arc::clone(&work_state);
                let work_cvar = std::sync::Arc::clone(&work_cvar);
                let next_disc_id = std::sync::Arc::clone(&next_disc_id);
                let scan_counters = std::sync::Arc::clone(&scan_counters);
                let tx = tx.clone();
                let pause_lock = std::sync::Arc::clone(&pause_lock);
                let pause_cvar = std::sync::Arc::clone(&pause_cvar);
                let skip_all_errors = std::sync::Arc::clone(&skip_all_errors);
                let overwrite_policy = std::sync::Arc::clone(&overwrite_policy);
                let overwrite_prompt_lock = std::sync::Arc::clone(&overwrite_prompt_lock);
                let cancelled = std::sync::Arc::clone(&cancelled);

                let h = std::thread::spawn(move || {
                    loop {
                        // Wait if paused due to an error in another worker
                        {
                            let mut paused = pause_lock.lock().unwrap();
                            while *paused && !cancelled.load(std::sync::atomic::Ordering::SeqCst) {
                                paused = pause_cvar.wait(paused).unwrap();
                            }
                        }

                        if cancelled.load(std::sync::atomic::Ordering::SeqCst) {
                            break;
                        }

                        let work_item = {
                            let mut guard = work_state.lock().unwrap();
                            loop {
                                if cancelled.load(std::sync::atomic::Ordering::SeqCst) {
                                    break None;
                                }
                                if let Some(item) = guard.queue.pop_front() {
                                    break Some(item);
                                }
                                if guard.pending_scans == 0 {
                                    break None;
                                }
                                guard = work_cvar.wait(guard).unwrap();
                            }
                        };
                        let Some(work_item) = work_item else {
                            break;
                        };

                        match work_item {
                            WorkItem::ScanRemoteDir {
                                queue_id,
                                protocol,
                                host,
                                port,
                                username,
                                password,
                                remote_path,
                                local_path,
                                remove_source,
                            } => {
                                let _ = tx.send(TransferProgressUpdate::Log {
                                    kind: ServerLogKind::Command,
                                    message: format!("CWD {}", remote_path),
                                });
                                let _ = tx.send(TransferProgressUpdate::Log {
                                    kind: ServerLogKind::Command,
                                    message: "PASV".to_string(),
                                });
                                let _ = tx.send(TransferProgressUpdate::Log {
                                    kind: ServerLogKind::Command,
                                    message: "LIST".to_string(),
                                });

                                {
                                    let sc = scan_counters.lock().unwrap();
                                    let _ = tx.send(TransferProgressUpdate::ScanProgress {
                                        batch_id,
                                        is_scanning: true,
                                        current_path: remote_path.clone(),
                                        dirs_scanned: sc.dirs_scanned,
                                        files_found: sc.files_found,
                                        bytes_found: sc.bytes_found,
                                    });
                                }

                                let mut disc_items = Vec::new();
                                let mut new_work = Vec::new();
                                let mut new_scans = 0usize;
                                let mut new_files = 0usize;
                                let mut new_bytes = 0u64;

                                match crate::network::list_remote_directory(
                                    protocol,
                                    &host,
                                    port,
                                    &username,
                                    password.as_deref(),
                                    &remote_path,
                                    true,
                                ) {
                                    Ok(entries) => {
                                        let _ = tx.send(TransferProgressUpdate::Log {
                                            kind: ServerLogKind::Response,
                                            message: format!("226 Nalezeno {} položek v {}", entries.len(), remote_path),
                                        });
                                        for child in entries {
                                            if child.name == ".." || child.name == "." {
                                                continue;
                                            }
                                            let child_id = next_disc_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                            let child_local = local_path.join(&child.name);
                                            let child_size = if child.is_dir { 0 } else { child.size };
                                            disc_items.push(TransferQueueItem {
                                                id: child_id,
                                                batch_id,
                                                filename: child.name.clone(),
                                                source_path: child.path.clone(),
                                                target_path: child_local.to_string_lossy().to_string(),
                                                direction: TransferDirection::Download,
                                                protocol,
                                                size_bytes: child_size,
                                                transferred_bytes: 0,
                                                speed_mbps: 0.0,
                                                status: TransferStatus::Queued,
                                                is_dir: child.is_dir,
                                                parent_id: Some(queue_id),
                                            });
                                            if child.is_dir {
                                                let _ = std::fs::create_dir_all(&child_local);
                                                new_scans += 1;
                                                new_work.push(WorkItem::ScanRemoteDir {
                                                    queue_id: child_id,
                                                    protocol,
                                                    host: host.clone(),
                                                    port,
                                                    username: username.clone(),
                                                    password: password.clone(),
                                                    remote_path: child.path,
                                                    local_path: child_local,
                                                    remove_source,
                                                });
                                            } else {
                                                new_files += 1;
                                                new_bytes += child.size;
                                                new_work.push(WorkItem::TransferFile(TransferTask {
                                                    queue_id: child_id,
                                                    filename: child.name,
                                                    source_display: child.path.clone(),
                                                    target_display: child_local.to_string_lossy().to_string(),
                                                    size_bytes: child.size,
                                                    kind: TransferKind::Download {
                                                        protocol,
                                                        host: host.clone(),
                                                        port,
                                                        username: username.clone(),
                                                        password: password.clone(),
                                                        remote_path: child.path,
                                                        local_path: child_local,
                                                        is_dir: false,
                                                        remove_source,
                                                    },
                                                }));
                                            }
                                        }
                                    }
                                    Err(err_str) => {
                                        let _ = tx.send(TransferProgressUpdate::Log {
                                            kind: ServerLogKind::Error,
                                            message: format!("Chyba čtení složky {}: {}", remote_path, err_str),
                                        });
                                    }
                                }

                                if !disc_items.is_empty() {
                                    let _ = tx.send(TransferProgressUpdate::DiscoveredItems { items: disc_items });
                                }

                                let (dirs_scanned, files_found, bytes_found) = {
                                    let mut sc = scan_counters.lock().unwrap();
                                    sc.dirs_scanned += 1;
                                    sc.files_found += new_files;
                                    sc.bytes_found += new_bytes;
                                    (sc.dirs_scanned, sc.files_found, sc.bytes_found)
                                };

                                let still_scanning = {
                                    let mut guard = work_state.lock().unwrap();
                                    for w in new_work {
                                        guard.queue.push_back(w);
                                    }
                                    guard.pending_scans = guard.pending_scans.saturating_add(new_scans).saturating_sub(1);
                                    work_cvar.notify_all();
                                    guard.pending_scans > 0
                                };

                                let _ = tx.send(TransferProgressUpdate::ScanProgress {
                                    batch_id,
                                    is_scanning: still_scanning,
                                    current_path: remote_path,
                                    dirs_scanned,
                                    files_found,
                                    bytes_found,
                                });
                                if !still_scanning {
                                    let _ = tx.send(TransferProgressUpdate::BatchInitialized {
                                        total_items: files_found,
                                        total_bytes: bytes_found,
                                    });
                                }
                            }
                            WorkItem::ScanLocalDir {
                                queue_id,
                                direction,
                                protocol,
                                host,
                                port,
                                username,
                                password,
                                src_path,
                                dest_path,
                                is_remote_upload,
                                remove_source,
                            } => {
                                let display_path = src_path.to_string_lossy().to_string();
                                {
                                    let sc = scan_counters.lock().unwrap();
                                    let _ = tx.send(TransferProgressUpdate::ScanProgress {
                                        batch_id,
                                        is_scanning: true,
                                        current_path: display_path.clone(),
                                        dirs_scanned: sc.dirs_scanned,
                                        files_found: sc.files_found,
                                        bytes_found: sc.bytes_found,
                                    });
                                }

                                let mut disc_items = Vec::new();
                                let mut new_work = Vec::new();
                                let mut new_scans = 0usize;
                                let mut new_files = 0usize;
                                let mut new_bytes = 0u64;

                                if let Ok(entries) = std::fs::read_dir(&src_path) {
                                    for entry_res in entries.flatten() {
                                        let child_path = entry_res.path();
                                        let name = entry_res.file_name().to_string_lossy().to_string();
                                        if name == ".." || name == "." {
                                            continue;
                                        }
                                        let is_child_dir = entry_res.file_type().map(|ft| ft.is_dir()).unwrap_or(false);
                                        let size = if is_child_dir {
                                            0
                                        } else {
                                            entry_res.metadata().map(|m| m.len()).unwrap_or(0)
                                        };
                                        let child_id = next_disc_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                        let child_dest = format!("{}/{}", dest_path.trim_end_matches('/'), name);
                                        disc_items.push(TransferQueueItem {
                                            id: child_id,
                                            batch_id,
                                            filename: name.clone(),
                                            source_path: child_path.to_string_lossy().to_string(),
                                            target_path: child_dest.clone(),
                                            direction,
                                            protocol,
                                            size_bytes: size,
                                            transferred_bytes: 0,
                                            speed_mbps: 0.0,
                                            status: TransferStatus::Queued,
                                            is_dir: is_child_dir,
                                            parent_id: Some(queue_id),
                                        });
                                        if is_child_dir {
                                            if is_remote_upload {
                                                let _ = remote_mkdir(protocol, &host, port, &username, password.as_deref(), &child_dest);
                                            } else {
                                                let _ = std::fs::create_dir_all(&child_dest);
                                            }
                                            new_scans += 1;
                                            new_work.push(WorkItem::ScanLocalDir {
                                                queue_id: child_id,
                                                direction,
                                                protocol,
                                                host: host.clone(),
                                                port,
                                                username: username.clone(),
                                                password: password.clone(),
                                                src_path: child_path,
                                                dest_path: child_dest,
                                                is_remote_upload,
                                                remove_source,
                                            });
                                        } else {
                                            new_files += 1;
                                            new_bytes += size;
                                            let kind = if is_remote_upload {
                                                TransferKind::Upload {
                                                    protocol,
                                                    host: host.clone(),
                                                    port,
                                                    username: username.clone(),
                                                    password: password.clone(),
                                                    local_path: child_path.clone(),
                                                    remote_path: child_dest.clone(),
                                                    is_dir: false,
                                                    remove_source,
                                                }
                                            } else {
                                                TransferKind::Local {
                                                    src: child_path.clone(),
                                                    dest: PathBuf::from(&child_dest),
                                                    remove_source,
                                                }
                                            };
                                            new_work.push(WorkItem::TransferFile(TransferTask {
                                                queue_id: child_id,
                                                filename: name,
                                                source_display: child_path.to_string_lossy().to_string(),
                                                target_display: child_dest,
                                                size_bytes: size,
                                                kind,
                                            }));
                                        }
                                    }
                                }

                                if !disc_items.is_empty() {
                                    let _ = tx.send(TransferProgressUpdate::DiscoveredItems { items: disc_items });
                                }

                                let (dirs_scanned, files_found, bytes_found) = {
                                    let mut sc = scan_counters.lock().unwrap();
                                    sc.dirs_scanned += 1;
                                    sc.files_found += new_files;
                                    sc.bytes_found += new_bytes;
                                    (sc.dirs_scanned, sc.files_found, sc.bytes_found)
                                };

                                let still_scanning = {
                                    let mut guard = work_state.lock().unwrap();
                                    for w in new_work {
                                        guard.queue.push_back(w);
                                    }
                                    guard.pending_scans = guard.pending_scans.saturating_add(new_scans).saturating_sub(1);
                                    work_cvar.notify_all();
                                    guard.pending_scans > 0
                                };

                                let _ = tx.send(TransferProgressUpdate::ScanProgress {
                                    batch_id,
                                    is_scanning: still_scanning,
                                    current_path: display_path,
                                    dirs_scanned,
                                    files_found,
                                    bytes_found,
                                });
                                if !still_scanning {
                                    let _ = tx.send(TransferProgressUpdate::BatchInitialized {
                                        total_items: files_found,
                                        total_bytes: bytes_found,
                                    });
                                }
                            }
                            WorkItem::TransferFile(task) => {
                                // Check if local destination file already exists before downloading
                                if let TransferKind::Download { local_path, .. } = &task.kind {
                                    if local_path.exists() {
                                        let mut should_skip = false;
                                        let policy = overwrite_policy.load(std::sync::atomic::Ordering::SeqCst);
                                        if policy == 2 {
                                            should_skip = true;
                                        } else if policy == 0 {
                                            let _prompt_guard = overwrite_prompt_lock.lock().unwrap();
                                            let policy_now = overwrite_policy.load(std::sync::atomic::Ordering::SeqCst);
                                            if policy_now == 2 {
                                                should_skip = true;
                                            } else if policy_now == 0 && !cancelled.load(std::sync::atomic::Ordering::SeqCst) {
                                                {
                                                    let mut p = pause_lock.lock().unwrap();
                                                    *p = true;
                                                }
                                                let local_size = std::fs::metadata(local_path).map(|m| m.len()).unwrap_or(0);
                                                let (resp_tx, resp_rx) = std::sync::mpsc::channel();
                                                let _ = tx.send(TransferProgressUpdate::PromptOverwrite {
                                                    queue_id: task.queue_id,
                                                    filename: task.filename.clone(),
                                                    src: task.source_display.clone(),
                                                    target: task.target_display.clone(),
                                                    remote_size: task.size_bytes,
                                                    local_size,
                                                    resp_tx,
                                                });
                                                let action = resp_rx.recv().unwrap_or(OverwriteAction::Cancel);
                                                match action {
                                                    OverwriteAction::Overwrite => {}
                                                    OverwriteAction::OverwriteAll => {
                                                        overwrite_policy.store(1, std::sync::atomic::Ordering::SeqCst);
                                                    }
                                                    OverwriteAction::Skip => {
                                                        should_skip = true;
                                                    }
                                                    OverwriteAction::SkipAll => {
                                                        overwrite_policy.store(2, std::sync::atomic::Ordering::SeqCst);
                                                        should_skip = true;
                                                    }
                                                    OverwriteAction::Cancel => {
                                                        cancelled.store(true, std::sync::atomic::Ordering::SeqCst);
                                                        {
                                                            let mut guard = work_state.lock().unwrap();
                                                            guard.queue.clear();
                                                            guard.pending_scans = 0;
                                                            work_cvar.notify_all();
                                                        }
                                                        should_skip = true;
                                                    }
                                                }
                                                {
                                                    let mut p = pause_lock.lock().unwrap();
                                                    *p = false;
                                                    pause_cvar.notify_all();
                                                }
                                            }
                                        }

                                        if should_skip {
                                            if !cancelled.load(std::sync::atomic::Ordering::SeqCst) {
                                                let _ = tx.send(TransferProgressUpdate::Log {
                                                    kind: ServerLogKind::Status,
                                                    message: format!("Přeskočeno (soubor již existuje): {}", task.filename),
                                                });
                                                let _ = tx.send(TransferProgressUpdate::ItemDone {
                                                    queue_id: task.queue_id,
                                                    size_bytes: 0,
                                                });
                                            }
                                            continue;
                                        }
                                    }
                                }

                                loop {
                                    if cancelled.load(std::sync::atomic::Ordering::SeqCst) {
                                        break;
                                    }

                                    let queue_id = task.queue_id;
                                    let task_size = task.size_bytes;
                                    let filename = task.filename.clone();

                                    let _ = tx.send(TransferProgressUpdate::ItemStarted {
                                        filename: filename.clone(),
                                        src: task.source_display.clone(),
                                        target: task.target_display.clone(),
                                        size_bytes: task_size,
                                        queue_id,
                                    });

                                    let start_time = std::time::Instant::now();
                                    let tx_prog = tx.clone();
                                    let mut on_prog = move |cur_bytes: u64, total_bytes: u64| {
                                        let real_total = if total_bytes > 0 { total_bytes } else { task_size };
                                        let elapsed = start_time.elapsed().as_secs_f64();
                                        let speed = if elapsed > 0.05 {
                                            (cur_bytes as f64 / 1_048_576.0) / elapsed
                                        } else {
                                            0.0
                                        };
                                        let eta = if speed > 0.01 && real_total > cur_bytes {
                                            Some(((real_total.saturating_sub(cur_bytes)) as f64 / (speed * 1_048_576.0)) as u64)
                                        } else {
                                            None
                                        };
                                        let _ = tx_prog.send(TransferProgressUpdate::Progress {
                                            queue_id,
                                            bytes_transferred: cur_bytes,
                                            total_bytes: real_total,
                                            speed_mbps: speed,
                                            eta_seconds: eta,
                                        });
                                    };

                                    let tx_log = tx.clone();
                                    let mut on_log = move |kind: ServerLogKind, message: String| {
                                        let _ = tx_log.send(TransferProgressUpdate::Log { kind, message });
                                    };

                                    let res = match &task.kind {
                                        TransferKind::Download { protocol, host, port, username, password, remote_path, local_path, remove_source, .. } => {
                                            let r = download_from_remote_with_progress_and_log(
                                                *protocol,
                                                host,
                                                *port,
                                                username,
                                                password.as_deref(),
                                                remote_path,
                                                local_path,
                                                task_size,
                                                &mut on_prog,
                                                &mut on_log,
                                            );
                                            if r.is_ok() && *remove_source {
                                                let _ = remote_delete(*protocol, host, *port, username, password.as_deref(), remote_path);
                                            }
                                            r
                                        }
                                        TransferKind::Upload { protocol, host, port, username, password, local_path, remote_path, remove_source, .. } => {
                                            let r = upload_to_remote_with_progress_and_log(
                                                *protocol,
                                                host,
                                                *port,
                                                username,
                                                password.as_deref(),
                                                local_path,
                                                remote_path,
                                                &mut on_prog,
                                                &mut on_log,
                                            );
                                            if r.is_ok() && *remove_source {
                                                let _ = delete_local_item(local_path, false);
                                            }
                                            r
                                        }
                                        TransferKind::Local { src, dest, remove_source } => {
                                            if let Some((archive_path, inner_path)) = crate::archive::split_archive_path(src) {
                                                crate::archive::extract_entry_to(&archive_path, &inner_path, dest.parent().unwrap_or(dest))
                                            } else if *remove_source {
                                                move_local_item_with_progress(src, dest, &mut on_prog).map_err(|e| e.to_string())
                                            } else {
                                                copy_local_item_with_progress(src, dest, &mut on_prog).map(|_| ()).map_err(|e| e.to_string())
                                            }
                                        }
                                    };

                                    if let Err(err_str) = res {
                                        let _ = tx.send(TransferProgressUpdate::Log {
                                            kind: ServerLogKind::Error,
                                            message: format!("Chyba přenosu {}: {}", filename, err_str),
                                        });

                                        if skip_all_errors.load(std::sync::atomic::Ordering::SeqCst) {
                                            let _ = tx.send(TransferProgressUpdate::ItemFailed { queue_id, error: err_str });
                                            break;
                                        }

                                        // Stop other workers from picking up new tasks while user decides
                                        {
                                            let mut p = pause_lock.lock().unwrap();
                                            *p = true;
                                        }

                                        let (resp_tx, resp_rx) = std::sync::mpsc::channel();
                                        let _ = tx.send(TransferProgressUpdate::PromptError {
                                            queue_id,
                                            filename: filename.clone(),
                                            src: task.source_display.clone(),
                                            target: task.target_display.clone(),
                                            error: err_str.clone(),
                                            resp_tx,
                                        });

                                        let action = resp_rx.recv().unwrap_or(TransferErrorAction::Cancel);
                                        match action {
                                            TransferErrorAction::Retry => {
                                                // Loop again to retry transferring this task
                                                continue;
                                            }
                                            TransferErrorAction::Skip => {
                                                let _ = tx.send(TransferProgressUpdate::ItemFailed { queue_id, error: err_str });
                                                {
                                                    let mut p = pause_lock.lock().unwrap();
                                                    *p = false;
                                                    pause_cvar.notify_all();
                                                }
                                                break;
                                            }
                                            TransferErrorAction::SkipAll => {
                                                skip_all_errors.store(true, std::sync::atomic::Ordering::SeqCst);
                                                let _ = tx.send(TransferProgressUpdate::ItemFailed { queue_id, error: err_str });
                                                {
                                                    let mut p = pause_lock.lock().unwrap();
                                                    *p = false;
                                                    pause_cvar.notify_all();
                                                }
                                                break;
                                            }
                                            TransferErrorAction::Cancel => {
                                                cancelled.store(true, std::sync::atomic::Ordering::SeqCst);
                                                {
                                                    let mut guard = work_state.lock().unwrap();
                                                    guard.queue.clear();
                                                    guard.pending_scans = 0;
                                                    work_cvar.notify_all();
                                                }
                                                let _ = tx.send(TransferProgressUpdate::ItemFailed { queue_id, error: err_str });
                                                {
                                                    let mut p = pause_lock.lock().unwrap();
                                                    *p = false;
                                                    pause_cvar.notify_all();
                                                }
                                                break;
                                            }
                                        }
                                    } else {
                                        let _ = tx.send(TransferProgressUpdate::Log {
                                            kind: ServerLogKind::Response,
                                            message: format!("226 Přenos dokončen: {}", filename),
                                        });
                                        let _ = tx.send(TransferProgressUpdate::ItemDone {
                                            queue_id,
                                            size_bytes: task_size,
                                        });
                                        // If unpausing after successful retry
                                        {
                                            let mut p = pause_lock.lock().unwrap();
                                            if *p {
                                                *p = false;
                                                pause_cvar.notify_all();
                                            }
                                        }
                                        break;
                                    }
                                }
                            }
                        }
                    }
                });
                worker_handles.push(h);
            }

            for h in worker_handles {
                let _ = h.join();
            }

            let _ = tx.send(TransferProgressUpdate::AllFinished);
        });

        // Spawn GPUI task to pump messages into UI
        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                loop {
                    let mut batch_msgs = Vec::new();
                    while let Ok(msg) = rx.try_recv() {
                        batch_msgs.push(msg);
                        if batch_msgs.len() >= 2000 {
                            break;
                        }
                    }

                    let mut finished = false;
                    if !batch_msgs.is_empty() {
                        let _ = this.update(&mut cx, |view, cx| {
                            if cancel_signal_ui.load(std::sync::atomic::Ordering::SeqCst) {
                                view.transfer_queue.clear();
                                view.batch_scan_state.clear();
                                view.active_transfer = None;
                                return;
                            }

                            // Coalesce multiple Progress messages for the same queue_id in this tick
                            let mut latest_progress: std::collections::HashMap<usize, (u64, u64, f64, Option<u64>)> = std::collections::HashMap::new();
                            let mut non_progress_msgs = Vec::with_capacity(batch_msgs.len());
                            for msg in batch_msgs {
                                match msg {
                                    TransferProgressUpdate::Progress { queue_id, bytes_transferred, total_bytes, speed_mbps, eta_seconds } => {
                                        latest_progress.insert(queue_id, (bytes_transferred, total_bytes, speed_mbps, eta_seconds));
                                    }
                                    other => non_progress_msgs.push(other),
                                }
                            }

                            // Build quick id -> index map if we have updates to apply
                            let mut id_to_idx: std::collections::HashMap<usize, usize> =
                                std::collections::HashMap::with_capacity(view.transfer_queue.len());
                            for (idx, q) in view.transfer_queue.iter().enumerate() {
                                id_to_idx.insert(q.id, idx);
                            }

                            for (queue_id, (bytes_transferred, total_bytes, speed_mbps, eta_seconds)) in latest_progress {
                                if let Some(t) = &mut view.active_transfer {
                                    t.speed_mbps = speed_mbps;
                                    t.eta_seconds = eta_seconds;
                                    t.file_bytes_transferred = bytes_transferred;
                                }
                                if let Some(&idx) = id_to_idx.get(&queue_id) {
                                    if let Some(q) = view.transfer_queue.get_mut(idx) {
                                        q.transferred_bytes = bytes_transferred;
                                        if total_bytes > 0 && (q.size_bytes == 0 || q.size_bytes < total_bytes) {
                                            q.size_bytes = total_bytes;
                                        }
                                        q.speed_mbps = speed_mbps;
                                        q.status = TransferStatus::Transferring;
                                    }
                                }
                            }

                            let mut any_item_done = false;
                            for msg in non_progress_msgs {
                                match msg {
                                    TransferProgressUpdate::BatchInitialized { total_items, total_bytes } => {
                                        if let Some(t) = &mut view.active_transfer {
                                            t.total_items = total_items;
                                            t.total_bytes = total_bytes;
                                            t.is_scanning = false;
                                        }
                                    }
                                    TransferProgressUpdate::ScanProgress {
                                        batch_id: scan_batch_id,
                                        is_scanning,
                                        current_path,
                                        dirs_scanned,
                                        files_found,
                                        bytes_found,
                                    } => {
                                        if is_scanning {
                                            view.batch_scan_state.insert(
                                                scan_batch_id,
                                                BatchScanState {
                                                    is_scanning,
                                                    current_path,
                                                    dirs_scanned,
                                                    files_found,
                                                    bytes_found,
                                                },
                                            );
                                        } else {
                                            view.batch_scan_state.remove(&scan_batch_id);
                                        }
                                        if let Some(t) = &mut view.active_transfer {
                                            t.is_scanning = is_scanning;
                                            t.total_items = files_found;
                                            t.total_bytes = bytes_found;
                                        }
                                    }
                                    TransferProgressUpdate::ItemStarted { filename, src, target, size_bytes, queue_id } => {
                                        if let Some(t) = &mut view.active_transfer {
                                            t.current_filename = filename.clone();
                                            t.source_path = src;
                                            t.target_path = target;
                                            t.file_bytes_transferred = 0;
                                            t.file_bytes_total = size_bytes;
                                        }
                                        if let Some(&idx) = id_to_idx.get(&queue_id) {
                                            if let Some(q) = view.transfer_queue.get_mut(idx) {
                                                q.status = TransferStatus::Transferring;
                                            }
                                        }
                                    }
                                    TransferProgressUpdate::Progress { .. } => {}
                                    TransferProgressUpdate::ItemDone { queue_id, size_bytes } => {
                                        if let Some(&idx) = id_to_idx.get(&queue_id) {
                                            if let Some(q) = view.transfer_queue.get_mut(idx) {
                                                q.status = TransferStatus::Completed;
                                                let final_sz = if q.size_bytes > 0 {
                                                    q.size_bytes
                                                } else if size_bytes > 0 {
                                                    size_bytes
                                                } else {
                                                    q.transferred_bytes
                                                };
                                                q.size_bytes = final_sz;
                                                q.transferred_bytes = final_sz;
                                            }
                                        }
                                        any_item_done = true;
                                        if let Some(t) = &mut view.active_transfer {
                                            t.total_bytes_transferred += size_bytes;
                                        }
                                    }
                                    TransferProgressUpdate::ItemFailed { queue_id, error } => {
                                        if let Some(&idx) = id_to_idx.get(&queue_id) {
                                            if let Some(q) = view.transfer_queue.get_mut(idx) {
                                                q.status = TransferStatus::Failed;
                                            }
                                        }
                                        if let Some(t) = &mut view.active_transfer {
                                            t.error_message = Some(error);
                                        }
                                    }
                                    TransferProgressUpdate::PromptError { queue_id, filename, src, target, error, resp_tx } => {
                                        if let Some(t) = &mut view.active_transfer {
                                            t.error_message = Some(error.clone());
                                        }
                                        view.transfer_error_prompt = Some(TransferErrorPromptState {
                                            queue_id,
                                            filename,
                                            source: src,
                                            target,
                                            error,
                                            resp_tx,
                                        });
                                        view.active_modal = ActiveModal::TransferError;
                                    }
                                    TransferProgressUpdate::PromptOverwrite { queue_id, filename, src, target, remote_size, local_size, resp_tx } => {
                                        view.transfer_overwrite_prompt = Some(TransferOverwritePromptState {
                                            queue_id,
                                            filename,
                                            source: src,
                                            target,
                                            remote_size,
                                            local_size,
                                            resp_tx,
                                        });
                                        view.active_modal = ActiveModal::TransferOverwrite;
                                    }
                                    TransferProgressUpdate::DiscoveredItems { items } => {
                                        let base_idx = view.transfer_queue.len();
                                        for (offset, it) in items.iter().enumerate() {
                                            id_to_idx.insert(it.id, base_idx + offset);
                                        }
                                        view.transfer_queue.extend(items);
                                    }
                                    TransferProgressUpdate::Log { kind, message } => {
                                        view.log_server(kind, message);
                                    }
                                    TransferProgressUpdate::AllFinished => {
                                        finished = true;
                                    }
                                }
                            }

                            if any_item_done {
                                check_and_mark_completed_parents(&mut view.transfer_queue);
                            }

                            if finished {
                                view.transfer_cancel_signal = None;
                                view.batch_scan_state.clear();
                                if cancel_signal_ui.load(std::sync::atomic::Ordering::SeqCst) {
                                    view.transfer_queue.clear();
                                    view.active_transfer = None;
                                    view.show_queue = false;
                                } else {
                                    check_and_mark_completed_parents(&mut view.transfer_queue);
                                    if let Some(t) = &mut view.active_transfer {
                                        t.is_scanning = false;
                                        t.is_completed = true;
                                        t.file_bytes_transferred = t.file_bytes_total;
                                    }
                                    view.transfer_queue.retain(|q| q.status != TransferStatus::Completed);
                                    if view.transfer_queue.is_empty() {
                                        view.active_transfer = None;
                                        view.show_queue = false;
                                    }
                                }
                                view.reload_local();
                                view.reload_right();
                            }

                            cx.notify();
                        });
                    }

                    if finished {
                        break;
                    }

                    cx.background_executor().timer(std::time::Duration::from_millis(60)).await;
                }
            }
        }).detach();
    }

    pub(crate) fn cancel_all_transfers(&mut self, cx: &mut Context<Self>) {
        if let Some(signal) = self.transfer_cancel_signal.take() {
            signal.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        if let Some(prompt) = self.transfer_error_prompt.take() {
            let _ = prompt.resp_tx.send(TransferErrorAction::Cancel);
        }
        if let Some(prompt) = self.transfer_overwrite_prompt.take() {
            let _ = prompt.resp_tx.send(OverwriteAction::Cancel);
        }
        self.transfer_queue.clear();
        self.batch_scan_state.clear();
        self.active_transfer = None;
        self.show_queue = false;
        if self.active_modal == ActiveModal::TransferProgress
            || self.active_modal == ActiveModal::TransferError
            || self.active_modal == ActiveModal::TransferOverwrite
        {
            self.active_modal = ActiveModal::None;
        }
        self.reload_local();
        self.reload_right();
        cx.notify();
    }

    pub(crate) fn is_transfer_in_progress(&self) -> bool {
        self.active_transfer.as_ref().is_some_and(|t| !t.is_completed)
            || self.transfer_cancel_signal.is_some()
            || self.transfer_queue.iter().any(|i| i.status == TransferStatus::Transferring || i.status == TransferStatus::Queued)
    }

    pub(crate) fn handle_transfer_overwrite_action(
        &mut self,
        action: OverwriteAction,
        cx: &mut Context<Self>,
    ) {
        if action == OverwriteAction::Cancel {
            self.cancel_all_transfers(cx);
            return;
        }
        if let Some(prompt) = self.transfer_overwrite_prompt.take() {
            let _ = prompt.resp_tx.send(action);
        }
        self.active_modal = ActiveModal::None;
        cx.notify();
    }

    pub(crate) fn handle_transfer_error_action(
        &mut self,
        action: TransferErrorAction,
        cx: &mut Context<Self>,
    ) {
        if action == TransferErrorAction::Cancel {
            self.cancel_all_transfers(cx);
            return;
        }
        if let Some(prompt) = self.transfer_error_prompt.take() {
            let _ = prompt.resp_tx.send(action);
        }
        self.active_modal = ActiveModal::None;
        cx.notify();
    }

    pub(crate) fn copy_selected_item(&mut self, remove_source: bool, cx: &mut Context<Self>) {
        let items: Vec<FileEntry> = match self.active_pane {
            ActivePane::Local => {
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
                        self.right_entries
                            .get(self.right_selected)
                            .filter(|e| e.name != "..")
                            .cloned()
                            .into_iter()
                            .collect()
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
                        session
                            .entries
                            .get(session.selected_index)
                            .filter(|e| e.name != "..")
                            .cloned()
                            .into_iter()
                            .collect()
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

        let pane = self.active_pane;
        self.copy_items(items, pane, remove_source, cx);
    }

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

    fn apply_multirename_field_val(&mut self, val: String) {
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

    fn apply_find_field_val(&mut self, val: String) {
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

            let (tx, rx) = std::sync::mpsc::channel::<Result<Vec<FileEntry>, String>>();

            std::thread::spawn(move || {
                let res = list_remote_directory(
                    protocol,
                    &host_clone,
                    port,
                    &user_clone,
                    pwd_clone.as_deref(),
                    &remote_dir_clone,
                    show_hidden,
                );
                let _ = tx.send(res);
            });

            let site_clone = site.clone();
            cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
                let mut cx = cx.clone();
                async move {
                    loop {
                        match rx.try_recv() {
                            Ok(res) => {
                                let _ = this.update(&mut cx, |view, cx| {
                                    view.site_is_connecting = false;
                                    match res {
                                        Ok(entries) => {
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
                                            });
                                            view.active_session_idx = view.sessions.len() - 1;
                                            view.active_pane = ActivePane::Remote;
                                            view.active_modal = ActiveModal::None;
                                            view.active_site_field = SiteEditField::None;
                                            view.session_dropdown_open = false;
                                            view.site_error_message = None;
                                            view.trigger_remote_flash(site_clone.env_color, false, cx);
                                        }
                                        Err(err) => {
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

    pub(crate) fn is_editable_remote_file(&self, filename: &str) -> bool {
        is_editable_file(filename, &self.editable_extensions)
    }

    pub(crate) fn open_remote_file_for_editing(&mut self, entry: FileEntry, custom_app: Option<PathBuf>, cx: &mut Context<Self>) {
        let Some(session) = self.sessions.get(self.active_session_idx) else { return; };
        if custom_app.is_none() && !self.is_editable_remote_file(&entry.name) {
            self.log_server(
                ServerLogKind::Response,
                format!("Soubor '{}' nemá povolenou příponu pro přímou editaci (Nastavení -> Editace souborů).", entry.name),
            );
            return;
        }

        let temp_base = std::env::temp_dir()
            .join("ruster_remote_edit")
            .join(format!("session_{}", session.id));
        let safe_rel = entry.path.trim_start_matches('/').to_string();
        let local_path = temp_base.join(&safe_rel);

        if let Some(p) = local_path.parent() {
            let _ = std::fs::create_dir_all(p);
        }

        let existing_watched_path = self.watched_remote_files.iter()
            .find(|w| w.session_id == session.id && w.remote_path == entry.path && w.local_path.exists())
            .map(|w| w.local_path.clone());

        if let Some(existing_path) = existing_watched_path {
            if let Some(ref app) = custom_app {
                let app_name = app.file_name().and_then(|s| s.to_str()).unwrap_or("aplikaci");
                self.log_server(
                    ServerLogKind::Response,
                    format!("[Remote Edit] Otevírám lokální kopii '{}' v '{}'...", entry.name, app_name),
                );
                let _ = std::process::Command::new("open").arg("-a").arg(app).arg(&existing_path).spawn();
            } else {
                self.log_server(
                    ServerLogKind::Response,
                    format!("[Remote Edit] Otevírám lokální kopii '{}' v editoru...", entry.name),
                );
                cx.open_with_system(&existing_path);
                let _ = std::process::Command::new("open").arg(&existing_path).spawn();
            }
            return;
        }

        let session_id = session.id;
        let protocol = session.protocol;
        let host = session.host.clone();
        let port = session.port;
        let username = session.username.clone();
        let password = session.password.clone();
        let remote_path = entry.path.clone();
        let filename = entry.name.clone();
        let size = entry.size;
        let local_path_clone = local_path.clone();

        self.log_server(
            ServerLogKind::Command,
            format!("[Remote Edit] Stahuji '{}' do dočasné složky pro úpravu...", remote_path),
        );

        let (tx, rx) = std::sync::mpsc::channel::<Result<WatchedRemoteFile, String>>();
        std::thread::spawn(move || {
            let res = download_from_remote_with_progress_and_log(
                protocol,
                &host,
                port,
                &username,
                password.as_deref(),
                &remote_path,
                &local_path_clone,
                size,
                |_cur, _tot| {},
                |_kind, _msg| {},
            );
            match res {
                Ok(()) => {
                    let meta = std::fs::metadata(&local_path_clone);
                    let mtime = meta.as_ref().ok().and_then(|m| m.modified().ok()).unwrap_or(std::time::SystemTime::now());
                    let actual_size = meta.as_ref().ok().map(|m| m.len()).unwrap_or(size);
                    let _ = tx.send(Ok(WatchedRemoteFile {
                        session_id,
                        session_name: format!("{}@{}", username, host),
                        protocol,
                        host,
                        port,
                        username,
                        password,
                        remote_path,
                        local_path: local_path_clone,
                        filename,
                        last_mtime: mtime,
                        last_size: actual_size,
                        is_uploading: false,
                    }));
                }
                Err(e) => {
                    let _ = tx.send(Err(e));
                }
            }
        });

        let app_to_open = custom_app;
        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                loop {
                    match rx.try_recv() {
                        Ok(Ok(watched)) => {
                            let local_path = watched.local_path.clone();
                            let fname = watched.filename.clone();
                            let app_ref = app_to_open.clone();
                            let _ = this.update(&mut cx, |view, cx| {
                                view.watched_remote_files.retain(|w| w.local_path != local_path);
                                view.watched_remote_files.push(watched);
                                if let Some(ref app) = app_ref {
                                    let app_name = app.file_name().and_then(|s| s.to_str()).unwrap_or("vybrané aplikaci");
                                    view.log_server(
                                        ServerLogKind::Response,
                                        format!("[Remote Edit] '{}' byl stažen a otevřen v '{}'. Úpravy se automaticky nahrají zpět na server.", fname, app_name),
                                    );
                                    let _ = std::process::Command::new("open").arg("-a").arg(app).arg(&local_path).spawn();
                                } else {
                                    view.log_server(
                                        ServerLogKind::Response,
                                        format!("[Remote Edit] '{}' byl stažen a otevřen v editoru. Úpravy se automaticky nahrají zpět na server.", fname),
                                    );
                                    cx.open_with_system(&local_path);
                                    let _ = std::process::Command::new("open").arg(&local_path).spawn();
                                }
                                cx.notify();
                            });
                            break;
                        }
                        Ok(Err(err)) => {
                            let _ = this.update(&mut cx, |view, cx| {
                                view.log_server(
                                    ServerLogKind::Error,
                                    format!("[Remote Edit] Chyba při stahování souboru pro úpravu: {}", err),
                                );
                                cx.notify();
                            });
                            break;
                        }
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                        Err(std::sync::mpsc::TryRecvError::Empty) => {
                            cx.background_executor().timer(std::time::Duration::from_millis(50)).await;
                        }
                    }
                }
            }
        }).detach();
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn pick_application_prompt() -> Option<PathBuf> {
        pick_application_prompt_macos()
    }

    #[cfg(not(target_os = "macos"))]
    pub(crate) fn pick_application_prompt() -> Option<PathBuf> {
        None
    }

    pub(crate) fn start_remote_edit_watcher(cx: &mut Context<Self>) {
        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                loop {
                    cx.background_executor().timer(std::time::Duration::from_millis(800)).await;

                    let pending = this.update(&mut cx, |view, _| {
                        let mut list = Vec::new();
                        for w in &mut view.watched_remote_files {
                            if w.is_uploading || !w.local_path.exists() {
                                continue;
                            }
                            if let Ok(meta) = std::fs::metadata(&w.local_path) {
                                if let Ok(mtime) = meta.modified() {
                                    if mtime > w.last_mtime || meta.len() != w.last_size {
                                        w.is_uploading = true;
                                        w.last_mtime = mtime;
                                        w.last_size = meta.len();
                                        list.push(w.clone());
                                    }
                                }
                            }
                        }
                        list
                    });

                    let Ok(to_upload) = pending else { break; };

                    for item in to_upload {
                        let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
                        let session_id = item.session_id;
                        let local_path = item.local_path.clone();
                        let remote_path = item.remote_path.clone();
                        let filename = item.filename.clone();
                        let protocol = item.protocol;
                        let host = item.host.clone();
                        let port = item.port;
                        let username = item.username.clone();
                        let password = item.password.clone();

                        let _ = this.update(&mut cx, |view, cx| {
                            view.log_server(
                                ServerLogKind::Command,
                                format!("[Remote Edit] Detekována změna souboru '{}'. Automaticky nahrávám zpět na server...", filename),
                            );
                            cx.notify();
                        });

                        let remote_path_upload = remote_path.clone();
                        std::thread::spawn(move || {
                            std::thread::sleep(std::time::Duration::from_millis(200));
                            let res = upload_to_remote_with_progress_and_log(
                                protocol,
                                &host,
                                port,
                                &username,
                                password.as_deref(),
                                &local_path,
                                &remote_path_upload,
                                |_cur, _tot| {},
                                |_kind, _msg| {},
                            );
                            let _ = tx.send(res);
                        });

                        loop {
                            match rx.try_recv() {
                                Ok(res) => {
                                    let _ = this.update(&mut cx, |view, cx| {
                                        if let Some(w) = view.watched_remote_files.iter_mut().find(|w| w.session_id == session_id && w.remote_path == remote_path) {
                                            w.is_uploading = false;
                                            if let Ok(meta) = std::fs::metadata(&w.local_path) {
                                                if let Ok(mtime) = meta.modified() {
                                                    w.last_mtime = mtime;
                                                    w.last_size = meta.len();
                                                }
                                            }
                                        }
                                        match res {
                                            Ok(()) => {
                                                view.log_server(
                                                    ServerLogKind::Response,
                                                    format!("[Remote Edit] Soubor '{}' byl úspěšně automaticky uložen na server.", filename),
                                                );
                                                if let Some(s) = view.sessions.get(view.active_session_idx) {
                                                    if s.id == session_id {
                                                        let parent = std::path::Path::new(&remote_path)
                                                            .parent()
                                                            .map(|p| p.to_string_lossy().to_string())
                                                            .unwrap_or_else(|| "/".to_string());
                                                        if s.current_path == parent || s.current_path == remote_path {
                                                            let cur = s.current_path.clone();
                                                            view.navigate_remote(cur);
                                                        }
                                                    }
                                                }
                                            }
                                            Err(err) => {
                                                view.log_server(
                                                    ServerLogKind::Error,
                                                    format!("[Remote Edit] Chyba při nahrávání souboru '{}': {}", filename, err),
                                                );
                                            }
                                        }
                                        cx.notify();
                                    });
                                    break;
                                }
                                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                                    let _ = this.update(&mut cx, |view, _| {
                                        if let Some(w) = view.watched_remote_files.iter_mut().find(|w| w.session_id == session_id && w.remote_path == remote_path) {
                                            w.is_uploading = false;
                                        }
                                    });
                                    break;
                                }
                                Err(std::sync::mpsc::TryRecvError::Empty) => {
                                    cx.background_executor().timer(std::time::Duration::from_millis(50)).await;
                                }
                            }
                        }
                    }
                }
            }
        }).detach();
    }

    pub(crate) fn trigger_remote_flash(&mut self, color: u32, is_disconnect: bool, cx: &mut Context<Self>) {
        self.remote_flash_id = self.remote_flash_id.wrapping_add(1);
        let flash_id = self.remote_flash_id;

        self.remote_flash = Some(PaneFlash {
            color,
            opacity: 1.0,
            is_disconnect,
        });
        cx.notify();

        let total_duration_ms = if is_disconnect { 450 } else { 750 };
        let frame_interval_ms = 16;
        let total_frames = (total_duration_ms / frame_interval_ms).max(1);

        cx.spawn(move |this: gpui::WeakEntity<RusterView>, cx: &mut gpui::AsyncApp| {
            let mut cx = cx.clone();
            async move {
                for frame in 1..=total_frames {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(frame_interval_ms as u64))
                        .await;

                    let progress = frame as f32 / total_frames as f32;
                    let opacity = (1.0 - progress).powi(2);

                    let still_running = this.update(&mut cx, |view, cx| {
                        if view.remote_flash_id != flash_id {
                            return false;
                        }
                        if let Some(flash) = &mut view.remote_flash {
                            flash.opacity = opacity;
                        }
                        cx.notify();
                        true
                    });

                    if still_running.is_err() || still_running.ok() == Some(false) {
                        return;
                    }
                }

                let _ = this.update(&mut cx, |view, cx| {
                    if view.remote_flash_id == flash_id {
                        view.remote_flash = None;
                        cx.notify();
                    }
                });
            }
        }).detach();
    }

    pub(crate) fn disconnect_active_session(&mut self, cx: &mut Context<Self>) {
        if self.sessions.is_empty() {
            self.session_dropdown_open = false;
            return;
        }
        if self.is_transfer_in_progress() {
            self.session_dropdown_open = false;
            self.active_modal = ActiveModal::DisconnectConfirm;
            cx.notify();
            return;
        }
        self.perform_disconnect_active_session(cx);
    }

    pub(crate) fn perform_disconnect_active_session(&mut self, cx: &mut Context<Self>) {
        if self.is_transfer_in_progress() {
            self.cancel_all_transfers(cx);
        }
        if !self.sessions.is_empty() {
            let session = self.sessions.remove(self.active_session_idx);
            let session_id = session.id;
            let env_color = session.env_color;
            self.watched_remote_files.retain(|w| w.session_id != session_id);
            if self.active_session_idx >= self.sessions.len() {
                self.active_session_idx = self.sessions.len().saturating_sub(1);
            }
            if self.sessions.is_empty() {
                self.show_queue = false;
                self.active_pane = ActivePane::Local;
                self.reload_right();
            }
            self.trigger_remote_flash(env_color, true, cx);
        }
        self.session_dropdown_open = false;
    }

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
    }
}

impl Drop for RusterView {
    fn drop(&mut self) {
        self.persist_app_state();
    }
}

#[cfg(target_os = "macos")]
#[allow(unexpected_cfgs)]
fn pick_application_prompt_macos() -> Option<PathBuf> {
    use objc::rc::autoreleasepool;
    use objc::runtime::{NO, YES};
    use objc::{class, msg_send, sel, sel_impl};
    use std::ffi::CStr;

    autoreleasepool(|| unsafe {
        let panel: *mut objc::runtime::Object = msg_send![class!(NSOpenPanel), openPanel];
        if panel.is_null() {
            return None;
        }
        let _: () = msg_send![panel, setCanChooseFiles: YES];
        let _: () = msg_send![panel, setCanChooseDirectories: NO];
        let _: () = msg_send![panel, setAllowsMultipleSelection: NO];
        let _: () = msg_send![panel, setResolvesAliases: YES];
        let _: () = msg_send![panel, setTreatsFilePackagesAsDirectories: NO];

        let apps_path: *mut objc::runtime::Object = msg_send![
            class!(NSString),
            stringWithUTF8String: b"/Applications\0".as_ptr() as *const libc::c_char
        ];
        if !apps_path.is_null() {
            let apps_url: *mut objc::runtime::Object = msg_send![
                class!(NSURL),
                fileURLWithPath: apps_path
            ];
            if !apps_url.is_null() {
                let _: () = msg_send![panel, setDirectoryURL: apps_url];
            }
        }

        let app_ext: *mut objc::runtime::Object = msg_send![
            class!(NSString),
            stringWithUTF8String: b"app\0".as_ptr() as *const libc::c_char
        ];
        if !app_ext.is_null() {
            let types_array: *mut objc::runtime::Object = msg_send![
                class!(NSArray),
                arrayWithObject: app_ext
            ];
            if !types_array.is_null() {
                let _: () = msg_send![panel, setAllowedFileTypes: types_array];
            }
        }

        let res: isize = msg_send![panel, runModal];
        if res == 1 {
            let url: *mut objc::runtime::Object = msg_send![panel, URL];
            if !url.is_null() {
                let path: *mut objc::runtime::Object = msg_send![url, path];
                if !path.is_null() {
                    let utf8: *const libc::c_char = msg_send![path, UTF8String];
                    if !utf8.is_null() {
                        let cstr = CStr::from_ptr(utf8);
                        let s = cstr.to_string_lossy().into_owned();
                        if !s.is_empty() {
                            return Some(PathBuf::from(s));
                        }
                    }
                }
            }
        }
        None
    })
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

