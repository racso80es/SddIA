//! Adaptador productivo `CycleArtifactStorePort` → ops L1 (fuera de sddia-core).

use sddia_core::ports::cycle_artifact_store::{
    ArtifactRef, CriteriaState, CriterionStateItem, CriterionStatus, CycleArtifactStoreError,
    CycleArtifactStorePort, GetCriteriaStateRequest, GetValidationVerdictRequest,
    RecordScopeTrimRequest, ResolveArtifactRefRequest, ScopeTrimEvidence, ScopeTrimKind,
    ValidationVerdict,
};
use sw_cycle_persist::ops::{check_open_acs, read_validacion, resolve_persist_ref};
use sw_cycle_persist::{ArtifactFsPort, CheckResult, PersistRef};

use super::repo_artifact_fs::RepoArtifactFs;

pub struct SwCyclePersistStoreAdapter<F: ArtifactFsPort> {
    fs: F,
}

impl SwCyclePersistStoreAdapter<RepoArtifactFs> {
    pub fn for_repo(root: impl Into<std::path::PathBuf>) -> Self {
        Self {
            fs: RepoArtifactFs::new(root),
        }
    }
}

impl<F: ArtifactFsPort> SwCyclePersistStoreAdapter<F> {
    pub fn new(fs: F) -> Self {
        Self { fs }
    }

    fn persist_from_artifact(art: &ArtifactRef) -> Result<PersistRef, CycleArtifactStoreError> {
        resolve_persist_ref(Some(art.id.as_str()), None)
            .or_else(|_| PersistRef::parse_existing(&art.id))
            .map_err(|e| CycleArtifactStoreError::InvalidRequest(e.to_string()))
    }
}

impl<F: ArtifactFsPort> CycleArtifactStorePort for SwCyclePersistStoreAdapter<F> {
    fn resolve_ref(
        &self,
        req: ResolveArtifactRefRequest,
    ) -> Result<ArtifactRef, CycleArtifactStoreError> {
        let hint = req.hint.trim();
        if hint.is_empty() {
            return Err(CycleArtifactStoreError::InvalidRequest("hint vacío".into()));
        }
        let persist = if hint.contains('/') {
            resolve_persist_ref(Some(hint), None)
        } else {
            // hint opaco: intentar como path relativo canónico incompleto → Invalid
            Err(sw_cycle_persist::PersistRefError::InvalidPath(hint.into()))
        }
        .or_else(|_| {
            // kind+slug embebido "feature:slug" / "refactorization:slug"
            if let Some((k, s)) = hint.split_once(':') {
                resolve_persist_ref(Some(k), Some(s))
            } else {
                Err(sw_cycle_persist::PersistRefError::InvalidPath(hint.into()))
            }
        })
        .map_err(|e| CycleArtifactStoreError::InvalidRequest(e.to_string()))?;
        Ok(ArtifactRef {
            id: persist.canonical_relative_path(),
        })
    }

    fn get_criteria_state(
        &self,
        req: GetCriteriaStateRequest,
    ) -> Result<CriteriaState, CycleArtifactStoreError> {
        let persist = Self::persist_from_artifact(&req.artifact)?;
        let open = check_open_acs(&self.fs, &persist)
            .map_err(CycleArtifactStoreError::Storage)?;
        let items = open
            .into_iter()
            .map(|id| CriterionStateItem {
                id,
                status: CriterionStatus::Open,
            })
            .collect();
        Ok(CriteriaState { items })
    }

    fn get_validation_verdict(
        &self,
        req: GetValidationVerdictRequest,
    ) -> Result<ValidationVerdict, CycleArtifactStoreError> {
        let persist = Self::persist_from_artifact(&req.artifact)?;
        let manifest = read_validacion(&self.fs, &persist).map_err(|e| {
            if e.contains("no encontrada") {
                CycleArtifactStoreError::NotFound(req.artifact.id.clone())
            } else {
                CycleArtifactStoreError::Storage(e)
            }
        })?;
        if let Some(g) = manifest.global.as_deref() {
            let u = g.trim().to_ascii_uppercase();
            if u == "APTO" {
                return Ok(ValidationVerdict::Apto);
            }
            if u == "NO_APTO" || u == "NO-APTO" || u == "FAIL" {
                return Ok(ValidationVerdict::NoApto);
            }
        }
        if manifest.checks.is_empty() {
            return Ok(ValidationVerdict::Inconcluso);
        }
        let mut any_apto_pass = false;
        let mut any_fail = false;
        let mut any_open_or_other = false;
        let mut any_not_applicable = false;
        for c in &manifest.checks {
            match CheckResult::parse(&c.result) {
                CheckResult::Apto | CheckResult::Pass => any_apto_pass = true,
                CheckResult::NotApplicable => any_not_applicable = true,
                CheckResult::NoApto | CheckResult::Fail => any_fail = true,
                CheckResult::Open | CheckResult::Other(_) => any_open_or_other = true,
            }
        }
        if any_fail {
            Ok(ValidationVerdict::NoApto)
        } else if any_apto_pass && !any_open_or_other {
            Ok(ValidationVerdict::Apto)
        } else if any_not_applicable && !any_apto_pass && !any_open_or_other {
            Ok(ValidationVerdict::Inconcluso)
        } else {
            Ok(ValidationVerdict::Inconcluso)
        }
    }

    fn record_scope_trim(
        &self,
        req: RecordScopeTrimRequest,
    ) -> Result<ScopeTrimEvidence, CycleArtifactStoreError> {
        // Bloque A: evidencia opaca mínima; writers Bloque B fuera de alcance.
        let _ = Self::persist_from_artifact(&req.artifact)?;
        let _ = ScopeTrimKind::Other;
        Ok(ScopeTrimEvidence {
            kind: req.kind,
            amount: req.amount,
            note: req.note.or_else(|| Some("ola-2a-stub".into())),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sw_cycle_persist::{FakeArtifactFs, PersistKind, PersistRef};

    #[test]
    fn verdict_apto_with_na_checks() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Fix, "aut241-mix").unwrap();
        fs.seed(
            &format!("{}/validacion.md", persist.as_relative_path()),
            "---\nglobal: APTO\nchecks:\n  AC-1: APTO\n  DOC_PLAN: N/A\n---\n",
        );
        let store = SwCyclePersistStoreAdapter::new(fs);
        let art = store
            .resolve_ref(ResolveArtifactRefRequest {
                hint: persist.as_relative_path().to_string(),
            })
            .unwrap();
        let v = store
            .get_validation_verdict(GetValidationVerdictRequest { artifact: art })
            .unwrap();
        assert_eq!(v, ValidationVerdict::Apto);
    }

    #[test]
    fn verdict_inconcluso_all_na_without_apto() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Fix, "aut241-all-na").unwrap();
        fs.seed(
            &format!("{}/validacion.md", persist.as_relative_path()),
            "---\nchecks:\n  DOC_PLAN: N/A\n---\n",
        );
        let store = SwCyclePersistStoreAdapter::new(fs);
        let art = store
            .resolve_ref(ResolveArtifactRefRequest {
                hint: persist.as_relative_path().to_string(),
            })
            .unwrap();
        let v = store
            .get_validation_verdict(GetValidationVerdictRequest { artifact: art })
            .unwrap();
        assert_eq!(v, ValidationVerdict::Inconcluso);
    }

    #[test]
    fn verdict_no_apto_when_na_plus_fail() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Fix, "aut241-na-fail").unwrap();
        fs.seed(
            &format!("{}/validacion.md", persist.as_relative_path()),
            "---\nchecks:\n  DOC_PLAN: N/A\n  AC-1: NO_APTO\n---\n",
        );
        let store = SwCyclePersistStoreAdapter::new(fs);
        let art = store
            .resolve_ref(ResolveArtifactRefRequest {
                hint: persist.as_relative_path().to_string(),
            })
            .unwrap();
        let v = store
            .get_validation_verdict(GetValidationVerdictRequest { artifact: art })
            .unwrap();
        assert_eq!(v, ValidationVerdict::NoApto);
    }

    #[test]
    fn resolve_path_and_verdict() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Fix, "b1").unwrap();
        fs.seed(
            &format!("{}/validacion.md", persist.as_relative_path()),
            "---\nglobal: APTO\nchecks:\n  AC-1: APTO\n---\n",
        );
        let store = SwCyclePersistStoreAdapter::new(fs);
        let art = store
            .resolve_ref(ResolveArtifactRefRequest {
                hint: persist.as_relative_path().to_string(),
            })
            .unwrap();
        assert_eq!(art.id, persist.canonical_relative_path());
        let v = store
            .get_validation_verdict(GetValidationVerdictRequest { artifact: art })
            .unwrap();
        assert_eq!(v, ValidationVerdict::Apto);
    }
}
