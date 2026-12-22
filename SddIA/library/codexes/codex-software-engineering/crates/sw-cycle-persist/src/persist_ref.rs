//! PersistRef — escritura canónica plural; lectura alias singular (D-P3 / AC-1).

use sddia_core::primitives::{RelRepoPath, Slug};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PersistKind {
    Feature,
    Fix,
    Refactor,
}

impl PersistKind {
    pub fn canonical_root(self) -> &'static str {
        match self {
            Self::Feature => "docs/features",
            Self::Fix => "docs/fixes",
            Self::Refactor => "docs/refactors",
        }
    }

    pub fn from_process(process: &str) -> Result<Self, PersistRefError> {
        match process.trim() {
            "feature" => Ok(Self::Feature),
            "bug-fix" | "fix" | "bugfix" => Ok(Self::Fix),
            "refactorization" | "refactor" => Ok(Self::Refactor),
            other => Err(PersistRefError::UnknownKind(other.to_string())),
        }
    }
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PersistRefError {
    #[error("unknown persist kind: {0}")]
    UnknownKind(String),
    #[error("invalid persist path: {0}")]
    InvalidPath(String),
    #[error("empty slug")]
    EmptySlug,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PersistRef {
    kind: PersistKind,
    slug: String,
    /// true si el path de origen usó alias singular `docs/refactor/`.
    legacy_alias: bool,
    /// Path relativo conservado (plural o alias) — lectura no muta histórico.
    relative_path: String,
}

impl PersistRef {
    /// Escritura canónica — siempre plural.
    pub fn canonical(kind: PersistKind, slug: impl Into<String>) -> Result<Self, PersistRefError> {
        let slug = slug.into();
        let trimmed = slug.trim();
        if trimmed.is_empty() {
            return Err(PersistRefError::EmptySlug);
        }
        let parsed = Slug::parse(trimmed).map_err(|e| PersistRefError::InvalidPath(e.to_string()))?;
        let relative_path = format!("{}/{}", kind.canonical_root(), parsed.as_str());
        RelRepoPath::parse(&relative_path).map_err(|e| PersistRefError::InvalidPath(e.to_string()))?;
        Ok(Self {
            kind,
            slug: parsed.as_str().to_string(),
            legacy_alias: false,
            relative_path,
        })
    }

    /// Acepta plural canónico y alias singular `docs/refactor/<slug>` sin mutar histórico.
    pub fn parse_existing(path: &str) -> Result<Self, PersistRefError> {
        let raw = path.trim().trim_start_matches("./");
        RelRepoPath::parse(raw).map_err(|e| PersistRefError::InvalidPath(e.to_string()))?;
        let parts: Vec<&str> = raw.split('/').filter(|p| !p.is_empty()).collect();
        if parts.len() < 3 || parts[0] != "docs" {
            return Err(PersistRefError::InvalidPath(path.to_string()));
        }
        let root = parts[1];
        let slug = parts[2];
        if slug.is_empty() {
            return Err(PersistRefError::InvalidPath(path.to_string()));
        }
        let (kind, legacy) = match root {
            "features" => (PersistKind::Feature, false),
            "fixes" => (PersistKind::Fix, false),
            "refactors" => (PersistKind::Refactor, false),
            "refactor" => (PersistKind::Refactor, true),
            other => {
                return Err(PersistRefError::UnknownKind(other.to_string()));
            }
        };
        let relative_path = format!("docs/{root}/{slug}");
        Ok(Self {
            kind,
            slug: slug.to_string(),
            legacy_alias: legacy,
            relative_path,
        })
    }

    pub fn as_relative_path(&self) -> &str {
        &self.relative_path
    }

    pub fn is_legacy_alias(&self) -> bool {
        self.legacy_alias
    }

    pub fn kind(&self) -> PersistKind {
        self.kind
    }

    pub fn slug(&self) -> &str {
        &self.slug
    }

    /// Path canónico plural (aunque se haya leído por alias).
    pub fn canonical_relative_path(&self) -> String {
        format!("{}/{}", self.kind.canonical_root(), self.slug)
    }

    pub fn as_rel_repo_path(&self) -> Result<RelRepoPath, PersistRefError> {
        RelRepoPath::parse(&self.relative_path).map_err(|e| PersistRefError::InvalidPath(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_write_is_plural() {
        let r = PersistRef::canonical(PersistKind::Feature, "man-60-x").unwrap();
        assert_eq!(r.as_relative_path(), "docs/features/man-60-x");
        assert!(!r.is_legacy_alias());
    }

    #[test]
    fn refactor_canonical_uses_plural() {
        let r = PersistRef::canonical(PersistKind::Refactor, "man-59").unwrap();
        assert_eq!(r.as_relative_path(), "docs/refactors/man-59");
    }

    #[test]
    fn parse_legacy_singular_without_rename() {
        let r = PersistRef::parse_existing("docs/refactor/man-59-foo").unwrap();
        assert!(r.is_legacy_alias());
        assert_eq!(r.as_relative_path(), "docs/refactor/man-59-foo");
        assert_eq!(r.canonical_relative_path(), "docs/refactors/man-59-foo");
        assert_eq!(r.kind(), PersistKind::Refactor);
    }

    #[test]
    fn parse_plural_ok() {
        let r = PersistRef::parse_existing("./docs/fixes/bug-1").unwrap();
        assert_eq!(r.as_relative_path(), "docs/fixes/bug-1");
        assert!(!r.is_legacy_alias());
    }

    #[test]
    fn canonical_rejects_invalid_slug() {
        assert!(PersistRef::canonical(PersistKind::Feature, "Bad_Slug").is_err());
    }

    #[test]
    fn parse_existing_rejects_dot_dot() {
        assert!(PersistRef::parse_existing("docs/features/../x").is_err());
    }

    #[test]
    fn parse_preserves_historic_long_slug() {
        let long = "a".repeat(80);
        let path = format!("docs/features/{long}");
        let r = PersistRef::parse_existing(&path).unwrap();
        assert_eq!(r.slug().len(), 80);
    }

    #[test]
    fn as_rel_repo_path_roundtrip() {
        let r = PersistRef::canonical(PersistKind::Feature, "sw-cycle-persist-v2").unwrap();
        let p = r.as_rel_repo_path().unwrap();
        assert_eq!(p.as_str(), "docs/features/sw-cycle-persist-v2");
    }
}
