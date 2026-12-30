//! GitSha40 local — 40 hex; rechaza HEAD/REF:/refs/ y simbólicos (D-SHA / L-SHA).

use std::fmt;
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum GitSha40Error {
    #[error("empty sha")]
    Empty,
    #[error("symbolic ref rejected: {0}")]
    SymbolicRef(String),
    #[error("invalid length {got} (expected 40)")]
    InvalidLength { got: usize },
    #[error("non-hex character in sha")]
    NonHex,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GitSha40(String);

impl GitSha40 {
    pub fn parse(raw: &str) -> Result<Self, GitSha40Error> {
        let s = raw.trim();
        if s.is_empty() {
            return Err(GitSha40Error::Empty);
        }
        let upper = s.to_ascii_uppercase();
        if upper == "HEAD"
            || upper.starts_with("REF:")
            || s.contains('/')
            || s.starts_with("refs/")
        {
            return Err(GitSha40Error::SymbolicRef(s.to_string()));
        }
        if s.len() != 40 {
            return Err(GitSha40Error::InvalidLength { got: s.len() });
        }
        if !s.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(GitSha40Error::NonHex);
        }
        Ok(Self(s.to_ascii_lowercase()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for GitSha40 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl serde::Serialize for GitSha40 {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> serde::Deserialize<'de> for GitSha40 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::parse(&s).map_err(serde::de::Error::custom)
    }
}

impl schemars::JsonSchema for GitSha40 {
    fn schema_name() -> String {
        "GitSha40".into()
    }

    fn json_schema(_gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        schemars::schema::SchemaObject {
            instance_type: Some(schemars::schema::InstanceType::String.into()),
            string: Some(Box::new(schemars::schema::StringValidation {
                min_length: Some(40),
                max_length: Some(40),
                ..Default::default()
            })),
            ..Default::default()
        }
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = "0123456789abcdef0123456789ABCDEF01234567";

    #[test]
    fn accepts_40_hex_normalized_lower() {
        let sha = GitSha40::parse(VALID).unwrap();
        assert_eq!(sha.as_str(), VALID.to_ascii_lowercase());
    }

    #[test]
    fn rejects_head() {
        assert!(matches!(
            GitSha40::parse("HEAD"),
            Err(GitSha40Error::SymbolicRef(_))
        ));
    }

    #[test]
    fn rejects_short() {
        assert!(matches!(
            GitSha40::parse("abc1234"),
            Err(GitSha40Error::InvalidLength { .. })
        ));
    }

    #[test]
    fn rejects_non_hex() {
        let bad = "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz";
        assert_eq!(bad.len(), 40);
        assert!(matches!(GitSha40::parse(bad), Err(GitSha40Error::NonHex)));
    }

    #[test]
    fn rejects_empty() {
        assert!(matches!(GitSha40::parse("  "), Err(GitSha40Error::Empty)));
    }

    #[test]
    fn rejects_refs_heads() {
        assert!(matches!(
            GitSha40::parse("refs/heads/main"),
            Err(GitSha40Error::SymbolicRef(_))
        ));
    }
}
