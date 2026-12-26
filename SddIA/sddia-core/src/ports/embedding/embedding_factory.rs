//! Fábrica DI kernel-safe para embeddings (MAN-36, fail-closed).

use std::collections::HashMap;
use std::sync::Arc;

use sddia_core_memory::embedding::{
    EmbeddingError, EmbeddingPort, EMBEDDING_PROVIDER_LOCAL_HASHING,
};
use sddia_core_memory::LocalHashingEmbedder;

pub const ENV_EMBEDDING_PROVIDER: &str = "SDDIA_EMBEDDING_PROVIDER";
pub const VAULT_EMBEDDING_PROVIDER: &str = "embedding.provider";
pub const PROVIDER_LOCAL_HASHING: &str = EMBEDDING_PROVIDER_LOCAL_HASHING;

pub type EmbeddingBuilder =
    Box<dyn Fn() -> Result<Arc<dyn EmbeddingPort>, EmbeddingError> + Send + Sync>;

/// Capas MAN-36 ya leídas por el host. None o trim vacío = capa ausente.
#[derive(Debug, Clone, Default)]
pub struct EmbeddingProviderLayers {
    pub so: Option<String>,
    pub instance: Option<String>,
    pub global: Option<String>,
    pub binding: Option<String>,
}

#[derive(Default)]
pub struct EmbeddingDiFactory {
    builders: HashMap<String, EmbeddingBuilder>,
}

impl EmbeddingDiFactory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_builder(&mut self, id: impl Into<String>, builder: EmbeddingBuilder) {
        let id = id.into();
        let trimmed = id.trim();
        if trimmed.is_empty() {
            return;
        }
        self.builders.insert(trimmed.to_string(), builder);
    }

    pub fn register_local_hashing(&mut self) {
        self.register_builder(
            PROVIDER_LOCAL_HASHING,
            Box::new(|| Ok(Arc::new(LocalHashingEmbedder) as Arc<dyn EmbeddingPort>)),
        );
    }

    pub fn select_embedding_provider_id(
        layers: &EmbeddingProviderLayers,
    ) -> Result<String, EmbeddingError> {
        for raw in [
            layers.so.as_ref(),
            layers.instance.as_ref(),
            layers.global.as_ref(),
            layers.binding.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            let t = raw.trim();
            if !t.is_empty() {
                return Ok(t.to_string());
            }
        }
        Err(EmbeddingError::ProviderUnavailable {
            provider: String::new(),
            reason: "embedding provider unresolved".into(),
        })
    }

    pub fn resolve_selected(&self, id: &str) -> Result<Arc<dyn EmbeddingPort>, EmbeddingError> {
        let norm = id.trim();
        let builder = self.builders.get(norm).ok_or_else(|| {
            EmbeddingError::ProviderUnavailable {
                provider: norm.to_string(),
                reason: "no builder registered".into(),
            }
        })?;
        builder().map_err(|e| match e {
            EmbeddingError::ProviderUnavailable { provider, reason } => {
                EmbeddingError::ProviderUnavailable { provider, reason }
            }
            other => EmbeddingError::ProviderUnavailable {
                provider: norm.to_string(),
                reason: other.to_string(),
            },
        })
    }

    pub fn resolve(
        &self,
        layers: &EmbeddingProviderLayers,
    ) -> Result<Arc<dyn EmbeddingPort>, EmbeddingError> {
        let id = Self::select_embedding_provider_id(layers)?;
        self.resolve_selected(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layers(
        so: Option<&str>,
        instance: Option<&str>,
        global: Option<&str>,
        binding: Option<&str>,
    ) -> EmbeddingProviderLayers {
        EmbeddingProviderLayers {
            so: so.map(str::to_string),
            instance: instance.map(str::to_string),
            global: global.map(str::to_string),
            binding: binding.map(str::to_string),
        }
    }

    #[test]
    fn empty_layers_are_provider_unavailable() {
        let f = EmbeddingDiFactory::new();
        assert!(matches!(
            f.resolve(&layers(None, None, None, None)),
            Err(EmbeddingError::ProviderUnavailable { .. })
        ));
    }

    #[test]
    fn so_precedence_wins_over_lower_layers() {
        let mut f = EmbeddingDiFactory::new();
        f.register_local_hashing();
        let port = f
            .resolve(&layers(
                Some("local-hashing"),
                Some("other"),
                Some("other2"),
                Some("other3"),
            ))
            .expect("resolve");
        assert_eq!(port.descriptor().provider, PROVIDER_LOCAL_HASHING);
    }

    #[test]
    fn instance_wins_when_so_absent() {
        let mut f = EmbeddingDiFactory::new();
        f.register_local_hashing();
        let port = f
            .resolve(&layers(
                None,
                Some("local-hashing"),
                Some("semantic-missing"),
                None,
            ))
            .expect("resolve");
        assert_eq!(port.descriptor().provider, PROVIDER_LOCAL_HASHING);
    }

    #[test]
    fn global_wins_when_so_and_instance_absent() {
        let mut f = EmbeddingDiFactory::new();
        f.register_local_hashing();
        let port = f
            .resolve(&layers(None, None, Some("local-hashing"), Some("other")))
            .expect("resolve");
        assert_eq!(port.descriptor().provider, PROVIDER_LOCAL_HASHING);
    }

    #[test]
    fn binding_wins_when_only_binding_present() {
        let mut f = EmbeddingDiFactory::new();
        f.register_local_hashing();
        let port = f
            .resolve(&layers(None, None, None, Some("local-hashing")))
            .expect("resolve");
        assert_eq!(port.descriptor().provider, PROVIDER_LOCAL_HASHING);
    }

    #[test]
    fn unregistered_id_is_provider_unavailable() {
        let mut f = EmbeddingDiFactory::new();
        f.register_local_hashing();
        assert!(matches!(
            f.resolve(&layers(Some("semantic-missing"), None, None, None)),
            Err(EmbeddingError::ProviderUnavailable { .. })
        ));
    }

    #[test]
    fn unknown_so_does_not_fallback_to_hashing() {
        let mut f = EmbeddingDiFactory::new();
        f.register_local_hashing();
        assert!(matches!(
            f.resolve(&layers(Some("unknown"), None, None, None)),
            Err(EmbeddingError::ProviderUnavailable { .. })
        ));
    }

    #[test]
    fn failing_constructor_is_provider_unavailable() {
        let mut f = EmbeddingDiFactory::new();
        f.register_builder(
            "broken",
            Box::new(|| {
                Err(EmbeddingError::InvalidResponse {
                    reason: "constructor failed".into(),
                })
            }),
        );
        let resolved = f.resolve(&layers(Some("broken"), None, None, None));
        match resolved {
            Err(EmbeddingError::ProviderUnavailable { reason, .. }) => {
                assert!(reason.contains("constructor failed"));
            }
            _ => panic!("expected ProviderUnavailable"),
        }
    }

    #[test]
    fn new_factory_does_not_implicitly_register_hashing() {
        let f = EmbeddingDiFactory::new();
        assert!(matches!(
            f.resolve(&layers(Some("local-hashing"), None, None, None)),
            Err(EmbeddingError::ProviderUnavailable { .. })
        ));
    }

    #[test]
    fn embedding_factory_has_no_vault_io_markers() {
        let src = include_str!("embedding_factory.rs");
        let prod = src.split("#[cfg(test)]").next().unwrap_or(src);
        assert!(!prod.contains("use std::fs"));
        assert!(!prod.contains("env::var"));
        assert!(!prod.contains(".dev/.env"));
    }
}

#[cfg(test)]
mod reexport_wire_tests {
    use std::sync::Arc;

    use super::super::{
        embedding_contract_suite, EmbeddingDescriptor, EmbeddingDiFactory, EmbeddingError,
        EmbeddingPort, PROVIDER_LOCAL_HASHING,
    };
    use sddia_core_memory::LocalHashingEmbedder;

    #[test]
    fn reexported_types_compile_and_suite_runs_on_arc_dyn() {
        let port: Arc<dyn EmbeddingPort> = Arc::new(LocalHashingEmbedder);
        let _desc = EmbeddingDescriptor {
            provider: port.descriptor().provider.clone(),
            model: port.descriptor().model.clone(),
            dim: port.descriptor().dim,
            norm: port.descriptor().norm.clone(),
        };
        let _ = matches!(EmbeddingError::EmptyInput, EmbeddingError::EmptyInput);
        embedding_contract_suite(port.as_ref());
        let mut f = EmbeddingDiFactory::new();
        f.register_local_hashing();
        let _ = f.resolve_selected(PROVIDER_LOCAL_HASHING).unwrap();
    }
}
