//! Ruta relativa de repositorio — parseo exclusivamente léxico.

use crate::ports::cycle_artifact_store::CycleArtifactStoreError;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RelRepoPath(String);

fn has_control_chars(s: &str) -> bool {
    s.chars().any(|c| {
        let u = c as u32;
        u <= 0x1f || u == 0x7f
    })
}

fn reject_segment(seg: &str) -> Option<CycleArtifactStoreError> {
    if seg.is_empty() {
        return Some(CycleArtifactStoreError::InvalidRequest(
            "segmento vacío en ruta".into(),
        ));
    }
    if seg == "." || seg == ".." {
        return Some(CycleArtifactStoreError::InvalidRequest(
            "segmento . o .. prohibido".into(),
        ));
    }
    if has_control_chars(seg) {
        return Some(CycleArtifactStoreError::InvalidRequest(
            "carácter de control en segmento".into(),
        ));
    }
    None
}

impl RelRepoPath {
    pub fn parse(raw: &str) -> Result<Self, CycleArtifactStoreError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed == "/" {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "ruta vacía o solo raíz".into(),
            ));
        }
        if trimmed.starts_with('/') || trimmed.starts_with('~') {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "ruta absoluta o ~ prohibida".into(),
            ));
        }
        if trimmed.contains('\\') {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "separador \\ prohibido".into(),
            ));
        }
        if trimmed.contains('\0') {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "NUL prohibido".into(),
            ));
        }
        // Unidad Windows C: o UNC \\
        if trimmed.len() >= 2 {
            let bytes = trimmed.as_bytes();
            if bytes.get(1) == Some(&b':') && bytes.first().map(|b| b.is_ascii_alphabetic()).unwrap_or(false)
            {
                return Err(CycleArtifactStoreError::InvalidRequest(
                    "ruta con unidad Windows prohibida".into(),
                ));
            }
        }
        if trimmed.starts_with("\\\\") {
            return Err(CycleArtifactStoreError::InvalidRequest(
                "UNC prohibida".into(),
            ));
        }
        for seg in trimmed.split('/') {
            if let Some(e) = reject_segment(seg) {
                return Err(e);
            }
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn parent(&self) -> Option<RelRepoPath> {
        let pos = self.0.rfind('/')?;
        if pos == 0 {
            return None;
        }
        if pos == usize::MAX {
            return None;
        }
        RelRepoPath::parse(&self.0[..pos]).ok()
    }

    pub fn join_segment(&self, segment: &str) -> Result<RelRepoPath, CycleArtifactStoreError> {
        if let Some(e) = reject_segment(segment) {
            return Err(e);
        }
        let joined = if self.0.is_empty() {
            segment.to_string()
        } else {
            format!("{}/{}", self.0, segment)
        };
        RelRepoPath::parse(&joined)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_lexical_relative() {
        let p = RelRepoPath::parse("exp/a1").unwrap();
        assert_eq!(p.as_str(), "exp/a1");
    }

    #[test]
    fn rejects_traversal_and_absolute() {
        assert!(RelRepoPath::parse("../x").is_err());
        assert!(RelRepoPath::parse("/abs").is_err());
        assert!(RelRepoPath::parse("a//b").is_err());
        assert!(RelRepoPath::parse("C:\\x").is_err());
    }
}