# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.5.1] - 2026-12-22

### Added
- **Empty-Space Context Menu in File Panes**:
  - Enabled right-clicking anywhere in the empty area of the left local, right local, and remote file panes to open a directory-level context menu (New Folder, Create Symlink, Select All, Refresh, Find Files, Go to Folder, Reveal in Finder, Open in Terminal, Disk Usage).

## [0.5.0] - 2026-12-21

### Added
- **Pane Tabs (`Cmd+T`, `Cmd+W`)**:
  - Added horizontal tab bars to both left and right panes with live directory/session titles, quick tab creation (`+`), switching, and closing.
- **Built-in File Preview & macOS Quick Look (`Cmd+Y` / `F3`)**:
  - Added a read-only file preview modal with line-numbered monospace text view, multi-protocol remote preview (SFTP, SCP, FTP, FTPS, S3, WebDAV), and native macOS Quick Look (`qlmanage -p`) integration for local files.
- **Open in Terminal (`Cmd+Shift+T`) & Remote Live Tail (`tail -f`)**:
  - Added native terminal launcher supporting Terminal.app, iTerm2, Ghostty, and Warp for both local folders and remote SSH directories (configurable in Settings).
  - Added a **Live Tail** tab in the bottom panel with real-time remote `tail -f` streaming, Pause/Resume, Clear, and Stop controls.
- **Symlink Management**:
  - Displayed symlink indicators (`↗`) and resolved targets (`→ target`) in file lists, added a Create Symlink modal (local and remote SSH), and added a Follow Symlinks option in Directory Synchronization.
- **SSH ControlMaster, ProxyJump & `known_hosts` Verification**:
  - Enabled persistent SSH connection multiplexing (`ControlMaster`) with automatic cleanup on disconnect.
  - Added ProxyJump (`-J`) and explicit SSH identity key (`-i`) support in Site Manager and `~/.ssh/config` import.
  - Added interactive SSH host-key verification modal displaying SHA256 fingerprints for unknown or changed hosts before connecting.
  - Added native SSH key file picker, `ssh-agent` key inspection (`ssh-add -l`), and `0600` key permission warning with one-click fix.
- **S3 / Cloudflare R2 / MinIO & WebDAV Protocols**:
  - Added zero-dependency S3-compatible (AWS SigV4) and WebDAV protocol support for browsing, uploading, downloading, creating folders, and deleting items.
- **Bandwidth Throttling & Download Resume**:
  - Added configurable transfer bandwidth limits (`scp -l`, `curl --limit-rate`) with a status pill in the bottom bar and automatic resume support (`curl -C -`) for partial downloads.
- **Touch ID Lock, Encrypted Backup & macOS Notifications**:
  - Added optional Touch ID lock (`LocalAuthentication`) for Site Manager.
  - Added AES-256 PBKDF2 encrypted export/import of profiles, settings, and Keychain credentials.
  - Added macOS Notification Center alerts on transfer batch completion/failure.
- **In-App Self-Update & Universal Binary Support**:
  - Added "Download & Install" self-updater in the Update modal with atomic `.app` bundle swap, `.bak` rollback, and relaunch.
  - Added `--universal` (`arm64` + `x86_64` via `lipo`) packaging to `bundle.sh` and `.github/workflows/release.yml`.

### Changed
- **Modularized Application Architecture & Expanded Test Suite**:
  - Refactored monolithic `src/app.rs` into focused submodules under `src/app/` (`mod.rs`, `navigation.rs`, `transfers.rs`, `actions.rs`, `modals.rs`, `remote_edit.rs`, `keyboard.rs`).
  - Expanded automated unit test suite from 44 to 100 tests covering cloud SigV4/XML, SSH control, backup encryption, macOS integration, config persistence, rename, sync, diff, and update logic.
  - Localized all new UI strings across all 10 supported languages.

## [0.4.16] - 2026-12-12

### Added
- **Native macOS Drag & Drop to External Applications**:
  - Implemented native `NSDraggingSession` (`src/drag_macos.rs`) for dragging selected local files and folders from Ruster directly into Finder, Desktop, Mail, Terminal, or other macOS apps with system file icons.
  - Added `ExternalPaths` drop handling on all pane containers to support dragging files from Finder into Ruster (including remote upload when connected) as well as between panes, with automatic local refresh after external move/trash operations.

### Fixed
- **Shift+Arrow Selection Deselection on Reverse**:
  - Tracked anchor indices (`shift_anchor_local` / `shift_anchor_remote`) so holding `Shift` and stepping back with `ArrowUp` / `ArrowDown` toward the anchor deselects the stepped-back item instead of leaving it selected.

## [0.4.15] - 2026-11-28

### Added
- **Disconnect Confirmation During Active Transfers**:
  - Prompting for confirmation (`ActiveModal::DisconnectConfirm`) when clicking Disconnect while a transfer is in progress, and aborting active transfers upon confirmation.
- **File Overwrite / Skip Prompt**:
  - Added `ActiveModal::TransferOverwrite` when downloading files from FTP/SFTP to a local path that already exists, with **Overwrite**, **Overwrite All**, **Skip**, **Skip All**, and **Cancel Transfer** options.

### Changed
- **Concurrent Directory Scanning & Immediate Transfer Start**:
  - Replaced sequential pre-transfer directory scanning with a shared worker pool (`ScanRemoteDir` / `ScanLocalDir` + `TransferFile`), starting file transfers as soon as the first files are discovered while streaming live scan progress (`BatchScanState`) to the queue panel.
- **Single-Level Queue Expansion & UI Performance**:
  - Stopped auto-expanding all discovered folders in the transfer queue so expanding shows only one level at a time.
  - Batched UI progress updates, memoized directory stats (`compute_dir_stats_memoized`), and optimized parent completion checks to $O(N)$ to eliminate UI stutter on large queues.
- **Transient FTP Timeout Retries & Localized Error Modal**:
  - Added automatic retries (up to 3 attempts) for transient curl download errors (`28`, `7`, `18`, `56`) and localized file/source/target/error labels in `render_transfer_error_modal`.

## [0.4.14] - 2026-11-20

### Added
- **Blinking Text Input Cursor**:
  - Added a 530ms cursor blink timer across all active text inputs (Site Manager, dialogs, Multi-Rename, Find Files, Settings, and filter bar) that pauses only when no input is focused and resets immediately on typing or cursor movement.

## [0.4.13] - 2026-11-20

### Changed
- **Site Manager Search Autofocus**:
  - Automatically focuses the search input (`SiteEditField::Search`) when opening the Connection Manager (`SiteManager`) dialog, allowing immediate typing to filter saved remote connections.

## [0.4.12] - 2026-11-17

### Fixed
- **Disk Usage Physical Space & Filtering**:
  - Switched file size calculation in Disk Usage (`src/disk_usage.rs`) from logical `metadata.len()` to physical allocated disk space (`st_blocks * 512`), preventing sparse files and cloud placeholders from inflating reported usage.
  - Added macOS `SF_DATALESS` detection and `.icloud` stub filtering to skip offloaded cloud-only files and folders without triggering downloads.
  - Enforced filesystem boundary checks (`st_dev`) and `statfs` (`MNT_LOCAL` + local filesystem type verification) so scans never traverse network shares, FUSE/FileProvider mounts, or double-count `/System/Volumes/Data`.
  - Expanded directory exclusions for cloud storage providers (`OneDrive`, `Google Drive`, `Dropbox`, `iCloud Drive`, `Library/CloudStorage`, `Library/FileProvider`, etc.) and macOS managed media libraries (`*.photoslibrary`, `*.musiclibrary`, `*.tvlibrary`).
  - Added hardlink deduplication by `(st_dev, st_ino)` so shared inodes are counted only once.

## [0.4.11] - 2026-11-17

### Fixed
- **Site Manager Text Inputs & Selection**:
  - Replaced static text rendering in Connection Manager (`SiteManager`) fields with selectable `ShapedLine` canvas rendering, supporting click-to-position cursor, mouse drag selection, double-click word selection, triple-click select-all, and horizontal scrolling/clipping for long values.
  - Fixed `Cmd+A` / `Ctrl+A` deleting field contents instead of selecting all text, and added `Cmd+C` (Copy), `Cmd+X` (Cut), `Shift`+arrow/Home/End selection, and `Option`+arrow/Backspace word navigation.
  - Switched character input to use `event.keystroke.key_char` (with `space` fallback) so uppercase letters, symbols, Czech diacritics, and `Option`-modified characters type accurately.
  - Prevented out-of-range `Port` input from resetting the port to `0`.

## [0.4.10] - 2026-11-14

### Fixed
- **Asynchronous Remote Delete**:
  - `confirm_delete` now executes `remote_delete` and refreshes the remote directory listing (`list_remote_directory`) on a background thread via `std::thread::spawn` + `cx.spawn`, preventing UI freezes when deleting files or folders over FTP/FTPS/SFTP/SCP.
  - Streams deletion commands, responses, and errors to the server log and updates `remote_error_banner` on failure.
- **Transfer Queue Panel**:
  - Automatically hides the transfer queue panel once all transfers complete.

## [0.4.9] - 2026-11-14

### Fixed
- **Open With Application Crash**:
  - Deferred `NSOpenPanel` invocation in `open_selected_item_with_app` out of `cx.listener` via `cx.spawn` so `RusterView` and `App` borrows are released before AppKit runs its modal event loop, preventing `BorrowMutError` panics on macOS.
  - Wrapped `pick_application_prompt_macos` in `objc::rc::autoreleasepool` and passed proper `YES`/`NO` `BOOL` values to `NSOpenPanel`.

## [0.4.8] - 2026-11-13

### Fixed
- **Auto-Update Loop & Homebrew Cask Release**:
  - `perform_in_app_update` now verifies `Contents/Info.plist` after `brew upgrade` and automatically falls back to direct GitHub Release download (`Ruster.zip`) if Homebrew did not actually update the running bundle (or if the app is outside `/Applications`).
  - Fixed `.github/workflows/release.yml` to checkout `origin/main` before updating `Casks/ruster.rb` so Homebrew Cask bumps are never rejected when pushing.

## [0.4.7] - 2026-11-13

### Added
- **Connection Folders in Connection Manager**:
  - Added collapsible folders (`group` field) for organizing saved remote connections, with a **New Folder** button in the sidebar and an inline **Folder** field in the connection form.
  - WinSCP import now preserves session folder hierarchies in `group` while keeping `RemoteDirectory` in the remote path field.

### Fixed
- **WinSCP Import & FTP Connection**:
  - Fixed percent-decoding of `UserName`, `HostName`, `PublicKeyFile`, and `RemoteDirectory` when importing WinSCP `.ini`/`.reg` files, ensuring usernames with backslashes (e.g., `domain%5Cuser`) and encrypted passwords decrypt cleanly without leaking the `username + host` prefix.
  - Fixed FTP directory listing URL construction in `list_via_ftp_curl` to always include a leading `/` on the target path, preventing curl `"Port number was not a decimal number"` errors.
- **UI Overflow Fixes**:
  - Constrained long file paths in the Import dialog and long connection names/subtitles in the Connection Manager header with `.min_w_0()`, `.overflow_hidden()`, and `.text_ellipsis()` so they never overflow modal bounds or push environment color swatches off-screen.

## [0.4.6] - 2026-11-12

### Fixed
- **Import / Export File Picker Crash**:
  - Replaced synchronous `NSOpenPanel::runModal` / `NSSavePanel::runModal` calls inside UI click handlers with GPUI's native asynchronous `prompt_for_paths` and `prompt_for_new_path` to eliminate re-entrancy crashes when clicking "Browse..." or "Export to File...".

## [0.4.5] - 2026-11-12

### Added
- **Full Configuration & Server Import / Export**:
  - Unified **Import Configuration & Servers** dialog accessible from the top menu bar (`Connections → Import...`) or Connection Manager.
  - **WinSCP Import**: Imports session profiles from exported `WinSCP.ini` or Windows Registry (`.reg`) files, supporting FTP, FTPS (Explicit / Implicit TLS), SFTP, SCP, custom ports, and folder hierarchies.
  - **WinSCP Password Decryption**: Seamlessly decodes obfuscated WinSCP session passwords using the reversible algorithm and saves credentials directly into native macOS Keychain.
  - **Ruster JSON Backup & Restore**: Full JSON backup and restore with selective options for remote servers, saved Keychain passwords, application settings (theme, locale, layout), and favorite paths.
  - **OpenSSH Config Import**: Flexible import from `~/.ssh/config` or custom OpenSSH configuration files.
  - **Comprehensive Export Dialog**: Selective JSON export with configurable toggles for servers, passwords (with security warning), settings, and bookmarks.
  - Native macOS file picker integration (`NSOpenPanel` / `NSSavePanel`) for seamless file selection and saving.
  - Complete internationalization across all 10 world languages.

## [0.4.4] - 2026-11-04

### Changed
- **Disk Usage Analyzer UI Polish**:
  - Replaced text labels for "Home" and "Disks" navigation shortcuts with clean native SVG icons.
  - Complete internationalization across all 10 supported languages with zero language mixing (fully localized category badges, extension classifications, live scanning status, progress indicators, table headers, and action buttons).
  - Added dedicated Close button in bottom action bar.

## [0.4.3] - 2026-11-04

### Added
- **Local Disk Usage Analyzer (`Cmd+Shift+U` / `Alt+F9`)**:
  - Comprehensive disk space analyzer for local drives and folders.
  - Interactive multi-level hierarchical tree view with collapsible/expandable folders, proportional usage progress bars, and item counts.
  - Category breakdown banner categorized into Code & Dev, Media, Documents, Archives, Applications, System, and Other.
  - Tabular breakdown of disk space consumed by file extensions with percentages and counts.
  - Top 100 Largest Files tab displaying largest individual files with quick Reveal in Finder and direct pane navigation.
  - Non-blocking asynchronous background scanner with live real-time progress indicators (scanned directory, file/folder counters, bytes).
  - Clickable breadcrumb path navigation and quick disk / Home switches.
  - Double-click on any folder or file row opens the corresponding location in Ruster's active pane.
  - Automatic filtering preventing scans from hanging on cloud storage directories (Google Drive, iCloud Drive, OneDrive, Dropbox, etc.).

## [0.4.2] - 2026-10-31

### Added
- **Multi-Rename Tool (`Cmd+M` / `F2`)**:
  - Comprehensive batch file and folder rename with find & replace, regex support with capture groups, case conversions (UPPER, lower, Title Case, Sentence case), numeric sequencing `[C]` / `[C:start:step:digits]`, and date tags `[Y]`, `[M]`, `[D]`.
  - Real-time live preview of new names, name collision detection, and instant undo capability.
- **Find Files (`Cmd+Shift+F` / `Alt+F7`)**:
  - Advanced asynchronous file search with wildcard and regex filename matching, file size and date filters, and text search inside files (with UTF-8 and CP1250 encoding support).
  - Non-blocking background worker thread with real-time streaming results and "Feed to Listbox" feature to load matching results directly into a file pane.
- **Compare Files (`Cmd+D`)**:
  - Built-in LCS (Longest Common Subsequence) side-by-side and unified line diff tool with syntax highlighting for additions, deletions, and modifications.
  - Fast binary byte-by-byte comparison for binary files, and one-click launch of external diff tools (`opendiff` / FileMerge, VS Code, DiffMerge).
- **Archive Password Encryption**:
  - AES-256 encryption support for creating and extracting password-protected `.zip` and `.7z` archives using native `sevenz-rust` and `zip` crates.
  - Password fields with visibility toggles in Compress (`Alt+F5`) and Extract (`Alt+F6`) dialogs.
- **Modernized Connection Manager**:
  - Re-architected dual-pane site manager modal with real-time server search filtering by name, host, user, and remote directory.
  - Streamlined connection profile editing: clean protocol dropdown selector (SFTP, SCP, FTPS Explicit, FTPS Implicit, FTP), host + port grid, username and password with show/hide toggle.
  - Configurable initial remote directory navigating directly to the desired remote path on connect.
  - Direct number input for concurrent transfer limits (1–10) with +/- quick steppers.
  - Clean server list displaying name and destination path (`user@host:path`) with aesthetic color dot indicators, floppy disk save icon, and icon-only actions with tooltips.

### Fixed
- **In-App Updater Process Relaunch**:
  - Fixed macOS application relaunch after auto-update in `src/update.rs` using reliable `open -n -a` detachment script preventing stale process locks.

## [0.4.1] - 2026-10-30

### Added
- **Archive Virtual File System (VFS)**:
  - Local browsing of `.zip`, `.tar.gz` / `.tgz`, `.tar`, `.7z`, `.rar`, and `.gz` archives directly as virtual folders.
  - Seamless navigation into archive directories, nested subfolders, and return to parent directory via `..` or Backspace.
  - Interactive breadcrumbs displaying archive internal paths with instant jump navigation.
  - Transparent on-demand extraction for previewing and opening files inside archives with default macOS applications.
  - Selective extraction via `F5`: copy/extract selected files or folders directly out of an archive into the opposite pane.
  - State persistence: remembers and re-opens current directory even when located inside an archive.

### Fixed
- **Tooltip Positioning**:
  - Encapsulated tooltip cards in an outer container with top padding (`28px`) and left padding (`10px`), ensuring the tooltip is physically rendered clearly below and slightly to the right of the mouse cursor pointer.

## [0.4.0] - 2026-10-30

### Added
- **Archive Management (Pack & Unpack)**:
  - **Compress (Alt+F5)**: Pack selected files and folders into `.zip`, `.tar.gz`, or `.7z` archives with interactive format switching and auto-extension updating.
  - **Extract (Alt+F6)**: Extract archives (`.zip`, `.tar.gz`, `.tgz`, `.tar`, `.7z`, `.rar`, `.gz`) to current or custom directory with directory traversal security protection.
  - **Remote SSH Acceleration**: Running compress or extract on remote SFTP/SCP panels executes directly on the remote server via SSH commands (`zip`, `unzip`, `tar`, `7z`, `unrar`) without transferring large archive payloads over the network.
  - **Context Menu & App Menu Integration**: Added "Compress to Archive..." and conditional "Extract Archive..." to right-click menus and main Actions menu.
  - **Full Localization**: Integrated archive titles, labels, and actions across all 10 supported world languages.

## [0.3.9] - 2026-10-29

### Added
- **Favorite Locations Popover**: Added a star icon button to the pane navigation header (between Home and Drives) allowing quick navigation to bookmarked folders. Includes default bookmarks (Home and Downloads), current folder bookmarking with duplicate prevention, and one-click removal with persistence in `~/.config/ruster/favorites.conf`.
- **Open in Terminal**: Added an "Open in Terminal" option to the context menu and application menu (shortcut `Cmd+Option+T`) for local panes and directories.
- **Detailed File/Folder Hover Tooltips**: Enhanced file tooltips to display comprehensive item metadata including icon, type, exact byte size, octal and symbolic permissions, owner, creation date, modification date, and full path.

### Fixed
- **Tooltip Multiline Wrapping and Layout Stability**: Ensured long file names and paths wrap cleanly within a fixed-width container without overflowing or triggering full-window height inflation.
- **Reveal in Finder for Right Local Pane**: Fixed "Reveal in Finder" context menu action when the right pane is operating in local mode.

## [0.3.8] - 2026-10-28

### Fixed
- **Window Size Height Inflation on Launch**: Resolved a macOS titlebar height mismatch where saving `window.bounds()` (window frame including titlebar) caused the content area to expand by ~40px on every app restart. Switched to `window.viewport_size()`, ignored size updates in fullscreen mode, and clamped initial bounds to primary display dimensions.
- **Settings Toggle Switch & Text Overflow**: Fixed long localized setting labels pushing and squeezing toggle switches into 20px circles. Added `flex_shrink_0()` to switch pills, `whitespace_normal()` and `min_w_0()` for multiline wrapping, and unified concise description texts across all supported languages.

## [0.3.4] - 2026-10-28

### Added
- **Automatic Windows-1250 (CP1250) Fallback**: When downloading files from legacy Windows IIS FTP servers that store filenames in ANSI/CP1250 instead of UTF-8, Ruster now automatically recovers and retries with CP1250 byte percent-encoding if UTF-8 fails with error 78.
- **Server Error Details in Dialog**: Transfer error modals now capture and display exact error responses from the remote server (e.g. `550 Access denied`) instead of generic exit codes.

### Fixed
- **Multiple Consecutive Spaces in FTP Listings**: Fixed directory parser collapsing consecutive spaces into a single space, resolving "File not found" (error 78) download failures on files with double spaces.
- **Smooth Batch Progress Bar**: Fixed progress bar resetting and turning dark gray between files; progress bar remains active and smoothly increments across the entire batch.
- **Modal Filename Wrapping**: Prevented long filenames and error descriptions from overflowing the transfer error dialog by enabling multiline wrapping.
- **Parallel Connections Respect Settings**: Ensured transfers respect both site-specific and global concurrent connection settings for true parallel downloads and uploads.

## [0.3.3] - 2026-10-28

### Added
- **Vertically Resizable Transfer Queue**: The bottom transfer queue panel can now be resized vertically by dragging its top border handle, resets to default on double-click, and remembers its height across app restarts.
- **FTP UTF-8 & Czech Character Encoding Support**: Added automatic UTF-8 negotiation (`OPTS UTF8 ON`) and encoding fallback (Windows-1250, ISO-8859-2) for FTP listings so Czech accented characters display properly.
- **Persistent Show Hidden Files**: Toggling hidden files (`Cmd+Shift+.` or in Settings) now persists to configuration across app restarts.

### Changed
- **Immediate Settings Auto-Save & Streamlined UI**: Removed the redundant "Uložit a zavřít" (Save & Close) footer button from Settings modal since all configuration changes save immediately to disk.
- **Centralized Search Action**: Removed redundant search icons from individual pane headers in favor of the primary search action in the main toolbar.

### Fixed
- **Queue Cleanup on Cancel**: Canceling transfers from the queue, progress bar, or error dialog now immediately stops worker threads and empties the transfer queue cleanly.
- **Removed Broken File List Scrollbar**: Cleaned up the non-functional scrollbars from file listing panels.

## [0.3.2] - 2026-10-28

### Added
- **Remote Synchronization Quick Action**: Added a direct synchronization icon to the top toolbar when connected to an active remote server, opening the directory synchronization modal with one click.
- **Interactive Transfer Error Recovery**: Transfers now pause on failed uploads/downloads/copies and present an action dialog with options to Retry (Zkusit znovu), Skip (Přeskočit), Skip All (Přeskočit vše), or Cancel (Zrušit přenos).
- **Collapsible Transfer Log**: The server transfer log is now hidden by default in the bottom transfer panel, allowing the file queue and progress bars to occupy full width. Added a quick toggle button to reveal/hide the log on demand.

## [0.3.1] - 2026-10-26

### Changed
- **Official Rebranding to Ruster**: Completed the rebranding of all binaries, `.app` bundle, Homebrew cask formula, and configurations to **Ruster**.
- **Social & Share Assets**: Added new high-resolution social share and GitLab Open Graph previews with brand badges and refreshed screenshot titles.

## [0.3.0] - 2026-10-26

### Changed
- **Project Rebranding to Ruster**: Renamed the entire project, binaries, app bundle, Homebrew cask, and configurations from MacSCP to **Ruster**.

### Added
- **One-Click In-App Updater**: Added a one-click **"Aktualizovat nyní"** (Update Now) button directly to the update modal. Automatically updates via Homebrew if managed by Homebrew, or downloads, unpacks, un-quarantines, and replaces `/Applications/Ruster.app` directly from GitHub releases without opening the Terminal.
- **One-Click Restart**: Added a **"Restartovat Ruster"** button upon update completion that cleanly re-launches the newly updated Ruster instance.

## [0.2.9] - 2026-10-26

### Added
- **Transfers & Concurrent Connections Setting in Settings Modal**: Added configuration control for maximum concurrent transfers (1 to 10) in global application Settings (`Cmd+,`).
- **Concurrent Transfer Visual Indicators**: Batch header in the bottom transfer bar now shows total aggregate speed across all active worker threads and displays the number of active parallel transfers (e.g. `— 3 paralelně`).

## [0.2.8] - 2026-10-26

### Removed
- **Unformatted Changelog Box in Update Modal**: Removed the unformatted raw Markdown/URL changelog box from the update dialog in favor of a clean dialog layout with version comparisons, direct Homebrew upgrade command, and a primary GitHub release action button.

## [0.2.7] - 2026-10-26

### Fixed
- **Modal Overlay Hover Leak**: Suppressed file row tooltips and drag handlers whenever any modal dialog (Connection Manager, Synchronize, Settings, Permissions) or context menu is open, preventing background file tooltips from appearing over open modal dialogs.

## [0.2.6] - 2026-10-26

### Added
- **Asynchronous Connection & Progress Feedback**:
  - Connection attempts from Connection Manager now run completely in the background via dedicated worker thread and non-blocking polling, preventing window freezes while establishing SSH/FTP connections.
  - Interactive "Connecting..." button state with animated spinner and click-lock to prevent repeated connection requests.
  - Informational connecting banner displayed directly in the Site Manager dialog (`Connecting to <host>:<port>...`) with error fallback on connection failure.
  - Full localization in English, Czech, German, Spanish, French, Italian, Polish, Portuguese, Chinese, and Japanese.

## [0.2.5] - 2026-10-26

### Fixed
- **Non-Blocking Directory Synchronization**:
  - Replaced blocking thread join with a non-blocking background thread and asynchronous message queue, eliminating UI freezes and beachball cursors during directory comparison.
  - Added real-time scanning progress indicator in the Synchronize modal (`Scanning local...`, `Scanning remote...`, count of discovered items).
  - Maintained 120fps UI responsiveness so the window can be moved, resized, or closed freely while scanning remote files.

## [0.2.4] - 2026-10-26

### Fixed
- **File Name Tooltip Position**: Added vertical spacing (`margin-top: 14px`) to the full file name hover tooltip so it renders comfortably below the cursor and does not obstruct the active row.

## [0.2.3] - 2026-10-26

### Added
- **SSH Config Import Feedback & Notifications**:
  - Renamed Site Manager import button to clear action label (`Import SSH` / `Importovat SSH`) across all 10 supported languages.
  - Interactive status banner in the Site Manager providing immediate, unambiguous feedback:
    - Success notification with exact count of newly imported servers.
    - Informational notice when all servers in `~/.ssh/config` are already present in the saved list.
    - Helpful alert when `~/.ssh/config` does not exist or does not contain any valid host configurations.
  - Full localization in English, Czech, German, Spanish, French, Italian, Polish, Portuguese, Chinese, and Japanese.
  - Unit tests covering SSH config parsing, wildcard host exclusion, and multilingual import messages.

## [0.2.2] - 2026-10-26

### Added
- **Per-Panel File & Directory Filtering (`Cmd+F`)**:
  - Filter bar toggled in both panels simultaneously with `Cmd+F` or magnifying glass icon buttons in the panel headers and main toolbar.
  - Independent filtering per panel: each panel maintains its own filter query and applies it strictly to its own entries.
  - Clear visual focus indicator with active border, icon color, and cursor. Easily switch between panel filters with `Tab` or mouse click.
  - Real-time result counter (`visible/total`) in the filter bar and status bar that excludes the parent `..` directory.
  - Seamless clearing via `Escape` (clears active query on first press, closes both filter bars on second press).
- **Environment & Connection Colors**:
  - 5 customizable environment colors selectable in the Site Manager (Red, Orange, Blue, Green, Purple).
  - Selected items in the panel are highlighted with the connection's custom accent color.
  - Minimalist colored indicator dot displayed next to the server name in the remote panel header and session switcher.
- **Connection Manager Double-Click Connect**:
  - Double-clicking any saved profile in the Site Manager immediately connects to the server.
- **Full File Name Hover Tooltip**:
  - Hovering over any file or directory row reveals a native GPUI tooltip with the complete file name after a 500ms delay, preventing issues with long truncated names.

## [0.2.1] - 2026-10-26

### Fixed
- **Synchronize Modal Layout**: Fixed horizontal overflowing of synchronization options (checkboxes and compare button) by introducing flex-wrapping and concise, polished localization strings across all 10 supported languages.
- **Site Manager Modal Layout**: Pinned the *Save* and *Connect* footer buttons with `flex_shrink_0()` to prevent them from being pushed outside the modal dialog when connection errors or long hostnames/messages are displayed.
- **Error Banners Overflow Protection**: Added dedicated scrollable containers (`overflow_y_scroll()`) for connection and synchronization error messages to prevent layout displacement.

## [0.2.0] - 2026-10-26

### Added
- **Full Directory Synchronization (`Cmd+S`)**:
  - Compare local and remote (or dual local) directories with recursive subfolder scanning.
  - Direction selection: **Local ➔ Remote (Upload)**, **Remote ➔ Local (Download)**, and **Both Directions ⇄ (Two-Way)**.
  - Flexible comparison criteria: By modification timestamp & file size, timestamp only, or size only.
  - Optional **Mirror Mode**: Remove obsolete target files that no longer exist in the source directory.
  - Interactive Diff Preview: Review missing, newer, and size-differing files with per-file checkboxes, summary stats, and "Select All" / "Deselect All" toggles.
  - Seamless background execution via the transfer queue with real-time transfer progress, speed, and auto-refresh on completion.
  - Complete internationalization across all 10 supported languages.

## [0.1.1] - 2026-10-26

### Fixed
- Fixed rounded corner clipping artifacts in light mode where square header and footer backgrounds bled outside modal dialog curves (Settings, Site Manager, Update).
- Fixed modal body flex sizing in Settings dialog to ensure scrollable content does not compress the footer button.

## [0.1.0] - 2026-10-25

### Added
- Initial release of Ruster (originally MacSCP): Native dual-pane SFTP/SCP client for macOS built with Rust and GPUI.
- Dual-pane file management (local and remote).
- Fast multi-threaded transfers over SFTP, SCP, and FTP.
- Keyring integration for secure password storage.
- Remote file editing with external editors (VS Code, TextEdit, etc.).
- Light and dark theme support.
- Multi-language interface support (English, Czech, German, Spanish, French, Italian, Polish, Portuguese, Chinese, Japanese).
- Automatic updates via GitHub Releases.
