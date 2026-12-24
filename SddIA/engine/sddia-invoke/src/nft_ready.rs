use sddia_aduana::core::frontmatter::parse_frontmatter;
use sddia_aduana::CapabilityKind;
use serde_json::Value;
use std::path::Path;

pub fn validate_nft_ready(repo: &Path, slug: &str, payload: &Value) -> Result<(), String> {
    validate_slug(slug)?;
    if let Some(id) = payload.get("identity").and_then(|v| v.as_str()) {
        if id != slug {
            return Err("payload.identity debe igualar el slug nft".into());
        }
    }
    let genome = repo.join("SddIA/nfts").join(format!("{slug}.md"));
    if !genome.is_file() {
        return Ok(());
    }
    validate_genome_frontmatter(&genome, slug)
}

fn validate_slug(slug: &str) -> Result<(), String> {
    let s = slug.trim();
    if s.is_empty() {
        return Err("nft slug inválido".into());
    }
    if s.contains('/') || s.contains('\\') || s.contains("..") || s.contains(' ') {
        return Err("nft slug inválido".into());
    }
    let re = regex_simple_kebab(s);
    if !re {
        return Err("nft slug inválido".into());
    }
    Ok(())
}

fn regex_simple_kebab(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(c) = chars.next() else {
        return false;
    };
    if !c.is_ascii_lowercase() && !c.is_ascii_digit() {
        return false;
    }
    let mut expect_segment_start = false;
    for c in chars {
        if c == '-' {
            expect_segment_start = true;
            continue;
        }
        if expect_segment_start {
            if !c.is_ascii_lowercase() && !c.is_ascii_digit() {
                return false;
            }
            expect_segment_start = false;
        } else if !c.is_ascii_lowercase() && !c.is_ascii_digit() {
            return false;
        }
    }
    !s.ends_with('-')
}

fn validate_genome_frontmatter(path: &Path, slug: &str) -> Result<(), String> {
    let fm = parse_frontmatter(path)?;
    if let Some(name) = fm.get("name").and_then(|v| v.as_str()) {
        if name != slug {
            return Err("frontmatter name debe igualar slug nft".into());
        }
    }
    if let Some(t) = fm.get("type").and_then(|v| v.as_str()) {
        if t != "nft" {
            return Err("frontmatter type debe ser nft".into());
        }
    }
    if let Some(uuid) = fm.get("uuid").and_then(|v| v.as_str()) {
        if !looks_like_uuid(uuid) {
            return Err("frontmatter uuid inválido".into());
        }
    }
    if let Some(nr) = fm.get("nft_ready") {
        let ok = matches!(nr, serde_yaml::Value::Bool(true))
            || nr.as_str().is_some_and(|s| s.eq_ignore_ascii_case("true"));
        if !ok {
            return Err("frontmatter nft_ready debe ser true".into());
        }
    }
    Ok(())
}

fn looks_like_uuid(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 5 {
        return false;
    }
  let lens = [8usize, 4, 4, 4, 12];
    parts
        .iter()
        .zip(lens.iter())
        .all(|(p, &n)| p.len() == n && p.chars().all(|c| c.is_ascii_hexdigit()))
}

pub fn nft_genome_rel(slug: &str) -> String {
    format!("SddIA/nfts/{slug}.md")
}

#[allow(dead_code)]
pub fn kind_requires_nft_gate(kind: CapabilityKind) -> bool {
    matches!(kind, CapabilityKind::Nft)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn slug_kebab_ok() {
        assert!(validate_slug("my-nft-2").is_ok());
        assert!(validate_slug("bad/").is_err());
        assert!(validate_slug("Bad").is_err());
    }

    #[test]
    fn passthrough_without_catalog() {
        let tmp = TempDir::new().unwrap();
        assert!(validate_nft_ready(tmp.path(), "alpha", &serde_json::json!({})).is_ok());
    }

    #[test]
    fn rejects_wrong_type_in_genome() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path().join("SddIA/nfts");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("x.md"),
            "---\nname: x\ntype: tool\n---\nbody\n",
        )
        .unwrap();
        assert!(validate_nft_ready(tmp.path(), "x", &serde_json::json!({})).is_err());
    }

    #[test]
    fn accepts_nft_genome() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path().join("SddIA/nfts");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("y.md"),
            "---\nname: y\ntype: nft\nuuid: 11111111-2222-3333-4444-555555555555\nnft_ready: true\n---\n",
        )
        .unwrap();
        assert!(validate_nft_ready(tmp.path(), "y", &serde_json::json!({})).is_ok());
    }
}