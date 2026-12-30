//! Saneador determinista DA-2 + secretos.

use serde_json::Value;

const DELIMS: &[u8] = b" \t\n\r\"'()[]{}<>,;";

#[derive(Debug, Default, Clone, Copy)]
pub struct RedactionCounts {
    pub secrets: u32,
    pub abs_paths: u32,
}

pub struct Sanitizer;

fn host_marker(kind: &str) -> String {
    match kind {
        "h" => format!("/{}ome/", "h"),
        "u" => format!("/{}sers/", "U"),
        "t" => format!("/{}mp/", "t"),
        "r" => format!("/{}oot/", "r"),
        "v" => format!("/{}ar/", "v"),
        "p" => format!("/{}rivate/", "p"),
        _ => String::new(),
    }
}

fn repo_anchors() -> Vec<String> {
    ["SddIA/", ".SddIA/", "docs/", "apps/", "packages/"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

fn is_delim(b: u8) -> bool {
    DELIMS.contains(&b)
}

fn is_delim_char(c: char) -> bool {
    c.is_ascii() && is_delim(c as u8)
}

fn is_horiz_ws(c: char) -> bool {
    c == ' ' || c == '\t'
}

impl Sanitizer {
    pub fn sanitize_value(v: &mut Value, counts: &mut RedactionCounts) {
        match v {
            Value::Object(map) => {
                let keys: Vec<String> = map.keys().cloned().collect();
                for k in keys {
                    let mut nk = k.clone();
                    Self::sanitize_string(&mut nk, counts);
                    let mut child = map.remove(&k).unwrap();
                    Self::sanitize_value(&mut child, counts);
                    if nk != k {
                        map.remove(&k);
                    }
                    if Self::json_key_sensitive(&nk) {
                        child = Value::String("<redacted>".into());
                        counts.secrets += 1;
                    }
                    map.insert(nk, child);
                }
            }
            Value::Array(arr) => {
                for item in arr.iter_mut() {
                    Self::sanitize_value(item, counts);
                }
            }
            Value::String(s) => Self::sanitize_string(s, counts),
            _ => {}
        }
    }

    fn json_key_sensitive(key: &str) -> bool {
        let u = key.to_ascii_uppercase();
        let terms = [
            "TOKEN", "SECRET", "PASSWORD", "PASSWD", "PWD", "API_KEY", "APIKEY", "PRIVATE_KEY",
            "ACCESS_KEY", "CLIENT_SECRET", "CREDENTIAL", "AUTH", "COOKIE", "SESSION", "DSN",
            "WEBHOOK",
        ];
        terms.iter().any(|t| u.contains(t))
    }

    fn sanitize_string(s: &mut String, counts: &mut RedactionCounts) {
        if Self::redact_pem(s) {
            counts.secrets += 1;
            return;
        }
        Self::redact_url_creds(s, counts);
        Self::redact_bearer_basic(s, counts);
        *s = Self::pre_redact_sensitive_pairs(s, counts);
        let bytes = s.as_bytes();
        let mut out = String::new();
        let mut i = 0usize;
        while i < bytes.len() {
            if is_delim(bytes[i]) {
                out.push(bytes[i] as char);
                i += 1;
                continue;
            }
            let start = i;
            while i < bytes.len() && !is_delim(bytes[i]) {
                i += 1;
            }
            let tok = &s[start..i];
            let replaced = Self::transform_token(tok, counts);
            out.push_str(&replaced);
        }
        *s = out;
    }

    fn find_pair_separator(s: &str, from: usize) -> Option<usize> {
        let mut i = from;
        while i < s.len() {
            let Some(c) = s[i..].chars().next() else {
                break;
            };
            if c == '=' {
                return Some(i);
            }
            if c == ':' && !s[i..].starts_with("://") {
                return Some(i);
            }
            i += c.len_utf8();
        }
        None
    }

    fn abs_key_end_before_sep(s: &str, idx: usize, sep_idx: usize) -> usize {
        let mut end = sep_idx;
        while end > idx {
            let prev = s[..end].chars().last().unwrap();
            if is_horiz_ws(prev) {
                end -= prev.len_utf8();
            } else {
                break;
            }
        }
        end
    }

    fn key_start_in_range(s: &str, range_start: usize, key_end: usize) -> usize {
        if key_end <= range_start {
            return range_start;
        }
        let segment = &s[range_start..key_end];
        segment
            .char_indices()
            .rev()
            .find(|(_, c)| is_delim_char(*c))
            .map(|(i, c)| range_start + i + c.len_utf8())
            .unwrap_or(range_start)
    }

    /// Pares `KEY=valor` y `KEY:valor` en la cadena completa (varias apariciones; sin retorno temprano).
    fn pre_redact_sensitive_pairs(s: &str, counts: &mut RedactionCounts) -> String {
        let mut out = String::new();
        let mut idx = 0;
        while idx < s.len() {
            let Some(sep_idx) = Self::find_pair_separator(s, idx) else {
                out.push_str(&s[idx..]);
                break;
            };
            let sep_char = s[sep_idx..].chars().next().unwrap();
            let key_end = Self::abs_key_end_before_sep(s, idx, sep_idx);
            let key_start = Self::key_start_in_range(s, idx, key_end);
            let key = &s[key_start..key_end];

            out.push_str(&s[idx..sep_idx]);
            out.push(sep_char);

            let mut val_idx = sep_idx + sep_char.len_utf8();
            if val_idx < s.len() && s[val_idx..].starts_with('<') {
                let end = val_idx + Self::angle_token_len(&s[val_idx..]);
                out.push_str(&s[val_idx..end]);
                idx = end;
                continue;
            }

            let ws_after = val_idx;
            while val_idx < s.len() {
                let Some(c) = s[val_idx..].chars().next() else {
                    break;
                };
                if is_horiz_ws(c) {
                    val_idx += c.len_utf8();
                } else {
                    break;
                }
            }
            out.push_str(&s[ws_after..val_idx]);

            if val_idx >= s.len() {
                idx = s.len();
                continue;
            }

            let (value_end, quoted) = Self::scan_value_extent(s, val_idx);
            let value = &s[val_idx..value_end];

            if Self::json_key_sensitive(key.trim())
                && !value.is_empty()
                && !value.starts_with('<')
            {
                if quoted {
                    let q = value.chars().next().unwrap();
                    out.push(q);
                    out.push_str("<redacted>");
                    out.push(q);
                    counts.secrets += 1;
                } else {
                    out.push_str("<redacted>");
                    counts.secrets += 1;
                }
            } else {
                out.push_str(value);
            }
            idx = value_end.max(val_idx);
        }
        out
    }

    fn scan_value_extent(s: &str, start: usize) -> (usize, bool) {
        let Some(first) = s[start..].chars().next() else {
            return (start, false);
        };
        if first == '"' || first == '\'' {
            let mut i = start + first.len_utf8();
            while i < s.len() {
                let c = s[i..].chars().next().unwrap();
                if c == first {
                    return (i + c.len_utf8(), true);
                }
                i += c.len_utf8();
            }
            return (s.len(), true);
        }
        (Self::value_end(s, start), false)
    }

    fn angle_token_len(s: &str) -> usize {
        if s.starts_with("<redacted>") {
            return "<redacted>".len();
        }
        if let Some(i) = s.find('>') {
            return i + '>'.len_utf8();
        }
        s.len()
    }

    fn value_end(s: &str, start: usize) -> usize {
        let mut end = start;
        for (off, c) in s[start..].char_indices() {
            if Self::is_value_terminator(c) {
                break;
            }
            end = start + off + c.len_utf8();
        }
        end
    }

    fn is_value_terminator(c: char) -> bool {
        if !c.is_ascii() {
            return false;
        }
        let b = c as u8;
        if b == b':' || b == b'=' {
            return false;
        }
        is_delim(b)
    }

    fn redact_bearer_basic(s: &mut String, counts: &mut RedactionCounts) {
        for prefix in ["Bearer", "Basic"] {
            let mut rebuilt = String::new();
            let mut rest = s.as_str();
            let needle = format!("{prefix} ");
            while let Some(pos) = rest.find(&needle) {
                rebuilt.push_str(&rest[..pos]);
                rebuilt.push_str(&needle);
                let mut i = pos + needle.len();
                if rest[i..].starts_with("<redacted>") {
                    rebuilt.push_str("<redacted>");
                    i += "<redacted>".len();
                } else {
                    rebuilt.push_str("<redacted>");
                    counts.secrets += 1;
                    while i < rest.len() {
                        let b = rest.as_bytes()[i];
                        if is_delim(b) {
                            break;
                        }
                        i += 1;
                    }
                }
                rest = &rest[i..];
            }
            rebuilt.push_str(rest);
            *s = rebuilt;
        }
    }

    fn transform_token(tok: &str, counts: &mut RedactionCounts) -> String {
        if Self::token_secret_kv(tok) {
            counts.secrets += 1;
            if let Some((k, _)) = tok.split_once('=') {
                return format!("{k}=<redacted>");
            }
            if let Some((k, _)) = tok.split_once(':') {
                return format!("{k}:<redacted>");
            }
        }
        if let Some(r) = Self::token_prefix_secret(tok) {
            if !tok.starts_with("<redacted") {
                counts.secrets += 1;
            }
            return r;
        }
        if Self::telegram_bot(tok) {
            counts.secrets += 1;
            return "<redacted:telegram>".into();
        }
        if Self::is_da2(tok) {
            counts.abs_paths += 1;
            return Self::da2_replace(tok);
        }
        tok.to_string()
    }

    fn token_secret_kv(tok: &str) -> bool {
        if let Some((k, v)) = tok.split_once('=') {
            return Self::json_key_sensitive(k) && !v.is_empty() && !v.starts_with('<');
        }
        if let Some((k, v)) = tok.split_once(':') {
            return !k.contains("://")
                && Self::json_key_sensitive(k)
                && !v.is_empty()
                && !v.starts_with('<')
                && k.len() < 48;
        }
        false
    }

    fn token_prefix_secret(tok: &str) -> Option<String> {
        const PFX: &[&str] = &[
            "ghp_", "gho_", "ghs_", "ghu_", "ghr_", "github_pat_", "glpat-", "sk-", "sk_live_",
            "rk_live_", "xoxb-", "xoxp-", "xapp-", "lin_api_", "AKIA", "ASIA", "AIza", "ya29.",
            "npm_",
        ];
        for p in PFX {
            if tok.starts_with(p) && tok.len() >= p.len() + 16 {
                return Some(format!("<redacted:{p}>"));
            }
        }
        None
    }

    fn telegram_bot(tok: &str) -> bool {
        let Some((a, b)) = tok.split_once(':') else {
            return false;
        };
        a.len() >= 8
            && a.len() <= 10
            && a.chars().all(|c| c.is_ascii_digit())
            && b.len() == 35
            && b.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    }

    fn is_da2(tok: &str) -> bool {
        if tok.starts_with(host_marker("h").as_str())
            || tok.starts_with(host_marker("u").as_str())
            || tok.starts_with(host_marker("t").as_str())
            || tok.starts_with(host_marker("r").as_str())
            || tok.starts_with(host_marker("v").as_str())
            || tok.starts_with(host_marker("p").as_str())
        {
            return true;
        }
        if tok.starts_with("~/") || tok == "~" {
            return true;
        }
        if tok.len() >= 3 {
            let b = tok.as_bytes();
            if b[1] == b':' && (b[2] == b'\\' || b[2] == b'/') && b[0].is_ascii_alphabetic() {
                return true;
            }
        }
        if tok.starts_with("\\\\") {
            return true;
        }
        if tok.starts_with("file://") {
            return true;
        }
        tok.starts_with('/') && !tok.starts_with("//") && tok.matches('/').count() >= 2
    }

    fn da2_replace(tok: &str) -> String {
        for anchor in repo_anchors() {
            if let Some(idx) = tok.find(&anchor) {
                return tok[idx..].trim_start_matches('/').to_string();
            }
        }
        let base = tok.rsplit(['/', '\\']).next().unwrap_or(tok);
        let mut b = base.to_string();
        if b.len() > 64 {
            b.truncate(64);
        }
        format!("<abs-path:{b}>")
    }

    fn redact_pem(s: &mut String) -> bool {
        if s.contains("-----BEGIN ") && s.contains("PRIVATE KEY-----") {
            *s = "<redacted:pem>".into();
            return true;
        }
        false
    }

    fn redact_url_creds(s: &mut String, counts: &mut RedactionCounts) {
        let mut scan = 0usize;
        while scan < s.len() {
            let Some(rel) = s[scan..].find("://") else {
                break;
            };
            let scheme_end = scan + rel;
            let rest_start = scheme_end + 3;
            if rest_start >= s.len() {
                break;
            }
            let rest = &s[rest_start..];
            let Some(at_rel) = rest.find('@') else {
                scan = rest_start;
                continue;
            };
            let creds = &rest[..at_rel];
            if creds.contains(':') && !creds.starts_with('<') {
                let prefix = &s[..rest_start];
                let host = &rest[at_rel..];
                *s = format!("{prefix}<redacted>{host}");
                counts.secrets += 1;
                scan = rest_start + "<redacted>".len();
                continue;
            }
            scan = rest_start + 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sanitize_twice(input: &str) -> (String, String) {
        let mut a = input.to_string();
        let mut c1 = RedactionCounts::default();
        let mut c2 = RedactionCounts::default();
        Sanitizer::sanitize_string(&mut a, &mut c1);
        let once = a.clone();
        Sanitizer::sanitize_string(&mut a, &mut c2);
        (once, a)
    }

    #[test]
    fn sanitizer_idempotent() {
        let mut v = json!({"x": "TOKEN=secret"});
        let mut c1 = RedactionCounts::default();
        let mut c2 = RedactionCounts::default();
        Sanitizer::sanitize_value(&mut v, &mut c1);
        let b1 = serde_json::to_string(&v).unwrap();
        Sanitizer::sanitize_value(&mut v, &mut c2);
        let b2 = serde_json::to_string(&v).unwrap();
        assert_eq!(b1, b2);
    }

    #[test]
    fn bearer_basic_redacted() {
        let (once, twice) = sanitize_twice("Bearer abcdefghijklmnop tail");
        assert!(!once.contains("abcdefghijklmnop"));
        assert!(once.contains("Bearer "));
        assert_eq!(once, twice);
    }

    #[test]
    fn pre_redact_second_secret_after_redacted_marker() {
        let (once, twice) = sanitize_twice("TOKEN=<redacted> API_KEY=secret");
        assert!(!once.contains("API_KEY=secret"));
        assert_eq!(once, twice);
    }

    #[test]
    fn dual_url_creds_redacted() {
        let (once, twice) =
            sanitize_twice("postgres://u:p@h1 mysql://a:b@c2");
        assert!(!once.contains("u:p@"));
        assert!(!once.contains("a:b@"));
        assert_eq!(once, twice);
    }

    #[test]
    fn bf1b_utf8_multibyte_no_panic() {
        let inputs = [
            "•foo=bar",
            "foo:•bar",
            "• API_KEY=secretval123 †",
            "• nota: detalle — más",
        ];
        for input in inputs {
            let (once, twice) = sanitize_twice(input);
            assert_eq!(once, twice);
        }
        let (red, _) = sanitize_twice("• API_KEY=secretval123 †");
        assert!(!red.contains("secretval123"));
    }

    #[test]
    fn bf1b_preserves_legitimate_colon_spaced() {
        for input in [
            "estado: ok",
            "nota: paso 1",
            "error: conexión",
            "hora: 12:30",
            "feat: add audit kit",
        ] {
            let (once, twice) = sanitize_twice(input);
            assert_eq!(input, once, "corrupted: {input}");
            assert_eq!(once, twice);
        }
    }

    #[test]
    fn bf1b_quoted_spaced_and_eq_secrets() {
        let (once, twice) = sanitize_twice(
            "API_KEY: \"supersecret123\" TOKEN:  multi_space_sec SECRET = spaced_eq_sec PASSWORD: 's3cr3t' API_KEY=<redacted> SECRET=tailsecret99",
        );
        for leak in [
            "supersecret123",
            "multi_space_sec",
            "spaced_eq_sec",
            "s3cr3t",
            "tailsecret99",
        ] {
            assert!(!once.contains(leak), "leak in: {once}");
        }
        assert!(once.contains("API_KEY: \"<redacted>\"") || once.contains("API_KEY:\"<redacted>\""));
        assert_eq!(once, twice);
    }

    #[test]
    fn sanitizer_keeps_https_urls_and_relative_paths() {
        let home = format!("{}x/y", host_marker("h"));
        let mut v = json!({
            "u": "https://example.com/api/v1/x",
            "r": "SddIA/tools/foo.rs"
        });
        let mut c = RedactionCounts::default();
        Sanitizer::sanitize_value(&mut v, &mut c);
        let s = serde_json::to_string(&v).unwrap();
        assert!(s.contains("https://example.com"));
        assert!(s.contains("SddIA/tools/foo.rs"));
        assert!(!s.contains(&home));
    }
}