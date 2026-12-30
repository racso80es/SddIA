//! Crate satélite: contrato cerrado de informes de auditoría (AUT-355 / PBI-AUD-1).

pub mod computer;
pub mod derived;
pub mod enums;
pub mod envelope_schema;
pub mod error;
pub mod git_sha40;
pub mod payload;
pub mod schema_emit;
pub mod validate;
pub mod wave_zero;
pub mod wrappers;

pub use computer::{assert_derived_matches, AuditReportComputer};
pub use derived::{AuditReportDerived, SeverityCounts};
pub use enums::{
    AuditCategory, AuditEffortEst, AuditKind, AuditLayer, AuditSeverity, AuditVerdict,
};
pub use envelope_schema::{
    AuditReportEnvelopeSchema, AUDIT_REPORT_KIND_ID, AUDIT_REPORT_KIND_PAIRED,
};
pub use error::AuditContractError;
pub use git_sha40::{GitSha40, GitSha40Error};
pub use payload::{AuditFinding, AuditLocation, AuditReportPayload, PbiCandidate};
pub use schema_emit::emit_audit_report_schema;
pub use validate::{validate_audit_report_payload, AUDIT_PAYLOAD_SCHEMA_VERSION};
pub use wave_zero::{WaveZeroAxis, WaveZeroMatrix};
pub use wrappers::{AuditRelPath, AuditSlug, ConstitutionRef};

#[cfg(test)]
mod oracles {
    use super::*;
    use crate::computer::assert_derived_matches;
    use crate::validate::validate_audit_report_payload;
    use sddia_core::ports::cycle_artifact_store::{CycleArtifactStoreError, DerivableState};
    use serde_json::{json, Value};

    const SHA_MIXED: &str = "0123456789abcdef0123456789ABCDEF01234567";

    fn minimal(kind: &str) -> Value {
        json!({
            "schema_version": "1.0.0",
            "audit_kind": kind,
            "profile_or_initiative": "red-team-security",
            "base_head_sha": SHA_MIXED,
            "findings": [],
            "pbi_candidates": [],
            "unverified_gaps": []
        })
    }

    fn finding() -> Value {
        json!({
            "id": "f1",
            "severity": "high",
            "category": "security",
            "invariant_ref": "L-DA2",
            "location": { "path": "src/lib.rs", "line_start": 1, "line_end": 1 },
            "evidence": "e",
            "recommended_action": "fix"
        })
    }

    fn parse_payload(v: Value) -> AuditReportPayload {
        serde_json::from_value(v).expect("payload")
    }

    fn matrix_with_axes(n: usize) -> Value {
        let axes: Vec<Value> = (0..n)
            .map(|i| {
                json!({
                    "id": format!("ax{i}"),
                    "title": "t",
                    "objective": "o",
                    "summary": "s",
                    "coupled_paths": ["src/lib.rs"],
                    "linked_findings": []
                })
            })
            .collect();
        json!({
            "initiative_id": "lab-meta-telemetry",
            "constitution_ref": "SddIA/CONSTITUTION_CORE.md",
            "axes": axes,
            "pbi_sequence": []
        })
    }

    #[test]
    fn rejects_unknown_fields_closed_structs() {
        let mut p = minimal("system_deep_audit");
        p.as_object_mut().unwrap().insert("narrative_md".into(), json!("x"));
        assert!(serde_json::from_value::<AuditReportPayload>(p).is_err());

        let mut f = finding();
        f.as_object_mut().unwrap().insert("extra".into(), json!(1));
        let mut p = minimal("system_deep_audit");
        p["findings"] = json!([f]);
        assert!(serde_json::from_value::<AuditReportPayload>(p).is_err());

        let loc = json!({ "path": "src/lib.rs", "line_start": 1, "line_end": 1, "col": 2 });
        assert!(serde_json::from_value::<AuditLocation>(loc).is_err());

        let cand = json!({
            "title": "t",
            "layer": "core",
            "effort_est": "S",
            "linked_findings": [],
            "acceptance_hint": "h",
            "bonus": true
        });
        assert!(serde_json::from_value::<PbiCandidate>(cand).is_err());

        let derived = json!({
            "counts_by_severity": { "critical": 0, "high": 0, "medium": 0, "low": 0 },
            "total_findings": 0,
            "verdict": "AUDIT_OK",
            "extra": 1
        });
        assert!(serde_json::from_value::<AuditReportDerived>(derived).is_err());

        let mut m = matrix_with_axes(1);
        m.as_object_mut().unwrap().insert("noise".into(), json!(true));
        assert!(serde_json::from_value::<WaveZeroMatrix>(m).is_err());

        let axis = json!({
            "id": "ax0",
            "title": "t",
            "objective": "o",
            "summary": "s",
            "coupled_paths": ["src/lib.rs"],
            "linked_findings": [],
            "extra": 1
        });
        assert!(serde_json::from_value::<WaveZeroAxis>(axis).is_err());
    }

    #[test]
    fn rejects_absolute_paths_da2() {
        for bad in ["/tmp/x", "~/x", "C:\\x"] {
            let mut p = minimal("system_deep_audit");
            let mut f = finding();
            f["location"]["path"] = json!(bad);
            p["findings"] = json!([f]);
            assert!(
                serde_json::from_value::<AuditReportPayload>(p).is_err(),
                "path {bad}"
            );

            let mut m = matrix_with_axes(1);
            m["axes"][0]["coupled_paths"] = json!([bad]);
            assert!(
                serde_json::from_value::<WaveZeroMatrix>(m).is_err(),
                "coupled {bad}"
            );

            let mut m = matrix_with_axes(1);
            m["constitution_ref"] = json!(bad);
            assert!(
                serde_json::from_value::<WaveZeroMatrix>(m).is_err(),
                "constitution {bad}"
            );
        }
    }

    #[test]
    fn sha_rejects_symbolic_and_accepts_mixed_hex() {
        for bad in ["HEAD", "abc1234", "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"] {
            let mut p = minimal("system_deep_audit");
            p["base_head_sha"] = json!(bad);
            assert!(
                serde_json::from_value::<AuditReportPayload>(p).is_err(),
                "sha {bad}"
            );
        }
        let p = parse_payload(minimal("system_deep_audit"));
        assert_eq!(p.base_head_sha.as_str(), SHA_MIXED.to_ascii_lowercase());
    }

    fn payload_with_lines(start: u32, end: u32) -> AuditReportPayload {
        let mut p = minimal("system_deep_audit");
        let mut f = finding();
        f["location"]["line_start"] = json!(start);
        f["location"]["line_end"] = json!(end);
        p["findings"] = json!([f]);
        parse_payload(p)
    }

    #[test]
    fn validate_line_bounds() {
        assert!(validate_audit_report_payload(&payload_with_lines(0, 1)).is_err());
        assert!(validate_audit_report_payload(&payload_with_lines(3, 2)).is_err());
        assert!(validate_audit_report_payload(&payload_with_lines(1, 1)).is_ok());
    }

    #[test]
    fn validate_axes_cardinality_and_absent_matrix() {
        let mut p = minimal("wave_zero_probe");
        p["wave_zero_matrix"] = matrix_with_axes(0);
        let parsed = parse_payload(p);
        assert!(validate_audit_report_payload(&parsed).is_err());

        let mut p = minimal("wave_zero_probe");
        p["wave_zero_matrix"] = matrix_with_axes(5);
        let parsed = parse_payload(p);
        assert!(validate_audit_report_payload(&parsed).is_err());

        let mut p = minimal("wave_zero_probe");
        p["wave_zero_matrix"] = matrix_with_axes(1);
        let parsed = parse_payload(p);
        assert!(validate_audit_report_payload(&parsed).is_ok());

        let mut p = minimal("wave_zero_probe");
        p["wave_zero_matrix"] = matrix_with_axes(4);
        let parsed = parse_payload(p);
        assert!(validate_audit_report_payload(&parsed).is_ok());

        let parsed = parse_payload(minimal("wave_zero_probe"));
        assert!(parsed.wave_zero_matrix.is_none());
        assert!(validate_audit_report_payload(&parsed).is_ok());
    }

    #[test]
    fn compute_derived_ignores_wave_zero_matrix() {
        let base = parse_payload(minimal("system_deep_audit"));
        let d0 = AuditReportPayload::compute_derived(&base);

        let mut p = minimal("system_deep_audit");
        p["wave_zero_matrix"] = matrix_with_axes(1);
        let with_one = parse_payload(p);
        assert_eq!(AuditReportPayload::compute_derived(&with_one), d0);

        let mut p = minimal("system_deep_audit");
        p["wave_zero_matrix"] = matrix_with_axes(4);
        let with_four = parse_payload(p);
        assert_eq!(AuditReportPayload::compute_derived(&with_four), d0);
    }

    fn derived_of(p: &AuditReportPayload) -> AuditReportDerived {
        AuditReportPayload::compute_derived(p)
    }

    #[test]
    fn derived_mismatch_on_each_verdict() {
        let ok = parse_payload(minimal("system_deep_audit"));
        let mut stored = derived_of(&ok);
        assert_eq!(stored.verdict, AuditVerdict::AuditOk);
        stored.verdict = AuditVerdict::AuditPartial;
        assert!(matches!(
            assert_derived_matches(&ok, &stored),
            Err(CycleArtifactStoreError::DerivedMismatch(_))
        ));

        let mut partial_v = minimal("system_deep_audit");
        partial_v["unverified_gaps"] = json!(["gap-1"]);
        let partial = parse_payload(partial_v);
        let mut stored = derived_of(&partial);
        assert_eq!(stored.verdict, AuditVerdict::AuditPartial);
        stored.verdict = AuditVerdict::AuditOk;
        assert!(matches!(
            assert_derived_matches(&partial, &stored),
            Err(CycleArtifactStoreError::DerivedMismatch(_))
        ));

        let mut findings_v = minimal("system_deep_audit");
        findings_v["findings"] = json!([finding()]);
        let findings = parse_payload(findings_v);
        let mut stored = derived_of(&findings);
        assert_eq!(stored.verdict, AuditVerdict::AuditFindings);
        stored.verdict = AuditVerdict::AuditOk;
        assert!(matches!(
            assert_derived_matches(&findings, &stored),
            Err(CycleArtifactStoreError::DerivedMismatch(_))
        ));

        assert!(assert_derived_matches(&ok, &derived_of(&ok)).is_ok());
        assert!(assert_derived_matches(&partial, &derived_of(&partial)).is_ok());
        assert!(assert_derived_matches(&findings, &derived_of(&findings)).is_ok());
    }

    #[test]
    fn serde_roundtrip_minimal_per_audit_kind() {
        for kind in ["system_deep_audit", "wave_zero_probe"] {
            let original = parse_payload(minimal(kind));
            let encoded = serde_json::to_value(&original).unwrap();
            let back: AuditReportPayload = serde_json::from_value(encoded).unwrap();
            assert_eq!(back, original);
            assert!(validate_audit_report_payload(&back).is_ok());
        }
    }

    #[test]
    fn satellite_manifest_has_no_sw_cycle_persist() {
        let manifest = include_str!("../Cargo.toml");
        assert!(!manifest.contains("sw-cycle-persist"));
        assert!(!manifest.contains("sddia-io"));
        assert!(!manifest.contains("execute-process"));
    }

    #[test]
    fn constitution_ref_accepts_rel_and_document_id() {
        assert!(ConstitutionRef::parse("SddIA/CONSTITUTION_CORE.md").is_ok());
        assert!(ConstitutionRef::parse("CONSTITUTION_CORE").is_ok());
        assert!(ConstitutionRef::parse("/tmp/x").is_err());
        assert!(ConstitutionRef::parse("~/x").is_err());
        assert!(ConstitutionRef::parse("").is_err());
    }
}
