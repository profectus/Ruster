use std::path::PathBuf;
use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub release_url: String,
    pub release_notes: String,
}

#[derive(Clone, Debug)]
pub enum UpdateStatus {
    Checking,
    Available(UpdateInfo),
    Updating { version: String, message: String },
    ReadyToRestart { version: String },
    UpToDate(String),
    Error(String),
}

/// Compares semver version strings like "0.2.0" and "0.1.0" or "v1.0.0" and "0.9.5".
/// Returns true if `latest` is strictly newer than `current`.
pub fn is_newer_version(latest: &str, current: &str) -> bool {
    let parse_parts = |v: &str| -> Vec<u32> {
        let clean = v.trim().trim_start_matches('v').trim_start_matches('V');
        clean
            .split('.')
            .map(|part| {
                // Take only leading numeric digits if suffixes like -beta or -rc exist
                let num_str: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
                num_str.parse::<u32>().unwrap_or(0)
            })
            .collect()
    };

    let latest_parts = parse_parts(latest);
    let current_parts = parse_parts(current);

    let max_len = latest_parts.len().max(current_parts.len());
    for i in 0..max_len {
        let l = latest_parts.get(i).copied().unwrap_or(0);
        let c = current_parts.get(i).copied().unwrap_or(0);
        if l > c {
            return true;
        } else if l < c {
            return false;
        }
    }
    false
}

/// Checks GitHub Releases API for the latest version of Ruster.
/// Uses system `curl` to avoid extra HTTP dependencies.
pub fn fetch_latest_release() -> Result<Option<UpdateInfo>, String> {
    let current_version = env!("CARGO_PKG_VERSION").to_string();

    let output = Command::new("curl")
        .args([
            "-s",
            "--max-time",
            "6",
            "-H",
            "Accept: application/vnd.github.v3+json",
            "-H",
            "User-Agent: Ruster-App",
            "https://api.github.com/repos/profectus/ruster/releases/latest",
        ])
        .output()
        .map_err(|e| format!("Failed to execute curl: {e}"))?;

    if !output.status.success() {
        return Err("Curl request failed".to_string());
    }

    let body = String::from_utf8_lossy(&output.stdout);
    if body.trim().is_empty() || body.contains("\"message\": \"Not Found\"") {
        return Ok(None);
    }

    // Simple JSON field extraction without heavy json parser dependencies
    let tag = extract_json_string(&body, "tag_name").unwrap_or_default();
    let html_url = extract_json_string(&body, "html_url")
        .unwrap_or_else(|| "https://github.com/profectus/ruster/releases/latest".to_string());
    let release_notes = extract_json_string(&body, "body").unwrap_or_default();

    if tag.is_empty() {
        return Ok(None);
    }

    let clean_tag = tag.trim_start_matches('v').trim_start_matches('V').to_string();

    if is_newer_version(&clean_tag, &current_version) {
        Ok(Some(UpdateInfo {
            current_version,
            latest_version: clean_tag,
            release_url: html_url,
            release_notes,
        }))
    } else {
        Ok(None)
    }
}

fn extract_json_string(json: &str, field: &str) -> Option<String> {
    let needle = format!("\"{field}\":");
    let pos = json.find(&needle)?;
    let rest = &json[pos + needle.len()..];
    let start_quote = rest.find('"')?;
    let content_start = &rest[start_quote + 1..];

    let mut result = String::new();
    let mut escaped = false;
    for c in content_start.chars() {
        if escaped {
            match c {
                'n' => result.push('\n'),
                'r' => result.push('\r'),
                't' => result.push('\t'),
                '\"' => result.push('\"'),
                '\\' => result.push('\\'),
                other => result.push(other),
            }
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == '"' {
            return Some(result);
        } else {
            result.push(c);
        }
    }
    None
}

pub fn find_brew_binary() -> Option<PathBuf> {
    for p in &["/opt/homebrew/bin/brew", "/usr/local/bin/brew"] {
        let path = PathBuf::from(p);
        if path.exists() {
            return Some(path);
        }
    }
    if let Ok(output) = Command::new("which").arg("brew").output() {
        if output.status.success() {
            let s = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
    }
    None
}

/// Validates that a URL is an HTTPS GitHub release asset download URL.
/// Rejects non-HTTPS schemes, non-GitHub hosts, non-release paths, whitespace, and path traversal.
pub fn validate_github_release_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("Download URL must not be empty".to_string());
    }
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Download URL must not contain whitespace or control characters".to_string());
    }
    if !trimmed.starts_with("https://github.com/") {
        return Err("Download URL must use HTTPS and point to github.com".to_string());
    }
    if !trimmed.contains("/releases/download/") {
        return Err("Download URL must be a GitHub releases download URL".to_string());
    }
    if trimmed.contains("..") {
        return Err("Download URL must not contain path traversal segments".to_string());
    }
    Ok(())
}

/// Builds the canonical GitHub release asset URL for a given version string.
pub fn release_download_url(version: &str) -> String {
    let clean = version.trim().trim_start_matches(['v', 'V']);
    format!("https://github.com/profectus/ruster/releases/download/v{clean}/Ruster.zip")
}

/// Walks up from an executable path to locate the enclosing `.app` bundle directory, if any.
pub fn detect_app_bundle_path(exe_path: &std::path::Path) -> Option<PathBuf> {
    for ancestor in exe_path.ancestors() {
        if ancestor.extension().and_then(|e| e.to_str()) == Some("app") {
            return Some(ancestor.to_path_buf());
        }
    }
    None
}

pub fn locate_target_app() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(app_path) = detect_app_bundle_path(&exe) {
            return app_path;
        }
    }
    let ruster_app = PathBuf::from("/Applications/Ruster.app");
    if ruster_app.exists() {
        return ruster_app;
    }
    let legacy_app = PathBuf::from("/Applications/MacSCP.app");
    if legacy_app.exists() {
        return legacy_app;
    }
    ruster_app
}

fn find_app_bundle_in_dir(dir: &std::path::Path) -> Option<PathBuf> {
    let direct = dir.join("Ruster.app");
    if direct.is_dir() {
        return Some(direct);
    }
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let nested = path.join("Ruster.app");
            if nested.is_dir() {
                return Some(nested);
            }
        }
    }
    None
}

/// Downloads a release `.zip` from an HTTPS GitHub releases URL, extracts it with `ditto -xk`,
/// and spawns a detached `/bin/sh` updater script that waits for the current PID to exit,
/// atomically swaps the `.app` bundle (with `.bak` rollback on failure), clears quarantine,
/// and relaunches via `open -a`.
pub fn download_and_install_update(
    download_url: &str,
    progress_tx: Option<std::sync::mpsc::Sender<String>>,
) -> Result<PathBuf, String> {
    validate_github_release_url(download_url)?;

    let report = |msg: &str| {
        if let Some(ref tx) = progress_tx {
            let _ = tx.send(msg.to_string());
        }
    };

    let pid = std::process::id();
    let tmp_dir = PathBuf::from(format!("/tmp/ruster_update_{pid}"));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir)
        .map_err(|e| format!("Failed to create temporary update directory: {e}"))?;

    let zip_path = tmp_dir.join("Ruster.zip");
    let extract_dir = tmp_dir.join("extracted");

    report("Downloading update package...");
    let curl_res = Command::new("/usr/bin/curl")
        .args([
            "-fL",
            "--silent",
            "--show-error",
            "--max-time",
            "120",
            "-o",
        ])
        .arg(&zip_path)
        .arg(download_url)
        .output()
        .map_err(|e| {
            let _ = std::fs::remove_dir_all(&tmp_dir);
            format!("Failed to execute curl: {e}")
        })?;

    if !curl_res.status.success() {
        let stderr = String::from_utf8_lossy(&curl_res.stderr).trim().to_string();
        let _ = std::fs::remove_dir_all(&tmp_dir);
        return Err(if stderr.is_empty() {
            "Failed to download update package".to_string()
        } else {
            format!("Failed to download update package: {stderr}")
        });
    }

    report("Extracting update archive...");
    std::fs::create_dir_all(&extract_dir).map_err(|e| {
        let _ = std::fs::remove_dir_all(&tmp_dir);
        format!("Failed to create extraction directory: {e}")
    })?;

    let ditto_res = Command::new("/usr/bin/ditto")
        .args(["-xk"])
        .arg(&zip_path)
        .arg(&extract_dir)
        .output()
        .map_err(|e| {
            let _ = std::fs::remove_dir_all(&tmp_dir);
            format!("Failed to execute ditto: {e}")
        })?;

    if !ditto_res.status.success() {
        let stderr = String::from_utf8_lossy(&ditto_res.stderr).trim().to_string();
        let _ = std::fs::remove_dir_all(&tmp_dir);
        return Err(if stderr.is_empty() {
            "Failed to extract update archive".to_string()
        } else {
            format!("Failed to extract update archive: {stderr}")
        });
    }

    let new_app = match find_app_bundle_in_dir(&extract_dir) {
        Some(path) => path,
        None => {
            let _ = std::fs::remove_dir_all(&tmp_dir);
            return Err("Ruster.app was not found inside the downloaded archive".to_string());
        }
    };

    let target_app = locate_target_app();
    let backup_app = PathBuf::from(format!("{}.bak", target_app.to_string_lossy()));

    report("Preparing atomic install and relaunch...");
    let script = r#"
PID="$1"
NEW_APP="$2"
TARGET_APP="$3"
BACKUP_APP="$4"
TMP_DIR="$5"

# Wait for the running Ruster process to exit
i=0
while [ "$i" -lt 100 ]; do
    if ! kill -0 "$PID" 2>/dev/null; then
        break
    fi
    sleep 0.1
    i=$((i + 1))
done

if kill -0 "$PID" 2>/dev/null; then
    kill -9 "$PID" 2>/dev/null || true
    sleep 0.2
fi

# Atomic swap with .bak rollback on failure
rm -rf "$BACKUP_APP"
HAD_OLD=0
if [ -e "$TARGET_APP" ]; then
    if mv "$TARGET_APP" "$BACKUP_APP"; then
        HAD_OLD=1
    else
        rm -rf "$TMP_DIR"
        exit 1
    fi
fi

if ! mv "$NEW_APP" "$TARGET_APP" 2>/dev/null; then
    if ! /usr/bin/ditto "$NEW_APP" "$TARGET_APP"; then
        rm -rf "$TARGET_APP"
        if [ "$HAD_OLD" -eq 1 ] && [ -e "$BACKUP_APP" ]; then
            mv "$BACKUP_APP" "$TARGET_APP" || true
        fi
        rm -rf "$TMP_DIR"
        exit 1
    fi
fi

rm -rf "$BACKUP_APP"
/usr/bin/xattr -dr com.apple.quarantine "$TARGET_APP" 2>/dev/null || true
rm -rf "$TMP_DIR"
/usr/bin/open -a "$TARGET_APP"
"#;

    use std::os::unix::process::CommandExt;
    Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .arg("ruster_self_update")
        .arg(pid.to_string())
        .arg(&new_app)
        .arg(&target_app)
        .arg(&backup_app)
        .arg(&tmp_dir)
        .process_group(0)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| {
            let _ = std::fs::remove_dir_all(&tmp_dir);
            format!("Failed to launch updater script: {e}")
        })?;

    report("Update ready. Restarting Ruster...");
    Ok(target_app)
}

pub fn restart_app() {
    let target_app = locate_target_app();
    let app_pid = std::process::id().to_string();

    let script = r#"
        # 1. Wait for current Ruster process to completely terminate
        for i in $(seq 1 50); do
            if ! kill -0 "$1" 2>/dev/null; then
                break
            fi
            sleep 0.1
        done

        # 2. If it somehow didn't exit within 5 seconds, force terminate it
        if kill -0 "$1" 2>/dev/null; then
            kill -9 "$1" 2>/dev/null
        fi

        # 3. Brief pause for WindowServer & LaunchServices to release previous state
        sleep 0.2

        # 4. Remove quarantine attribute if present
        /usr/bin/xattr -dr com.apple.quarantine "$2" 2>/dev/null

        # 5. Launch the newly installed application cleanly (without -n to avoid instance collisions)
        /usr/bin/open "$2"
    "#;

    use std::os::unix::process::CommandExt;
    let _ = Command::new("/bin/bash")
        .arg("-c")
        .arg(script)
        .arg("ruster_restart")
        .arg(app_pid)
        .arg(target_app.to_string_lossy().to_string())
        .process_group(0)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();

    std::process::exit(0);
}

/// Reads `CFBundleShortVersionString` from a macOS `.app` bundle's `Info.plist`.
fn read_app_bundle_version(app_path: &std::path::Path) -> Option<String> {
    let plist_path = app_path.join("Contents/Info.plist");
    let content = std::fs::read_to_string(plist_path).ok()?;
    parse_plist_short_version(&content)
}

fn parse_plist_short_version(plist_xml: &str) -> Option<String> {
    let key_idx = plist_xml.find("<key>CFBundleShortVersionString</key>")?;
    let after_key = &plist_xml[key_idx..];
    let start = after_key.find("<string>")? + "<string>".len();
    let rest = &after_key[start..];
    let end = rest.find("</string>")?;
    let ver = rest[..end].trim();
    if ver.is_empty() {
        None
    } else {
        Some(ver.to_string())
    }
}

pub fn perform_in_app_update(version: &str, mut on_progress: impl FnMut(String)) -> Result<(), String> {
    on_progress("Ověřuji instalaci...".to_string());
    let target_app = locate_target_app();
    let in_applications = target_app.starts_with("/Applications");

    // 1. If Homebrew is managing ruster (or legacy macscp) in /Applications, try upgrading through brew first
    if in_applications {
        if let Some(brew) = find_brew_binary() {
            let is_ruster = Command::new(&brew)
                .args(["list", "--cask", "ruster"])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
            let is_macscp = !is_ruster && Command::new(&brew)
                .args(["list", "--cask", "macscp"])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);

            if is_ruster || is_macscp {
                let cask_name = if is_ruster { "ruster" } else { "macscp" };
                on_progress("Aktualizuji repozitář Homebrew...".to_string());
                let _ = Command::new(&brew).arg("update").output();

                on_progress("Instaluji novou verzi přes Homebrew...".to_string());
                let res = Command::new(&brew)
                    .args(["upgrade", "--cask", "--no-ask", cask_name])
                    .output();

                if let Ok(out) = res {
                    if out.status.success() {
                        let updated = read_app_bundle_version(&target_app)
                            .map(|v| !is_newer_version(version, &v))
                            .unwrap_or(false);
                        if updated {
                            let _ = Command::new("/usr/bin/xattr")
                                .args(["-dr", "com.apple.quarantine", target_app.to_str().unwrap()])
                                .output();
                            return Ok(());
                        }
                    }
                }
            }
        }
    }

    // 2. Direct download from GitHub releases
    on_progress(format!("Stahuji balíček v{} z GitHubu...", version));
    let tmp_dir = PathBuf::from("/tmp/ruster_update");
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir).map_err(|e| format!("Nelze vytvořit dočasnou složku: {e}"))?;

    let zip_path = tmp_dir.join("Ruster.zip");
    let download_url = format!("https://github.com/profectus/ruster/releases/download/v{version}/Ruster.zip");

    let curl_res = Command::new("/usr/bin/curl")
        .args([
            "-L",
            "--fail",
            "-s",
            "--max-time", "120",
            "-o", zip_path.to_str().unwrap(),
            &download_url,
        ])
        .output()
        .map_err(|e| format!("Chyba při stahování: {e}"))?;

    if !curl_res.status.success() {
        return Err("Stažení nové verze se nezdařilo".to_string());
    }

    on_progress("Rozbaluji novou verzi...".to_string());
    let extract_dir = tmp_dir.join("extracted");
    let _ = std::fs::create_dir_all(&extract_dir);

    let ditto_res = Command::new("/usr/bin/ditto")
        .args([
            "-xk",
            zip_path.to_str().unwrap(),
            extract_dir.to_str().unwrap(),
        ])
        .output()
        .map_err(|e| format!("Chyba při rozbalování: {e}"))?;

    if !ditto_res.status.success() {
        return Err("Nepodařilo se rozbalit archiv aplikace".to_string());
    }

    let new_app = extract_dir.join("Ruster.app");
    if !new_app.exists() {
        return Err("V archivu nebyl nalezen soubor Ruster.app".to_string());
    }

    // Remove Gatekeeper quarantine
    let _ = Command::new("/usr/bin/xattr")
        .args(["-dr", "com.apple.quarantine", new_app.to_str().unwrap()])
        .output();

    on_progress("Instaluji novou verzi do /Applications...".to_string());
    let target_app = locate_target_app();

    // Safely replace the app bundle:
    // First atomically rename existing target_app to .old so the running process
    // isn't disturbed and the target path becomes completely free
    let backup_app = target_app.with_extension("app.old");
    let _ = std::fs::remove_dir_all(&backup_app);
    let _ = std::fs::rename(&target_app, &backup_app);

    if target_app.exists() {
        let _ = Command::new("/bin/rm")
            .args(["-rf", target_app.to_str().unwrap()])
            .output();
    }

    let cp_res = Command::new("/bin/cp")
        .args([
            "-R",
            new_app.to_str().unwrap(),
            target_app.to_str().unwrap(),
        ])
        .output()
        .map_err(|e| format!("Chyba při kopírování: {e}"))?;

    if !cp_res.status.success() {
        // Restore from backup if copy failed
        let _ = std::fs::rename(&backup_app, &target_app);
        return Err("Nepodařilo se přepsat stávající aplikaci".to_string());
    }

    // Clean up backup
    let _ = std::fs::remove_dir_all(&backup_app);

    let _ = Command::new("/usr/bin/xattr")
        .args(["-dr", "com.apple.quarantine", target_app.to_str().unwrap()])
        .output();

    let _ = std::fs::remove_dir_all(&tmp_dir);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_comparisons() {
        assert!(is_newer_version("0.2.0", "0.1.0"));
        assert!(is_newer_version("v0.2.0", "0.1.0"));
        assert!(is_newer_version("v1.0.0", "0.9.9"));
        assert!(is_newer_version("0.1.1", "0.1.0"));
        assert!(!is_newer_version("0.1.0", "0.1.0"));
        assert!(!is_newer_version("v0.1.0", "0.1.0"));
        assert!(!is_newer_version("0.0.9", "0.1.0"));
        assert!(!is_newer_version("0.0.1", "0.1.0"));
        assert!(is_newer_version("1.0.0-rc1", "0.9.0"));
    }

    #[test]
    fn test_json_extractor() {
        let sample = r#"{
            "tag_name": "v0.2.0",
            "html_url": "https://github.com/profectus/ruster/releases/tag/v0.2.0",
            "body": "Awesome new release\nBug fixes"
        }"#;

        assert_eq!(extract_json_string(sample, "tag_name"), Some("v0.2.0".to_string()));
        assert_eq!(
            extract_json_string(sample, "html_url"),
            Some("https://github.com/profectus/ruster/releases/tag/v0.2.0".to_string())
        );
        assert!(extract_json_string(sample, "body").unwrap().contains("Awesome new release"));
    }

    #[test]
    fn test_detect_app_bundle_path() {
        use std::path::Path;

        assert_eq!(
            detect_app_bundle_path(Path::new("/Applications/Ruster.app/Contents/MacOS/ruster")),
            Some(PathBuf::from("/Applications/Ruster.app"))
        );
        assert_eq!(
            detect_app_bundle_path(Path::new("/Users/dev/My Apps/Ruster.app/Contents/MacOS/ruster")),
            Some(PathBuf::from("/Users/dev/My Apps/Ruster.app"))
        );
        assert_eq!(
            detect_app_bundle_path(Path::new("/Applications/Ruster.app")),
            Some(PathBuf::from("/Applications/Ruster.app"))
        );
        assert_eq!(
            detect_app_bundle_path(Path::new("/usr/local/bin/ruster")),
            None
        );
        assert_eq!(
            detect_app_bundle_path(Path::new("/Users/dev/Ruster/target/release/ruster")),
            None
        );
    }

    #[test]
    fn test_validate_github_release_url() {
        assert!(validate_github_release_url(
            "https://github.com/profectus/ruster/releases/download/v0.4.0/Ruster.zip"
        )
        .is_ok());
        assert!(validate_github_release_url(
            "https://github.com/profectus/ruster/releases/download/v1.0.0-beta.1/Ruster.zip"
        )
        .is_ok());

        // Reject insecure HTTP
        assert!(validate_github_release_url(
            "http://github.com/profectus/ruster/releases/download/v0.4.0/Ruster.zip"
        )
        .is_err());
        // Reject non-GitHub hosts
        assert!(validate_github_release_url(
            "https://evil.example.com/profectus/ruster/releases/download/v0.4.0/Ruster.zip"
        )
        .is_err());
        // Reject GitHub URLs that are not release downloads
        assert!(validate_github_release_url(
            "https://github.com/profectus/ruster/releases/tag/v0.4.0"
        )
        .is_err());
        assert!(validate_github_release_url("https://github.com/profectus/ruster").is_err());
        // Reject empty, whitespace, and path traversal
        assert!(validate_github_release_url("").is_err());
        assert!(validate_github_release_url(
            "https://github.com/profectus/ruster/releases/download/v0.4.0/Ruster.zip\nrm -rf /"
        )
        .is_err());
        assert!(validate_github_release_url(
            "https://github.com/profectus/ruster/releases/download/../v0.4.0/Ruster.zip"
        )
        .is_err());
    }

    #[test]
    fn test_release_download_url() {
        assert_eq!(
            release_download_url("0.4.0"),
            "https://github.com/profectus/ruster/releases/download/v0.4.0/Ruster.zip"
        );
        assert_eq!(
            release_download_url("v0.4.0"),
            "https://github.com/profectus/ruster/releases/download/v0.4.0/Ruster.zip"
        );
    }
}
