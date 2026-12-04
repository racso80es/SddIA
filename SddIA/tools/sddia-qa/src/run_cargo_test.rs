//! AUT-166: vía gobernada `sddia-qa run-cargo-test` (cargo acotado; Cerbero no abre `cargo`).

use serde_json::json;
use std::path::Path;
use std::process::Command;

const DENIED_FLAGS: &[&str] = &[
    "--manifest-path",
    "--target-dir",
    "--config",
    "--config-value",
    "-Z",
    "--out-dir",
    "--message-format",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CargoTestArgs {
    pub package: Option<String>,
    pub lib_only: bool,
    pub exact: bool,
    pub filters: Vec<String>,
    pub cargo_passthrough: Vec<String>,
}

pub fn parse_run_cargo_test_args(args: &[String]) -> Result<CargoTestArgs, String> {
    let mut out = CargoTestArgs {
        package: None,
        lib_only: false,
        exact: false,
        filters: Vec::new(),
        cargo_passthrough: Vec::new(),
    };
    let mut i = 0usize;
    // Optional leading `--` separates sddia-qa from subcommand args (clap-style).
    if args.first().map(String::as_str) == Some("--") {
        i = 1;
    }
    let mut after_double_dash = false;
    while i < args.len() {
        let a = args[i].as_str();
        if after_double_dash {
            validate_passthrough(a)?;
            out.cargo_passthrough.push(a.to_string());
            i += 1;
            continue;
        }
        if a == "--" {
            after_double_dash = true;
            i += 1;
            continue;
        }
        if DENIED_FLAGS.iter().any(|d| a == *d || a.starts_with(&format!("{d}="))) {
            return Err(format!("run-cargo-test: flag denegado: {a}"));
        }
        if a == "-p" || a == "--package" {
            let pkg = args
                .get(i + 1)
                .map(|s| s.as_str())
                .ok_or_else(|| "run-cargo-test: -p requiere crate".to_string())?;
            validate_package(pkg)?;
            out.package = Some(pkg.to_string());
            i += 2;
            continue;
        }
        if let Some(pkg) = a.strip_prefix("-p=") {
            validate_package(pkg)?;
            out.package = Some(pkg.to_string());
            i += 1;
            continue;
        }
        if let Some(pkg) = a.strip_prefix("--package=") {
            validate_package(pkg)?;
            out.package = Some(pkg.to_string());
            i += 1;
            continue;
        }
        if a == "--lib" {
            out.lib_only = true;
            i += 1;
            continue;
        }
        if a == "--exact" {
            out.exact = true;
            i += 1;
            continue;
        }
        if a.starts_with('-') {
            return Err(format!("run-cargo-test: flag no permitido: {a}"));
        }
        validate_filter(a)?;
        out.filters.push(a.to_string());
        i += 1;
    }
    Ok(out)
}

fn validate_package(pkg: &str) -> Result<(), String> {
    if pkg.is_empty()
        || pkg.contains('/')
        || pkg.contains('\\')
        || pkg.contains(' ')
        || pkg.contains('\0')
    {
        return Err(format!("run-cargo-test: package inválido: {pkg}"));
    }
    if !pkg
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(format!("run-cargo-test: package inválido: {pkg}"));
    }
    Ok(())
}

fn validate_filter(f: &str) -> Result<(), String> {
    if f.contains('\0') || f.contains(' ') || f.contains(';') || f.contains('|') || f.contains('&')
    {
        return Err(format!("run-cargo-test: filter inválido: {f}"));
    }
    Ok(())
}

fn validate_passthrough(a: &str) -> Result<(), String> {
    if a.starts_with("--test-threads=") || a == "--nocapture" || a == "--quiet" {
        return Ok(());
    }
    if a == "--test-threads" {
        return Ok(());
    }
    if a.chars().all(|c| c.is_ascii_digit()) {
        return Ok(());
    }
    Err(format!("run-cargo-test: passthrough denegado: {a}"))
}

pub fn build_cargo_argv(parsed: &CargoTestArgs) -> Vec<String> {
    let mut argv = vec!["test".to_string()];
    if let Some(pkg) = &parsed.package {
        argv.push("-p".into());
        argv.push(pkg.clone());
    }
    if parsed.lib_only {
        argv.push("--lib".into());
    }
    for f in &parsed.filters {
        argv.push(f.clone());
    }
    if parsed.exact {
        argv.push("--exact".into());
    }
    if !parsed.cargo_passthrough.is_empty() {
        argv.push("--".into());
        argv.extend(parsed.cargo_passthrough.iter().cloned());
    }
    argv
}

/// Ejecuta `cargo test` acotado desde la raíz del repo SddIA.
pub fn run(repo: &Path, args: &[String]) -> i32 {
    let json_out = args.iter().any(|a| a == "--json");
    let filtered: Vec<String> = args.iter().filter(|a| a.as_str() != "--json").cloned().collect();
    let parsed = match parse_run_cargo_test_args(&filtered) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    let argv = build_cargo_argv(&parsed);
    let cargo_ws = repo.join("SddIA");
    if !cargo_ws.join("Cargo.toml").is_file() {
        eprintln!("run-cargo-test: workspace Cargo.toml ausente en {}", cargo_ws.display());
        return 1;
    }
    let output = match Command::new("cargo")
        .args(&argv)
        .current_dir(&cargo_ws)
        .output()
    {
        Ok(o) => o,
        Err(e) => {
            eprintln!("run-cargo-test: spawn cargo: {e}");
            return 1;
        }
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let code = output.status.code().unwrap_or(1);
    if json_out {
        let report = json!({
            "ok": code == 0,
            "exit_code": code,
            "argv": argv,
            "stdout_tail": tail(&stdout, 4000),
            "stderr_tail": tail(&stderr, 4000),
        });
        println!("{}", serde_json::to_string(&report).unwrap_or_else(|_| "{}".into()));
    } else {
        print!("{stdout}");
        eprint!("{stderr}");
    }
    code
}

fn tail(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        s[s.len() - max..].to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_package_lib_filter() {
        let args = vec![
            "-p".into(),
            "execute-process".into(),
            "--lib".into(),
            "forge_already_present".into(),
        ];
        let p = parse_run_cargo_test_args(&args).unwrap();
        assert_eq!(p.package.as_deref(), Some("execute-process"));
        assert!(p.lib_only);
        assert_eq!(p.filters, vec!["forge_already_present".to_string()]);
        let argv = build_cargo_argv(&p);
        assert_eq!(
            argv,
            vec![
                "test".to_string(),
                "-p".into(),
                "execute-process".into(),
                "--lib".into(),
                "forge_already_present".into(),
            ]
        );
    }

    #[test]
    fn accepts_leading_double_dash_separator() {
        let args = vec![
            "--".into(),
            "-p".into(),
            "execute-process".into(),
            "--lib".into(),
        ];
        let p = parse_run_cargo_test_args(&args).unwrap();
        assert_eq!(p.package.as_deref(), Some("execute-process"));
        assert!(p.lib_only);
        assert!(p.cargo_passthrough.is_empty());
    }

    #[test]
    fn denies_manifest_path() {
        let args = vec!["--manifest-path".into(), "/tmp/evil/Cargo.toml".into()];
        let err = parse_run_cargo_test_args(&args).unwrap_err();
        assert!(err.contains("denegado"));
    }

    #[test]
    fn denies_shellish_package() {
        assert!(parse_run_cargo_test_args(&["-p".into(), "../evil".into()]).is_err());
    }

    #[test]
    fn allows_test_threads_passthrough() {
        let args = vec![
            "-p".into(),
            "sddia-qa".into(),
            "--".into(),
            "--test-threads=1".into(),
        ];
        let p = parse_run_cargo_test_args(&args).unwrap();
        assert_eq!(p.cargo_passthrough, vec!["--test-threads=1".to_string()]);
    }
}
