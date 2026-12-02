//! resolve_persist_ref — kind/slug o path crudo → PersistRef.

use crate::persist_ref::{PersistKind, PersistRef, PersistRefError};

pub fn resolve_persist_ref(
    kind_or_path: Option<&str>,
    slug: Option<&str>,
) -> Result<PersistRef, PersistRefError> {
    match (kind_or_path, slug) {
        (Some(path), _) if path.contains('/') => PersistRef::parse_existing(path),
        (Some(kind), Some(slug)) => {
            let k = PersistKind::from_process(kind)?;
            PersistRef::canonical(k, slug)
        }
        (Some(path), None) => {
            let k = PersistKind::from_process(path)?;
            Err(PersistRefError::InvalidPath(format!(
                "falta slug para kind '{k:?}'"
            )))
        }
        _ => Err(PersistRefError::InvalidPath(
            "se requiere path o (kind + slug)".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_kind_slug_canonical() {
        let r = resolve_persist_ref(Some("feature"), Some("man-60")).unwrap();
        assert_eq!(r.as_relative_path(), "docs/features/man-60");
    }

    #[test]
    fn resolves_raw_path() {
        let r = resolve_persist_ref(Some("docs/refactor/old"), None).unwrap();
        assert!(r.is_legacy_alias());
    }
}
