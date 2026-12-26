//! Puerto DOMAIN_BLIND de embeddings (contrato + suite).

pub mod contract_suite;
pub mod descriptor;
pub mod error;
pub mod guard;
pub mod port;

pub use contract_suite::embedding_contract_suite;
pub use descriptor::EmbeddingDescriptor;
pub use error::EmbeddingError;
pub use guard::assert_rows_compatible_with_port;
pub use port::EmbeddingPort;

/// Id canónico del proveedor hashing local (**L-HASH**).
pub const EMBEDDING_PROVIDER_LOCAL_HASHING: &str = "local-hashing";

#[cfg(test)]
mod contract_tests {
    use std::sync::Arc;

    use super::*;

    fn assert_object_safe(port: &dyn EmbeddingPort) {
        let _ = port.descriptor();
    }

    #[test]
    fn embedding_port_is_object_safe() {
        let port = crate::LocalHashingEmbedder;
        assert_object_safe(&port);
        let arc: Arc<dyn EmbeddingPort> = Arc::new(crate::LocalHashingEmbedder);
        let _ = arc.embed_text("probe").unwrap();
    }

    #[test]
    fn descriptor_serde_roundtrip() {
        let d = EmbeddingDescriptor {
            provider: "local-hashing".into(),
            model: "sddia-local-hashing-v1".into(),
            dim: 384,
            norm: "l2".into(),
        };
        let json = serde_json::to_string(&d).unwrap();
        let back: EmbeddingDescriptor = serde_json::from_str(&json).unwrap();
        assert_eq!(d, back);
    }

    #[test]
    fn embedding_error_variants_match() {
        assert!(matches!(
            EmbeddingError::ModelMismatch {
                expected: "a".into(),
                actual: "b".into()
            },
            EmbeddingError::ModelMismatch { .. }
        ));
        assert!(matches!(
            EmbeddingError::DimensionMismatch {
                expected: 1,
                actual: 2
            },
            EmbeddingError::DimensionMismatch { .. }
        ));
        assert!(matches!(EmbeddingError::EmptyInput, EmbeddingError::EmptyInput));
        assert!(matches!(
            EmbeddingError::ProviderUnavailable {
                provider: "p".into(),
                reason: "r".into()
            },
            EmbeddingError::ProviderUnavailable { .. }
        ));
        assert!(matches!(
            EmbeddingError::InvalidResponse {
                reason: "r".into()
            },
            EmbeddingError::InvalidResponse { .. }
        ));
    }

    #[test]
    fn suite_passes_on_local_hashing() {
        let port = crate::LocalHashingEmbedder;
        let t0 = std::time::Instant::now();
        embedding_contract_suite(&port);
        assert!(t0.elapsed() < std::time::Duration::from_millis(1));
    }
}

#[cfg(test)]
mod deps_guard {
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
    fn memory_cargo_has_no_network_ml_deps() {
        let manifest = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"));
        for forbidden in ["tokio", "reqwest", "hyper", "ort", "onnx", "tch"] {
            assert!(
                !forbidden_dep_present(forbidden, manifest),
                "forbidden dependency {forbidden} in sddia-core-memory"
            );
        }
    }
}