//! AUT-183 Laudo Opción A: vacunas herméticas invocables vía `cargo test --lib sddia_run_wrapper`.
//! Ejecuta lógica de `sddia_shell_lib.sh` y `sddia-run.sh` con `bash` en fixtures sintéticos.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

fn workspace_repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("workspace repo root")
}

fn bash_run(repo_root: &Path, script: &str, extra_env: &[(&str, &str)]) -> (i32, String, String) {
    let mut cmd = Command::new("bash");
    cmd.arg("-c").arg(script).current_dir(repo_root);
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("bash spawn");
    let code = out.status.code().unwrap_or(-1);
    (
        code,
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn source_lib(repo_root: &Path) -> String {
    format!(
        "source \"{}/SddIA/scripts/common/sddia_shell_lib.sh\"",
        repo_root.display()
    )
}

fn fixture_elves(tmp: &TempDir) -> PathBuf {
    let repo = tmp.path().join("repo");
    let debug = repo.join("SddIA/target/debug");
    let release = repo.join("SddIA/target/release");
    std::fs::create_dir_all(&debug).expect("debug dir");
    std::fs::create_dir_all(&release).expect("release dir");
    for p in [&debug, &release] {
        let bin = p.join("execute-process");
        std::fs::copy("/bin/true", &bin).expect("copy true");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    Command::new("touch")
        .args(["-d", "2020-01-01 00:00:00"])
        .arg(release.join("execute-process"))
        .status()
        .ok();
    Command::new("touch")
        .args(["-d", "2024-01-01 00:00:00"])
        .arg(debug.join("execute-process"))
        .status()
        .ok();
    repo
}

#[test]
fn sddia_run_wrapper_t1_discard_foreign_and_broken_pin_dir() {
    let ws = workspace_repo_root();
    let tmp = TempDir::new().expect("tmpdir");
    let synthetic = fixture_elves(&tmp);
    let foreign = tmp.path().join("foreign");
    std::fs::create_dir_all(&foreign).unwrap();
    let foreign_bin = foreign.join("execute-process");
    std::fs::copy("/bin/true", &foreign_bin).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&foreign_bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    let script_foreign = format!(
        r#"
set -euo pipefail
{lib}
export SDDIA_EXECUTE_PROCESS_BIN="{foreign_bin}"
_sddia_discard_foreign_orchestrator_pin "{syn}"
[[ -z "${{SDDIA_EXECUTE_PROCESS_BIN:-}}" ]] || {{ echo "pin still set"; exit 1; }}
echo OK_T1_FOREIGN
"#,
        lib = source_lib(&ws),
        foreign_bin = foreign_bin.display(),
        syn = synthetic.display(),
    );
    let (code, stdout, stderr) = bash_run(&ws, &script_foreign, &[]);
    assert_eq!(code, 0, "stderr={stderr}");
    assert!(stdout.contains("OK_T1_FOREIGN"), "stdout={stdout}");

    let script_broken = format!(
        r#"
set -euo pipefail
{lib}
export SDDIA_EXECUTE_PROCESS_BIN="{syn}/no-such-pin-dir/execute-process"
_sddia_discard_foreign_orchestrator_pin "{syn}"
[[ -z "${{SDDIA_EXECUTE_PROCESS_BIN:-}}" ]] || {{ echo "broken pin survived"; exit 1; }}
echo OK_T1_BROKEN_PIN_DIR
"#,
        lib = source_lib(&ws),
        syn = synthetic.display(),
    );
    let (code2, stdout2, stderr2) = bash_run(&ws, &script_broken, &[]);
    assert_eq!(code2, 0, "stderr={stderr2}");
    assert!(stdout2.contains("OK_T1_BROKEN_PIN_DIR"), "stdout={stdout2}");
}

#[test]
fn sddia_run_wrapper_t2_prefer_release_when_stale_gate_off() {
    let ws = workspace_repo_root();
    let tmp = TempDir::new().expect("tmpdir");
    let synthetic = fixture_elves(&tmp);
    let release = synthetic.join("SddIA/target/release/execute-process");
    let script = format!(
        r#"
set -euo pipefail
{lib}
unset SDDIA_EXECUTE_PROCESS_BIN || true
SDDIA_ALLOW_STALE_RUNTIME=0 _sddia_resolve_orchestrator "{syn}" || exit 1
[[ "$SDDIA_EXECUTE_PROCESS_BIN" == "{release}" ]] || {{ echo "got=$SDDIA_EXECUTE_PROCESS_BIN"; exit 1; }}
echo OK_T2
"#,
        lib = source_lib(&ws),
        syn = synthetic.display(),
        release = release.display(),
    );
    let (code, stdout, stderr) = bash_run(&ws, &script, &[("SDDIA_ALLOW_STALE_RUNTIME", "0")]);
    assert_eq!(code, 0, "stderr={stderr} stdout={stdout}");
    assert!(stdout.contains("OK_T2"));
}

#[test]
fn sddia_run_wrapper_t3_prefer_debug_when_allow_stale() {
    let ws = workspace_repo_root();
    let tmp = TempDir::new().expect("tmpdir");
    let synthetic = fixture_elves(&tmp);
    let debug = synthetic.join("SddIA/target/debug/execute-process");
    let script = format!(
        r#"
set -euo pipefail
{lib}
unset SDDIA_EXECUTE_PROCESS_BIN || true
SDDIA_ALLOW_STALE_RUNTIME=1 _sddia_resolve_orchestrator "{syn}" || exit 1
[[ "$SDDIA_EXECUTE_PROCESS_BIN" == "{debug}" ]] || {{ echo "got=$SDDIA_EXECUTE_PROCESS_BIN"; exit 1; }}
echo OK_T3
"#,
        lib = source_lib(&ws),
        syn = synthetic.display(),
        debug = debug.display(),
    );
    let (code, stdout, stderr) = bash_run(&ws, &script, &[("SDDIA_ALLOW_STALE_RUNTIME", "1")]);
    assert_eq!(code, 0, "stderr={stderr} stdout={stdout}");
    assert!(stdout.contains("OK_T3"));
}

#[test]
fn sddia_run_wrapper_t4_wrapper_accept_pr_json_validation_not_enoent() {
    let ws = workspace_repo_root();
    let tmp = TempDir::new().expect("tmpdir");
    let inputs = tmp.path().join("inputs.json");
    let mut f = std::fs::File::create(&inputs).expect("inputs");
    writeln!(f, "{{}}").unwrap();

    let script = format!(
        r#"
set -euo pipefail
cd "{ws}"
out="$(SDDIA_ALLOW_STALE_RUNTIME=0 ./sddia-run.sh --process accept-pr --foreground --inputs-file "{inputs}" 2>&1)" || true
printf '%s' "$out" | grep -q 'os error 2' && {{ echo "enoent leak: $out"; exit 1; }}
printf '%s' "$out" | grep -q 'INPUT_VALIDATION' || {{ echo "missing validation: $out"; exit 1; }}
printf '%s' "$out" | grep -q 'source_branch' || {{ echo "missing source_branch: $out"; exit 1; }}
echo OK_T4_WRAPPER
"#,
        ws = ws.display(),
        inputs = inputs.display(),
    );
    let (code, stdout, stderr) = bash_run(&ws, &script, &[("SDDIA_ALLOW_STALE_RUNTIME", "0")]);
    assert_eq!(code, 0, "stderr={stderr} stdout={stdout}");
    assert!(stdout.contains("OK_T4_WRAPPER"));
}

#[test]
fn sddia_run_wrapper_runs_qa_shell_vacuna_in_isolation() {
    let ws = workspace_repo_root();
    let script_path = ws.join("SddIA/scripts/qa/test-sddia-run-orchestrator-resolve.sh");
    assert!(
        script_path.is_file(),
        "missing {}",
        script_path.display()
    );
    let (code, stdout, stderr) = bash_run(
        &ws,
        &format!("bash \"{}\"", script_path.display()),
        &[("SDDIA_ALLOW_STALE_RUNTIME", "0")],
    );
    assert_eq!(code, 0, "stderr={stderr} stdout={stdout}");
    assert!(stdout.contains("OK sddia-run-orchestrator-resolve"));
}

fn copy_elf(src: &str, dest: &Path) {
    std::fs::copy(src, dest).expect("copy elf");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dest, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn fixture_invoke_elves(tmp: &TempDir) -> PathBuf {
    let repo = tmp.path().join("repo");
    let debug = repo.join("SddIA/target/debug");
    let release = repo.join("SddIA/target/release");
    std::fs::create_dir_all(&debug).expect("debug dir");
    std::fs::create_dir_all(&release).expect("release dir");
    for p in [&debug, &release] {
        copy_elf("/bin/true", &p.join("sddia-invoke"));
        copy_elf("/bin/true", &p.join("execute-process"));
    }
    Command::new("touch")
        .args(["-d", "2020-01-01 00:00:00"])
        .arg(release.join("sddia-invoke"))
        .status()
        .ok();
    Command::new("touch")
        .args(["-d", "2024-01-01 00:00:00"])
        .arg(debug.join("sddia-invoke"))
        .status()
        .ok();
    repo
}

fn install_wrapper_fixture(ws: &Path, repo: &Path) {
    let scripts = repo.join("SddIA/scripts/common");
    std::fs::create_dir_all(&scripts).expect("scripts");
    std::fs::copy(
        ws.join("SddIA/scripts/common/sddia_shell_lib.sh"),
        scripts.join("sddia_shell_lib.sh"),
    )
    .expect("copy lib");
    std::fs::copy(ws.join("sddia-run.sh"), repo.join("sddia-run.sh")).expect("copy wrapper");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(
            repo.join("sddia-run.sh"),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }
}

#[test]
fn sddia_run_wrapper_invoke_prefer_release_when_stale_gate_off() {
    let ws = workspace_repo_root();
    let tmp = TempDir::new().expect("tmpdir");
    let synthetic = fixture_invoke_elves(&tmp);
    let release = synthetic.join("SddIA/target/release/sddia-invoke");
    let script = format!(
        r#"
set -euo pipefail
{lib}
unset SDDIA_INVOKE_BIN || true
SDDIA_ALLOW_STALE_RUNTIME=0 _sddia_resolve_invoke "{syn}" || exit 1
[[ "$SDDIA_INVOKE_BIN" == "{release}" ]] || {{ echo "got=$SDDIA_INVOKE_BIN"; exit 1; }}
echo OK_INVOKE_RELEASE
"#,
        lib = source_lib(&ws),
        syn = synthetic.display(),
        release = release.display(),
    );
    let (code, stdout, stderr) = bash_run(&ws, &script, &[("SDDIA_ALLOW_STALE_RUNTIME", "0")]);
    assert_eq!(code, 0, "stderr={stderr} stdout={stdout}");
    assert!(stdout.contains("OK_INVOKE_RELEASE"));
}

#[test]
fn sddia_run_wrapper_dispatches_capability_flags_to_invoke() {
    let ws = workspace_repo_root();
    let tmp = TempDir::new().expect("tmpdir");
    let repo = tmp.path().join("repo");
    let debug = repo.join("SddIA/target/debug");
    let release = repo.join("SddIA/target/release");
    std::fs::create_dir_all(&debug).unwrap();
    std::fs::create_dir_all(&release).unwrap();
    copy_elf("/bin/true", &release.join("execute-process"));
    copy_elf("/bin/true", &debug.join("execute-process"));
    copy_elf("/bin/echo", &release.join("sddia-invoke"));
    copy_elf("/bin/echo", &debug.join("sddia-invoke"));
    install_wrapper_fixture(&ws, &repo);

    for flag in ["--tool", "--skill", "--action", "--nft"] {
        let script = format!(
            r#"
set -euo pipefail
cd "{repo}"
unset SDDIA_EXECUTE_PROCESS_BIN SDDIA_INVOKE_BIN || true
out="$(SDDIA_ALLOW_STALE_RUNTIME=0 ./sddia-run.sh {flag} demo-cap)"
printf '%s' "$out" | grep -q -- '{flag} demo-cap' || {{ echo "dispatch miss flag={flag} out=$out"; exit 1; }}
echo OK_DISPATCH_{flag}
"#,
            repo = repo.display(),
            flag = flag,
        );
        let (code, stdout, stderr) = bash_run(&ws, &script, &[("SDDIA_ALLOW_STALE_RUNTIME", "0")]);
        assert_eq!(code, 0, "flag={flag} stderr={stderr} stdout={stdout}");
        assert!(stdout.contains(&format!("OK_DISPATCH_{flag}")));
    }
}

#[test]
fn sddia_run_wrapper_keeps_process_on_orchestrator() {
    let ws = workspace_repo_root();
    let tmp = TempDir::new().expect("tmpdir");
    let repo = tmp.path().join("repo");
    let debug = repo.join("SddIA/target/debug");
    let release = repo.join("SddIA/target/release");
    std::fs::create_dir_all(&debug).unwrap();
    std::fs::create_dir_all(&release).unwrap();
    copy_elf("/bin/echo", &release.join("execute-process"));
    copy_elf("/bin/echo", &debug.join("execute-process"));
    copy_elf("/bin/true", &release.join("sddia-invoke"));
    copy_elf("/bin/true", &debug.join("sddia-invoke"));
    install_wrapper_fixture(&ws, &repo);

    let script = format!(
        r#"
set -euo pipefail
cd "{repo}"
unset SDDIA_EXECUTE_PROCESS_BIN SDDIA_INVOKE_BIN || true
out="$(SDDIA_ALLOW_STALE_RUNTIME=0 ./sddia-run.sh --process accept-pr --inputs '{{}}')"
printf '%s' "$out" | grep -q -- '--process accept-pr' || {{ echo "process not on orchestrator: $out"; exit 1; }}
echo OK_PROCESS_ORCH
"#,
        repo = repo.display(),
    );
    let (code, stdout, stderr) = bash_run(&ws, &script, &[("SDDIA_ALLOW_STALE_RUNTIME", "0")]);
    assert_eq!(code, 0, "stderr={stderr} stdout={stdout}");
    assert!(stdout.contains("OK_PROCESS_ORCH"));
}

#[test]
fn sddia_run_wrapper_live_skill_flag_not_unknown_argument() {
    let ws = workspace_repo_root();
    let script = format!(
        r#"
set -euo pipefail
cd "{ws}"
out="$(SDDIA_ALLOW_STALE_RUNTIME=0 ./sddia-run.sh --skill 2>&1)" || true
printf '%s' "$out" | grep -q 'argumento desconocido: --skill' && {{ echo "skill still unknown: $out"; exit 1; }}
echo OK_LIVE_SKILL_ROUTED
"#,
        ws = ws.display(),
    );
    let (code, stdout, stderr) = bash_run(&ws, &script, &[("SDDIA_ALLOW_STALE_RUNTIME", "0")]);
    assert_eq!(code, 0, "stderr={stderr} stdout={stdout}");
    assert!(stdout.contains("OK_LIVE_SKILL_ROUTED"));
}

#[test]
fn execute_process_tool_flag_still_accepted_for_retrocompat() {
    let ws = workspace_repo_root();
    let script = format!(
        r#"
set -euo pipefail
cd "{ws}"
bin="SddIA/target/release/execute-process"
[[ -x "$bin" ]] || bin="SddIA/target/debug/execute-process"
out="$("$bin" --tool 2>&1)" || true
printf '%s' "$out" | grep -q 'argumento desconocido: --tool' && {{ echo "tool flag lost: $out"; exit 1; }}
printf '%s' "$out" | grep -q -- '--tool requiere valor' || {{ echo "unexpected tool error: $out"; exit 1; }}
echo OK_RETRO_TOOL
"#,
        ws = ws.display(),
    );
    let (code, stdout, stderr) = bash_run(&ws, &script, &[("SDDIA_ALLOW_STALE_RUNTIME", "0")]);
    assert_eq!(code, 0, "stderr={stderr} stdout={stdout}");
    assert!(stdout.contains("OK_RETRO_TOOL"));
}