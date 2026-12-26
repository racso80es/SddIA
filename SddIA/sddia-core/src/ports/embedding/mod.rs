//! Puerto de embeddings — reexport wire desde `sddia-core-memory` + fábrica DI.

pub mod embedding_factory;

pub use embedding_factory::{
    EmbeddingBuilder, EmbeddingDiFactory, EmbeddingProviderLayers, ENV_EMBEDDING_PROVIDER,
    PROVIDER_LOCAL_HASHING, VAULT_EMBEDDING_PROVIDER,
};
pub use sddia_core_memory::embedding::{
    embedding_contract_suite, EmbeddingDescriptor, EmbeddingError, EmbeddingPort,
    EMBEDDING_PROVIDER_LOCAL_HASHING,
};
pub use sddia_core_memory::{LocalHashingEmbedder, EMBEDDING_DIM, EMBEDDING_MODEL, EMBEDDING_NORM};

#[cfg(test)]
mod ac4_guards {
    use std::fs;
    use std::path::PathBuf;

    fn forbidden_dep_present(name: &str, manifest: &str) -> bool {
        for line in manifest.lines() {
            let t = line.trim();
            if t.starts_with('#') {
                continue;
            }
            if t.starts_with(&format!("{name} =")) || t == name {
                return true;
            }
        }
        false
    }

    #[test]
    fn core_cargo_has_no_network_ml_deps() {
        let manifest = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"));
        for forbidden in ["tokio", "reqwest", "hyper", "ort", "onnx", "tch"] {
            assert!(
                !forbidden_dep_present(forbidden, manifest),
                "forbidden dependency {forbidden} in sddia-core"
            );
        }
    }

    #[test]
    fn execute_process_p7_guard_unchanged_surface() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let ep_cargo = root.join("../engine/execute-process/Cargo.toml");
        let manifest = fs::read_to_string(&ep_cargo).expect("read execute-process Cargo.toml");
        assert!(
            manifest.contains("sddia-core-memory"),
            "baseline dep sddia-core-memory must remain"
        );
        let dep_lines = manifest
            .lines()
            .skip_while(|l| !l.trim().starts_with("[dependencies]"))
            .skip(1)
            .take_while(|l| !l.trim().starts_with('['))
            .filter(|l| !l.trim().is_empty() && !l.trim().starts_with('#'))
            .count();
        assert_eq!(dep_lines, 26, "execute-process dependency count frozen for P7");

        let handlers_dir = root.join("../engine/execute-process/src/engine/handlers");
        let handler_files = fs::read_dir(&handlers_dir)
            .expect("handlers dir")
            .filter_map(|e| e.ok())
            .filter(|e| {
                let name = e.file_name();
                e.path().extension().is_some_and(|x| x == "rs") && name != "mod.rs"
            })
            .count();
        assert_eq!(handler_files, 30, "no new execute-process handler modules");
    }
}