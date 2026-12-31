//! Anclas relativas cruzables (AUT-367).

const MAX_ANCHOR_BYTES: usize = 512;

pub(crate) fn path_token_is_absolute_host(raw: &str) -> bool {
    let t = raw.trim();
    if t.starts_with('/') || t.starts_with("~/") {
        return true;
    }
    let b = t.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

/// Normaliza un token de ruta relativa anclable o devuelve `None` si no es rescatable.
pub fn normalize_relative_file_anchor(raw: &str) -> Option<String> {
    let mut s = raw.trim().to_string();
    for pfx in ["?? ", "- ", "* "] {
        if let Some(rest) = s.strip_prefix(pfx) {
            s = rest.trim().to_string();
            break;
        }
    }
    let bytes = s.as_bytes();
    if bytes.len() >= 2 {
        let first = bytes[0];
        if (first == b'`' || first == b'\'' || first == b'"') && first == bytes[bytes.len() - 1] {
            s = s[1..s.len() - 1].trim().to_string();
        }
    }
    if let Some(rest) = s.strip_prefix("./") {
        s = rest.to_string();
    }
    s = s.trim_end_matches('/').to_string();

    if s.is_empty() || s.len() > MAX_ANCHOR_BYTES {
        return None;
    }
    if s.chars().any(|c| c.is_whitespace() || c.is_control())
        || s.contains(['`', '"', '\'', '*', '?', '<', '>', '|', '\\'])
        || s.split('/').any(|seg| seg == "..")
        || path_token_is_absolute_host(&s)
        || !["docs/", "SddIA/", ".SddIA/"]
            .iter()
            .any(|p| s.starts_with(p))
        || [
            ".SddIA/workspaces/",
            ".SddIA/telemetry/",
            ".SddIA/state/",
            ".SddIA/vector_store/",
        ]
        .iter()
        .any(|p| s.starts_with(p))
    {
        return None;
    }
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aut367_anchor_ok_bad_idempotent() {
        let ok = [
            ("docs/features/demo", "docs/features/demo"),
            ("  ./docs/fixes/aut-367/  ", "docs/fixes/aut-367"),
            ("?? docs/fixes/aut-367/", "docs/fixes/aut-367"),
            ("- SddIA/engine/mod.rs", "SddIA/engine/mod.rs"),
            ("`docs/fixes/aut-365/spec.md`", "docs/fixes/aut-365/spec.md"),
            (".SddIA/agenda/x.md", ".SddIA/agenda/x.md"),
        ];
        for (raw, want) in ok {
            let got = normalize_relative_file_anchor(raw).expect(raw);
            assert_eq!(got, want);
            assert_eq!(normalize_relative_file_anchor(&got).as_deref(), Some(want));
        }
        for raw in [
            "docs/a.md\nmás texto", "ver docs/a.md", "docs/a b.md", "`docs/a.md` y `docs/b.md`",
            "docs/../etc/x", "apps/web/features/x", "rel/store", "?? ", "` `", "\"\"",
            ".SddIA/workspaces/bug-fix/uuid", ".SddIA/telemetry/run/x", ".SddIA/state/tracker/x",
            ".SddIA/vector_store/lancedb", "/home/u/docs/x", "~/docs",
        ] {
            assert!(normalize_relative_file_anchor(raw).is_none(), "{raw}");
        }
        let win = ['C', ':', '\\'].iter().collect::<String>();
        assert!(normalize_relative_file_anchor(&format!("{win}x/docs")).is_none());
    }
}