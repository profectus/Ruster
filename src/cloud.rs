use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

/// Shared directory/file entry returned by S3 and WebDAV listings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: String,
    pub etag: String,
}

/// Configuration for AWS S3, Cloudflare R2, MinIO, and compatible object stores.
#[derive(Debug, Clone)]
pub struct S3Config {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key: String,
    pub secret_key: String,
    pub path_style: bool,
}

/// Configuration for WebDAV servers.
#[derive(Debug, Clone)]
pub struct WebDavConfig {
    pub base_url: String,
    pub username: String,
    pub password: String,
    pub ignore_tls_errors: bool,
}

// ---------------------------------------------------------------------------
// Pure Rust SHA-256 & HMAC-SHA256
// ---------------------------------------------------------------------------

fn is_prime(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2u32;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

fn first_n_primes(count: usize) -> Vec<u32> {
    let mut primes = Vec::with_capacity(count);
    let mut candidate = 2u32;
    while primes.len() < count {
        if is_prime(candidate) {
            primes.push(candidate);
        }
        candidate += 1;
    }
    primes
}

/// Computes the 8 initial hash words and 64 round constants from the fractional
/// parts of square/cube roots of the first 64 primes.
fn sha256_params() -> ([u32; 8], [u32; 64]) {
    let primes = first_n_primes(64);
    let scale = 4_294_967_296.0_f64; // 2^32
    let mut init = [0u32; 8];
    for (i, &p) in primes.iter().take(8).enumerate() {
        init[i] = ((p as f64).sqrt().fract() * scale) as u32;
    }
    let mut round = [0u32; 64];
    for (i, &p) in primes.iter().enumerate() {
        round[i] = ((p as f64).cbrt().fract() * scale) as u32;
    }
    (init, round)
}

/// Incremental SHA-256 hasher (FIPS 180-4).
#[derive(Debug, Clone)]
pub struct Sha256 {
    state: [u32; 8],
    round_k: [u32; 64],
    buf: [u8; 64],
    buf_len: usize,
    total_len: u64,
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256 {
    pub fn new() -> Self {
        let (state, round_k) = sha256_params();
        Self {
            state,
            round_k,
            buf: [0u8; 64],
            buf_len: 0,
            total_len: 0,
        }
    }

    pub fn update(&mut self, mut input: &[u8]) {
        self.total_len = self.total_len.wrapping_add(input.len() as u64);

        if self.buf_len > 0 {
            let need = 64 - self.buf_len;
            let take = need.min(input.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&input[..take]);
            self.buf_len += take;
            input = &input[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                self.compress(&block);
                self.buf_len = 0;
            }
        }

        while input.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&input[..64]);
            self.compress(&block);
            input = &input[64..];
        }

        if !input.is_empty() {
            self.buf[..input.len()].copy_from_slice(input);
            self.buf_len = input.len();
        }
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let bit_len = self.total_len.wrapping_mul(8);
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;

        if self.buf_len > 56 {
            for b in &mut self.buf[self.buf_len..64] {
                *b = 0;
            }
            let block = self.buf;
            self.compress(&block);
            self.buf_len = 0;
        }

        for b in &mut self.buf[self.buf_len..56] {
            *b = 0;
        }
        self.buf[56..64].copy_from_slice(&bit_len.to_be_bytes());
        let block = self.buf;
        self.compress(&block);

        let mut out = [0u8; 32];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for i in 0..64 {
            let big_s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h
                .wrapping_add(big_s1)
                .wrapping_add(ch)
                .wrapping_add(self.round_k[i])
                .wrapping_add(w[i]);
            let big_s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = big_s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }

        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
        self.state[5] = self.state[5].wrapping_add(f);
        self.state[6] = self.state[6].wrapping_add(g);
        self.state[7] = self.state[7].wrapping_add(h);
    }
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize()
}

pub fn bytes_to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

pub fn sha256_hex(data: &[u8]) -> String {
    bytes_to_hex(&sha256(data))
}

pub fn sha256_file_hex(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("Failed to open {:?}: {}", path, e))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65_536];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Failed to read {:?}: {}", path, e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(bytes_to_hex(&hasher.finalize()))
}

pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    const BLOCK_SIZE: usize = 64;
    let mut k_block = [0u8; BLOCK_SIZE];
    if key.len() > BLOCK_SIZE {
        let hashed = sha256(key);
        k_block[..32].copy_from_slice(&hashed);
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; BLOCK_SIZE];
    let mut opad = [0x5cu8; BLOCK_SIZE];
    for i in 0..BLOCK_SIZE {
        ipad[i] ^= k_block[i];
        opad[i] ^= k_block[i];
    }

    let mut inner = Sha256::new();
    inner.update(&ipad);
    inner.update(data);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(&opad);
    outer.update(&inner_hash);
    outer.finalize()
}

// ---------------------------------------------------------------------------
// AWS Signature Version 4 & S3 URL Helpers
// ---------------------------------------------------------------------------

fn is_rfc3986_unreserved(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~')
}

fn percent_encode(input: &str, encode_slash: bool) -> String {
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        if is_rfc3986_unreserved(b) || (!encode_slash && b == b'/') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn canonical_query_string(params: &[(&str, &str)]) -> String {
    let mut encoded: Vec<(String, String)> = params
        .iter()
        .map(|(k, v)| (percent_encode(k, true), percent_encode(v, true)))
        .collect();
    encoded.sort();
    encoded
        .into_iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect::<Vec<_>>()
        .join("&")
}

/// Formats a Unix timestamp in seconds as `YYYYMMDDTHHMMSSZ`.
pub fn format_amz_date(unix_secs: u64) -> String {
    let days = (unix_secs / 86_400) as i64;
    let rem = unix_secs % 86_400;
    let hour = rem / 3600;
    let min = (rem % 3600) / 60;
    let sec = rem % 60;

    // Civil date conversion from days since 1970-01-01.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }

    format!(
        "{:04}{:02}{:02}T{:02}{:02}{:02}Z",
        y, m, d, hour, min, sec
    )
}

pub fn current_amz_date() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format_amz_date(secs)
}

fn split_endpoint(endpoint: &str) -> (&str, &str) {
    let trimmed = endpoint.trim().trim_end_matches('/');
    if let Some(rest) = trimmed.strip_prefix("https://") {
        ("https", rest)
    } else if let Some(rest) = trimmed.strip_prefix("http://") {
        ("http", rest)
    } else {
        ("https", trimmed)
    }
}

/// Resolves `(full_url, host_header, canonical_uri)` for an S3 object key.
pub fn s3_target(config: &S3Config, key: &str, query: &str) -> (String, String, String) {
    let (scheme, base_host) = split_endpoint(&config.endpoint);
    let base_host = base_host.trim_end_matches('/');
    let clean_key = key.trim_start_matches('/');
    let encoded_key = percent_encode(clean_key, false);

    let (host_header, canonical_uri) = if config.path_style || config.bucket.is_empty() {
        let uri = if config.bucket.is_empty() {
            format!("/{}", encoded_key)
        } else if encoded_key.is_empty() {
            format!("/{}/", config.bucket)
        } else {
            format!("/{}/{}", config.bucket, encoded_key)
        };
        (base_host.to_string(), uri)
    } else {
        let host = format!("{}.{}", config.bucket, base_host);
        let uri = format!("/{}", encoded_key);
        (host, uri)
    };

    let full_url = if query.is_empty() {
        format!("{}://{}{}", scheme, host_header, canonical_uri)
    } else {
        format!("{}://{}{}?{}", scheme, host_header, canonical_uri, query)
    };
    (full_url, host_header, canonical_uri)
}

/// Computes AWS Signature Version 4 headers for an S3 request.
///
/// Returns the complete set of headers (including `Host`, `x-amz-date`,
/// `x-amz-content-sha256`, any `extra_headers`, and `Authorization`).
pub fn sign_s3_request(
    config: &S3Config,
    method: &str,
    canonical_uri: &str,
    canonical_query: &str,
    host_header: &str,
    payload_hash: &str,
    amz_date: &str,
    extra_headers: &[(&str, &str)],
) -> Result<Vec<(String, String)>, String> {
    if amz_date.len() < 8 {
        return Err("Invalid amz_date format; expected YYYYMMDDTHHMMSSZ".to_string());
    }
    let date_stamp = &amz_date[..8];
    let region = if config.region.trim().is_empty() {
        "us-east-1"
    } else {
        config.region.trim()
    };

    let mut headers: Vec<(String, String)> = vec![
        ("host".to_string(), host_header.trim().to_string()),
        (
            "x-amz-content-sha256".to_string(),
            payload_hash.trim().to_string(),
        ),
        ("x-amz-date".to_string(), amz_date.trim().to_string()),
    ];
    for &(k, v) in extra_headers {
        let lk = k.trim().to_ascii_lowercase();
        if !lk.is_empty() {
            let trimmed_v = collapse_header_whitespace(v);
            if let Some(existing) = headers.iter_mut().find(|(ek, _)| ek == &lk) {
                existing.1 = trimmed_v;
            } else {
                headers.push((lk, trimmed_v));
            }
        }
    }
    headers.sort_by(|a, b| a.0.cmp(&b.0));

    let canonical_headers: String = headers
        .iter()
        .map(|(k, v)| format!("{}:{}\n", k, v))
        .collect();
    let signed_headers: String = headers
        .iter()
        .map(|(k, _)| k.as_str())
        .collect::<Vec<_>>()
        .join(";");

    let canonical_request = format!(
        "{}\n{}\n{}\n{}\n{}\n{}",
        method.to_ascii_uppercase(),
        canonical_uri,
        canonical_query,
        canonical_headers,
        signed_headers,
        payload_hash.trim()
    );

    let credential_scope = format!("{}/{}/s3/aws4_request", date_stamp, region);
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{}\n{}\n{}",
        amz_date.trim(),
        credential_scope,
        sha256_hex(canonical_request.as_bytes())
    );

    let k_secret = format!("AWS4{}", config.secret_key);
    let k_date = hmac_sha256(k_secret.as_bytes(), date_stamp.as_bytes());
    let k_region = hmac_sha256(&k_date, region.as_bytes());
    let k_service = hmac_sha256(&k_region, b"s3");
    let k_signing = hmac_sha256(&k_service, b"aws4_request");
    let signature = bytes_to_hex(&hmac_sha256(&k_signing, string_to_sign.as_bytes()));

    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={}/{}, SignedHeaders={}, Signature={}",
        config.access_key, credential_scope, signed_headers, signature
    );

    let mut result = headers;
    result.push(("Authorization".to_string(), authorization));
    Ok(result)
}

fn collapse_header_whitespace(s: &str) -> String {
    let mut out = String::new();
    let mut prev_ws = false;
    for ch in s.trim().chars() {
        if ch.is_ascii_whitespace() {
            if !prev_ws {
                out.push(' ');
                prev_ws = true;
            }
        } else {
            out.push(ch);
            prev_ws = false;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Minimal Namespace-Agnostic XML Helpers & Parsers
// ---------------------------------------------------------------------------

fn unescape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        if let Some(semi) = after.find(';') {
            let entity = &after[..semi];
            let decoded = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    u32::from_str_radix(&entity[2..], 16)
                        .ok()
                        .and_then(char::from_u32)
                }
                _ if entity.starts_with('#') => entity[1..].parse::<u32>().ok().and_then(char::from_u32),
                _ => None,
            };
            if let Some(ch) = decoded {
                out.push(ch);
                rest = &after[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = after;
    }
    out.push_str(rest);
    out
}

fn local_tag_name(raw_name: &str) -> &str {
    let trimmed = raw_name.trim();
    match trimmed.rsplit_once(':') {
        Some((_, local)) => local,
        None => trimmed,
    }
}

/// Finds all inner slices for elements matching `target_local` (case-insensitive,
/// ignoring any XML namespace prefix like `D:`, `d:`, `ns0:`).
fn extract_xml_blocks<'a>(xml: &'a str, target_local: &str) -> Vec<&'a str> {
    let mut results = Vec::new();
    let mut pos = 0usize;
    let bytes = xml.as_bytes();

    while pos < bytes.len() {
        let Some(rel_lt) = xml[pos..].find('<') else {
            break;
        };
        let lt = pos + rel_lt;
        if lt + 1 >= bytes.len() {
            break;
        }
        let next = bytes[lt + 1];
        if next == b'/' || next == b'!' || next == b'?' {
            pos = lt + 1;
            continue;
        }
        let Some(rel_gt) = xml[lt..].find('>') else {
            break;
        };
        let gt = lt + rel_gt;
        let open_inner = &xml[lt + 1..gt];
        let self_closing = open_inner.trim_end().ends_with('/');
        let name_token = open_inner
            .split(|c: char| c.is_ascii_whitespace() || c == '/')
            .next()
            .unwrap_or("");
        if local_tag_name(name_token).eq_ignore_ascii_case(target_local) {
            if self_closing {
                results.push("");
                pos = gt + 1;
                continue;
            }
            let content_start = gt + 1;
            let mut scan = content_start;
            let mut depth = 1usize;
            let mut matched_end = None;
            while scan < bytes.len() {
                let Some(r) = xml[scan..].find('<') else {
                    break;
                };
                let t_start = scan + r;
                let Some(rg) = xml[t_start..].find('>') else {
                    break;
                };
                let t_end = t_start + rg;
                let inner = xml[t_start + 1..t_end].trim();
                if let Some(close_name) = inner.strip_prefix('/') {
                    let close_tok = close_name
                        .split(|c: char| c.is_ascii_whitespace())
                        .next()
                        .unwrap_or("");
                    if local_tag_name(close_tok).eq_ignore_ascii_case(target_local) {
                        depth -= 1;
                        if depth == 0 {
                            matched_end = Some((t_start, t_end + 1));
                            break;
                        }
                    }
                } else if !inner.starts_with('!') && !inner.starts_with('?') && !inner.ends_with('/') {
                    let open_tok = inner
                        .split(|c: char| c.is_ascii_whitespace() || c == '/')
                        .next()
                        .unwrap_or("");
                    if local_tag_name(open_tok).eq_ignore_ascii_case(target_local) {
                        depth += 1;
                    }
                }
                scan = t_end + 1;
            }
            if let Some((end_start, next_pos)) = matched_end {
                results.push(&xml[content_start..end_start]);
                pos = next_pos;
                continue;
            }
        }
        pos = gt + 1;
    }

    results
}

fn first_xml_text(xml: &str, target_local: &str) -> Option<String> {
    extract_xml_blocks(xml, target_local)
        .into_iter()
        .next()
        .map(|s| unescape_xml(s.trim()))
}

fn has_xml_tag(xml: &str, target_local: &str) -> bool {
    !extract_xml_blocks(xml, target_local).is_empty()
}

/// Parses an S3 `ListObjectsV2` XML response into `CloudEntry` items.
pub fn parse_s3_list_xml(xml: &str, prefix: &str) -> Result<Vec<CloudEntry>, String> {
    if xml.trim().is_empty() {
        return Err("Empty S3 XML response".to_string());
    }
    if has_xml_tag(xml, "Error") {
        let code = first_xml_text(xml, "Code").unwrap_or_else(|| "UnknownError".to_string());
        let msg = first_xml_text(xml, "Message").unwrap_or_else(|| "S3 request failed".to_string());
        return Err(format!("S3 error ({}): {}", code, msg));
    }

    let norm_prefix = prefix.trim_start_matches('/');
    let mut entries = Vec::new();

    for cp in extract_xml_blocks(xml, "CommonPrefixes") {
        if let Some(p) = first_xml_text(cp, "Prefix") {
            let rel = p.strip_prefix(norm_prefix).unwrap_or(&p);
            let name = rel.trim_matches('/').to_string();
            if !name.is_empty() {
                entries.push(CloudEntry {
                    name,
                    is_dir: true,
                    size: 0,
                    modified: String::new(),
                    etag: String::new(),
                });
            }
        }
    }

    for item in extract_xml_blocks(xml, "Contents") {
        let Some(key) = first_xml_text(item, "Key") else {
            continue;
        };
        let rel = key.strip_prefix(norm_prefix).unwrap_or(&key);
        if rel.is_empty() || rel == "/" {
            continue;
        }
        let is_dir = key.ends_with('/');
        let name = rel.trim_end_matches('/').to_string();
        let size = first_xml_text(item, "Size")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        let modified = first_xml_text(item, "LastModified").unwrap_or_default();
        let etag = first_xml_text(item, "ETag")
            .unwrap_or_default()
            .trim_matches('"')
            .to_string();

        entries.push(CloudEntry {
            name,
            is_dir,
            size,
            modified,
            etag,
        });
    }

    Ok(entries)
}

fn s3_next_continuation_token(xml: &str) -> Option<String> {
    let truncated = first_xml_text(xml, "IsTruncated")
        .map(|s| s.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    if truncated {
        first_xml_text(xml, "NextContinuationToken").filter(|t| !t.is_empty())
    } else {
        None
    }
}

/// Parses a WebDAV `PROPFIND` XML response into `CloudEntry` items.
/// Handles `<D:response>`, `<d:response>`, `<response>`, and other namespace prefixes.
pub fn parse_webdav_propfind_xml(xml: &str, base_path: &str) -> Result<Vec<CloudEntry>, String> {
    if xml.trim().is_empty() {
        return Err("Empty WebDAV XML response".to_string());
    }

    let norm_base = normalize_url_path(base_path);
    let mut entries = Vec::new();

    for resp in extract_xml_blocks(xml, "response") {
        let Some(raw_href) = first_xml_text(resp, "href") else {
            continue;
        };
        let href_path = extract_path_from_href(&raw_href);
        let decoded_path = percent_decode(&href_path);
        let norm_href = normalize_url_path(&decoded_path);

        if norm_href == norm_base {
            continue;
        }

        let name = norm_href
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("")
            .to_string();
        if name.is_empty() {
            continue;
        }

        let prop_block = extract_xml_blocks(resp, "prop")
            .into_iter()
            .next()
            .unwrap_or(resp);
        let is_dir = extract_xml_blocks(prop_block, "resourcetype")
            .into_iter()
            .any(|rt| has_xml_tag(rt, "collection"))
            || href_path.ends_with('/');
        let size = if is_dir {
            0
        } else {
            first_xml_text(prop_block, "getcontentlength")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0)
        };
        let modified = first_xml_text(prop_block, "getlastmodified").unwrap_or_default();
        let etag = first_xml_text(prop_block, "getetag")
            .unwrap_or_default()
            .trim_matches('"')
            .to_string();

        entries.push(CloudEntry {
            name,
            is_dir,
            size,
            modified,
            etag,
        });
    }

    Ok(entries)
}

fn extract_path_from_href(href: &str) -> &str {
    let trimmed = href.trim();
    if let Some(after_scheme) = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
    {
        match after_scheme.find('/') {
            Some(idx) => &after_scheme[idx..],
            None => "/",
        }
    } else {
        trimmed
    }
}

fn normalize_url_path(path: &str) -> String {
    let mut cleaned = path.trim().to_string();
    if let Some(idx) = cleaned.find('?') {
        cleaned.truncate(idx);
    }
    if !cleaned.starts_with('/') {
        cleaned.insert(0, '/');
    }
    while cleaned.contains("//") {
        cleaned = cleaned.replace("//", "/");
    }
    if cleaned.len() > 1 {
        cleaned = cleaned.trim_end_matches('/').to_string();
    }
    cleaned
}

// ---------------------------------------------------------------------------
// `/usr/bin/curl` Execution Helpers
// ---------------------------------------------------------------------------

const CURL_BIN: &str = "/usr/bin/curl";
const HTTP_MARKER: &str = "\n__RUSTER_HTTP_CODE__:";

fn escape_curl_config_value(val: &str) -> String {
    val.replace('\\', "\\\\").replace('"', "\\\"")
}

fn split_http_status(raw: &str) -> (u16, &str) {
    if let Some(idx) = raw.rfind(HTTP_MARKER) {
        let body = &raw[..idx];
        let code_str = raw[idx + HTTP_MARKER.len()..].trim();
        let code = code_str.parse::<u16>().unwrap_or(0);
        (code, body)
    } else {
        (0, raw)
    }
}

fn run_curl_with_config(
    args: &[String],
    stdin_config: &str,
) -> Result<(u16, String, String), String> {
    let mut cmd = Command::new(CURL_BIN);
    cmd.args(args)
        .arg("--config")
        .arg("-")
        .arg("-w")
        .arg(format!("{}{}", HTTP_MARKER, "%{http_code}"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to spawn {}: {}", CURL_BIN, e))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(stdin_config.as_bytes())
            .map_err(|e| format!("Failed to write curl config: {}", e))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("Failed waiting for curl: {}", e))?;

    let stdout_raw = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let (status_code, body) = split_http_status(&stdout_raw);
    let body_owned = body.to_string();

    if !output.status.success() {
        return Err(if stderr.is_empty() {
            format!("curl failed with exit code {:?}", output.status.code())
        } else {
            stderr
        });
    }

    Ok((status_code, body_owned, stderr))
}

fn format_headers_for_curl(headers: &[(String, String)]) -> String {
    let mut cfg = String::new();
    for (k, v) in headers {
        if k.eq_ignore_ascii_case("host") {
            continue;
        }
        let line = format!("{}: {}", k, v);
        cfg.push_str(&format!("header = \"{}\"\n", escape_curl_config_value(&line)));
    }
    cfg
}

fn ensure_http_ok(status: u16, body: &str, op: &str, allow_codes: &[u16]) -> Result<(), String> {
    if (200..300).contains(&status) || allow_codes.contains(&status) {
        return Ok(());
    }
    let detail = body.trim();
    if detail.is_empty() {
        Err(format!("{} failed with HTTP {}", op, status))
    } else {
        let snippet: String = detail.chars().take(300).collect();
        Err(format!("{} failed with HTTP {}: {}", op, status, snippet))
    }
}

// ---------------------------------------------------------------------------
// S3 Operations via `/usr/bin/curl`
// ---------------------------------------------------------------------------

pub fn s3_list(config: &S3Config, prefix: &str) -> Result<Vec<CloudEntry>, String> {
    let norm_prefix = prefix.trim_start_matches('/');
    let mut all_entries = Vec::new();
    let mut token: Option<String> = None;

    loop {
        let mut params = vec![("delimiter", "/"), ("list-type", "2")];
        if !norm_prefix.is_empty() {
            params.push(("prefix", norm_prefix));
        }
        let token_ref = token.clone();
        if let Some(ref t) = token_ref {
            params.push(("continuation-token", t.as_str()));
        }
        let query = canonical_query_string(&params);
        let (url, host_header, canonical_uri) = s3_target(config, "", &query);
        let payload_hash = sha256_hex(b"");
        let amz_date = current_amz_date();
        let headers = sign_s3_request(
            config,
            "GET",
            &canonical_uri,
            &query,
            &host_header,
            &payload_hash,
            &amz_date,
            &[],
        )?;

        let cfg = format_headers_for_curl(&headers);
        let args = vec!["-sS".to_string(), url];
        let (status, body, _) = run_curl_with_config(&args, &cfg)?;
        ensure_http_ok(status, &body, "S3 ListObjectsV2", &[])?;

        let page = parse_s3_list_xml(&body, norm_prefix)?;
        all_entries.extend(page);

        token = s3_next_continuation_token(&body);
        if token.is_none() {
            break;
        }
    }

    Ok(all_entries)
}

pub fn s3_download(
    config: &S3Config,
    key: &str,
    local_path: &Path,
    bandwidth_limit_kbps: Option<u64>,
    resume: bool,
) -> Result<(), String> {
    let (url, host_header, canonical_uri) = s3_target(config, key, "");
    let payload_hash = sha256_hex(b"");
    let amz_date = current_amz_date();
    let headers = sign_s3_request(
        config,
        "GET",
        &canonical_uri,
        "",
        &host_header,
        &payload_hash,
        &amz_date,
        &[],
    )?;

    if let Some(parent) = local_path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }

    let cfg = format_headers_for_curl(&headers);
    let mut args = vec!["-sS".to_string(), "-o".to_string(), local_path.to_string_lossy().to_string()];
    if resume {
        args.push("-C".to_string());
        args.push("-".to_string());
    }
    if let Some(kbps) = bandwidth_limit_kbps.filter(|&k| k > 0) {
        args.push("--limit-rate".to_string());
        args.push(format!("{}k", kbps));
    }
    args.push(url);

    let (status, body, _) = run_curl_with_config(&args, &cfg)?;
    let allowed: &[u16] = if resume { &[416] } else { &[] };
    ensure_http_ok(status, &body, "S3 download", allowed)
}

pub fn s3_upload(
    config: &S3Config,
    key: &str,
    local_path: &Path,
    bandwidth_limit_kbps: Option<u64>,
) -> Result<(), String> {
    let (url, host_header, canonical_uri) = s3_target(config, key, "");
    let payload_hash = sha256_file_hex(local_path)?;
    let amz_date = current_amz_date();
    let headers = sign_s3_request(
        config,
        "PUT",
        &canonical_uri,
        "",
        &host_header,
        &payload_hash,
        &amz_date,
        &[],
    )?;

    let cfg = format_headers_for_curl(&headers);
    let mut args = vec![
        "-sS".to_string(),
        "-X".to_string(),
        "PUT".to_string(),
        "-T".to_string(),
        local_path.to_string_lossy().to_string(),
    ];
    if let Some(kbps) = bandwidth_limit_kbps.filter(|&k| k > 0) {
        args.push("--limit-rate".to_string());
        args.push(format!("{}k", kbps));
    }
    args.push(url);

    let (status, body, _) = run_curl_with_config(&args, &cfg)?;
    ensure_http_ok(status, &body, "S3 upload", &[])
}

pub fn s3_delete(config: &S3Config, key: &str) -> Result<(), String> {
    let (url, host_header, canonical_uri) = s3_target(config, key, "");
    let payload_hash = sha256_hex(b"");
    let amz_date = current_amz_date();
    let headers = sign_s3_request(
        config,
        "DELETE",
        &canonical_uri,
        "",
        &host_header,
        &payload_hash,
        &amz_date,
        &[],
    )?;

    let cfg = format_headers_for_curl(&headers);
    let args = vec!["-sS".to_string(), "-X".to_string(), "DELETE".to_string(), url];
    let (status, body, _) = run_curl_with_config(&args, &cfg)?;
    ensure_http_ok(status, &body, "S3 delete", &[])
}

pub fn s3_mkdir(config: &S3Config, dir_key: &str) -> Result<(), String> {
    let trimmed = dir_key.trim_start_matches('/').trim_end_matches('/');
    let marker_key = format!("{}/", trimmed);
    let (url, host_header, canonical_uri) = s3_target(config, &marker_key, "");
    let payload_hash = sha256_hex(b"");
    let amz_date = current_amz_date();
    let headers = sign_s3_request(
        config,
        "PUT",
        &canonical_uri,
        "",
        &host_header,
        &payload_hash,
        &amz_date,
        &[("content-length", "0")],
    )?;

    let cfg = format_headers_for_curl(&headers);
    let args = vec!["-sS".to_string(), "-X".to_string(), "PUT".to_string(), url];
    let (status, body, _) = run_curl_with_config(&args, &cfg)?;
    ensure_http_ok(status, &body, "S3 mkdir", &[])
}

// ---------------------------------------------------------------------------
// WebDAV Operations via `/usr/bin/curl`
// ---------------------------------------------------------------------------

fn webdav_url(config: &WebDavConfig, remote_path: &str) -> String {
    let base = config.base_url.trim().trim_end_matches('/');
    let rel = remote_path.trim_start_matches('/');
    if rel.is_empty() {
        format!("{}/", base)
    } else {
        format!("{}/{}", base, percent_encode(rel, false))
    }
}

fn webdav_full_path(config: &WebDavConfig, remote_path: &str) -> String {
    let base_path = extract_path_from_href(config.base_url.trim());
    let base_norm = base_path.trim_end_matches('/');
    let rel = remote_path.trim_start_matches('/');
    if rel.is_empty() {
        if base_norm.is_empty() {
            "/".to_string()
        } else {
            base_norm.to_string()
        }
    } else {
        format!("{}/{}", base_norm, rel)
    }
}

fn webdav_curl_config(config: &WebDavConfig, extra_headers: &[(&str, &str)]) -> String {
    let mut cfg = String::new();
    if !config.username.is_empty() || !config.password.is_empty() {
        let userpwd = format!("{}:{}", config.username, config.password);
        cfg.push_str(&format!("user = \"{}\"\n", escape_curl_config_value(&userpwd)));
    }
    for &(k, v) in extra_headers {
        let line = format!("{}: {}", k, v);
        cfg.push_str(&format!("header = \"{}\"\n", escape_curl_config_value(&line)));
    }
    cfg
}

fn webdav_base_args(config: &WebDavConfig) -> Vec<String> {
    let mut args = vec!["-sS".to_string()];
    if config.ignore_tls_errors {
        args.push("-k".to_string());
    }
    args
}

pub fn webdav_list(config: &WebDavConfig, remote_path: &str) -> Result<Vec<CloudEntry>, String> {
    let url = webdav_url(config, remote_path);
    let body = concat!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>",
        "<d:propfind xmlns:d=\"DAV:\">",
        "<d:prop><d:resourcetype/><d:getcontentlength/><d:getlastmodified/><d:getetag/></d:prop>",
        "</d:propfind>"
    );
    let cfg = webdav_curl_config(
        config,
        &[("Depth", "1"), ("Content-Type", "application/xml; charset=utf-8")],
    );
    let mut args = webdav_base_args(config);
    args.extend([
        "-X".to_string(),
        "PROPFIND".to_string(),
        "--data".to_string(),
        body.to_string(),
        url,
    ]);

    let (status, resp_body, _) = run_curl_with_config(&args, &cfg)?;
    ensure_http_ok(status, &resp_body, "WebDAV PROPFIND", &[])?;

    let full_path = webdav_full_path(config, remote_path);
    parse_webdav_propfind_xml(&resp_body, &full_path)
}

pub fn webdav_download(
    config: &WebDavConfig,
    remote_path: &str,
    local_path: &Path,
    bandwidth_limit_kbps: Option<u64>,
    resume: bool,
) -> Result<(), String> {
    if let Some(parent) = local_path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }
    let url = webdav_url(config, remote_path);
    let cfg = webdav_curl_config(config, &[]);
    let mut args = webdav_base_args(config);
    args.extend(["-o".to_string(), local_path.to_string_lossy().to_string()]);
    if resume {
        args.push("-C".to_string());
        args.push("-".to_string());
    }
    if let Some(kbps) = bandwidth_limit_kbps.filter(|&k| k > 0) {
        args.push("--limit-rate".to_string());
        args.push(format!("{}k", kbps));
    }
    args.push(url);

    let (status, body, _) = run_curl_with_config(&args, &cfg)?;
    let allowed: &[u16] = if resume { &[416] } else { &[] };
    ensure_http_ok(status, &body, "WebDAV download", allowed)
}

pub fn webdav_upload(
    config: &WebDavConfig,
    remote_path: &str,
    local_path: &Path,
    bandwidth_limit_kbps: Option<u64>,
) -> Result<(), String> {
    let url = webdav_url(config, remote_path);
    let cfg = webdav_curl_config(config, &[]);
    let mut args = webdav_base_args(config);
    args.extend([
        "-T".to_string(),
        local_path.to_string_lossy().to_string(),
    ]);
    if let Some(kbps) = bandwidth_limit_kbps.filter(|&k| k > 0) {
        args.push("--limit-rate".to_string());
        args.push(format!("{}k", kbps));
    }
    args.push(url);

    let (status, body, _) = run_curl_with_config(&args, &cfg)?;
    ensure_http_ok(status, &body, "WebDAV upload", &[])
}

pub fn webdav_delete(config: &WebDavConfig, remote_path: &str) -> Result<(), String> {
    let url = webdav_url(config, remote_path);
    let cfg = webdav_curl_config(config, &[]);
    let mut args = webdav_base_args(config);
    args.extend(["-X".to_string(), "DELETE".to_string(), url]);

    let (status, body, _) = run_curl_with_config(&args, &cfg)?;
    ensure_http_ok(status, &body, "WebDAV DELETE", &[])
}

pub fn webdav_mkdir(config: &WebDavConfig, remote_path: &str) -> Result<(), String> {
    let url = webdav_url(config, remote_path);
    let cfg = webdav_curl_config(config, &[]);
    let mut args = webdav_base_args(config);
    args.extend(["-X".to_string(), "MKCOL".to_string(), url]);

    let (status, body, _) = run_curl_with_config(&args, &cfg)?;
    ensure_http_ok(status, &body, "WebDAV MKCOL", &[405])
}

pub fn webdav_rename(
    config: &WebDavConfig,
    old_path: &str,
    new_path: &str,
) -> Result<(), String> {
    let src_url = webdav_url(config, old_path);
    let dst_url = webdav_url(config, new_path);
    let cfg = webdav_curl_config(config, &[("Destination", &dst_url), ("Overwrite", "T")]);
    let mut args = webdav_base_args(config);
    args.extend(["-X".to_string(), "MOVE".to_string(), src_url]);

    let (status, body, _) = run_curl_with_config(&args, &cfg)?;
    ensure_http_ok(status, &body, "WebDAV MOVE", &[])
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sha256_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn test_sha256_streaming_chunks() {
        let data = b"The quick brown fox jumps over the lazy dog".repeat(10);
        let one_shot = sha256_hex(&data);
        let mut h = Sha256::new();
        for chunk in data.chunks(17) {
            h.update(chunk);
        }
        assert_eq!(bytes_to_hex(&h.finalize()), one_shot);
    }

    #[test]
    fn test_hmac_sha256_rfc4231() {
        // RFC 4231 Test Case 2
        let mac = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(
            bytes_to_hex(&mac),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );

        // Key longer than block size (64 bytes)
        let long_key = vec![0xaau8; 131];
        let mac_long = hmac_sha256(
            &long_key,
            b"Test Using Larger Than Block-Size Key - Hash Key First",
        );
        assert_eq!(
            bytes_to_hex(&mac_long),
            "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
        );
    }

    #[test]
    fn test_sigv4_signing_aws_reference() {
        let cfg = S3Config {
            endpoint: "https://s3.amazonaws.com".to_string(),
            region: "us-east-1".to_string(),
            bucket: "examplebucket".to_string(),
            access_key: "AKIAIOSFODNN7EXAMPLE".to_string(),
            secret_key: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".to_string(),
            path_style: false,
        };
        let payload_hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let headers = sign_s3_request(
            &cfg,
            "GET",
            "/test.txt",
            "",
            "examplebucket.s3.amazonaws.com",
            payload_hash,
            "20130524T000000Z",
            &[("Range", "bytes=0-9")],
        )
        .unwrap();

        let auth = headers
            .iter()
            .find(|(k, _)| k == "Authorization")
            .map(|(_, v)| v.as_str())
            .unwrap();

        assert_eq!(
            auth,
            "AWS4-HMAC-SHA256 Credential=AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request, SignedHeaders=host;range;x-amz-content-sha256;x-amz-date, Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
        );
    }

    #[test]
    fn test_s3_target_styles() {
        let path_cfg = S3Config {
            endpoint: "http://127.0.0.1:9000/".to_string(),
            region: "us-east-1".to_string(),
            bucket: "my-bucket".to_string(),
            access_key: "k".to_string(),
            secret_key: "s".to_string(),
            path_style: true,
        };
        let (url, host, uri) = s3_target(&path_cfg, "dir/hello world.txt", "");
        assert_eq!(host, "127.0.0.1:9000");
        assert_eq!(uri, "/my-bucket/dir/hello%20world.txt");
        assert_eq!(url, "http://127.0.0.1:9000/my-bucket/dir/hello%20world.txt");

        let vhost_cfg = S3Config {
            endpoint: "https://r2.cloudflarestorage.com".to_string(),
            region: "auto".to_string(),
            bucket: "assets".to_string(),
            access_key: "k".to_string(),
            secret_key: "s".to_string(),
            path_style: false,
        };
        let (vurl, vhost, vuri) = s3_target(&vhost_cfg, "img.png", "list-type=2");
        assert_eq!(vhost, "assets.r2.cloudflarestorage.com");
        assert_eq!(vuri, "/img.png");
        assert_eq!(vurl, "https://assets.r2.cloudflarestorage.com/img.png?list-type=2");
    }

    #[test]
    fn test_format_amz_date() {
        assert_eq!(format_amz_date(0), "19700101T000000Z");
        assert_eq!(format_amz_date(1_369_353_600), "20130524T000000Z");
    }

    #[test]
    fn test_parse_s3_list_xml() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/">
  <Name>demo</Name>
  <Prefix>docs/</Prefix>
  <IsTruncated>true</IsTruncated>
  <NextContinuationToken>tok123</NextContinuationToken>
  <Contents>
    <Key>docs/</Key>
    <LastModified>2025-01-01T00:00:00.000Z</LastModified>
    <ETag>&quot;d41d8cd98f00b204e9800998ecf8427e&quot;</ETag>
    <Size>0</Size>
  </Contents>
  <Contents>
    <Key>docs/report &amp; summary.pdf</Key>
    <LastModified>2025-03-10T12:34:56.000Z</LastModified>
    <ETag>"abc123def456"</ETag>
    <Size>4096</Size>
  </Contents>
  <CommonPrefixes>
    <Prefix>docs/archive/</Prefix>
  </CommonPrefixes>
</ListBucketResult>"#;

        let entries = parse_s3_list_xml(xml, "docs/").unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "archive");
        assert!(entries[0].is_dir);
        assert_eq!(entries[1].name, "report & summary.pdf");
        assert!(!entries[1].is_dir);
        assert_eq!(entries[1].size, 4096);
        assert_eq!(entries[1].etag, "abc123def456");
        assert_eq!(entries[1].modified, "2025-03-10T12:34:56.000Z");
        assert_eq!(s3_next_continuation_token(xml).as_deref(), Some("tok123"));
    }

    #[test]
    fn test_parse_s3_error_xml() {
        let xml = r#"<Error><Code>AccessDenied</Code><Message>Access Denied</Message></Error>"#;
        let err = parse_s3_list_xml(xml, "").unwrap_err();
        assert!(err.contains("AccessDenied"));
    }

    #[test]
    fn test_parse_webdav_propfind_xml_namespaces() {
        let xml_upper = r#"<?xml version="1.0" encoding="utf-8"?>
<D:multistatus xmlns:D="DAV:">
  <D:response>
    <D:href>/dav/files/</D:href>
    <D:propstat><D:prop><D:resourcetype><D:collection/></D:resourcetype></D:prop></D:propstat>
  </D:response>
  <D:response>
    <D:href>/dav/files/Sub%20Dir/</D:href>
    <D:propstat><D:prop>
      <D:resourcetype><D:collection/></D:resourcetype>
      <D:getlastmodified>Mon, 01 Jan 2025 10:00:00 GMT</D:getlastmodified>
    </D:prop></D:propstat>
  </D:response>
  <D:response>
    <D:href>/dav/files/hello%20world.txt</D:href>
    <D:propstat><D:prop>
      <D:resourcetype/>
      <D:getcontentlength>1234</D:getcontentlength>
      <D:getlastmodified>Tue, 02 Jan 2025 11:00:00 GMT</D:getlastmodified>
      <D:getetag>"etag-99"</D:getetag>
    </D:prop></D:propstat>
  </D:response>
</D:multistatus>"#;

        let entries = parse_webdav_propfind_xml(xml_upper, "/dav/files").unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "Sub Dir");
        assert!(entries[0].is_dir);
        assert_eq!(entries[1].name, "hello world.txt");
        assert!(!entries[1].is_dir);
        assert_eq!(entries[1].size, 1234);
        assert_eq!(entries[1].etag, "etag-99");

        // Lowercase prefix and default namespace
        let xml_lower = r#"<multistatus xmlns="DAV:">
  <response>
    <href>https://example.com/dav/</href>
    <propstat><prop><resourcetype><collection/></resourcetype></prop></propstat>
  </response>
  <d:response xmlns:d="DAV:">
    <d:href>/dav/notes.md</d:href>
    <d:propstat><d:prop><d:getcontentlength>42</d:getcontentlength></d:prop></d:propstat>
  </d:response>
</multistatus>"#;
        let entries2 = parse_webdav_propfind_xml(xml_lower, "/dav/").unwrap();
        assert_eq!(entries2.len(), 1);
        assert_eq!(entries2[0].name, "notes.md");
        assert_eq!(entries2[0].size, 42);
    }
}
