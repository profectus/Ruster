use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const CONTROL_DIR: &str = "/tmp/ruster_ctl";
const SSH_BIN: &str = "/usr/bin/ssh";
const SSH_KEYSCAN_BIN: &str = "/usr/bin/ssh-keyscan";
const SSH_KEYGEN_BIN: &str = "/usr/bin/ssh-keygen";
const SSH_ADD_BIN: &str = "/usr/bin/ssh-add";

/// Host key verification result against `~/.ssh/known_hosts`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostKeyStatus {
    Known,
    Unknown {
        host: String,
        port: u16,
        key_type: String,
        fingerprint: String,
        raw_key: String,
    },
    Changed {
        host: String,
        port: u16,
        key_type: String,
        old_fingerprint: String,
        new_fingerprint: String,
        raw_key: String,
    },
}

/// Key loaded into `ssh-agent`, parsed from `ssh-add -l`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentKey {
    pub bits: u32,
    pub fingerprint: String,
    pub comment: String,
    pub key_type: String,
}

/// Private key file permission status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyPermStatus {
    Ok { mode: u32 },
    TooOpen { mode: u32 },
}

// ---------------------------------------------------------------------------
// SSH ControlMaster
// ---------------------------------------------------------------------------

fn fnv1a_64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in data {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

/// Returns a short, deterministic Unix socket path under `/tmp/ruster_ctl/`
/// so it always stays well beneath the 104-byte macOS `sun_path` limit.
pub fn control_socket_path(host: &str, port: u16, user: &str) -> PathBuf {
    let identity = format!(
        "{}@{}:{}",
        user.trim(),
        host.trim().to_ascii_lowercase(),
        port
    );
    let digest = fnv1a_64(identity.as_bytes());
    PathBuf::from(CONTROL_DIR).join(format!("cm_{:016x}", digest))
}

/// Returns SSH CLI arguments enabling ControlMaster multiplexing for `socket_path`.
pub fn control_master_args(socket_path: &Path) -> Vec<String> {
    vec![
        "-o".to_string(),
        "ControlMaster=auto".to_string(),
        "-o".to_string(),
        format!("ControlPath={}", socket_path.to_string_lossy()),
        "-o".to_string(),
        "ControlPersist=60".to_string(),
    ]
}

/// Ensures the `/tmp/ruster_ctl` socket directory exists with mode `0700`.
pub fn ensure_control_dir() -> Result<PathBuf, String> {
    let dir = PathBuf::from(CONTROL_DIR);
    if !dir.exists() {
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Failed to create {}: {}", CONTROL_DIR, e))?;
    }
    let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
    Ok(dir)
}

/// Sends `-O exit` to close an active ControlMaster socket for `(host, port, user)`.
pub fn close_control_master(host: &str, port: u16, user: &str) -> Result<(), String> {
    let socket = control_socket_path(host, port, user);
    if !socket.exists() {
        return Ok(());
    }
    let target = if user.trim().is_empty() {
        host.trim().to_string()
    } else {
        format!("{}@{}", user.trim(), host.trim())
    };
    let output = Command::new(SSH_BIN)
        .args([
            "-O",
            "exit",
            "-o",
            &format!("ControlPath={}", socket.to_string_lossy()),
            "-p",
            &port.to_string(),
            &target,
        ])
        .output()
        .map_err(|e| format!("Failed to run ssh -O exit: {}", e))?;

    if output.status.success() || !socket.exists() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if stderr.is_empty() {
            "Failed to close SSH ControlMaster".to_string()
        } else {
            stderr
        })
    }
}

// ---------------------------------------------------------------------------
// Host Key Verification (`known_hosts`)
// ---------------------------------------------------------------------------

pub fn format_known_host_token(host: &str, port: u16) -> String {
    let h = host.trim().to_ascii_lowercase();
    if port == 22 {
        h
    } else {
        format!("[{}]:{}", h, port)
    }
}

/// Parses a non-comment `known_hosts` line into `(host_tokens, key_type, key_data)`.
pub fn parse_known_hosts_line(line: &str) -> Option<(Vec<String>, String, String)> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let mut parts = trimmed.split_whitespace();
    let first = parts.next()?;
    let (hosts_field, key_type, key_data) = if first.starts_with('@') {
        // Optional marker such as @cert-authority or @revoked
        (parts.next()?, parts.next()?, parts.next()?)
    } else {
        (first, parts.next()?, parts.next()?)
    };
    let hosts: Vec<String> = hosts_field
        .split(',')
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    if hosts.is_empty() {
        return None;
    }
    Some((hosts, key_type.to_string(), key_data.to_string()))
}

/// Finds plain (non-hashed) `known_hosts` entries matching `(host, port)`.
/// Returns `(key_type, key_data)` tuples.
pub fn find_known_host_entries(content: &str, host: &str, port: u16) -> Vec<(String, String)> {
    let target = format_known_host_token(host, port);
    let mut matches = Vec::new();
    for line in content.lines() {
        if let Some((hosts, key_type, key_data)) = parse_known_hosts_line(line) {
            if hosts.iter().any(|h| h == &target) {
                matches.push((key_type, key_data));
            }
        }
    }
    matches
}

/// Parses `ssh-keyscan` output into `(key_type, key_data, raw_line)` tuples.
pub fn parse_keyscan_output(output: &str) -> Vec<(String, String, String)> {
    let mut keys = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(_host) = parts.next() else {
            continue;
        };
        let (Some(key_type), Some(key_data)) = (parts.next(), parts.next()) else {
            continue;
        };
        keys.push((key_type.to_string(), key_data.to_string(), trimmed.to_string()));
    }
    keys
}

/// Extracts the fingerprint token (e.g. `SHA256:...`) from `ssh-keygen -lf` output.
pub fn parse_ssh_keygen_fingerprint(output: &str) -> Option<String> {
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() >= 2 {
            return Some(parts[1].to_string());
        }
    }
    None
}

fn known_hosts_path() -> Result<PathBuf, String> {
    let home = std::env::var("HOME").map_err(|_| "HOME environment variable not set".to_string())?;
    Ok(PathBuf::from(home).join(".ssh").join("known_hosts"))
}

fn compute_key_fingerprint(raw_key_line: &str) -> Result<String, String> {
    let mut child = Command::new(SSH_KEYGEN_BIN)
        .args(["-lf", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn {}: {}", SSH_KEYGEN_BIN, e))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(raw_key_line.as_bytes())
            .and_then(|_| stdin.write_all(b"\n"))
            .map_err(|e| format!("Failed to pass key to ssh-keygen: {}", e))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("Failed waiting for ssh-keygen: {}", e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            "ssh-keygen failed to fingerprint key".to_string()
        } else {
            stderr
        });
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_ssh_keygen_fingerprint(&stdout)
        .ok_or_else(|| "Unable to parse fingerprint from ssh-keygen output".to_string())
}

fn pick_preferred_key(keys: &[(String, String, String)]) -> Option<(String, String, String)> {
    const PREFERENCE: &[&str] = &[
        "ssh-ed25519",
        "ecdsa-sha2-nistp256",
        "ecdsa-sha2-nistp384",
        "ecdsa-sha2-nistp521",
        "ssh-rsa",
    ];
    for pref in PREFERENCE {
        if let Some(found) = keys.iter().find(|(kt, _, _)| kt == pref) {
            return Some(found.clone());
        }
    }
    keys.first().cloned()
}

fn lookup_hashed_known_hosts(host_token: &str, kh_path: &Path) -> Vec<(String, String)> {
    if !kh_path.exists() {
        return Vec::new();
    }
    let Ok(output) = Command::new(SSH_KEYGEN_BIN)
        .args(["-F", host_token, "-f", &kh_path.to_string_lossy()])
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_keyscan_output(&stdout)
        .into_iter()
        .map(|(kt, kd, _)| (kt, kd))
        .collect()
}

/// Checks a remote host's SSH key against `~/.ssh/known_hosts` using `ssh-keyscan`.
pub fn check_host_key(host: &str, port: u16) -> Result<HostKeyStatus, String> {
    let output = Command::new(SSH_KEYSCAN_BIN)
        .args(["-T", "5", "-p", &port.to_string(), host.trim()])
        .output()
        .map_err(|e| format!("Failed to spawn {}: {}", SSH_KEYSCAN_BIN, e))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let scanned = parse_keyscan_output(&stdout);
    if scanned.is_empty() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("ssh-keyscan returned no host keys for {}:{}", host, port)
        } else {
            stderr
        });
    }

    let kh_path = known_hosts_path()?;
    let host_token = format_known_host_token(host, port);
    let mut existing = if kh_path.exists() {
        let content = fs::read_to_string(&kh_path)
            .map_err(|e| format!("Failed to read {:?}: {}", kh_path, e))?;
        find_known_host_entries(&content, host, port)
    } else {
        Vec::new()
    };
    if existing.is_empty() {
        existing = lookup_hashed_known_hosts(&host_token, &kh_path);
    }

    // If any scanned key matches an existing known_hosts entry, it is known.
    for (scan_type, scan_data, _) in &scanned {
        if existing
            .iter()
            .any(|(ek_type, ek_data)| ek_type == scan_type && ek_data == scan_data)
        {
            return Ok(HostKeyStatus::Known);
        }
    }

    let (key_type, key_data, _raw_scan) = pick_preferred_key(&scanned)
        .ok_or_else(|| "No usable host key returned by ssh-keyscan".to_string())?;
    let normalized_raw = format!("{} {} {}", host_token, key_type, key_data);
    let new_fingerprint = compute_key_fingerprint(&normalized_raw)?;

    if let Some((old_type, old_data)) = existing
        .iter()
        .find(|(t, _)| t == &key_type)
        .or_else(|| existing.first())
    {
        let old_line = format!("{} {} {}", host_token, old_type, old_data);
        let old_fingerprint =
            compute_key_fingerprint(&old_line).unwrap_or_else(|_| "unknown".to_string());
        Ok(HostKeyStatus::Changed {
            host: host.trim().to_string(),
            port,
            key_type,
            old_fingerprint,
            new_fingerprint,
            raw_key: normalized_raw,
        })
    } else {
        Ok(HostKeyStatus::Unknown {
            host: host.trim().to_string(),
            port,
            key_type,
            fingerprint: new_fingerprint,
            raw_key: normalized_raw,
        })
    }
}

/// Safely appends or replaces a host key entry in `~/.ssh/known_hosts`.
pub fn trust_host_key(host: &str, port: u16, raw_key: &str) -> Result<(), String> {
    let kh_path = known_hosts_path()?;
    if let Some(ssh_dir) = kh_path.parent() {
        if !ssh_dir.exists() {
            fs::create_dir_all(ssh_dir)
                .map_err(|e| format!("Failed to create {:?}: {}", ssh_dir, e))?;
            let _ = fs::set_permissions(ssh_dir, fs::Permissions::from_mode(0o700));
        }
    }

    let host_token = format_known_host_token(host, port);
    let entry_line = normalize_raw_key_line(&host_token, raw_key)?;

    // Remove existing entries (including hashed ones) via ssh-keygen -R if file exists.
    if kh_path.exists() {
        let _ = Command::new(SSH_KEYGEN_BIN)
            .args(["-R", &host_token, "-f", &kh_path.to_string_lossy()])
            .output();
    }

    // Ensure clean trailing newline before appending.
    let needs_newline = if kh_path.exists() {
        fs::read(&kh_path)
            .ok()
            .and_then(|b| b.last().copied())
            .map(|last| last != b'\n')
            .unwrap_or(false)
    } else {
        false
    };

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&kh_path)
        .map_err(|e| format!("Failed to open {:?}: {}", kh_path, e))?;

    if needs_newline {
        file.write_all(b"\n")
            .map_err(|e| format!("Failed to write newline to {:?}: {}", kh_path, e))?;
    }
    writeln!(file, "{}", entry_line)
        .map_err(|e| format!("Failed to append host key to {:?}: {}", kh_path, e))?;

    let _ = fs::set_permissions(&kh_path, fs::Permissions::from_mode(0o600));
    Ok(())
}

fn normalize_raw_key_line(host_token: &str, raw_key: &str) -> Result<String, String> {
    let parts: Vec<&str> = raw_key.trim().split_whitespace().collect();
    if parts.len() >= 3 {
        Ok(format!("{} {} {}", host_token, parts[1], parts[2]))
    } else if parts.len() == 2 {
        Ok(format!("{} {} {}", host_token, parts[0], parts[1]))
    } else {
        Err("Invalid raw_key format; expected '<host> <key-type> <base64>' or '<key-type> <base64>'".to_string())
    }
}

// ---------------------------------------------------------------------------
// `ssh-agent` Keys
// ---------------------------------------------------------------------------

/// Parses `ssh-add -l` output lines like:
/// `256 SHA256:abcdef... user@host (ED25519)`
pub fn parse_ssh_add_output(output: &str) -> Vec<AgentKey> {
    let mut keys = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with("The agent has no identities")
            || trimmed.starts_with("Could not open")
        {
            continue;
        }
        let mut parts = trimmed.splitn(3, char::is_whitespace);
        let (Some(bits_str), Some(fingerprint), Some(rest)) =
            (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let Ok(bits) = bits_str.parse::<u32>() else {
            continue;
        };
        let rest_trimmed = rest.trim();
        let (comment, key_type) = if let Some(open_idx) = rest_trimmed.rfind('(') {
            if let Some(close_rel) = rest_trimmed[open_idx..].find(')') {
                let kt = rest_trimmed[open_idx + 1..open_idx + close_rel]
                    .trim()
                    .to_string();
                let cm = rest_trimmed[..open_idx].trim().to_string();
                (cm, kt)
            } else {
                (rest_trimmed.to_string(), String::new())
            }
        } else {
            (rest_trimmed.to_string(), String::new())
        };

        keys.push(AgentKey {
            bits,
            fingerprint: fingerprint.to_string(),
            comment,
            key_type,
        });
    }
    keys
}

/// Lists keys currently loaded in `ssh-agent` via `ssh-add -l`.
pub fn list_agent_keys() -> Vec<AgentKey> {
    let Ok(output) = Command::new(SSH_ADD_BIN).arg("-l").output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_ssh_add_output(&stdout)
}

// ---------------------------------------------------------------------------
// Private Key Permissions
// ---------------------------------------------------------------------------

/// Checks whether an SSH private key file has safe permissions (`mode & 0o077 == 0`).
pub fn check_key_permissions(path: &Path) -> Result<KeyPermStatus, String> {
    let meta = fs::metadata(path)
        .map_err(|e| format!("Failed to stat {:?}: {}", path, e))?;
    let mode = meta.permissions().mode() & 0o777;
    if mode & 0o077 != 0 {
        Ok(KeyPermStatus::TooOpen { mode })
    } else {
        Ok(KeyPermStatus::Ok { mode })
    }
}

/// Sets private key permissions to `0600`.
pub fn fix_key_permissions(path: &Path) -> Result<(), String> {
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
        .map_err(|e| format!("Failed to chmod 0600 {:?}: {}", path, e))
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn test_control_socket_path_length_and_determinism() {
        let p1 = control_socket_path("Example.COM", 22, "alice");
        let p2 = control_socket_path("example.com", 22, "alice");
        let p3 = control_socket_path("example.com", 2222, "alice");
        assert_eq!(p1, p2);
        assert_ne!(p1, p3);
        assert!(p1.starts_with(CONTROL_DIR));

        let long_host = format!("{}.example.com", "a".repeat(200));
        let p_long = control_socket_path(&long_host, 22, "very_long_username_value");
        assert!(
            p_long.to_string_lossy().len() < 104,
            "Socket path exceeded 104 bytes: {}",
            p_long.display()
        );
    }

    #[test]
    fn test_control_master_args() {
        let sock = Path::new("/tmp/ruster_ctl/cm_0123456789abcdef");
        let args = control_master_args(sock);
        assert_eq!(
            args,
            vec![
                "-o",
                "ControlMaster=auto",
                "-o",
                "ControlPath=/tmp/ruster_ctl/cm_0123456789abcdef",
                "-o",
                "ControlPersist=60",
            ]
        );
    }

    #[test]
    fn test_parse_ssh_add_output() {
        let sample = "\
256 SHA256:abc123def456 alice@laptop (ED25519)
4096 SHA256:xyz789uvw012 my work key (RSA)
384 SHA256:ecdsa384key (ECDSA)
";
        let keys = parse_ssh_add_output(sample);
        assert_eq!(keys.len(), 3);
        assert_eq!(
            keys[0],
            AgentKey {
                bits: 256,
                fingerprint: "SHA256:abc123def456".to_string(),
                comment: "alice@laptop".to_string(),
                key_type: "ED25519".to_string(),
            }
        );
        assert_eq!(keys[1].bits, 4096);
        assert_eq!(keys[1].comment, "my work key");
        assert_eq!(keys[1].key_type, "RSA");
        assert_eq!(keys[2].bits, 384);
        assert_eq!(keys[2].comment, "");
        assert_eq!(keys[2].key_type, "ECDSA");

        assert!(parse_ssh_add_output("The agent has no identities.\n").is_empty());
    }

    #[test]
    fn test_known_hosts_parsing() {
        assert_eq!(format_known_host_token("Example.COM", 22), "example.com");
        assert_eq!(
            format_known_host_token("Example.COM", 2222),
            "[example.com]:2222"
        );

        let content = "\
# comment line
github.com,140.82.121.4 ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl
[myhost.internal]:2222 ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQ
@cert-authority *.example.org ssh-ed25519 AAAAC3NzaCert
";
        let gh = find_known_host_entries(content, "github.com", 22);
        assert_eq!(gh.len(), 1);
        assert_eq!(gh[0].0, "ssh-ed25519");

        let custom = find_known_host_entries(content, "myhost.internal", 2222);
        assert_eq!(custom.len(), 1);
        assert_eq!(custom[0].0, "ssh-rsa");

        assert!(find_known_host_entries(content, "myhost.internal", 22).is_empty());
    }

    #[test]
    fn test_parse_keyscan_and_fingerprint() {
        let scan = "\
# example.com:22 SSH-2.0-OpenSSH_9.6
example.com ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABgQ
example.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAITestKey
";
        let parsed = parse_keyscan_output(scan);
        assert_eq!(parsed.len(), 2);
        let picked = pick_preferred_key(&parsed).unwrap();
        assert_eq!(picked.0, "ssh-ed25519");

        let fp_out = "256 SHA256:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08 example.com (ED25519)\n";
        assert_eq!(
            parse_ssh_keygen_fingerprint(fp_out).as_deref(),
            Some("SHA256:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08")
        );
    }

    #[test]
    fn test_key_permissions_check_and_fix() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let tmp_file = std::env::temp_dir().join(format!("ruster_test_key_{}", nanos));
        fs::write(&tmp_file, "dummy key").unwrap();

        fs::set_permissions(&tmp_file, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            check_key_permissions(&tmp_file).unwrap(),
            KeyPermStatus::TooOpen { mode: 0o644 }
        );

        fix_key_permissions(&tmp_file).unwrap();
        assert_eq!(
            check_key_permissions(&tmp_file).unwrap(),
            KeyPermStatus::Ok { mode: 0o600 }
        );

        fs::set_permissions(&tmp_file, fs::Permissions::from_mode(0o400)).unwrap();
        assert_eq!(
            check_key_permissions(&tmp_file).unwrap(),
            KeyPermStatus::Ok { mode: 0o400 }
        );

        let _ = fs::remove_file(&tmp_file);
    }
}
