//! Native macOS integrations for Ruster.
//!
//! All integrations are implemented using standard macOS system tools
//! (`/usr/bin/osascript`, `/usr/bin/qlmanage`, `/usr/bin/open`, `/usr/bin/swift`)
//! with zero external crate dependencies.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Supported macOS terminal emulators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TerminalApp {
    Terminal,
    ITerm2,
    Ghostty,
    Warp,
}

impl TerminalApp {
    /// Human-readable display name for UI labels.
    pub fn display_name(self) -> &'static str {
        match self {
            TerminalApp::Terminal => "Terminal",
            TerminalApp::ITerm2 => "iTerm2",
            TerminalApp::Ghostty => "Ghostty",
            TerminalApp::Warp => "Warp",
        }
    }

    /// Application name passed to `open -a` or AppleScript.
    pub fn app_name(self) -> &'static str {
        match self {
            TerminalApp::Terminal => "Terminal",
            TerminalApp::ITerm2 => "iTerm",
            TerminalApp::Ghostty => "Ghostty",
            TerminalApp::Warp => "Warp",
        }
    }

    /// Standard `.app` bundle paths checked during detection.
    fn candidate_paths(self) -> &'static [&'static str] {
        match self {
            TerminalApp::Terminal => &[
                "/System/Applications/Utilities/Terminal.app",
                "/Applications/Utilities/Terminal.app",
                "/Applications/Terminal.app",
            ],
            TerminalApp::ITerm2 => &["/Applications/iTerm.app", "/Applications/iTerm2.app"],
            TerminalApp::Ghostty => &["/Applications/Ghostty.app"],
            TerminalApp::Warp => &["/Applications/Warp.app"],
        }
    }
}

/// Escapes a string for safe inclusion inside an AppleScript double-quoted string literal.
///
/// Replaces `\` with `\\`, `"` with `\"`, `\r` with `\r`, `\n` with `\n`, and `\t` with `\t`.
pub fn escape_applescript(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\r' => out.push_str("\\r"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            _ => out.push(ch),
        }
    }
    out
}

/// Escapes a string for safe inclusion as a single POSIX shell argument using single quotes.
///
/// Embedded single quotes are replaced with `'\''`.
pub fn escape_shell(input: &str) -> String {
    if input.is_empty() {
        return "''".to_string();
    }
    let mut out = String::with_capacity(input.len() + 4);
    out.push('\'');
    for ch in input.chars() {
        if ch == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(ch);
        }
    }
    out.push('\'');
    out
}

/// Builds the AppleScript source for displaying a macOS Notification Center notification.
pub fn build_notification_script(title: &str, subtitle: &str, body: &str) -> String {
    let mut script = format!(
        "display notification \"{}\" with title \"{}\"",
        escape_applescript(body),
        escape_applescript(title)
    );
    if !subtitle.is_empty() {
        script.push_str(&format!(" subtitle \"{}\"", escape_applescript(subtitle)));
    }
    script
}

/// Builds a shell-escaped `ssh` command line string.
pub fn build_ssh_command(
    host: &str,
    port: u16,
    user: &str,
    remote_dir: &str,
    key_path: Option<&str>,
    proxy_jump: Option<&str>,
) -> String {
    let mut parts: Vec<String> = vec!["ssh".to_string()];

    if port != 0 && port != 22 {
        parts.push("-p".to_string());
        parts.push(port.to_string());
    }

    if let Some(key) = key_path {
        let trimmed = key.trim();
        if !trimmed.is_empty() {
            parts.push("-i".to_string());
            parts.push(escape_shell(trimmed));
        }
    }

    if let Some(jump) = proxy_jump {
        let trimmed = jump.trim();
        if !trimmed.is_empty() {
            parts.push("-J".to_string());
            parts.push(escape_shell(trimmed));
        }
    }

    let trimmed_dir = remote_dir.trim();
    if !trimmed_dir.is_empty() {
        parts.push("-t".to_string());
    }

    let target = if user.trim().is_empty() {
        host.trim().to_string()
    } else {
        format!("{}@{}", user.trim(), host.trim())
    };
    parts.push(escape_shell(&target));

    if !trimmed_dir.is_empty() {
        let remote_cmd = format!("cd {} && exec $SHELL -l", escape_shell(trimmed_dir));
        parts.push(escape_shell(&remote_cmd));
    }

    parts.join(" ")
}

/// Builds AppleScript to run a shell command in Terminal.app or iTerm2.
pub fn build_terminal_script(app: TerminalApp, shell_cmd: &str) -> Result<String, String> {
    let escaped_cmd = escape_applescript(shell_cmd);
    match app {
        TerminalApp::Terminal => Ok(format!(
            "tell application \"Terminal\"\n    activate\n    do script \"{}\"\nend tell",
            escaped_cmd
        )),
        TerminalApp::ITerm2 => Ok(format!(
            "tell application \"iTerm\"\n    activate\n    if (count of windows) = 0 then\n        create window with default profile\n    end if\n    tell current session of current window\n        write text \"{}\"\n    end tell\nend tell",
            escaped_cmd
        )),
        other => Err(format!(
            "{} does not use AppleScript command dispatch",
            other.display_name()
        )),
    }
}

/// Sends a notification to macOS Notification Center via `/usr/bin/osascript`.
///
/// This function is non-blocking (spawns `osascript` in the background) and silently
/// ignores errors or non-macOS platforms.
pub fn send_notification(title: &str, subtitle: &str, body: &str) {
    #[cfg(target_os = "macos")]
    {
        let script = build_notification_script(title, subtitle, body);
        let _ = Command::new("/usr/bin/osascript")
            .arg("-e")
            .arg(script)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (title, subtitle, body);
    }
}

/// Opens a file or directory in macOS Quick Look (`qlmanage -p`) in the background.
pub fn open_quick_look(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        if !path.exists() {
            return Err(format!("Path does not exist: {}", path.display()));
        }
        Command::new("/usr/bin/qlmanage")
            .arg("-p")
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to launch Quick Look: {}", e))?;
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        Err("Quick Look is only available on macOS".to_string())
    }
}

/// Detects which supported terminal applications are installed on this Mac.
pub fn detect_installed_terminals() -> Vec<TerminalApp> {
    let mut found = Vec::new();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let all = [
        TerminalApp::Terminal,
        TerminalApp::ITerm2,
        TerminalApp::Ghostty,
        TerminalApp::Warp,
    ];

    for app in all {
        let mut installed = app.candidate_paths().iter().any(|p| Path::new(p).exists());
        if !installed {
            if let Some(ref h) = home {
                let user_app = h
                    .join("Applications")
                    .join(format!("{}.app", app.app_name()));
                installed = user_app.exists();
            }
        }
        if installed {
            found.push(app);
        }
    }
    found
}

fn resolve_terminal(preferred: Option<TerminalApp>) -> TerminalApp {
    let installed = detect_installed_terminals();
    if let Some(pref) = preferred {
        if installed.contains(&pref) {
            return pref;
        }
    }
    installed.into_iter().next().unwrap_or(TerminalApp::Terminal)
}

fn run_osascript(script: &str) -> Result<(), String> {
    let output = Command::new("/usr/bin/osascript")
        .arg("-e")
        .arg(script)
        .output()
        .map_err(|e| format!("Failed to run osascript: {}", e))?;
    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if stderr.is_empty() {
            format!("osascript exited with status {}", output.status)
        } else {
            stderr
        })
    }
}

/// Opens a local directory in the preferred (or first available) terminal application.
pub fn open_local_in_terminal(dir: &Path, preferred: Option<TerminalApp>) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        if !dir.exists() {
            return Err(format!("Directory does not exist: {}", dir.display()));
        }
        let target_app = resolve_terminal(preferred);
        let dir_str = dir.to_string_lossy();
        match target_app {
            TerminalApp::Terminal | TerminalApp::ITerm2 => {
                let cmd = format!("cd {}", escape_shell(&dir_str));
                let script = build_terminal_script(target_app, &cmd)?;
                run_osascript(&script)
            }
            TerminalApp::Ghostty | TerminalApp::Warp => {
                let status = Command::new("/usr/bin/open")
                    .arg("-a")
                    .arg(target_app.app_name())
                    .arg(dir)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .map_err(|e| {
                        format!(
                            "Failed to open {}: {}",
                            target_app.display_name(),
                            e
                        )
                    })?;
                if status.success() {
                    Ok(())
                } else {
                    Err(format!(
                        "open -a {} failed with status {}",
                        target_app.app_name(),
                        status
                    ))
                }
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (dir, preferred);
        Err("Open in Terminal is only available on macOS".to_string())
    }
}

/// Opens an SSH session in the preferred (or first available) terminal application.
pub fn open_remote_ssh_in_terminal(
    host: &str,
    port: u16,
    user: &str,
    remote_dir: &str,
    key_path: Option<&str>,
    proxy_jump: Option<&str>,
    preferred: Option<TerminalApp>,
) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        if host.trim().is_empty() {
            return Err("SSH host cannot be empty".to_string());
        }
        let ssh_cmd = build_ssh_command(host, port, user, remote_dir, key_path, proxy_jump);
        let target_app = resolve_terminal(preferred);

        match target_app {
            TerminalApp::Terminal | TerminalApp::ITerm2 => {
                let script = build_terminal_script(target_app, &ssh_cmd)?;
                run_osascript(&script)
            }
            TerminalApp::Ghostty => {
                let status = Command::new("/usr/bin/open")
                    .arg("-a")
                    .arg("Ghostty")
                    .arg("--args")
                    .arg("-e")
                    .arg("/bin/sh")
                    .arg("-c")
                    .arg(&ssh_cmd)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .map_err(|e| format!("Failed to launch Ghostty: {}", e))?;
                if status.success() {
                    Ok(())
                } else {
                    // Fall back to Terminal.app if Ghostty rejects args
                    let script = build_terminal_script(TerminalApp::Terminal, &ssh_cmd)?;
                    run_osascript(&script)
                }
            }
            TerminalApp::Warp => {
                // Warp does not expose a stable AppleScript API for running arbitrary commands;
                // write a short-lived executable `.command` file and open it with Warp.
                let script_path = write_temp_ssh_command(&ssh_cmd)?;
                let status = Command::new("/usr/bin/open")
                    .arg("-a")
                    .arg("Warp")
                    .arg(&script_path)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .map_err(|e| format!("Failed to launch Warp: {}", e))?;
                if status.success() {
                    Ok(())
                } else {
                    Err(format!("open -a Warp failed with status {}", status))
                }
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (host, port, user, remote_dir, key_path, proxy_jump, preferred);
        Err("Open SSH in Terminal is only available on macOS".to_string())
    }
}

#[cfg(target_os = "macos")]
fn write_temp_ssh_command(ssh_cmd: &str) -> Result<PathBuf, String> {
    use std::os::unix::fs::PermissionsExt;
    use std::time::{SystemTime, UNIX_EPOCH};

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!("ruster_ssh_{}.command", stamp));
    let contents = format!("#!/bin/sh\nrm -f -- \"$0\"\nexec {}\n", ssh_cmd);
    std::fs::write(&path, contents)
        .map_err(|e| format!("Failed to write temporary SSH script: {}", e))?;
    let mut perms = std::fs::metadata(&path)
        .map_err(|e| format!("Failed to stat temporary SSH script: {}", e))?
        .permissions();
    perms.set_mode(0o700);
    std::fs::set_permissions(&path, perms)
        .map_err(|e| format!("Failed to chmod temporary SSH script: {}", e))?;
    Ok(path)
}

/// Prompts the user for Touch ID (biometric) authentication via macOS `LocalAuthentication`.
///
/// Returns:
/// - `Ok(true)` if the user successfully authenticated.
/// - `Ok(false)` if Touch ID / biometrics are unavailable or the user cancelled/failed auth.
/// - `Err(msg)` if the helper process could not be executed.
pub fn authenticate_touch_id(reason: &str) -> Result<bool, String> {
    #[cfg(target_os = "macos")]
    {
        let swift_code = r#"
import Foundation
import LocalAuthentication

let context = LAContext()
var error: NSError?
let reason = ProcessInfo.processInfo.environment["RUSTER_AUTH_REASON"] ?? "Authenticate to continue"

if context.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: &error) {
    let semaphore = DispatchSemaphore(value: 0)
    var authenticated = false
    context.evaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, localizedReason: reason) { success, _ in
        authenticated = success
        semaphore.signal()
    }
    semaphore.wait()
    exit(authenticated ? 0 : 1)
} else {
    exit(2)
}
"#;

        let mut child = Command::new("/usr/bin/swift")
            .arg("-")
            .env("RUSTER_AUTH_REASON", reason)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to invoke Swift for Touch ID: {}", e))?;

        if let Some(mut stdin) = child.stdin.take() {
            use std::io::Write;
            let _ = stdin.write_all(swift_code.as_bytes());
        }

        let status = child
            .wait()
            .map_err(|e| format!("Failed while waiting for Touch ID result: {}", e))?;

        match status.code() {
            Some(0) => Ok(true),
            Some(1) | Some(2) => Ok(false),
            Some(code) => Err(format!("Touch ID helper exited with code {}", code)),
            None => Ok(false),
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = reason;
        Ok(false)
    }
}

/// Opens a native macOS file picker defaulted to `~/.ssh` with hidden files visible
/// so the user can select an SSH private key.
pub fn pick_ssh_key_file() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        let ssh_dir = std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join(".ssh"))
            .unwrap_or_else(|| PathBuf::from("/"));

        // Prefer NSOpenPanel via Swift so `showsHiddenFiles = true` works reliably.
        let swift_code = r#"
import AppKit
import Foundation

let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let panel = NSOpenPanel()
panel.title = "Select SSH Private Key"
panel.canChooseFiles = true
panel.canChooseDirectories = false
panel.allowsMultipleSelection = false
panel.showsHiddenFiles = true
if let dir = ProcessInfo.processInfo.environment["RUSTER_SSH_DIR"] {
    let url = URL(fileURLWithPath: dir, isDirectory: true)
    if FileManager.default.fileExists(atPath: url.path) {
        panel.directoryURL = url
    }
}
app.activate(ignoringOtherApps: true)
if panel.runModal() == .OK, let url = panel.url {
    print(url.path)
}
"#;

        if let Ok(mut child) = Command::new("/usr/bin/swift")
            .arg("-")
            .env("RUSTER_SSH_DIR", ssh_dir.as_os_str())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                use std::io::Write;
                let _ = stdin.write_all(swift_code.as_bytes());
            }
            if let Ok(output) = child.wait_with_output() {
                if output.status.success() {
                    let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
                    return if selected.is_empty() {
                        None
                    } else {
                        Some(PathBuf::from(selected))
                    };
                }
            }
        }

        // Fallback to AppleScript `choose file` if Swift is unavailable.
        let default_loc = escape_applescript(&ssh_dir.to_string_lossy());
        let script = if ssh_dir.exists() {
            format!(
                "POSIX path of (choose file with prompt \"Select SSH Private Key\" default location (POSIX file \"{}\"))",
                default_loc
            )
        } else {
            "POSIX path of (choose file with prompt \"Select SSH Private Key\")".to_string()
        };

        let output = Command::new("/usr/bin/osascript")
            .arg("-e")
            .arg(script)
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if selected.is_empty() {
            None
        } else {
            Some(PathBuf::from(selected))
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_applescript_basic_and_special() {
        assert_eq!(escape_applescript("hello"), "hello");
        assert_eq!(escape_applescript(""), "");
        assert_eq!(escape_applescript("say \"hi\""), "say \\\"hi\\\"");
        assert_eq!(escape_applescript("a\\b"), "a\\\\b");
        assert_eq!(escape_applescript("line1\nline2\tend\r"), "line1\\nline2\\tend\\r");
        assert_eq!(
            escape_applescript("path\\to\\\"file\""),
            "path\\\\to\\\\\\\"file\\\""
        );
    }

    #[test]
    fn test_escape_shell_basic_and_special() {
        assert_eq!(escape_shell(""), "''");
        assert_eq!(escape_shell("simple"), "'simple'");
        assert_eq!(escape_shell("/Users/my name/dir"), "'/Users/my name/dir'");
        assert_eq!(escape_shell("it's"), "'it'\\''s'");
        assert_eq!(escape_shell("$HOME;`id`"), "'$HOME;`id`'");
        assert_eq!(escape_shell("a'b'c"), "'a'\\''b'\\''c'");
    }

    #[test]
    fn test_build_notification_script() {
        let s = build_notification_script("Upload Done", "server.local", "Sent \"report.pdf\"");
        assert_eq!(
            s,
            "display notification \"Sent \\\"report.pdf\\\"\" with title \"Upload Done\" subtitle \"server.local\""
        );

        let s_no_sub = build_notification_script("Alert", "", "Hello\\World");
        assert_eq!(
            s_no_sub,
            "display notification \"Hello\\\\World\" with title \"Alert\""
        );
    }

    #[test]
    fn test_build_ssh_command_minimal() {
        let cmd = build_ssh_command("example.com", 22, "alice", "", None, None);
        assert_eq!(cmd, "ssh 'alice@example.com'");
    }

    #[test]
    fn test_build_ssh_command_empty_user() {
        let cmd = build_ssh_command("example.com", 22, "", "", None, None);
        assert_eq!(cmd, "ssh 'example.com'");
    }

    #[test]
    fn test_build_ssh_command_full_options() {
        let cmd = build_ssh_command(
            "prod.internal",
            2222,
            "deploy",
            "/var/www/my app",
            Some("/Users/dev/.ssh/id ed25519"),
            Some("bastion@jump.example.com"),
        );
        assert_eq!(
            cmd,
            "ssh -p 2222 -i '/Users/dev/.ssh/id ed25519' -J 'bastion@jump.example.com' -t 'deploy@prod.internal' 'cd '\\''/var/www/my app'\\'' && exec $SHELL -l'"
        );
    }

    #[test]
    fn test_build_ssh_command_ignores_empty_optional_fields() {
        let cmd = build_ssh_command("host", 0, "bob", "   ", Some("  "), Some(""));
        assert_eq!(cmd, "ssh 'bob@host'");
    }

    #[test]
    fn test_build_terminal_script_terminal_and_iterm() {
        let t = build_terminal_script(TerminalApp::Terminal, "cd '/tmp/a \"b\"'").unwrap();
        assert!(t.contains("tell application \"Terminal\""));
        assert!(t.contains("do script \"cd '/tmp/a \\\"b\\\"'\""));

        let i = build_terminal_script(TerminalApp::ITerm2, "ssh 'user@host'").unwrap();
        assert!(i.contains("tell application \"iTerm\""));
        assert!(i.contains("write text \"ssh 'user@host'\""));

        assert!(build_terminal_script(TerminalApp::Ghostty, "ls").is_err());
        assert!(build_terminal_script(TerminalApp::Warp, "ls").is_err());
    }

    #[test]
    fn test_terminal_app_metadata_and_detection() {
        assert_eq!(TerminalApp::Terminal.display_name(), "Terminal");
        assert_eq!(TerminalApp::ITerm2.display_name(), "iTerm2");
        assert_eq!(TerminalApp::Ghostty.display_name(), "Ghostty");
        assert_eq!(TerminalApp::Warp.display_name(), "Warp");

        // Sanity check: never panics on the current host.
        let detected = detect_installed_terminals();
        if cfg!(target_os = "macos") {
            assert!(detected.contains(&TerminalApp::Terminal));
        }
    }
}
