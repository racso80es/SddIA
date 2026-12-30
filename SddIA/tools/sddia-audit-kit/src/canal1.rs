//! Canal 1 — invocación del binario sellado `sddia-qa`.

use serde_json::Value;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

pub const CANAL1_SUBCOMMANDS: [&str; 7] = [
    "runtime-concurrency-status",
    "repo-baseline-status",
    "capabilities-manifest",
    "verify-compiled-capsules",
    "verify-contracts-parity",
    "telemetry-rollup",
    "list-anomalies",
];

const CANAL1_TIMEOUT: Duration = Duration::from_secs(300);
const CUMULO_REL: &str = "SddIA/core/cumulo.paths.json";

pub enum Canal1Outcome {
    Ok {
        exit_code: i32,
        body: Value,
    },
    Gap(String),
}

pub trait Canal1Source: Send + Sync {
    fn run(&self, subcommand: &str, args: &[String]) -> Canal1Outcome;
}

pub struct SealedQaBinary {
    repo_root: PathBuf,
}

impl SealedQaBinary {
    pub fn new(repo_root: PathBuf) -> Self {
        Self { repo_root }
    }

    fn resolve_binary(&self) -> Result<PathBuf, String> {
        let cumulo = self.repo_root.join(CUMULO_REL);
        let raw = std::fs::read_to_string(&cumulo).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        let native = v
            .get("compiled_capsules")
            .and_then(|c| c.get("native_root"))
            .and_then(|n| n.as_str())
            .unwrap_or("SddIA/target");
        let profiles = v
            .get("compiled_capsules")
            .and_then(|c| c.get("profiles"))
            .and_then(|p| p.as_array());
        let list: Vec<String> = profiles
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_else(|| vec!["release".into(), "debug".into()]);
        for profile in list {
            let bin_rel = format!("{native}/{profile}/sddia-qa");
            let witness_rel = format!("{bin_rel}.sha256");
            let bin = self.repo_root.join(&bin_rel);
            let witness = self.repo_root.join(&witness_rel);
            if bin.is_file() && witness.is_file() {
                return Ok(bin);
            }
        }
        Err("binary_absent".into())
    }
}

impl Canal1Source for SealedQaBinary {
    fn run(&self, subcommand: &str, args: &[String]) -> Canal1Outcome {
        let bin = match self.resolve_binary() {
            Ok(p) => p,
            Err(_) => return Canal1Outcome::Gap("binary_absent".into()),
        };
        let witness = PathBuf::from(format!("{}.sha256", bin.display()));
        if !witness.is_file() {
            return Canal1Outcome::Gap("witness_absent".into());
        }
        let mut cmd = Command::new(&bin);
        cmd.arg(subcommand)
            .arg("--json")
            .args(args)
            .current_dir(&self.repo_root)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(_) => return Canal1Outcome::Gap("spawn_failed".into()),
        };
        let mut stdout = child.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = stdout.read_to_end(&mut buf);
            let _ = tx.send(buf);
        });
        let max_polls = CANAL1_TIMEOUT.as_millis() / 50;
        for _ in 0..max_polls {
            if let Ok(Some(st)) = child.try_wait() {
                let out = rx.recv_timeout(Duration::from_secs(1)).unwrap_or_default();
                let body: Value = match serde_json::from_slice(&out) {
                    Ok(v) => v,
                    Err(_) => return Canal1Outcome::Gap("non_json_stdout".into()),
                };
                let code = st.code().unwrap_or(1);
                return Canal1Outcome::Ok {
                    exit_code: code,
                    body,
                };
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = child.kill();
        return Canal1Outcome::Gap("timeout".into());
    }
}

pub fn resolve_repo_root() -> Option<PathBuf> {
    let mut dir = std::env::current_dir().ok()?;
    loop {
        if dir.join(CUMULO_REL).is_file() {
            return Some(dir);
        }
        if !dir.pop() {
            return None;
        }
    }
}

#[cfg(test)]
pub struct FakeCanal1 {
    pub calls: std::sync::atomic::AtomicUsize,
    pub gap_subs: Vec<String>,
}

#[cfg(test)]
impl Canal1Source for FakeCanal1 {
    fn run(&self, subcommand: &str, _args: &[String]) -> Canal1Outcome {
        use std::sync::atomic::Ordering;
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.gap_subs.iter().any(|s| s == subcommand) {
            return Canal1Outcome::Gap("test_gap".into());
        }
        Canal1Outcome::Ok {
            exit_code: 0,
            body: serde_json::json!({}),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sealed_qa_binary_absent_yields_gaps() {
        let base = std::env::temp_dir().join(format!(
            "sddia-audit-kit-canal1-{}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&base);
        let qa = SealedQaBinary::new(base.clone());
        for sub in CANAL1_SUBCOMMANDS {
            match qa.run(sub, &[]) {
                Canal1Outcome::Gap(r) => assert_eq!(r, "binary_absent"),
                _ => panic!("expected gap"),
            }
        }
        let _ = std::fs::remove_dir_all(base);
    }
}