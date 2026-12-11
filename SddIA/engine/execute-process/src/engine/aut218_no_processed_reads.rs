//! Oráculo AC-1 AUT-218: corpus productivo sin `load_domain_ecsts(`.

#[cfg(test)]
mod tests {
    const CORPUS: &[(&str, &str)] = &[
        (
            "tracker_pbi_meta.rs",
            include_str!("tracker_pbi_meta.rs"),
        ),
        ("accept_pr.rs", include_str!("accept_pr.rs")),
        ("eda_bus.rs", include_str!("eda_bus.rs")),
        ("route_domain_core.rs", include_str!("route_domain_core.rs")),
        ("eda_bus_topology.rs", include_str!("eda_bus_topology.rs")),
    ];

    #[test]
    fn aut218_no_processed_reads_in_execute_process_corpus() {
        for (name, src) in CORPUS {
            assert!(
                !src.contains("load_domain_ecsts("),
                "{name} aún llama load_domain_ecsts("
            );
        }
    }

    #[test]
    fn aut218_orphan_false_with_proof_without_store() {
        use crate::engine::accept_pr::{orphan_merge_for_branch, scan_presented_for_branch};
        use crate::engine::pr_cycle_proofs::write_pr_presented_proof;
        use serde_json::json;
        use std::fs;

        let dir = std::env::temp_dir().join(format!("aut218-ac2-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("SddIA/core")).unwrap();
        fs::write(
            dir.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_instance":{"proofs":".SddIA/proofs"}}"#,
        )
        .unwrap();
        write_pr_presented_proof(
            &dir,
            "AUT-218",
            "refactor/aut-218",
            "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            &json!({}),
        )
        .unwrap();
        assert!(scan_presented_for_branch(&dir, "refactor/aut-218"));
        assert!(!orphan_merge_for_branch(&dir, "refactor/aut-218", None));
        let _ = fs::remove_dir_all(&dir);
    }
}
