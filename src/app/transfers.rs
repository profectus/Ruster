use std::path::PathBuf;
use gpui::Context;

use crate::model::{
    copy_local_item_with_progress, delete_local_item,
    move_local_item_with_progress, ActiveModal, ActivePane, ActiveTransferState, BatchScanState,
    BottomPanelTab, FileEntry, OverwriteAction, Protocol, ServerLogKind,
    TransferDirection, TransferErrorAction, TransferErrorPromptState,
    TransferOverwritePromptState, TransferQueueItem, TransferStatus,
};
use crate::network::{
    download_from_remote_with_progress_and_log, remote_delete, remote_mkdir,
    upload_to_remote_with_progress_and_log,
};

use super::RusterView;

#[derive(Clone, Debug)]
pub(super) enum TransferKind {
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


#[derive(Clone, Debug)]
pub(crate) struct TransferTask {
    pub(super) queue_id: usize,
    pub(super) filename: String,
    pub(super) source_display: String,
    pub(super) target_display: String,
    pub(super) size_bytes: u64,
    pub(super) kind: TransferKind,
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
                symlink_target: if is_symlink {
                    std::fs::read_link(&p).ok().map(|t| t.to_string_lossy().to_string())
                } else {
                    None
                },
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
                                    let failed_count = view
                                        .transfer_queue
                                        .iter()
                                        .filter(|q| q.batch_id == batch_id && q.status == TransferStatus::Failed)
                                        .count();
                                    let completed_count = view
                                        .transfer_queue
                                        .iter()
                                        .filter(|q| q.batch_id == batch_id && q.status == TransferStatus::Completed && !q.is_dir)
                                        .count();
                                    let summary_name = view
                                        .active_transfer
                                        .as_ref()
                                        .map(|t| t.current_filename.clone())
                                        .unwrap_or_default();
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
                                    if view.notifications_enabled && (failed_count > 0 || completed_count > 0) {
                                        let dir_label = match direction {
                                            TransferDirection::Upload => "Upload",
                                            TransferDirection::Download => "Download",
                                        };
                                        let (subtitle, body) = if failed_count > 0 {
                                            (
                                                format!("{} finished with errors", dir_label),
                                                format!("{} completed, {} failed", completed_count, failed_count),
                                            )
                                        } else if completed_count == 1 && !summary_name.is_empty() {
                                            (format!("{} complete", dir_label), summary_name)
                                        } else {
                                            (
                                                format!("{} complete", dir_label),
                                                format!("{} item(s) transferred", completed_count),
                                            )
                                        };
                                        crate::macos_ext::send_notification("Ruster", &subtitle, &body);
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

}
