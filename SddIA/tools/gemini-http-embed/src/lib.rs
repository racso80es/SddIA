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
pub const DEFAULT_BATCH_CHUNK: usize = 100;
const MAX_BATCH_CHUNK: usize = 100;

#[derive(Clone, Debug)]
pub struct GeminiEmbedConfig {
    pub api_key: Option<String>,
    pub base_url: String,
    pub timeout_secs: u64,
    pub use_ollama: bool,
    pub ollama_url: String,
    pub batch_chunk_size: usize,
}

impl Default for GeminiEmbedConfig {
    fn default() -> Self {
        Self {
            api_key: None,
            base_url: DEFAULT_BASE.into(),
            timeout_secs: DEFAULT_TIMEOUT_SECS,
            use_ollama: false,
            ollama_url: "http://127.0.0.1:11434".into(),
            batch_chunk_size: DEFAULT_BATCH_CHUNK,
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

    fn effective_batch_chunk(&self) -> usize {
        let from_env = std::env::var("SDDIA_EMBEDDING_BATCH_CHUNK")
            .ok()
            .and_then(|s| s.trim().parse::<usize>().ok());
        let raw = from_env.unwrap_or(self.config.batch_chunk_size);
        if raw == 0 {
            DEFAULT_BATCH_CHUNK
        } else {
            raw.min(MAX_BATCH_CHUNK)
        }
    }

    fn parse_batch_embeddings(body: &Value, expected: usize) -> Result<Vec<Vec<f32>>, EmbeddingError> {
        let items = body
            .get("embeddings")
            .and_then(|v| v.as_array())
            .ok_or_else(|| EmbeddingError::InvalidResponse {
                reason: "missing embeddings".into(),
            })?;
        if items.len() != expected {
            return Err(EmbeddingError::InvalidResponse {
                reason: "batch cardinality mismatch".into(),
            });
        }
        let mut out = Vec::with_capacity(items.len());
        for item in items {
            let values = item
                .get("values")
                .and_then(|v| v.as_array())
                .ok_or_else(|| EmbeddingError::InvalidResponse {
                    reason: "missing embedding.values".into(),
                })?;
            let vec: Vec<f32> = values
                .iter()
                .filter_map(|v| v.as_f64().map(|f| f as f32))
                .collect();
            if vec.len() != EMBEDDING_DIM {
                return Err(EmbeddingError::DimensionMismatch {
                    expected: EMBEDDING_DIM,
                    actual: vec.len(),
                });
            }
            out.push(Self::l2_normalize(vec)?);
        }
        Ok(out)
    }

    fn gemini_embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EmbeddingError> {
        if lab_mock_gemini_url().is_none() && lab_mock_outbound_enabled() {
            return texts
                .iter()
                .map(|t| Ok(Self::deterministic_mock_embedding(t)))
                .collect();
        }
        let chunk = self.effective_batch_chunk();
        let mut out = Vec::with_capacity(texts.len());
        for part in texts.chunks(chunk) {
            let url = format!(
                "{}/v1beta/models/{}:batchEmbedContents",
                self.config.base_url.trim_end_matches('/'),
                MODEL_ID
            );
            let requests: Vec<Value> = part
                .iter()
                .map(|text| {
                    json!({
                        "model": format!("models/{MODEL_ID}"),
                        "content": { "parts": [{ "text": text }] },
                        "outputDimensionality": EMBEDDING_DIM,
                    })
                })
                .collect();
            let body = json!({ "requests": requests });
            let resp = self.post_json(&url, &body)?;
            out.extend(Self::parse_batch_embeddings(&resp, part.len())?);
        }
        Ok(out)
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

    fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EmbeddingError> {
        if texts.is_empty() {
            return Ok(vec![]);
        }
        if texts.iter().any(|t| t.trim().is_empty()) {
            return Err(EmbeddingError::EmptyInput);
        }
        if self.config.use_ollama {
            return texts.iter().map(|t| self.ollama_embed_one(t)).collect();
        }
        self.gemini_embed_batch(texts)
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
        ENV_LOCK
            .get_or_init(|| Mutex::new(()))
            .lock()
            .unwrap_or_else(|e| e.into_inner())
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

    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    #[derive(Clone)]
    enum MockBatchMode {
        HappyUnnormalized,
        CardinalityShort,
        DimShort,
        Retry429ThenOk,
    }

    struct MockBatchServer {
        url: String,
        stop: Arc<AtomicBool>,
        paths: Arc<std::sync::Mutex<Vec<String>>>,
        bodies: Arc<std::sync::Mutex<Vec<String>>>,
        hits: Arc<AtomicUsize>,
        join: Option<thread::JoinHandle<()>>,
    }

    impl Drop for MockBatchServer {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            let _ = TcpStream::connect(self.url.trim_start_matches("http://"));
            if let Some(h) = self.join.take() {
                let _ = h.join();
            }
        }
    }

    fn start_mock_batch_server(mode: MockBatchMode) -> MockBatchServer {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock");
        listener.set_nonblocking(true).expect("nonblocking");
        let addr = listener.local_addr().unwrap();
        let url = format!("http://{addr}");
        let stop = Arc::new(AtomicBool::new(false));
        let paths = Arc::new(std::sync::Mutex::new(Vec::new()));
        let bodies = Arc::new(std::sync::Mutex::new(Vec::new()));
        let hits = Arc::new(AtomicUsize::new(0));
        let stop_t = stop.clone();
        let paths_t = paths.clone();
        let bodies_t = bodies.clone();
        let hits_t = hits.clone();
        let join = thread::spawn(move || {
            while !stop_t.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        handle_mock_client(stream, &mode, &paths_t, &bodies_t, &hits_t);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        MockBatchServer {
            url,
            stop,
            paths,
            bodies,
            hits,
            join: Some(join),
        }
    }

    fn handle_mock_client(
        mut stream: TcpStream,
        mode: &MockBatchMode,
        paths: &std::sync::Mutex<Vec<String>>,
        bodies: &std::sync::Mutex<Vec<String>>,
        hits: &AtomicUsize,
    ) {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
        let mut buf = Vec::new();
        let mut tmp = [0u8; 2048];
        loop {
            match stream.read(&mut tmp) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&tmp[..n]);
                    if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        let header_end = buf
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .map(|i| i + 4)
            .unwrap_or(buf.len());
        let headers = String::from_utf8_lossy(&buf[..header_end]).to_string();
        let content_length = headers
            .lines()
            .find_map(|l| {
                let lower = l.to_ascii_lowercase();
                lower
                    .strip_prefix("content-length:")
                    .and_then(|v| v.trim().parse::<usize>().ok())
            })
            .unwrap_or(0);
        let mut body = buf[header_end..].to_vec();
        while body.len() < content_length {
            match stream.read(&mut tmp) {
                Ok(0) => break,
                Ok(n) => body.extend_from_slice(&tmp[..n]),
                Err(_) => break,
            }
        }
        let request_line = headers.lines().next().unwrap_or("").to_string();
        let body_s = String::from_utf8_lossy(&body[..body.len().min(content_length)]).to_string();
        paths.lock().unwrap().push(request_line.clone());
        bodies.lock().unwrap().push(body_s.clone());
        let n = hits.fetch_add(1, Ordering::SeqCst) + 1;
        let parsed: Value = serde_json::from_str(&body_s).unwrap_or(json!({}));
        let req_n = parsed
            .get("requests")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        let (status, payload) = match mode {
            MockBatchMode::Retry429ThenOk if n == 1 => {
                ("429 Too Many Requests", String::new())
            }
            MockBatchMode::CardinalityShort => {
                let embeddings = mock_embeddings(req_n.saturating_sub(1), false, EMBEDDING_DIM);
                ("200 OK", json!({ "embeddings": embeddings }).to_string())
            }
            MockBatchMode::DimShort => {
                let embeddings = mock_embeddings(req_n.max(1), false, 8);
                ("200 OK", json!({ "embeddings": embeddings }).to_string())
            }
            _ => {
                let embeddings = mock_embeddings(req_n.max(1), true, EMBEDDING_DIM);
                ("200 OK", json!({ "embeddings": embeddings }).to_string())
            }
        };
        let extra = if status.starts_with("429") {
            "Retry-After: 0\r\n"
        } else {
            ""
        };
        let resp = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{payload}",
            payload.len()
        );
        let _ = stream.write_all(resp.as_bytes());
    }

    fn mock_embeddings(n: usize, unnormalized: bool, dim: usize) -> Vec<Value> {
        (0..n)
            .map(|i| {
                let mut values = vec![0.0f32; dim];
                if dim > 0 {
                    values[0] = if unnormalized { 3.0 + i as f32 } else { 1.0 };
                }
                if dim > 1 {
                    values[1] = if unnormalized { 4.0 } else { 0.0 };
                }
                json!({ "values": values })
            })
            .collect()
    }

    fn with_mock_url<T>(url: &str, f: impl FnOnce() -> T) -> T {
        std::env::set_var("SDDIA_LAB_MOCK_GEMINI_URL", url);
        std::env::remove_var("SDDIA_LAB_MOCK_OUTBOUND");
        std::env::set_var("GEMINI_API_KEY", "test-key");
        let out = f();
        std::env::remove_var("SDDIA_LAB_MOCK_GEMINI_URL");
        std::env::remove_var("GEMINI_API_KEY");
        out
    }

    #[test]
    fn ac1_embed_batch_posts_batch_embed_contents() {
        let _g = env_guard();
        let mock = start_mock_batch_server(MockBatchMode::HappyUnnormalized);
        with_mock_url(&mock.url, || {
            let port = GeminiHttpEmbedder::with_config(GeminiEmbedConfig::default()).unwrap();
            let out = port.embed_batch(&["alpha", "beta"]).expect("batch");
            assert_eq!(out.len(), 2);
            let paths = mock.paths.lock().unwrap().clone();
            assert!(
                paths.iter().any(|p| p.contains(":batchEmbedContents")),
                "expected HTTP :batchEmbedContents, got {paths:?}"
            );
        });
    }

    #[test]
    fn ac1_embed_batch_chunks_over_100() {
        let _g = env_guard();
        let mock = start_mock_batch_server(MockBatchMode::HappyUnnormalized);
        with_mock_url(&mock.url, || {
            let port = GeminiHttpEmbedder::with_config(GeminiEmbedConfig::default()).unwrap();
            let owned: Vec<String> = (0..101).map(|i| format!("t{i}")).collect();
            let texts: Vec<&str> = owned.iter().map(String::as_str).collect();
            let out = port.embed_batch(&texts).expect("batch");
            assert_eq!(out.len(), 101);
            assert_eq!(mock.hits.load(Ordering::SeqCst), 2, "101 texts must split into 2 POSTs");
            let bodies = mock.bodies.lock().unwrap().clone();
            assert_eq!(bodies.len(), 2);
            let first: Value = serde_json::from_str(&bodies[0]).unwrap();
            let second: Value = serde_json::from_str(&bodies[1]).unwrap();
            assert_eq!(first["requests"].as_array().unwrap().len(), 100);
            assert_eq!(second["requests"].as_array().unwrap().len(), 1);
        });
    }

    #[test]
    fn ac1_embed_batch_respects_configured_chunk() {
        let _g = env_guard();
        std::env::set_var("SDDIA_EMBEDDING_BATCH_CHUNK", "2");
        let mock = start_mock_batch_server(MockBatchMode::HappyUnnormalized);
        with_mock_url(&mock.url, || {
            let port = GeminiHttpEmbedder::with_config(GeminiEmbedConfig::default()).unwrap();
            let out = port.embed_batch(&["a", "b", "c", "d", "e"]).expect("batch");
            assert_eq!(out.len(), 5);
            assert_eq!(mock.hits.load(Ordering::SeqCst), 3);
        });
        std::env::remove_var("SDDIA_EMBEDDING_BATCH_CHUNK");
    }

    #[test]
    fn ac1_embed_batch_l2_normalizes_each_vector() {
        let _g = env_guard();
        let mock = start_mock_batch_server(MockBatchMode::HappyUnnormalized);
        with_mock_url(&mock.url, || {
            let port = GeminiHttpEmbedder::with_config(GeminiEmbedConfig::default()).unwrap();
            let out = port.embed_batch(&["norm-a", "norm-b"]).expect("batch");
            for v in out {
                let norm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
                assert!((norm - 1.0).abs() < 1e-5, "norm {norm}");
            }
        });
    }

    #[test]
    fn ac1_embed_batch_retries_http_429() {
        let _g = env_guard();
        let mock = start_mock_batch_server(MockBatchMode::Retry429ThenOk);
        with_mock_url(&mock.url, || {
            let port = GeminiHttpEmbedder::with_config(GeminiEmbedConfig::default()).unwrap();
            let out = port.embed_batch(&["retry-me"]).expect("batch after 429");
            assert_eq!(out.len(), 1);
            assert!(mock.hits.load(Ordering::SeqCst) >= 2);
        });
    }

    #[test]
    fn ac1_embed_batch_rejects_cardinality_or_dim() {
        let _g = env_guard();
        {
            let mock = start_mock_batch_server(MockBatchMode::CardinalityShort);
            with_mock_url(&mock.url, || {
                let port = GeminiHttpEmbedder::with_config(GeminiEmbedConfig::default()).unwrap();
                let err = port.embed_batch(&["a", "b"]).unwrap_err();
                assert!(
                    matches!(err, EmbeddingError::InvalidResponse { .. }),
                    "{err:?}"
                );
            });
        }
        {
            let mock = start_mock_batch_server(MockBatchMode::DimShort);
            with_mock_url(&mock.url, || {
                let port = GeminiHttpEmbedder::with_config(GeminiEmbedConfig::default()).unwrap();
                let err = port.embed_batch(&["a"]).unwrap_err();
                assert!(
                    matches!(err, EmbeddingError::DimensionMismatch { .. } | EmbeddingError::InvalidResponse { .. }),
                    "{err:?}"
                );
            });
        }
    }
}
