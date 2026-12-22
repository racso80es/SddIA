//! read_validacion — lee ValidacionManifest vía ArtifactFsPort.
//! En época v2 proyecta desde `validacion.json` (D-V1OPS).

use crate::domain_computer::SeDomainComputer;
use crate::dto_v2::check::CheckOutcome;
use crate::dto_v2::validacion::{GlobalVerdictV2, ValidacionPayloadV2};
use crate::epoch::{detect_epoch, ExpedienteEpoch};
use crate::fs_dual_store::FsDualArtifactStore;
use crate::persist_ref::PersistRef;
use crate::ports::{ArtifactFsError, ArtifactFsPort};
use crate::slots::locator_for;
use crate::validacion_manifest::{CheckEntry, ValidacionManifest};
use sddia_core::ports::cycle_artifact_store::{DualArtifactStore, DualReadRequest, ReadMode};

pub fn read_validacion(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<ValidacionManifest, String> {
    match detect_epoch(fs, persist).map_err(|e| e.to_string())? {
        ExpedienteEpoch::V2Strict => project_validacion_v2(fs, persist),
        ExpedienteEpoch::V1ReadOnly => read_validacion_v1(fs, persist),
    }
}

fn read_validacion_v1(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<ValidacionManifest, String> {
    let path = format!("{}/validacion.md", persist.as_relative_path());
    let raw = fs.read_text(&path).map_err(|e| match e {
        ArtifactFsError::NotFound(p) => format!("validacion no encontrada: {p}"),
        ArtifactFsError::Io(m) => m,
    })?;
    // Prefer frontmatter YAML si existe; si no, cuerpo completo.
    let payload = extract_frontmatter(&raw).unwrap_or(raw.as_str());
    ValidacionManifest::from_yaml_or_json(payload)
}

fn project_validacion_v2(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
) -> Result<ValidacionManifest, String> {
    let dir = persist.as_relative_path();
    let loc = locator_for(dir, "validacion").map_err(|e| e.to_string())?;
    let store = FsDualArtifactStore::new(fs);
    let computer = SeDomainComputer::for_kind("validacion").map_err(|e| e.to_string())?;
    let read = store
        .read(
            DualReadRequest {
                locator: loc,
                mode: ReadMode::StateOnly,
            },
            &computer,
        )
        .map_err(|e| e.to_string())?;
    let env = read
        .envelope
        .ok_or_else(|| "validacion v2: envelope ausente".to_string())?;
    let payload: ValidacionPayloadV2 =
        serde_json::from_value(env.payload).map_err(|e| format!("validacion v2 payload: {e}"))?;
    Ok(manifest_from_payload(&payload))
}

fn outcome_as_v1(outcome: &CheckOutcome) -> String {
    match outcome {
        CheckOutcome::Apto => "APTO".into(),
        CheckOutcome::NoApto { .. } => "NO_APTO".into(),
        CheckOutcome::Open => "OPEN".into(),
        CheckOutcome::PendingCi { .. } => "PENDING_CI".into(),
        CheckOutcome::NotApplicable => "N/A".into(),
    }
}

fn manifest_from_payload(payload: &ValidacionPayloadV2) -> ValidacionManifest {
    ValidacionManifest {
        checks: payload
            .checks
            .iter()
            .map(|c| CheckEntry {
                id: c.id.clone(),
                name: c.name.clone(),
                result: outcome_as_v1(&c.outcome),
            })
            .collect(),
        validated_base_sha: payload.validated_base_sha.clone(),
        validated_head_sha: payload.validated_head_sha.clone(),
        validated_tree_sha: payload.validated_tree_sha.clone(),
        diff_digest: payload.diff_digest.clone(),
        global: Some(match payload.global {
            GlobalVerdictV2::Apto => "APTO".into(),
            GlobalVerdictV2::NoApto => "NO_APTO".into(),
        }),
        non_blocking_findings: payload.non_blocking_findings.clone(),
    }
}

fn extract_frontmatter(raw: &str) -> Option<&str> {
    let trimmed = raw.trim_start();
    if !trimmed.starts_with("---") {
        return None;
    }
    let rest = trimmed.strip_prefix("---")?;
    let end = rest.find("\n---")?;
    Some(rest[..end].trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto_v2::check::{CheckOutcome, CheckV2};
    use crate::dto_v2::validacion::ValidacionPayloadV2;
    use crate::persist_ref::{PersistKind, PersistRef};
    use crate::testing::FakeArtifactFs;
    use crate::domain_computer::SeDomainComputer;
    use sddia_core::ports::cycle_artifact_store::{
        ArtifactIdentity, ArtifactProducer, DualWriteRequest,
    };
    use sddia_core::primitives::{ArtifactKind, RelRepoPath};

    #[test]
    fn v1_md_still_reads() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "v1-val").unwrap();
        fs.seed(
            &format!("{}/validacion.md", persist.as_relative_path()),
            "---\nglobal: APTO\nchecks:\n  AC-1: APTO\n---\n",
        );
        let m = read_validacion(&fs, &persist).unwrap();
        assert_eq!(m.global.as_deref(), Some("APTO"));
        assert_eq!(m.checks.len(), 1);
    }

    #[test]
    fn v2_projects_json_to_manifest() {
        let fs = FakeArtifactFs::new();
        let persist = PersistRef::canonical(PersistKind::Feature, "v2-val").unwrap();
        let dir = persist.as_relative_path();
        let payload = ValidacionPayloadV2 {
            feature_name: "v2-val".into(),
            branch: "feat/x".into(),
            global: GlobalVerdictV2::Apto,
            checks: vec![CheckV2 {
                id: "AC-1".into(),
                name: "persist".into(),
                outcome: CheckOutcome::Apto,
                evidence: vec![],
            }],
            git_changes: vec![],
            pbi_archived: false,
            validated_base_sha: None,
            validated_head_sha: None,
            validated_tree_sha: None,
            diff_digest: Some("sha256:abc".into()),
            non_blocking_findings: vec![],
        };
        let store = FsDualArtifactStore::new(&fs);
        let computer = SeDomainComputer::for_kind("validacion").unwrap();
        store
            .write(
                DualWriteRequest {
                    locator: locator_for(dir, "validacion").unwrap(),
                    payload: serde_json::to_value(&payload).unwrap(),
                    narrative_md: "# val".into(),
                    identity: ArtifactIdentity {
                        artifact_id: format!("{dir}/validacion"),
                        kind: ArtifactKind::parse("validacion", true).unwrap(),
                    },
                    producer: ArtifactProducer {
                        agent: "t".into(),
                        execution_id: "e".into(),
                    },
                },
                &computer,
            )
            .unwrap();
        let _ = RelRepoPath::parse(dir).unwrap();
        let m = read_validacion(&fs, &persist).unwrap();
        assert_eq!(m.global.as_deref(), Some("APTO"));
        assert_eq!(m.checks[0].id, "AC-1");
        assert_eq!(m.checks[0].result, "APTO");
        assert_eq!(m.diff_digest.as_deref(), Some("sha256:abc"));
    }
}
