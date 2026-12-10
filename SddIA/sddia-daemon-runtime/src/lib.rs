pub mod eda_bus;
pub mod eda_sweep;
pub mod github_bridge;
pub mod linear_bridge;
pub mod linear_bridge_webhook;
pub mod termination;

pub use termination::{
    clear_shutdown_request, install_termination_handlers, request_shutdown, shutdown_requested,
    sleep_interruptible,
};

use chrono::Utc;
use sddia_core::ports::event_manager::record_ecst as record_ecst_on_port;
use sddia_event_manager_host::with_productive_port;

pub fn is_filesystem_rel(raw: &str) -> bool {
    let s = raw.trim();
    !s.is_empty()
        && !s.ends_with(".redb")
        && (s.contains('/') || s.contains('\\') || s.starts_with('.'))
}

pub(crate) fn record_ecst_productive(repo: &Path, family: &str, event: &Value) -> Result<(), String> {
    with_productive_port(repo, "record_ecst", |port| {
        record_ecst_on_port(port, repo, family, event)
    })
}
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct BusTopology {
    pub pending: PathBuf,
    pub dead_letter: PathBuf,
    pub dead_letter_subscribers: PathBuf,
    pub telemetry: PathBuf,
    pub progress: PathBuf,
    pub orchestration: PathBuf,
    pub domain: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DaemonLock {
    daemon_name: String,
    pid: u32,
    started_at: String,
    heartbeat_interval_seconds: u64,
}

pub struct DaemonRuntime {
    repo: PathBuf,
    daemon_name: String,
    daemon_uuid: String,
    heartbeat_interval: Duration,
    lock_path: PathBuf,
    started_at: Instant,
    started_iso: String,
    last_emit: Instant,
    last_heartbeat_status: Option<String>,
    last_stimulus_at: Option<String>,
    bootstrapped: bool,
}

pub fn find_repo_root() -> Result<PathBuf, String> {
    let mut dir = std::env::current_dir().map_err(|e| format!("current_dir: {e}"))?;
    loop {
        if dir.join("SddIA/core/cumulo.paths.json").is_file() {
            return Ok(dir);
        }
        if !dir.pop() {
            break;
        }
    }
    Err("No se encontró raíz del workspace (SddIA/core/cumulo.paths.json)".into())
}

pub fn load_cumulo(repo: &Path) -> Result<Value, String> {
    let path = repo.join("SddIA/core/cumulo.paths.json");
    let raw = fs::read_to_string(&path).map_err(|e| format!("cumulo: {e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("cumulo JSON: {e}"))
}

fn rel_path(repo: &Path, rel: &str) -> PathBuf {
    let trimmed = rel.trim().trim_start_matches("./");
    repo.join(trimmed)
}

pub fn status_dir(repo: &Path) -> PathBuf {
    load_cumulo(repo)
        .ok()
        .and_then(|cfg| {
            cfg.get("daemons_instance")
                .and_then(|d| d.get("status"))
                .and_then(|v| v.as_str())
                .map(|s| rel_path(repo, s))
        })
        .unwrap_or_else(|| repo.join(".SddIA/daemons/status"))
}

pub fn state_dir(repo: &Path) -> PathBuf {
    load_cumulo(repo)
        .ok()
        .and_then(|cfg| {
            cfg.get("daemons_instance")
                .and_then(|d| d.get("state"))
                .and_then(|v| v.as_str())
                .map(|s| rel_path(repo, s))
        })
        .unwrap_or_else(|| repo.join(".SddIA/daemons/state"))
}

/// Side-channel de prueba de vida (Vía C): independiente del fan-out del bus.
pub fn heartbeats_dir(repo: &Path) -> PathBuf {
    state_dir(repo).join("heartbeats")
}

pub fn side_channel_path(repo: &Path, daemon_name: &str) -> PathBuf {
    heartbeats_dir(repo).join(format!("{daemon_name}.json"))
}

pub fn load_bus_topology(repo: &Path) -> BusTopology {
    let defaults = |repo: &Path| BusTopology {
        pending: repo.join("pending"),
        dead_letter: repo.join("dead-letter"),
        dead_letter_subscribers: repo.join("dead-letter/subscribers"),
        telemetry: repo.join("telemetry"),
        progress: repo.join("progress"),
        orchestration: repo.join("orchestration"),
        domain: repo.join("domain"),
    };
    let Ok(cfg) = load_cumulo(repo) else {
        return defaults(repo);
    };
    let bus = cfg.get("eda_bus").and_then(|v| v.as_object());
    let fractal = cfg.get("eda_fractal").and_then(|v| v.as_object());
    let mut top = defaults(repo);
    if let Some(bus) = bus {
        if let Some(p) = bus.get("pending").and_then(|v| v.as_str()) {
            if is_filesystem_rel(p) {
                top.pending = rel_path(repo, p);
            }
        }
        if let Some(dl) = bus.get("dead_letter").and_then(|v| v.as_str()).filter(|s| is_filesystem_rel(s)) {
            let dl_norm = dl.trim_end_matches('/');
            top.dead_letter = rel_path(repo, dl_norm);
            top.dead_letter_subscribers =
                rel_path(repo, &format!("{dl_norm}/subscribers"));
        }
    }
    if let Some(fractal) = fractal {
        for (key, dest) in [
            ("telemetry", &mut top.telemetry),
            ("progress", &mut top.progress),
            ("orchestration", &mut top.orchestration),
            ("domain", &mut top.domain),
        ] {
            if let Some(p) = fractal.get(key).and_then(|v| v.as_str()) {
                if is_filesystem_rel(p) {
                    *dest = rel_path(repo, p);
                }
            }
        }
        // Laudo B: eda_fractal.dead_letter prevalece sobre eda_bus.dead_letter
        if let Some(dl) = fractal.get("dead_letter").and_then(|v| v.as_str()).filter(|s| is_filesystem_rel(s)) {
            let dl_norm = dl.trim_end_matches('/');
            top.dead_letter = rel_path(repo, dl_norm);
            top.dead_letter_subscribers =
                rel_path(repo, &format!("{dl_norm}/subscribers"));
        }
    }
    top
}

/// MAN-49 R-01: no materializa topología de bus en disco (puerto = SSOT).
pub fn ensure_fractal_dirs(top: &BusTopology) -> Result<(), String> {
    let _ = top;
    Ok(())
}

/// MAN-49 R-01: no-op; pending/dead-letter viven en EventManagerPort.
pub fn ensure_bus_dirs(top: &BusTopology) -> Result<(), String> {
    let _ = top;
    Ok(())
}

fn iso_now() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

pub fn write_json_atomic(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir: {e}"))?;
    }
    let tmp = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| format!("json: {e}"))?;
    {
        let mut file = fs::File::create(&tmp).map_err(|e| format!("create tmp: {e}"))?;
        file.write_all(&bytes).map_err(|e| format!("write tmp: {e}"))?;
        file.write_all(b"\n").map_err(|e| format!("write nl: {e}"))?;
    }
    fs::rename(&tmp, path).map_err(|e| format!("rename: {e}"))
}

pub fn write_fractal_event(repo: &Path, _top: &BusTopology, event: &Value, family: &str) -> Result<(), String> {
    if !matches!(family, "telemetry" | "orchestration" | "domain") {
        return Err(format!("familia inválida: {family}"));
    }
    let _event_id = event
        .get("event_id")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| "event_id requerido".to_string())?;
    let mut stamped = event.clone();
    if family == "domain" {
        sddia_eda_catalog::stamp_published_event(repo, &mut stamped)?;
    }
    record_ecst_productive(repo, family, &stamped)
}

pub fn pid_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    #[cfg(not(target_family = "wasm"))]
    {
        unsafe { libc::kill(pid as i32, 0) == 0 }
    }
    #[cfg(target_family = "wasm")]
    {
        let _ = pid;
        false
    }
}

fn parse_daemon_spec(repo: &Path, daemon_name: &str) -> (String, u64) {
    let md = repo.join("SddIA/daemons").join(format!("{daemon_name}.md"));
    let Ok(raw) = fs::read_to_string(&md) else {
        return (String::new(), 30);
    };
    let mut uuid = String::new();
    let mut interval: u64 = 30;
    let mut in_execution = false;
    for line in raw.lines() {
        let t = line.trim();
        if t == "execution:" {
            in_execution = true;
            continue;
        }
        if in_execution && t.starts_with("heartbeat_interval_seconds:") {
            if let Some(n) = t.split(':').nth(1).and_then(|s| s.trim().parse::<u64>().ok()) {
                interval = n.max(5);
            }
        }
        if in_execution && !t.starts_with(' ') && !t.is_empty() && t.ends_with(':') && t != "execution:" {
            in_execution = false;
        }
        if t.starts_with("uuid:") {
            uuid = t
                .split(':')
                .nth(1)
                .map(|s| s.trim().trim_matches('"'))
                .unwrap_or("")
                .to_string();
        }
    }
    (uuid, interval)
}

fn normalize_heartbeat_status(status: &str) -> Result<&'static str, String> {
    match status.trim() {
        "alive" => Ok("alive"),
        "degraded" => Ok("degraded"),
        "shutting_down" => Ok("shutting_down"),
        other => Err(format!("heartbeat status inválido: {other}")),
    }
}

impl DaemonRuntime {
    pub fn new(repo: PathBuf, daemon_name: &str) -> Self {
        let (daemon_uuid, interval_secs) = parse_daemon_spec(&repo, daemon_name);
        Self {
            repo,
            daemon_name: daemon_name.to_string(),
            daemon_uuid,
            heartbeat_interval: Duration::from_secs(interval_secs),
            lock_path: PathBuf::new(),
            started_at: Instant::now(),
            started_iso: iso_now(),
            last_emit: Instant::now() - Duration::from_secs(3600),
            last_heartbeat_status: None,
            last_stimulus_at: None,
            bootstrapped: false,
        }
    }

    pub fn bootstrap(&mut self, top: &BusTopology) -> Result<(), String> {
        if self.bootstrapped {
            return Ok(());
        }
        self.lock_path = status_dir(&self.repo).join(format!("{}.lock", self.daemon_name));
        ensure_fractal_dirs(top)?;
        if let Some(existing) = self.read_lock()? {
            let other = existing.pid;
            if other != std::process::id() && pid_alive(other) {
                return Err(format!(
                    "[{}] lock activo pid={other}; abortando duplicado",
                    self.daemon_name
                ));
            }
            if other != std::process::id() {
                eprintln!(
                    "[{}] lock huérfano pid={other}; recuperando",
                    self.daemon_name
                );
                let _ = fs::remove_file(&self.lock_path);
            }
        }
        self.write_lock()?;
        self.emit_heartbeat(top, true, "alive")?;
        self.bootstrapped = true;
        Ok(())
    }

    pub fn note_stimulus(&mut self) {
        self.last_stimulus_at = Some(iso_now());
    }

    pub fn tick(&mut self, top: &BusTopology) -> Result<(), String> {
        self.tick_with_status(top, "alive")
    }

    pub fn tick_with_status(&mut self, top: &BusTopology, status: &str) -> Result<(), String> {
        if !self.bootstrapped {
            self.bootstrap(top)?;
        }
        self.emit_heartbeat(top, false, status)?;
        Ok(())
    }

    pub fn shutdown(&mut self) {
        if self.lock_path.is_file() {
            let _ = fs::remove_file(&self.lock_path);
        }
    }

    /// Best-effort `shutting_down` + borrado de lock (D-SH / AUT-111).
    pub fn graceful_shutdown(&mut self, top: &BusTopology) {
        let _ = self.tick_with_status(top, "shutting_down");
        self.shutdown();
    }

    fn read_lock(&self) -> Result<Option<DaemonLock>, String> {
        if !self.lock_path.is_file() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&self.lock_path).map_err(|e| format!("read lock: {e}"))?;
        let lock: DaemonLock = serde_json::from_str(&raw).map_err(|e| format!("lock JSON: {e}"))?;
        Ok(Some(lock))
    }

    fn write_lock(&self) -> Result<(), String> {
        let status = status_dir(&self.repo);
        fs::create_dir_all(&status).map_err(|e| format!("mkdir status: {e}"))?;
        let lock = DaemonLock {
            daemon_name: self.daemon_name.clone(),
            pid: std::process::id(),
            started_at: self.started_iso.clone(),
            heartbeat_interval_seconds: self.heartbeat_interval.as_secs(),
        };
        let bytes = serde_json::to_string_pretty(&lock).map_err(|e| format!("lock json: {e}"))?;
        fs::write(&self.lock_path, format!("{bytes}\n")).map_err(|e| format!("write lock: {e}"))
    }

    fn emit_heartbeat(
        &mut self,
        top: &BusTopology,
        force: bool,
        status: &str,
    ) -> Result<(), String> {
        let status = normalize_heartbeat_status(status)?;
        let status_changed = self.last_heartbeat_status.as_deref() != Some(status);
        if !force
            && !status_changed
            && self.last_emit.elapsed() < self.heartbeat_interval
        {
            return Ok(());
        }
        let ts = iso_now();
        let mut payload = json!({
            "daemon_name": self.daemon_name,
            "daemon_uuid": self.daemon_uuid,
            "pid": std::process::id(),
            "uptime_seconds": self.started_at.elapsed().as_secs(),
            "status": status,
            "timestamp": ts,
        });
        if let Some(stimulus) = &self.last_stimulus_at {
            payload["last_stimulus_at"] = json!(stimulus);
        }
        // Vía C: side-channel obligatorio (vitalidad sin fan-out).
        let side = json!({
            "daemon_name": self.daemon_name,
            "daemon_uuid": self.daemon_uuid,
            "pid": std::process::id(),
            "timestamp": ts,
            "uptime_seconds": self.started_at.elapsed().as_secs(),
            "status": status,
            "source": "side-channel",
            "heartbeat_interval_seconds": self.heartbeat_interval.as_secs(),
        });
        write_json_atomic(&side_channel_path(&self.repo, &self.daemon_name), &side)?;

        let event = json!({
            "event_id": Uuid::new_v4().to_string(),
            "event_type": "Daemon_Heartbeat",
            "timestamp": ts,
            "emitter_agent": self.daemon_name,
            "payload": payload,
        });
        // ECST bus: best-effort tras side-channel (inanición de fan-out no tumba si C OK).
        if let Err(e) = write_fractal_event(&self.repo, top, &event, "telemetry") {
            eprintln!(
                "[{}] Daemon_Heartbeat ECST falló (side-channel OK): {e}",
                self.daemon_name
            );
        }
        self.last_emit = Instant::now();
        self.last_heartbeat_status = Some(status.to_string());
        Ok(())
    }
}

impl Drop for DaemonRuntime {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Perfiles/`native_root` desde `compiled_capsules` (cumulo); default `["release","debug"]`.
fn load_execute_process_profiles(repo: &Path) -> (PathBuf, Vec<String>) {
    let default_root = repo.join("SddIA/target");
    let default_profiles = vec!["release".into(), "debug".into()];
    let cfg_path = repo.join("SddIA/core/cumulo.paths.json");
    let Ok(raw) = fs::read_to_string(&cfg_path) else {
        return (default_root, default_profiles);
    };
    let Ok(cfg) = serde_json::from_str::<Value>(&raw) else {
        return (default_root, default_profiles);
    };
    let Some(cc) = cfg.get("compiled_capsules") else {
        return (default_root, default_profiles);
    };
    let native_root = cc
        .get("native_root")
        .and_then(|v| v.as_str())
        .map(|s| repo.join(s.trim().trim_start_matches("./")))
        .unwrap_or(default_root);
    let profiles = cc
        .get("profiles")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|p| {
                    p.as_str()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string)
                })
                .collect::<Vec<_>>()
        })
        .filter(|v: &Vec<String>| !v.is_empty())
        .unwrap_or(default_profiles);
    (native_root, profiles)
}

/// AUT-214: primer ELF `execute-process` según `compiled_capsules.profiles` (sin mtime).
/// Revoca F-DEP-07 (preferencia debug por mtime) — alinea live con witness release.
pub fn resolve_execute_process_elf(repo: &Path) -> Option<PathBuf> {
    let (native_root, profiles) = load_execute_process_profiles(repo);
    for profile in &profiles {
        let p = native_root.join(profile).join("execute-process");
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::thread;
    use std::time::Duration as StdDuration;
    use std::time::SystemTime;

    #[test]
    fn lock_excludes_duplicate_pid() {
        let base = std::env::temp_dir().join(format!("sddia-daemon-test-{}", Uuid::new_v4()));
        let repo = base.clone();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"daemons_instance":{"status":".SddIA/daemons/status"},"eda_fractal":{}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join("SddIA/daemons")).unwrap();
        fs::write(
            repo.join("SddIA/daemons/test-daemon.md"),
            "uuid: \"00000000-0000-4000-8000-000000000001\"\nexecution:\n  heartbeat_interval_seconds: 5\n",
        )
        .unwrap();
        let top = load_bus_topology(&repo);
        let mut rt = DaemonRuntime::new(repo.clone(), "test-daemon");
        rt.bootstrap(&top).unwrap();
        assert!(rt.lock_path.is_file());
        rt.shutdown();
        thread::sleep(StdDuration::from_millis(20));
        assert!(!rt.lock_path.is_file());
        let _ = fs::remove_dir_all(base);
    }

    fn fixture_runtime() -> (PathBuf, DaemonRuntime, BusTopology) {
        let base = std::env::temp_dir().join(format!("sddia-daemon-test-{}", Uuid::new_v4()));
        let repo = base.clone();
        fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"daemons_instance":{"status":".SddIA/daemons/status","state":".SddIA/daemons/state"},"eda_fractal":{}}"#,
        )
        .unwrap();
        fs::create_dir_all(repo.join("SddIA/daemons")).unwrap();
        fs::write(
            repo.join("SddIA/daemons/test-daemon.md"),
            "uuid: \"00000000-0000-4000-8000-000000000001\"\nexecution:\n  heartbeat_interval_seconds: 5\n",
        )
        .unwrap();
        let top = load_bus_topology(&repo);
        let rt = DaemonRuntime::new(repo.clone(), "test-daemon");
        (base, rt, top)
    }

    fn side_status(repo: &Path) -> String {
        let raw = fs::read_to_string(side_channel_path(repo, "test-daemon")).unwrap();
        let v: Value = serde_json::from_str(&raw).unwrap();
        v["status"].as_str().unwrap_or("").to_string()
    }

    #[test]
    fn tick_with_status_degraded_writes_payload() {
        let (base, mut rt, top) = fixture_runtime();
        rt.bootstrap(&top).unwrap();
        assert_eq!(side_status(&rt.repo), "alive");
        rt.tick_with_status(&top, "degraded").unwrap();
        assert_eq!(side_status(&rt.repo), "degraded");
        rt.shutdown();
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn tick_defaults_alive() {
        let (base, mut rt, top) = fixture_runtime();
        rt.tick(&top).unwrap();
        assert_eq!(side_status(&rt.repo), "alive");
        rt.shutdown();
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn tick_rejects_unknown_status() {
        let (base, mut rt, top) = fixture_runtime();
        rt.bootstrap(&top).unwrap();
        assert_eq!(side_status(&rt.repo), "alive");
        let err = rt.tick_with_status(&top, "nope").unwrap_err();
        assert!(err.contains("inválido"), "{err}");
        assert_eq!(side_status(&rt.repo), "alive");
        rt.shutdown();
        let _ = fs::remove_dir_all(base);
    }

    fn touch_elf(path: &Path, when: SystemTime) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, b"\x7fELF").unwrap();
        let file = fs::File::options().write(true).open(path).unwrap();
        file.set_modified(when).unwrap();
    }

    fn write_cumulo_profiles(root: &Path) {
        fs::create_dir_all(root.join("SddIA/core")).unwrap();
        fs::write(
            root.join("SddIA/core/cumulo.paths.json"),
            r#"{"compiled_capsules":{"native_root":"SddIA/target","profiles":["release","debug"]}}"#,
        )
        .unwrap();
    }

    /// T1a: ambos perfiles; debug mtime posterior → sigue release (AUT-214).
    #[test]
    fn resolve_execute_process_elf_prefers_release_over_newer_debug() {
        let root = std::env::temp_dir().join(format!("daemon-orch-t1a-{}", Uuid::new_v4()));
        let _ = fs::remove_dir_all(&root);
        write_cumulo_profiles(&root);
        let now = SystemTime::now();
        touch_elf(
            &root.join("SddIA/target/release/execute-process"),
            now - Duration::from_secs(90),
        );
        touch_elf(
            &root.join("SddIA/target/debug/execute-process"),
            now,
        );
        let got = resolve_execute_process_elf(&root).unwrap();
        assert!(got.ends_with("release/execute-process"), "{got:?}");
        let _ = fs::remove_dir_all(&root);
    }

    /// T1b: solo debug → fallback debug.
    #[test]
    fn resolve_execute_process_elf_falls_back_to_debug() {
        let root = std::env::temp_dir().join(format!("daemon-orch-t1b-{}", Uuid::new_v4()));
        let _ = fs::remove_dir_all(&root);
        write_cumulo_profiles(&root);
        touch_elf(
            &root.join("SddIA/target/debug/execute-process"),
            SystemTime::now(),
        );
        let got = resolve_execute_process_elf(&root).unwrap();
        assert!(got.ends_with("debug/execute-process"), "{got:?}");
        let _ = fs::remove_dir_all(&root);
    }

    /// T1c: solo release → release; ninguno → None.
    #[test]
    fn resolve_execute_process_elf_release_only_or_none() {
        let root = std::env::temp_dir().join(format!("daemon-orch-t1c-{}", Uuid::new_v4()));
        let _ = fs::remove_dir_all(&root);
        write_cumulo_profiles(&root);
        assert!(resolve_execute_process_elf(&root).is_none());
        touch_elf(
            &root.join("SddIA/target/release/execute-process"),
            SystemTime::now(),
        );
        let got = resolve_execute_process_elf(&root).unwrap();
        assert!(got.ends_with("release/execute-process"), "{got:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn graceful_shutdown_removes_lock_and_emits_shutting_down() {
        let (base, mut rt, top) = fixture_runtime();
        rt.bootstrap(&top).unwrap();
        assert!(rt.lock_path.is_file());
        rt.graceful_shutdown(&top);
        assert_eq!(side_status(&rt.repo), "shutting_down");
        assert!(!rt.lock_path.is_file());
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn request_shutdown_flag_visible() {
        clear_shutdown_request();
        assert!(!shutdown_requested());
        request_shutdown();
        assert!(shutdown_requested());
        clear_shutdown_request();
        assert!(!shutdown_requested());
    }
}
