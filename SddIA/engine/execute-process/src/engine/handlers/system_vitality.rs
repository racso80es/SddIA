//! Handler nativo `system-vitality-probe`.

use super::super::daemons::{iso_now, state_dir, write_json_atomic};
use super::super::fractal::{load_fractal_dirs, write_fractal_event};
use crate::envelope::OrchestratorEnvelope;
use crate::engine::eda_port;
use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use uuid::Uuid;

const STATE_FILE: &str = "vitality-probe.json";

#[derive(Clone)]
struct ProbeResult {
    id: &'static str,
    ok: bool,
    cause: String,
}

fn state_path(repo: &Path) -> Result<std::path::PathBuf, String> {
    Ok(state_dir(repo)?.join(STATE_FILE))
}

fn load_probe_state(repo: &Path) -> Value {
    let Ok(path) = state_path(repo) else {
        return json!({"probes": {}});
    };
    if !path.is_file() {
        return json!({"probes": {}});
    }
    fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!({"probes": {}}))
}

fn save_probe_state(repo: &Path, state: &Value) -> Result<(), String> {
    write_json_atomic(&state_path(repo)?, state)
}

fn probe_bus_topology(repo: &Path) -> ProbeResult {
    let cumulo = repo.join("SddIA/core/cumulo.paths.json");
    if !cumulo.is_file() {
        return ProbeResult {
            id: "bus.topology",
            ok: false,
            cause: "ausente SddIA/core/cumulo.paths.json".into(),
        };
    }
    let raw = match fs::read_to_string(&cumulo) {
        Ok(t) => t,
        Err(e) => {
            return ProbeResult {
                id: "bus.topology",
                ok: false,
                cause: format!("no readable cumulo.paths.json: {e}"),
            };
        }
    };
    let cfg: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
            return ProbeResult {
                id: "bus.topology",
                ok: false,
                cause: format!("cumulo.paths.json JSON inválido: {e}"),
            };
        }
    };
    let mut subscriptions: Vec<String> = Vec::new();
    if let Some(rel) = cfg
        .get("eda_bus")
        .and_then(|b| b.get("subscriptions"))
        .and_then(|v| v.as_str())
    {
        subscriptions.push(rel.to_string());
    }
    if let Some(fractal) = cfg.get("eda_fractal").and_then(|v| v.as_object()) {
        for (key, val) in fractal {
            if !key.ends_with("_subscriptions") {
                continue;
            }
            if let Some(rel) = val.as_str() {
                subscriptions.push(rel.to_string());
            }
        }
    }
    if subscriptions.is_empty() {
        return ProbeResult {
            id: "bus.topology",
            ok: false,
            cause: "claves de suscripción ausentes en cumulo.paths.json".into(),
        };
    }
    for rel in &subscriptions {
        let path = repo.join(rel.trim().trim_start_matches("./"));
        if !path.is_file() {
            return ProbeResult {
                id: "bus.topology",
                ok: false,
                cause: format!("suscripción ausente: {rel}"),
            };
        }
    }
    if let Err(e) = eda_port::probe_productive_handshake(repo) {
        if e.contains("Database already open") || e.contains("Cannot acquire lock") {
            return ProbeResult {
                id: "bus.topology",
                ok: true,
                cause: "store ocupado".into(),
            };
        }
        return ProbeResult {
            id: "bus.topology",
            ok: false,
            cause: format!("events.redb no abre: {e}"),
        };
    }
    let overlay = repo.join(".SddIA/local.paths.json");
    if overlay.is_file() {
        match fs::read_to_string(&overlay).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
            Some(Value::Object(m)) if m.is_empty() => {
                return ProbeResult {
                    id: "bus.topology",
                    ok: false,
                    cause: "overlay .SddIA/local.paths.json es {}".into(),
                };
            }
            Some(_) => {}
            None => {
                return ProbeResult {
                    id: "bus.topology",
                    ok: false,
                    cause: "overlay .SddIA/local.paths.json JSON inválido".into(),
                };
            }
        }
    }
    ProbeResult {
        id: "bus.topology",
        ok: true,
        cause: "topología parseable".into(),
    }
}

fn qa_bin(repo: &Path) -> std::path::PathBuf {
    crate::engine::capsule_paths::resolve_native_bin_by_profiles(repo, "sddia-qa")
        .unwrap_or_else(|| crate::engine::capsule_paths::primary_native_bin_path(repo, "sddia-qa"))
}

fn probe_tools_index(repo: &Path) -> ProbeResult {
    let bin = qa_bin(repo);
    if !bin.is_file() {
        return ProbeResult {
            id: "cumulo.tools_index",
            ok: false,
            cause: format!("sddia-qa ausente: {}", bin.display()),
        };
    }
    match Command::new(&bin)
        .arg("verify-tools-index")
        .current_dir(repo)
        .output()
    {
        Ok(out) if out.status.success() => ProbeResult {
            id: "cumulo.tools_index",
            ok: true,
            cause: "verify-tools-index OK".into(),
        },
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr);
            let so = String::from_utf8_lossy(&out.stdout);
            ProbeResult {
                id: "cumulo.tools_index",
                ok: false,
                cause: format!(
                    "verify-tools-index FAILED: {}",
                    if !err.trim().is_empty() {
                        err.trim()
                    } else {
                        so.trim()
                    }
                ),
            }
        }
        Err(e) => ProbeResult {
            id: "cumulo.tools_index",
            ok: false,
            cause: format!("spawn sddia-qa: {e}"),
        },
    }
}

fn probe_cerbero_config(repo: &Path) -> ProbeResult {
    let ctx = repo.join("SddIA/norms/execution-contexts.md");
    if !ctx.is_file() {
        return ProbeResult {
            id: "cerbero.config",
            ok: false,
            cause: "ausente SddIA/norms/execution-contexts.md".into(),
        };
    }
    let raw = match fs::read_to_string(&ctx) {
        Ok(t) => t,
        Err(e) => {
            return ProbeResult {
                id: "cerbero.config",
                ok: false,
                cause: format!("no readable execution-contexts.md: {e}"),
            };
        }
    };
    if !raw.trim_start().starts_with("---") {
        return ProbeResult {
            id: "cerbero.config",
            ok: false,
            cause: "execution-contexts.md sin frontmatter YAML".into(),
        };
    }
    let revoked = repo.join(".SddIA/cerbero/revoked_entities.json");
    if revoked.is_file() {
        match fs::read_to_string(&revoked).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
            Some(_) => {}
            None => {
                return ProbeResult {
                    id: "cerbero.config",
                    ok: false,
                    cause: "JSON inválido: .SddIA/cerbero/revoked_entities.json".into(),
                };
            }
        }
    }
    ProbeResult {
        id: "cerbero.config",
        ok: true,
        cause: "execution-contexts.md parseable".into(),
    }
}

fn kalma_port() -> u16 {
    std::env::var("SDDIA_CLIENT_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8765)
}

fn http_get_status(host: &str, port: u16, path: &str) -> Result<u16, String> {
    let addr = format!("{host}:{port}");
    let sock: SocketAddr = addr
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .next()
        .ok_or_else(|| format!("no resolve {addr}"))?;
    let mut stream = TcpStream::connect_timeout(&sock, Duration::from_secs(2))
        .map_err(|e| format!("connect {addr}: {e}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .map_err(|e| e.to_string())?;
    write!(
        stream,
        "GET {path} HTTP/1.0\r\nHost: {host}\r\nConnection: close\r\n\r\n"
    )
    .map_err(|e| e.to_string())?;
    let mut buf = [0u8; 96];
    let n = stream.read(&mut buf).map_err(|e| e.to_string())?;
    let head = String::from_utf8_lossy(&buf[..n]);
    let code = head
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or_else(|| format!("respuesta HTTP ilegible: {}", head.chars().take(40).collect::<String>()))?;
    Ok(code)
}

fn probe_kalma2_http() -> ProbeResult {
    let port = kalma_port();
    match http_get_status("127.0.0.1", port, "/") {
        Ok(code) if (200..400).contains(&code) => ProbeResult {
            id: "kalma2.http",
            ok: true,
            cause: format!("GET / → {code}"),
        },
        Ok(code) => ProbeResult {
            id: "kalma2.http",
            ok: false,
            cause: format!("GET http://127.0.0.1:{port}/ status {code}"),
        },
        Err(e) => ProbeResult {
            id: "kalma2.http",
            ok: false,
            cause: e,
        },
    }
}

fn emit_vitality_event(repo: &Path, probes: &[ProbeResult], verdict: &str) -> Result<String, String> {
    let event_id = Uuid::new_v4().to_string();
    let event = json!({
        "event_id": event_id,
        "event_type": "System_Vitality_Probed",
        "timestamp": iso_now(),
        "emitter_agent": "system-vitality-probe",
        "payload": {
            "probes": probes.iter().map(|p| json!({
                "id": p.id,
                "ok": p.ok,
                "cause": p.cause,
            })).collect::<Vec<_>>(),
            "verdict": verdict,
            "red_probe_ids": probes.iter().filter(|p| !p.ok).map(|p| p.id).collect::<Vec<_>>(),
        },
    });
    let (tele_dir, _, _, _) = load_fractal_dirs(repo);
    write_fractal_event(repo, &event, &tele_dir)?;
    Ok(event_id)
}

fn emit_probe_fracture(repo: &Path, probe: &ProbeResult) -> Result<Value, String> {
    let event_id = Uuid::new_v4().to_string();
    let event = json!({
        "event_id": event_id,
        "event_type": "System_Fracture_Detected",
        "timestamp": iso_now(),
        "emitter_agent": "argos",
        "payload": {
            "process_name": "system-vitality-probe",
            "error_trace": format!("sonda {} en rojo: {}", probe.id, probe.cause),
            "agent_emitter": "argos",
            "attempted_action": "system-vitality-probe",
            "friction_id": format!("F-VITALIDAD-{}", probe.id.replace('.', "-").to_uppercase()),
        },
    });
    let (_, _, domain_dir, _) = load_fractal_dirs(repo);
    let seal = write_fractal_event(repo, &event, &domain_dir)?;
    Ok(json!({
        "event_id": seal.get("event_id").cloned().unwrap_or(json!(event_id)),
        "event_uri": seal.get("event_uri").cloned().unwrap_or(json!("")),
        "probe_id": probe.id,
    }))
}

pub fn run(repo: &Path, _inputs: &Value) -> Result<OrchestratorEnvelope, String> {
    let probes = vec![
        probe_bus_topology(repo),
        probe_tools_index(repo),
        probe_cerbero_config(repo),
        probe_kalma2_http(),
    ];
    let all_ok = probes.iter().all(|p| p.ok);
    let verdict = if all_ok { "ok" } else { "degraded" };
    let event_id = emit_vitality_event(repo, &probes, verdict)?;

    let mut state = load_probe_state(repo);
    if !state.get("probes").map(|v| v.is_object()).unwrap_or(false) {
        state["probes"] = json!({});
    }
    let mut fractures = Vec::new();
    for p in &probes {
        let already = state
            .get("probes")
            .and_then(|m| m.get(p.id))
            .and_then(|e| e.get("fracture_event_id"))
            .is_some();
        if p.ok {
            if let Some(obj) = state
                .get_mut("probes")
                .and_then(|m| m.as_object_mut())
            {
                obj.insert(
                    p.id.to_string(),
                    json!({"verdict": "green"}),
                );
            }
        } else if !already {
            let seal = emit_probe_fracture(repo, p)?;
            if let Some(obj) = state
                .get_mut("probes")
                .and_then(|m| m.as_object_mut())
            {
                obj.insert(
                    p.id.to_string(),
                    json!({
                        "verdict": "red",
                        "fracture_event_id": seal.get("event_id"),
                    }),
                );
            }
            fractures.push(seal);
        }
    }
    save_probe_state(repo, &state)?;

    let censo: Vec<Value> = probes
        .iter()
        .map(|p| {
            json!({
                "id": p.id,
                "ok": p.ok,
                "cause": p.cause,
            })
        })
        .collect();

    Ok(OrchestratorEnvelope {
        success: true,
        status_code: 0,
        data: Some(json!({
            "verdict": verdict,
            "probes": censo,
            "vitality_event_id": event_id,
            "fractures_emitted": fractures,
        })),
        error: None,
        execution_report: Some(json!({
            "process_name": "system-vitality-probe",
            "phases": [{
                "phase_name": "Sondas",
                "status": "executed",
                "handler": "system-vitality-probe-core",
            }],
        })),
        exit_code: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    fn write_cumulo_profiles(repo: &Path) {
        std::fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        std::fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"compiled_capsules":{"native_root":"SddIA/target","profiles":["release","debug"]}}"#,
        )
        .unwrap();
    }

    fn touch_qa(path: &std::path::PathBuf, when: SystemTime) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, b"\x7fELF").unwrap();
        let file = std::fs::File::options().write(true).open(path).unwrap();
        file.set_modified(when).unwrap();
    }

    /// T2a: ambos perfiles; debug más nuevo → release/sddia-qa.
    #[test]
    fn qa_bin_prefers_release_over_newer_debug() {
        let dir = tempfile::TempDir::new().unwrap();
        let repo = dir.path();
        write_cumulo_profiles(repo);
        let now = SystemTime::now();
        touch_qa(
            &repo.join("SddIA/target/release/sddia-qa"),
            now - Duration::from_secs(90),
        );
        touch_qa(&repo.join("SddIA/target/debug/sddia-qa"), now);
        let got = qa_bin(repo);
        assert!(got.ends_with("release/sddia-qa"), "{got:?}");
    }

    /// T2b: solo debug → fallback debug.
    #[test]
    fn qa_bin_falls_back_to_debug() {
        let dir = tempfile::TempDir::new().unwrap();
        let repo = dir.path();
        write_cumulo_profiles(repo);
        touch_qa(&repo.join("SddIA/target/debug/sddia-qa"), SystemTime::now());
        let got = qa_bin(repo);
        assert!(got.ends_with("debug/sddia-qa"), "{got:?}");
    }

    #[test]
    fn cerbero_red_when_execution_contexts_missing() {
        let dir = tempfile::TempDir::new().unwrap();
        let r = probe_cerbero_config(dir.path());
        assert!(!r.ok);
        assert!(r.cause.contains("execution-contexts.md"), "{}", r.cause);
    }

    #[test]
    fn cerbero_green_with_frontmatter() {
        let dir = tempfile::TempDir::new().unwrap();
        let repo = dir.path();
        std::fs::create_dir_all(repo.join("SddIA/norms")).unwrap();
        std::fs::write(
            repo.join("SddIA/norms/execution-contexts.md"),
            "---\nname: execution-contexts\n---\n# x\n",
        )
        .unwrap();
        let r = probe_cerbero_config(repo);
        assert!(r.ok, "{}", r.cause);
    }

    #[test]
    fn bus_topology_green_without_fractal_directories() {
        let dir = tempfile::TempDir::new().unwrap();
        let repo = dir.path();
        std::fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        for name in [
            "event-domain-subscriptions.json",
            "event-telemetry-subscriptions.json",
            "event-orchestration-subscriptions.json",
        ] {
            std::fs::write(repo.join("SddIA/core").join(name), "{}\n").unwrap();
        }
        std::fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{
  "event_bus": ".SddIA/runtime/eda-store.redb",
  "eda_bus": {
    "store": ".SddIA/runtime/eda-store.redb",
    "events": "events",
    "subscriptions": "SddIA/core/event-domain-subscriptions.json"
  },
  "eda_fractal": {
    "store": ".SddIA/runtime/eda-store.redb",
    "events": "events",
    "telemetry_subscriptions": "SddIA/core/event-telemetry-subscriptions.json",
    "orchestration_subscriptions": "SddIA/core/event-orchestration-subscriptions.json",
    "domain_subscriptions": "SddIA/core/event-domain-subscriptions.json"
  }
}
"#,
        )
        .unwrap();
        std::fs::create_dir_all(repo.join(".SddIA/runtime")).unwrap();
        let _redb = crate::engine::eda_port::test_lab::redb_eda_for(repo);
        let r = probe_bus_topology(repo);
        assert!(r.ok, "{}", r.cause);
        assert!(!repo.join("lab-bus/telemetry").exists());
        assert!(!repo.join("lab-bus/domain").exists());
        let db = sddia_event_manager_host::resolved_redb_path(repo).unwrap();
        assert!(db.is_file(), "store Redb ausente tras seed");
    }

    /// REDB-CA4: modo redb — emisiones de vitalidad/fractura no crean JSON en `lab-bus/`.
    #[test]
    fn redb_ca4_vitality_and_fracture_go_to_store() {
        let dir = tempfile::TempDir::new().unwrap();
        let repo = dir.path();
        std::fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        std::fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{"eda_bus":{"store":".SddIA/runtime/eda-store.redb","pending":"lab-bus/pending"}}"#,
        )
        .unwrap();
        std::fs::create_dir_all(repo.join(".SddIA/runtime")).unwrap();
        let _redb = crate::engine::eda_port::test_lab::redb_eda_for(repo);
        let probes = vec![ProbeResult {
            id: "cerbero.config",
            ok: false,
            cause: "test rojo".into(),
        }];
        let event_id = emit_vitality_event(repo, &probes, "degraded").expect("vitality");
        let seal = emit_probe_fracture(repo, &probes[0]).expect("fracture");
        assert!(!repo.join("lab-bus/telemetry").exists());
        assert!(!repo.join("lab-bus/pending").exists());
        assert!(!repo.join("lab-bus/domain").exists());
        crate::engine::eda_port::clear_port();
        let tele_syn = repo
            .join("lab-bus/telemetry")
            .join(format!("{event_id}.json"));
        assert!(
            crate::engine::eda_port::load_dispatched(repo, &event_id, &tele_syn)
                .expect("tele load")
                .is_some(),
            "vitality en telemetry"
        );
        let fracture_id = seal.get("event_id").and_then(|v| v.as_str()).unwrap();
        let domain_syn = repo
            .join("lab-bus/domain")
            .join(format!("{fracture_id}.json"));
        assert!(
            crate::engine::eda_port::load_dispatched(repo, fracture_id, &domain_syn)
                .expect("domain load")
                .is_some(),
            "fracture en domain"
        );
    }

    /// REDB-CA5: Locked → ok sin fractura de topología.
    #[test]
    fn redb_ca5_locked_store_is_green_topology() {
        let dir = tempfile::TempDir::new().unwrap();
        let repo = dir.path();
        std::fs::create_dir_all(repo.join("SddIA/core")).unwrap();
        for name in [
            "event-domain-subscriptions.json",
            "event-telemetry-subscriptions.json",
            "event-orchestration-subscriptions.json",
        ] {
            std::fs::write(repo.join("SddIA/core").join(name), "{}\n").unwrap();
        }
        std::fs::write(
            repo.join("SddIA/core/cumulo.paths.json"),
            r#"{
  "eda_bus": {
    "store": ".SddIA/runtime/eda-store.redb",
    "subscriptions": "SddIA/core/event-domain-subscriptions.json"
  },
  "eda_fractal": {
    "telemetry_subscriptions": "SddIA/core/event-telemetry-subscriptions.json",
    "orchestration_subscriptions": "SddIA/core/event-orchestration-subscriptions.json",
    "domain_subscriptions": "SddIA/core/event-domain-subscriptions.json"
  }
}
"#,
        )
        .unwrap();
        std::fs::create_dir_all(repo.join(".SddIA/runtime")).unwrap();
        {
            let _redb = crate::engine::eda_port::test_lab::redb_eda_for(repo);
        }
        crate::engine::eda_port::clear_port();
        let db = sddia_event_manager_host::resolved_redb_path(repo).unwrap();
        assert!(db.is_file(), "store Redb ausente tras seed");
        let ready = db.with_extension("ready");
        let mut holder = std::process::Command::new("python3")
            .arg("-c")
            .arg(
                "import fcntl,os,sys,time\n\
                 fd=os.open(sys.argv[1], os.O_RDWR)\n\
                 fcntl.flock(fd, fcntl.LOCK_EX|fcntl.LOCK_NB)\n\
                 open(sys.argv[2],'w').close()\n\
                 time.sleep(8)\n",
            )
            .arg(&db)
            .arg(&ready)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("python3 flock");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !ready.is_file() {
            assert!(std::time::Instant::now() < deadline, "sin lock");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        std::env::set_var("SDDIA_EVENT_MANAGER_OPEN_BUDGET_MS", "200");
        let r = probe_bus_topology(repo);
        std::env::remove_var("SDDIA_EVENT_MANAGER_OPEN_BUDGET_MS");
        let _ = holder.kill();
        let _ = holder.wait();
        let _ = std::fs::remove_file(&ready);
        assert!(r.ok, "{}", r.cause);
        assert_eq!(r.cause, "store ocupado");
    }
}
