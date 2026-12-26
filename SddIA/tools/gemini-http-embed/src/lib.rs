//! Adaptador HTTP `EmbeddingPort` para `gemini-embedding-001` @ 384 L2.

use std::fmt;
use std::time::Duration;

use serde_json::{json, Value};
use sddia_core_memory::embedding::{EmbeddingDescriptor, EmbeddingError, EmbeddingPort};
use sddia_core_memory::EMBEDDING_DIM;
use sddia_io::outbound_lab::{lab_mock_gemini_url, lab_mock_outbound_enabled};

pub const MODEL_ID: &str = "gemini-embedding-001";
pub const PROVIDER: &str = "gemini";
const DEFAULT_BASE: &str = "https://generativelanguage.googleapis.com";
const DEFAULT_TIMEOUT_SECS: u64 = 30;
const MAX_429_RETRIES: u32 = 5;

#[derive(Clone, Debug)]
pub struct GeminiEmbedConfig {
    pub api_key: Option<String>,
    pub base_url: String,
    pub timeout_secs: u64,
    pub use_ollama: bool,
    pub ollama_url: String,
}

impl Default for GeminiEmbedConfig {
    fn default() -> Self {
        Self {
            api_key: None,
            base_url: DEFAULT_BASE.into(),
            timeout_secs: DEFAULT_TIMEOUT_SECS,
            use_ollama: false,
            ollama_url: "http://127.0.0.1:11434".into(),
        }
    }
}

pub struct GeminiHttpEmbedder {
    config: GeminiEmbedConfig,
    resolved_key: Option<String>,
}

impl fmt::Debug for GeminiHttpEmbedder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GeminiHttpEmbedder")
            .field("api_key", &"***")
            .field("base_url", &self.config.base_url)
            .field("use_ollama", &self.config.use_ollama)
            .finish()
    }
}

impl GeminiHttpEmbedder {
    pub fn from_env() -> Result<Self, EmbeddingError> {
        let key = std::env::var("GEMINI_API_KEY")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        Self::with_config(GeminiEmbedConfig {
            api_key: key,
            ..GeminiEmbedConfig::default()
        })
    }

    pub fn with_api_key(api_key: impl Into<String>) -> Result<Self, EmbeddingError> {
        let k = api_key.into();
        if k.trim().is_empty() {
            return Err(EmbeddingError::ProviderUnavailable {
                provider: MODEL_ID.into(),
                reason: "GEMINI_API_KEY ausente".into(),
            });
        }
        Self::with_config(GeminiEmbedConfig {
            api_key: Some(k),
            ..GeminiEmbedConfig::default()
        })
    }

    pub fn with_config(mut cfg: GeminiEmbedConfig) -> Result<Self, EmbeddingError> {
        if cfg.use_ollama {
            return Ok(Self {
                resolved_key: None,
                config: cfg,
            });
        }
        if let Some(mock) = lab_mock_gemini_url() {
            cfg.base_url = mock;
        }
        let resolved_key = if let Some(k) = cfg.api_key.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            Some(k.to_string())
        } else if lab_mock_gemini_url().is_some() || lab_mock_outbound_enabled() {
            None
        } else {
            std::env::var("GEMINI_API_KEY")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };
        if resolved_key.is_none()
            && lab_mock_gemini_url().is_none()
            && !lab_mock_outbound_enabled()
        {
            return Err(EmbeddingError::ProviderUnavailable {
                provider: MODEL_ID.into(),
                reason: "GEMINI_API_KEY ausente".into(),
            });
        }
        Ok(Self {
            config: cfg,
            resolved_key,
        })
    }

    fn descriptor_values(&self) -> EmbeddingDescriptor {
        if self.config.use_ollama {
            EmbeddingDescriptor {
                provider: "ollama".into(),
                model: "ollama-embed".into(),
                dim: EMBEDDING_DIM,
                norm: "l2".into(),
            }
        } else {
            EmbeddingDescriptor {
                provider: PROVIDER.into(),
                model: MODEL_ID.into(),
                dim: EMBEDDING_DIM,
                norm: "l2".into(),
            }
        }
    }

    fn l2_normalize(mut v: Vec<f32>) -> Result<Vec<f32>, EmbeddingError> {
        let norm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm == 0.0 || !norm.is_finite() {
            return Err(EmbeddingError::InvalidResponse {
                reason: "zero-norm vector".into(),
            });
        }
        for x in &mut v {
            *x /= norm;
        }
        Ok(v)
    }

    /// Mock determinista por texto (lab / tests sin red).
    pub fn deterministic_mock_embedding(text: &str) -> Vec<f32> {
        let mut v = vec![0.0f32; EMBEDDING_DIM];
        let bytes = text.as_bytes();
        for (i, chunk) in bytes.chunks(4).enumerate() {
            let h = chunk.iter().fold(0u32, |acc, b| acc.wrapping_mul(31).wrapping_add(u32::from(*b)));
            let idx = (h as usize + i) % EMBEDDING_DIM;
            let sign = if (h >> 31) & 1 == 0 { 1.0 } else { -1.0 };
            v[idx] += sign;
        }
        Self::l2_normalize(v).expect("mock normalize")
    }

    fn embed_via_lab_mock(&self, text: &str) -> Result<Vec<f32>, EmbeddingError> {
        if lab_mock_outbound_enabled() && lab_mock_gemini_url().is_none() {
            return Ok(Self::deterministic_mock_embedding(text));
        }
        if lab_mock_gemini_url().is_some() && self.resolved_key.is_none() {
            return Ok(Self::deterministic_mock_embedding(text));
        }
        Ok(Self::deterministic_mock_embedding(text))
    }

    fn post_json(&self, url: &str, body: &Value) -> Result<Value, EmbeddingError> {
        for attempt in 0..=MAX_429_RETRIES {
            let mut req = ureq::post(url)
                .set("Content-Type", "application/json")
                .timeout(Duration::from_secs(self.config.timeout_secs));
            if let Some(key) = self.resolved_key.as_deref() {
                req = req.set("x-goog-api-key", key);
            }
            let resp = match req.send_json(body.clone()) {
                Ok(r) => r,
                Err(ureq::Error::Status(429, r)) => {
                    let retry_after = r
                        .header("Retry-After")
                        .and_then(|s| s.parse::<u64>().ok())
                        .map(|s| s.min(30))
                        .unwrap_or(1);
                    if attempt == MAX_429_RETRIES {
                        return Err(EmbeddingError::ProviderUnavailable {
                            provider: MODEL_ID.into(),
                            reason: "http-status-429".into(),
                        });
                    }
                    std::thread::sleep(Duration::from_millis(25 * (attempt + 1) as u64 + retry_after * 1000));
                    continue;
                }
                Err(ureq::Error::Status(code, _)) => {
                    return Err(EmbeddingError::ProviderUnavailable {
                        provider: MODEL_ID.into(),
                        reason: format!("http-status-{code}"),
                    });
                }
                Err(e) => {
                    return Err(EmbeddingError::ProviderUnavailable {
                        provider: MODEL_ID.into(),
                        reason: e.to_string(),
                    });
                }
            };
            return resp.into_json().map_err(|e| EmbeddingError::InvalidResponse {
                reason: format!("json: {e}"),
            });
        }
        Err(EmbeddingError::ProviderUnavailable {
            provider: MODEL_ID.into(),
            reason: "http-status-429".into(),
        })
    }

    fn parse_embedding_values(body: &Value) -> Result<Vec<f32>, EmbeddingError> {
        let values = body
            .pointer("/embedding/values")
            .or_else(|| body.pointer("/embeddings/0/values"))
            .and_then(|v| v.as_array())
            .ok_or_else(|| EmbeddingError::InvalidResponse {
                reason: "missing embedding.values".into(),
            })?;
        let out: Vec<f32> = values
            .iter()
            .filter_map(|v| v.as_f64().map(|f| f as f32))
            .collect();
        if out.len() != EMBEDDING_DIM {
            return Err(EmbeddingError::DimensionMismatch {
                expected: EMBEDDING_DIM,
                actual: out.len(),
            });
        }
        Self::l2_normalize(out)
    }

    fn gemini_embed_one(&self, text: &str) -> Result<Vec<f32>, EmbeddingError> {
        if lab_mock_outbound_enabled() || lab_mock_gemini_url().is_some() {
            return self.embed_via_lab_mock(text);
        }
        let url = format!(
            "{}/v1beta/models/{}:embedContent",
            self.config.base_url.trim_end_matches('/'),
            MODEL_ID
        );
        let body = json!({
            "model": format!("models/{MODEL_ID}"),
            "content": { "parts": [{ "text": text }] },
            "outputDimensionality": EMBEDDING_DIM,
        });
        let resp = self.post_json(&url, &body)?;
        Self::parse_embedding_values(&resp)
    }

    fn ollama_embed_one(&self, text: &str) -> Result<Vec<f32>, EmbeddingError> {
        let url = format!("{}/v1/embeddings", self.config.ollama_url.trim_end_matches('/'));
        let body = json!({
            "model": "nomic-embed-text",
            "input": text,
        });
        let resp = self.post_json(&url, &body)?;
        Self::parse_embedding_values(&resp)
    }
}

impl EmbeddingPort for GeminiHttpEmbedder {
    fn embed_text(&self, text: &str) -> Result<Vec<f32>, EmbeddingError> {
        if text.trim().is_empty() {
            return Err(EmbeddingError::EmptyInput);
        }
        if self.config.use_ollama {
            return self.ollama_embed_one(text);
        }
        self.gemini_embed_one(text)
    }

    fn descriptor(&self) -> EmbeddingDescriptor {
        self.descriptor_values()
    }
}

pub fn ollama_enabled_from_env() -> bool {
    matches!(
        std::env::var("SDDIA_EMBEDDING_OLLAMA")
            .unwrap_or_default()
            .trim()
            .to_lowercase()
            .as_str(),
        "1" | "true" | "yes" | "on"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_core_memory::embedding::embedding_contract_suite;
    use std::sync::{Mutex, OnceLock};

    static ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

    fn env_guard() -> std::sync::MutexGuard<'static, ()> {
        ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap()
    }

    #[test]
    fn cargo_toml_forbids_orchestrator_deps() {
        let manifest = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"));
        for forbidden in ["execute-process", "sddia-qa", "sddia-aduana"] {
            assert!(
                !manifest.contains(forbidden),
                "forbidden dep {forbidden}"
            );
        }
    }

    #[test]
    fn contract_suite_passes_on_deterministic_lab_mock() {
        let _g = env_guard();
        std::env::set_var("SDDIA_LAB_MOCK_OUTBOUND", "1");
        std::env::remove_var("SDDIA_LAB_MOCK_GEMINI_URL");
        std::env::remove_var("GEMINI_API_KEY");
        let port = GeminiHttpEmbedder::with_config(GeminiEmbedConfig::default()).unwrap();
        embedding_contract_suite(&port);
        std::env::remove_var("SDDIA_LAB_MOCK_OUTBOUND");
    }

    #[test]
    fn empty_input_is_empty_error() {
        let _g = env_guard();
        std::env::set_var("SDDIA_LAB_MOCK_OUTBOUND", "1");
        let port = GeminiHttpEmbedder::with_config(GeminiEmbedConfig::default()).unwrap();
        assert!(matches!(
            port.embed_text("   "),
            Err(EmbeddingError::EmptyInput)
        ));
        std::env::remove_var("SDDIA_LAB_MOCK_OUTBOUND");
    }

    #[test]
    fn api_key_redacted_in_debug() {
        let embedder = GeminiHttpEmbedder::with_api_key("secret-key").unwrap();
        let dbg = format!("{embedder:?}");
        assert!(!dbg.contains("secret-key"));
        assert!(dbg.contains("***"));
    }
}