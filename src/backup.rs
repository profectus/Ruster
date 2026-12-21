//! Encrypted profile & settings backup/restore using macOS's built-in `/usr/bin/openssl`.
//!
//! Encrypts a JSON bundle containing `sites.conf`, `state.conf`, `favorites.conf`, and
//! optionally exported Keychain secrets using:
//! `openssl enc -aes-256-cbc -pbkdf2 -iter 100000 -salt -pass env:RUSTER_BACKUP_PASS`
//!
//! Implemented with zero external crate dependencies.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const OPENSSL_BIN: &str = "/usr/bin/openssl";
const PASS_ENV_VAR: &str = "RUSTER_BACKUP_PASS";
const BUNDLE_VERSION: u32 = 1;

/// Allowed configuration files included in backups and permitted during restore.
const CONFIG_FILES: &[&str] = &["sites.conf", "state.conf", "favorites.conf"];

/// Summary returned after exporting an encrypted backup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupSummary {
    pub dest_path: PathBuf,
    pub files_included: Vec<String>,
    pub includes_secrets: bool,
    pub encrypted_bytes: usize,
}

/// Result returned after importing and restoring an encrypted backup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoredBackup {
    pub files_restored: Vec<String>,
    pub backup_dir: Option<PathBuf>,
    pub secrets_json: Option<String>,
    pub created_at: Option<String>,
}

/// Exports Ruster configuration files (and optional Keychain secrets JSON) into an
/// AES-256-CBC (PBKDF2, 100,000 iterations, salted) encrypted backup file.
pub fn export_encrypted_backup(
    dest_path: &Path,
    password: &str,
    config_dir: &Path,
    include_passwords: bool,
    secrets_json: Option<&str>,
) -> Result<BackupSummary, String> {
    if password.is_empty() {
        return Err("Backup password cannot be empty".to_string());
    }

    let mut files: BTreeMap<String, String> = BTreeMap::new();
    for name in CONFIG_FILES {
        let path = config_dir.join(name);
        if path.is_file() {
            let content = fs::read_to_string(&path)
                .map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;
            files.insert((*name).to_string(), content);
        }
    }

    let effective_secrets = if include_passwords {
        secrets_json.filter(|s| !s.is_empty())
    } else {
        None
    };

    let created_at = current_unix_timestamp();
    let payload_json = encode_bundle_json(&created_at, &files, effective_secrets);
    let ciphertext = run_openssl_enc(payload_json.as_bytes(), password, false)?;

    if let Some(parent) = dest_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| {
                format!(
                    "Failed to create backup directory {}: {}",
                    parent.display(),
                    e
                )
            })?;
        }
    }

    write_file_private(dest_path, &ciphertext)?;

    Ok(BackupSummary {
        dest_path: dest_path.to_path_buf(),
        files_included: files.keys().cloned().collect(),
        includes_secrets: effective_secrets.is_some(),
        encrypted_bytes: ciphertext.len(),
    })
}

/// Decrypts an encrypted backup file and restores its configuration files into `config_dir`.
///
/// Any pre-existing `.conf` files in `config_dir` that would be overwritten are copied into a
/// timestamped safety backup subdirectory before being replaced. If the backup contains
/// exported Keychain secrets, they are returned in `RestoredBackup::secrets_json`.
pub fn import_encrypted_backup(
    src_path: &Path,
    password: &str,
    config_dir: &Path,
) -> Result<RestoredBackup, String> {
    if password.is_empty() {
        return Err("Backup password cannot be empty".to_string());
    }
    if !src_path.is_file() {
        return Err(format!("Backup file not found: {}", src_path.display()));
    }

    let ciphertext = fs::read(src_path)
        .map_err(|e| format!("Failed to read backup file {}: {}", src_path.display(), e))?;
    if ciphertext.is_empty() {
        return Err("Backup file is empty".to_string());
    }

    let plaintext = run_openssl_enc(&ciphertext, password, true)?;
    let payload_json = String::from_utf8(plaintext)
        .map_err(|_| "Decrypted backup is not valid UTF-8 (wrong password or corrupted file)".to_string())?;

    let bundle = decode_bundle_json(&payload_json)?;

    // Filter to strictly allowed filenames to prevent path traversal.
    let to_restore: Vec<(String, String)> = bundle
        .files
        .into_iter()
        .filter(|(name, _)| CONFIG_FILES.contains(&name.as_str()))
        .collect();

    fs::create_dir_all(config_dir).map_err(|e| {
        format!(
            "Failed to create config directory {}: {}",
            config_dir.display(),
            e
        )
    })?;

    // Safely back up any existing config files before overwriting.
    let existing_to_backup: Vec<&str> = to_restore
        .iter()
        .map(|(name, _)| name.as_str())
        .filter(|name| config_dir.join(name).is_file())
        .collect();

    let backup_dir = if !existing_to_backup.is_empty() {
        let dir = config_dir.join(format!("backup_before_restore_{}", current_unix_timestamp()));
        fs::create_dir_all(&dir).map_err(|e| {
            format!(
                "Failed to create safety backup directory {}: {}",
                dir.display(),
                e
            )
        })?;
        for name in existing_to_backup {
            let from = config_dir.join(name);
            let to = dir.join(name);
            fs::copy(&from, &to).map_err(|e| {
                format!(
                    "Failed to back up existing {} to {}: {}",
                    from.display(),
                    to.display(),
                    e
                )
            })?;
        }
        Some(dir)
    } else {
        None
    };

    let mut files_restored = Vec::with_capacity(to_restore.len());
    for (name, content) in to_restore {
        let dest = config_dir.join(&name);
        write_file_private(&dest, content.as_bytes())?;
        files_restored.push(name);
    }

    Ok(RestoredBackup {
        files_restored,
        backup_dir,
        secrets_json: bundle.secrets_json,
        created_at: bundle.created_at,
    })
}

fn current_unix_timestamp() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".to_string())
}

fn write_file_private(path: &Path, data: &[u8]) -> Result<(), String> {
    fs::write(path, data).map_err(|e| format!("Failed to write {}: {}", path.display(), e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = fs::Permissions::from_mode(0o600);
        let _ = fs::set_permissions(path, perms);
    }
    Ok(())
}

fn run_openssl_enc(input: &[u8], password: &str, decrypt: bool) -> Result<Vec<u8>, String> {
    let mut cmd = Command::new(OPENSSL_BIN);
    cmd.arg("enc").arg("-aes-256-cbc");
    if decrypt {
        cmd.arg("-d");
    }
    cmd.args([
        "-pbkdf2",
        "-iter",
        "100000",
        "-salt",
        "-pass",
        "env:RUSTER_BACKUP_PASS",
    ])
    .env(PASS_ENV_VAR, password)
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to invoke {}: {}", OPENSSL_BIN, e))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(input)
            .map_err(|e| format!("Failed to pipe data to openssl: {}", e))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("Failed while waiting for openssl: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if decrypt {
            if stderr.is_empty() {
                "Failed to decrypt backup (wrong password or corrupted file)".to_string()
            } else {
                format!("Failed to decrypt backup: {}", stderr)
            }
        } else if stderr.is_empty() {
            format!("openssl encryption exited with status {}", output.status)
        } else {
            format!("openssl encryption failed: {}", stderr)
        });
    }

    Ok(output.stdout)
}

// ---------------------------------------------------------------------------
// Minimal standalone JSON encoder/decoder for the backup bundle
// ---------------------------------------------------------------------------

struct DecodedBundle {
    created_at: Option<String>,
    files: BTreeMap<String, String>,
    secrets_json: Option<String>,
}

fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 2);
    out.push('"');
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn encode_bundle_json(
    created_at: &str,
    files: &BTreeMap<String, String>,
    secrets_json: Option<&str>,
) -> String {
    let mut out = String::new();
    out.push_str("{\"version\":");
    out.push_str(&BUNDLE_VERSION.to_string());
    out.push_str(",\"created_at\":");
    out.push_str(&json_escape(created_at));
    out.push_str(",\"files\":{");
    for (idx, (k, v)) in files.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&json_escape(k));
        out.push(':');
        out.push_str(&json_escape(v));
    }
    out.push_str("},\"secrets_json\":");
    match secrets_json {
        Some(s) => out.push_str(&json_escape(s)),
        None => out.push_str("null"),
    }
    out.push('}');
    out
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\t' | b'\r' | b'\n' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn expect_byte(&mut self, expected: u8) -> Result<(), String> {
        self.skip_ws();
        match self.bytes.get(self.pos).copied() {
            Some(b) if b == expected => {
                self.pos += 1;
                Ok(())
            }
            other => Err(format!(
                "Invalid backup JSON: expected '{}', got {:?}",
                expected as char,
                other.map(|b| b as char)
            )),
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.expect_byte(b'"')?;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = *self
                        .bytes
                        .get(self.pos)
                        .ok_or_else(|| "Unexpected end of JSON escape".to_string())?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{08}'),
                        b'f' => out.push('\u{0C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&code) {
                                // UTF-16 surrogate pair
                                if self.bytes.get(self.pos..self.pos + 2) == Some(b"\\u") {
                                    self.pos += 2;
                                    let low = self.parse_hex4()?;
                                    let combined = 0x10000
                                        + (((code - 0xD800) as u32) << 10)
                                        + ((low - 0xDC00) as u32);
                                    if let Some(ch) = char::from_u32(combined) {
                                        out.push(ch);
                                    } else {
                                        return Err("Invalid Unicode surrogate pair".to_string());
                                    }
                                } else {
                                    return Err("Unpaired UTF-16 high surrogate".to_string());
                                }
                            } else if let Some(ch) = char::from_u32(code as u32) {
                                out.push(ch);
                            } else {
                                return Err("Invalid Unicode code point in JSON".to_string());
                            }
                        }
                        other => {
                            return Err(format!("Unsupported JSON escape '\\{}'", other as char));
                        }
                    }
                }
                _ => {
                    // Preserve multi-byte UTF-8 sequences directly.
                    self.pos -= 1;
                    let rest = std::str::from_utf8(&self.bytes[self.pos..])
                        .map_err(|_| "Invalid UTF-8 in JSON string".to_string())?;
                    let ch = rest
                        .chars()
                        .next()
                        .ok_or_else(|| "Unexpected end of JSON string".to_string())?;
                    out.push(ch);
                    self.pos += ch.len_utf8();
                }
            }
        }
        Err("Unterminated JSON string".to_string())
    }

    fn parse_hex4(&mut self) -> Result<u16, String> {
        let slice = self
            .bytes
            .get(self.pos..self.pos + 4)
            .ok_or_else(|| "Truncated \\uXXXX escape".to_string())?;
        let s = std::str::from_utf8(slice).map_err(|_| "Invalid \\uXXXX escape".to_string())?;
        self.pos += 4;
        u16::from_str_radix(s, 16).map_err(|_| format!("Invalid hex escape \\u{}", s))
    }

    fn parse_u32(&mut self) -> Result<u32, String> {
        self.skip_ws();
        let start = self.pos;
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        if self.pos == start {
            return Err("Expected integer in backup JSON".to_string());
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "Invalid integer in backup JSON".to_string())?;
        s.parse::<u32>()
            .map_err(|_| "Integer overflow in backup JSON".to_string())
    }

    fn parse_null(&mut self) -> Result<(), String> {
        self.skip_ws();
        if self.bytes.get(self.pos..self.pos + 4) == Some(b"null") {
            self.pos += 4;
            Ok(())
        } else {
            Err("Expected null in backup JSON".to_string())
        }
    }

    fn parse_optional_string(&mut self) -> Result<Option<String>, String> {
        match self.peek() {
            Some(b'n') => {
                self.parse_null()?;
                Ok(None)
            }
            Some(b'"') => self.parse_string().map(Some),
            _ => Err("Expected string or null in backup JSON".to_string()),
        }
    }

    fn parse_string_map(&mut self) -> Result<BTreeMap<String, String>, String> {
        let mut map = BTreeMap::new();
        self.expect_byte(b'{')?;
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(map);
        }
        loop {
            let key = self.parse_string()?;
            self.expect_byte(b':')?;
            let val = self.parse_string()?;
            map.insert(key, val);
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    break;
                }
                _ => return Err("Expected ',' or '}' in JSON object".to_string()),
            }
        }
        Ok(map)
    }

    fn skip_unknown_value(&mut self) -> Result<(), String> {
        match self.peek() {
            Some(b'"') => {
                let _ = self.parse_string()?;
                Ok(())
            }
            Some(b'n') => self.parse_null(),
            Some(b'0'..=b'9') => {
                let _ = self.parse_u32()?;
                Ok(())
            }
            Some(b'{') => {
                let _ = self.parse_string_map()?;
                Ok(())
            }
            _ => Err("Unexpected value in backup JSON".to_string()),
        }
    }
}

fn decode_bundle_json(input: &str) -> Result<DecodedBundle, String> {
    let mut p = JsonParser::new(input);
    p.expect_byte(b'{')?;

    let mut version: Option<u32> = None;
    let mut created_at: Option<String> = None;
    let mut files: Option<BTreeMap<String, String>> = None;
    let mut secrets_json: Option<String> = None;

    if p.peek() == Some(b'}') {
        return Err("Invalid backup JSON: empty object".to_string());
    }

    loop {
        let key = p.parse_string()?;
        p.expect_byte(b':')?;
        match key.as_str() {
            "version" => version = Some(p.parse_u32()?),
            "created_at" => created_at = p.parse_optional_string()?,
            "files" => files = Some(p.parse_string_map()?),
            "secrets_json" => secrets_json = p.parse_optional_string()?,
            _ => p.skip_unknown_value()?,
        }
        match p.peek() {
            Some(b',') => p.pos += 1,
            Some(b'}') => {
                break;
            }
            _ => return Err("Expected ',' or '}' at top level of backup JSON".to_string()),
        }
    }

    let ver = version.ok_or_else(|| "Backup JSON missing 'version' field".to_string())?;
    if ver != BUNDLE_VERSION {
        return Err(format!("Unsupported backup bundle version: {}", ver));
    }

    Ok(DecodedBundle {
        created_at,
        files: files.ok_or_else(|| "Backup JSON missing 'files' field".to_string())?,
        secrets_json,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn make_temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let pid = std::process::id();
        let dir = std::env::temp_dir().join(format!("ruster_backup_test_{}_{}_{}", pid, label, n));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn test_json_round_trip_with_special_chars() {
        let mut files = BTreeMap::new();
        files.insert(
            "sites.conf".to_string(),
            "host=\"prod\"\npath=C:\\dir\\sub\tnote=café\u{0007}\n".to_string(),
        );
        let secrets = "{\"site_1\":\"p@ss\\\"w0rd\\n!\"}";
        let encoded = encode_bundle_json("1734817689", &files, Some(secrets));
        let decoded = decode_bundle_json(&encoded).expect("decode valid bundle");
        assert_eq!(decoded.created_at.as_deref(), Some("1734817689"));
        assert_eq!(decoded.files, files);
        assert_eq!(decoded.secrets_json.as_deref(), Some(secrets));
    }

    #[test]
    fn test_full_encrypt_decrypt_round_trip_with_secrets() {
        let src_cfg = make_temp_dir("src_cfg");
        let dst_cfg = make_temp_dir("dst_cfg");
        let archive = make_temp_dir("out").join("ruster_backup.enc");

        fs::write(src_cfg.join("sites.conf"), "[site1]\nhost=example.com\n").unwrap();
        fs::write(src_cfg.join("state.conf"), "last_dir=/tmp\n").unwrap();
        fs::write(src_cfg.join("favorites.conf"), "/Users/test/Desktop\n").unwrap();
        // Unrelated file should not be included.
        fs::write(src_cfg.join("ignored.txt"), "nope").unwrap();

        let secrets = r#"{"site1":"s3cr3t!#$"}"#;
        let summary = export_encrypted_backup(&archive, "Str0ng!Pass", &src_cfg, true, Some(secrets))
            .expect("export should succeed");

        assert_eq!(summary.dest_path, archive);
        assert_eq!(
            summary.files_included,
            vec!["favorites.conf", "sites.conf", "state.conf"]
        );
        assert!(summary.includes_secrets);
        assert!(summary.encrypted_bytes > 32);

        // Ciphertext must not contain plaintext secrets.
        let raw = fs::read(&archive).unwrap();
        let raw_lossy = String::from_utf8_lossy(&raw);
        assert!(!raw_lossy.contains("s3cr3t"));
        assert!(!raw_lossy.contains("example.com"));

        let restored = import_encrypted_backup(&archive, "Str0ng!Pass", &dst_cfg)
            .expect("import should succeed");

        assert_eq!(restored.secrets_json.as_deref(), Some(secrets));
        assert!(restored.backup_dir.is_none());
        assert!(restored.created_at.is_some());
        assert_eq!(
            fs::read_to_string(dst_cfg.join("sites.conf")).unwrap(),
            "[site1]\nhost=example.com\n"
        );
        assert_eq!(
            fs::read_to_string(dst_cfg.join("state.conf")).unwrap(),
            "last_dir=/tmp\n"
        );
        assert_eq!(
            fs::read_to_string(dst_cfg.join("favorites.conf")).unwrap(),
            "/Users/test/Desktop\n"
        );
        assert!(!dst_cfg.join("ignored.txt").exists());

        let _ = fs::remove_dir_all(&src_cfg);
        let _ = fs::remove_dir_all(&dst_cfg);
        if let Some(p) = archive.parent() {
            let _ = fs::remove_dir_all(p);
        }
    }

    #[test]
    fn test_export_excludes_secrets_when_disabled() {
        let src_cfg = make_temp_dir("nosec_src");
        let dst_cfg = make_temp_dir("nosec_dst");
        let archive = make_temp_dir("nosec_out").join("backup.enc");

        fs::write(src_cfg.join("sites.conf"), "[s]\nhost=a.b\n").unwrap();

        let summary =
            export_encrypted_backup(&archive, "pw123", &src_cfg, false, Some("{\"s\":\"secret\"}"))
                .expect("export should succeed");
        assert!(!summary.includes_secrets);

        let restored = import_encrypted_backup(&archive, "pw123", &dst_cfg)
            .expect("import should succeed");
        assert!(restored.secrets_json.is_none());

        let _ = fs::remove_dir_all(&src_cfg);
        let _ = fs::remove_dir_all(&dst_cfg);
        if let Some(p) = archive.parent() {
            let _ = fs::remove_dir_all(p);
        }
    }

    #[test]
    fn test_wrong_password_fails_and_preserves_existing_files() {
        let src_cfg = make_temp_dir("wp_src");
        let dst_cfg = make_temp_dir("wp_dst");
        let archive = make_temp_dir("wp_out").join("backup.enc");

        fs::write(src_cfg.join("sites.conf"), "new_content").unwrap();
        fs::write(dst_cfg.join("sites.conf"), "existing_content").unwrap();

        export_encrypted_backup(&archive, "correct-password", &src_cfg, false, None)
            .expect("export should succeed");

        let err = import_encrypted_backup(&archive, "wrong-password", &dst_cfg)
            .expect_err("wrong password must fail");
        assert!(err.to_lowercase().contains("decrypt"));

        // Existing file must be completely untouched.
        assert_eq!(
            fs::read_to_string(dst_cfg.join("sites.conf")).unwrap(),
            "existing_content"
        );

        let _ = fs::remove_dir_all(&src_cfg);
        let _ = fs::remove_dir_all(&dst_cfg);
        if let Some(p) = archive.parent() {
            let _ = fs::remove_dir_all(p);
        }
    }

    #[test]
    fn test_restore_backs_up_existing_config_files() {
        let src_cfg = make_temp_dir("bak_src");
        let dst_cfg = make_temp_dir("bak_dst");
        let archive = make_temp_dir("bak_out").join("backup.enc");

        fs::write(src_cfg.join("sites.conf"), "restored_sites").unwrap();
        fs::write(dst_cfg.join("sites.conf"), "old_sites").unwrap();

        export_encrypted_backup(&archive, "pw", &src_cfg, false, None)
            .expect("export should succeed");

        let restored = import_encrypted_backup(&archive, "pw", &dst_cfg)
            .expect("import should succeed");

        let backup_dir = restored.backup_dir.expect("safety backup dir should be created");
        assert!(backup_dir.is_dir());
        assert_eq!(
            fs::read_to_string(backup_dir.join("sites.conf")).unwrap(),
            "old_sites"
        );
        assert_eq!(
            fs::read_to_string(dst_cfg.join("sites.conf")).unwrap(),
            "restored_sites"
        );

        let _ = fs::remove_dir_all(&src_cfg);
        let _ = fs::remove_dir_all(&dst_cfg);
        if let Some(p) = archive.parent() {
            let _ = fs::remove_dir_all(p);
        }
    }

    #[test]
    fn test_empty_password_and_missing_file_errors() {
        let cfg = make_temp_dir("err_cfg");
        let archive = cfg.join("backup.enc");

        assert!(export_encrypted_backup(&archive, "", &cfg, false, None).is_err());
        assert!(import_encrypted_backup(&archive, "", &cfg).is_err());
        assert!(import_encrypted_backup(&archive, "pw", &cfg).is_err());

        let _ = fs::remove_dir_all(&cfg);
    }
}
