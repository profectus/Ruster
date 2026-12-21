use std::path::PathBuf;
use gpui::Context;

use crate::model::{
    is_editable_file, ActiveModal, ActivePane, FileEntry, PaneFlash, ServerLogKind,
    WatchedRemoteFile,
};
use crate::network::{
    download_from_remote_with_progress_and_log, upload_to_remote_with_progress_and_log,
};

use super::RusterView;

impl RusterView {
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
            if matches!(session.protocol, crate::model::Protocol::Sftp | crate::model::Protocol::Scp) {
                let host = session.host.clone();
                let port = session.port;
                let username = session.username.clone();
                std::thread::spawn(move || {
                    let _ = crate::ssh_control::close_control_master(&host, port, &username);
                });
            }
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
