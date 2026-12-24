use std::process::Command;

fn bin() -> std::path::PathBuf {
    std::env::var("CARGO_BIN_EXE_sddia-invoke")
        .map(std::path::PathBuf::from)
        .expect("CARGO_BIN_EXE_sddia-invoke")
}

#[test]
fn contract_rejects_unknown_flag() {
    let out = Command::new(bin())
        .args(["--skill", "x", "--inputs", "{}", "--forge"])
        .output()
        .expect("spawn");
    assert!(!out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"success\":false"));
}

#[test]
fn contract_rejects_dual_kinds() {
    let out = Command::new(bin())
        .args(["--skill", "a", "--tool", "b", "--inputs", "{}"])
        .output()
        .expect("spawn");
    assert!(!out.status.success());
}