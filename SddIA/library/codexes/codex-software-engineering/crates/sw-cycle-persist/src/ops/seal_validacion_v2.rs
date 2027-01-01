//! `seal_or_reseal_validacion_v2` — sello diff en `validacion.json` sin mutar `.md` (AUT-372).

use crate::clear_sealed_block;
use crate::domain_computer::SeDomainComputer;
use crate::dto_v2::validacion::{GlobalVerdictV2, ValidacionPayloadV2};
use crate::fs_dual_store::FsDualArtifactStore;
use crate::git_sha40::GitSha40;
use crate::ops::epoch_gates::{inspect_gate_epoch, GateEpochSnapshot, V2SlotError};
use crate::persist_ref::PersistRef;
use crate::ports::ArtifactFsPort;
use crate::slots::locator_for;
use sddia_core::ports::cycle_artifact_store::{
    CycleArtifactStoreError, DualArtifactStore, DualPatchStateRequest, DualReadRequest,
    DualSealRequest, ReadMode,
};
use sddia_core::primitives::Rfc3339Timestamp;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidacionSealV2 {
    pub validated_base_sha: GitSha40,
    pub validated_head_sha: GitSha40,
    pub validated_tree_sha: GitSha40,
    pub diff_digest: String,
}

pub fn seal_or_reseal_validacion_v2(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    seal: &ValidacionSealV2,
    sealer: &str,
    sealed_at: Rfc3339Timestamp,
) -> Result<ValidacionPayloadV2, V2SlotError> {
    let GateEpochSnapshot::V2Strict(snap) = inspect_gate_epoch(fs, persist)? else {
        return Err(V2SlotError {
            slot: "epoch",
            error: CycleArtifactStoreError::InvalidRequest("época v1: use reseal_validacion".into()),
        });
    };
    snap.require_objectives()?;
    let val_ref = snap.validacion.as_ref().ok_or_else(|| V2SlotError {
        slot: "validacion",
        error: CycleArtifactStoreError::NotFound("validacion".into()),
    })?;
    if val_ref.payload.global != GlobalVerdictV2::Apto {
        return Err(V2SlotError {
            slot: "validacion",
            error: CycleArtifactStoreError::InvalidRequest("global no apto".into()),
        });
    }

    let computer = SeDomainComputer::for_kind("validacion").map_err(|e| V2SlotError {
        slot: "validacion",
        error: CycleArtifactStoreError::InvalidRequest(e.to_string()),
    })?;
    let loc = locator_for(persist.as_relative_path(), "validacion").map_err(|e| V2SlotError {
        slot: "validacion",
        error: CycleArtifactStoreError::InvalidRequest(e.to_string()),
    })?;
    let store = FsDualArtifactStore::new(fs);
    let full = store
        .read(
            DualReadRequest {
                locator: loc.clone(),
                mode: ReadMode::Full,
            },
            &computer,
        )
        .map_err(|error| V2SlotError {
            slot: "validacion",
            error,
        })?;
    let env = full
        .envelope
        .ok_or_else(|| V2SlotError {
            slot: "validacion",
            error: CycleArtifactStoreError::NotFound("envelope".into()),
        })?;
    let narrative_hash_before = env.integrity.narrative_sha256.clone();
    let producer = env.producer.clone();
    let mut payload: ValidacionPayloadV2 =
        serde_json::from_value(env.payload.clone()).map_err(|e| V2SlotError {
            slot: "validacion",
            error: CycleArtifactStoreError::InvalidRequest(e.to_string()),
        })?;

    let fields_match = payload.validated_base_sha.as_ref() == Some(&seal.validated_base_sha)
        && payload.validated_head_sha.as_ref() == Some(&seal.validated_head_sha)
        && payload.validated_tree_sha.as_ref() == Some(&seal.validated_tree_sha)
        && payload.diff_digest.as_deref() == Some(seal.diff_digest.as_str());
    if fields_match {
        if let Some(ref sealed) = env.sealed {
            if sealed.payload_sha256.as_str() == env.integrity.state_sha256.as_str() {
                return Ok(payload);
            }
        }
    }

    payload.validated_base_sha = Some(seal.validated_base_sha.clone());
    payload.validated_head_sha = Some(seal.validated_head_sha.clone());
    payload.validated_tree_sha = Some(seal.validated_tree_sha.clone());
    payload.diff_digest = Some(seal.diff_digest.clone());
    let payload_json = serde_json::to_value(&payload).map_err(|e| V2SlotError {
        slot: "validacion",
        error: CycleArtifactStoreError::InvalidRequest(e.to_string()),
    })?;

    let patched = store
        .patch_state(
            DualPatchStateRequest {
                locator: loc.clone(),
                payload: payload_json,
                producer,
            },
            &computer,
        )
        .map_err(|error| V2SlotError {
            slot: "validacion",
            error,
        })?;
    if patched.envelope.sealed.is_some() {
        clear_sealed_block(fs, &loc).map_err(|error| V2SlotError {
            slot: "validacion",
            error,
        })?;
    }
    store
        .seal(DualSealRequest {
            locator: loc.clone(),
            sealer: sealer.to_string(),
            sealed_at,
        })
        .map_err(|error| V2SlotError {
            slot: "validacion",
            error,
        })?;

    let after = store
        .read(
            DualReadRequest {
                locator: loc,
                mode: ReadMode::Full,
            },
            &computer,
        )
        .map_err(|error| V2SlotError {
            slot: "validacion",
            error,
        })?;
    let env_after = after.envelope.ok_or_else(|| V2SlotError {
        slot: "validacion",
        error: CycleArtifactStoreError::NotFound("post-seal".into()),
    })?;
    if env_after.integrity.narrative_sha256.as_str() != narrative_hash_before.as_str() {
        return Err(V2SlotError {
            slot: "validacion",
            error: CycleArtifactStoreError::NarrativeIntegrityMismatch("reseal".into()),
        });
    }
    let sealed = env_after.sealed.ok_or_else(|| V2SlotError {
        slot: "validacion",
        error: CycleArtifactStoreError::InvalidRequest("sin sealed".into()),
    })?;
    if sealed.payload_sha256.as_str() != env_after.integrity.state_sha256.as_str() {
        return Err(V2SlotError {
            slot: "validacion",
            error: CycleArtifactStoreError::InvalidRequest("sealed no converge".into()),
        });
    }
    serde_json::from_value(env_after.payload).map_err(|e| V2SlotError {
        slot: "validacion",
        error: CycleArtifactStoreError::InvalidRequest(e.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::{detect_epoch, ExpedienteEpoch};
    use crate::fs_dual_store::reseal_forbidden_in_v2;
    use crate::ops::write_pair;
    use crate::PersistKind;
    use serde_json::json;
    use sddia_core::ports::cycle_artifact_store::CycleArtifactStoreError;

    fn sha(n: char) -> GitSha40 {
        GitSha40::parse(&n.to_string().repeat(40)).unwrap()
    }

    fn persist() -> PersistRef {
        PersistRef::canonical(PersistKind::Feature, "aut372-seal").unwrap()
    }

    fn seed_v2(fs: &crate::testing::FakeArtifactFs) {
        let pref = persist();
        let dir = pref.as_relative_path();
        write_pair(
            fs,
            dir,
            "objectives",
            json!({
                "feature_name":"aut372-seal","process":"feature",
                "criteria":[{"id":"AC-1","name":"c","status":"closed"}]
            }),
            "# obj\n",
            "test",
            "372",
        )
        .unwrap();
        write_pair(
            fs,
            dir,
            "validacion",
            json!({
                "feature_name":"aut372-seal","branch":"feat/x","global":"apto",
                "checks":[],"git_changes":[],"pbi_archived":false,
                "non_blocking_findings":[]
            }),
            "# narrativa\n",
            "test",
            "372",
        )
        .unwrap();
    }

    #[test]
    fn clear_sealed_block_preserves_narrative_hash() {
        let fs = crate::testing::FakeArtifactFs::new();
        seed_v2(&fs);
        let pref = persist();
        let dir = pref.as_relative_path();
        let loc = locator_for(dir, "validacion").unwrap();
        let ts = Rfc3339Timestamp::parse("2026-01-01T00:00:00Z").unwrap();
        let store = FsDualArtifactStore::new(&fs);
        let computer = SeDomainComputer::for_kind("validacion").unwrap();
        store
            .seal(DualSealRequest {
                locator: loc.clone(),
                sealer: "t".into(),
                sealed_at: ts,
            })
            .unwrap();
        let before = fs
            .read_text(&format!("{dir}/validacion.json"))
            .unwrap();
        let narr_before = fs.read_text(&format!("{dir}/validacion.md")).unwrap();
        clear_sealed_block(&fs, &loc).unwrap();
        assert_eq!(fs.read_text(&format!("{dir}/validacion.md")).unwrap(), narr_before);
        let after: serde_json::Value =
            serde_json::from_str(&fs.read_text(&format!("{dir}/validacion.json")).unwrap()).unwrap();
        assert!(after.get("sealed").is_none() || after["sealed"].is_null());
        let before_v: serde_json::Value = serde_json::from_str(&before).unwrap();
        assert_eq!(
            before_v["integrity"]["narrative_sha256"],
            after["integrity"]["narrative_sha256"]
        );
        let _ = store.read(
            DualReadRequest {
                locator: loc,
                mode: ReadMode::Full,
            },
            &computer,
        );
    }

    #[test]
    fn seal_or_reseal_v2_first_seal_and_reseal_after_patch() {
        let fs = crate::testing::FakeArtifactFs::new();
        seed_v2(&fs);
        let ts = Rfc3339Timestamp::parse("2026-01-01T00:00:00Z").unwrap();
        let seal = ValidacionSealV2 {
            validated_base_sha: sha('a'),
            validated_head_sha: sha('b'),
            validated_tree_sha: sha('c'),
            diff_digest: "sha256:abc".into(),
        };
        seal_or_reseal_validacion_v2(&fs, &persist(), &seal, "delivery-close", ts.clone()).unwrap();
        let seal2 = ValidacionSealV2 {
            validated_base_sha: seal.validated_base_sha.clone(),
            validated_head_sha: seal.validated_head_sha.clone(),
            validated_tree_sha: seal.validated_tree_sha.clone(),
            diff_digest: "sha256:def".into(),
        };
        seal_or_reseal_validacion_v2(&fs, &persist(), &seal2, "reseal-pre-push", ts).unwrap();
        let pref = persist();
        let dir = pref.as_relative_path();
        let env: serde_json::Value =
            serde_json::from_str(&fs.read_text(&format!("{dir}/validacion.json")).unwrap()).unwrap();
        assert_eq!(
            env["sealed"]["payload_sha256"].as_str(),
            env["integrity"]["state_sha256"].as_str()
        );
        assert_eq!(env["payload"]["diff_digest"], "sha256:def");
    }

    #[test]
    fn seal_or_reseal_v2_rejects_narrative_tamper() {
        let fs = crate::testing::FakeArtifactFs::new();
        seed_v2(&fs);
        let pref = persist();
        let dir = pref.as_relative_path();
        fs.seed(&format!("{dir}/validacion.md"), "# tampered\n");
        let ts = Rfc3339Timestamp::parse("2026-01-01T00:00:00Z").unwrap();
        let seal = ValidacionSealV2 {
            validated_base_sha: sha('a'),
            validated_head_sha: sha('b'),
            validated_tree_sha: sha('c'),
            diff_digest: "sha256:abc".into(),
        };
        let err = seal_or_reseal_validacion_v2(&fs, &persist(), &seal, "t", ts).unwrap_err();
        assert_eq!(err.variant_tag(), "narrative_integrity");
    }

    #[test]
    fn reseal_validacion_still_forbidden_in_v2() {
        let fs = crate::testing::FakeArtifactFs::new();
        seed_v2(&fs);
        assert_eq!(
            detect_epoch(&fs, &persist()).unwrap(),
            ExpedienteEpoch::V2Strict
        );
        assert!(matches!(
            reseal_forbidden_in_v2(&fs, &persist()).unwrap_err(),
            CycleArtifactStoreError::InvalidRequest(_)
        ));
    }
}