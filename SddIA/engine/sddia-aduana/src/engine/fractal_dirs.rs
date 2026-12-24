//! Directorios fractales EDA desde Cúmulo (D-PATHS peaje).

use serde_json::Value;
use std::fs;
use std::path::Path;

pub fn load_fractal_dirs(repo: &Path) -> (String, String, String, String) {
    let defaults = (
        "telemetry".to_string(),
        "orchestration".to_string(),
        "domain".to_string(),
        "progress".to_string(),
    );
    let cfg_path = repo.join("SddIA/core/cumulo.paths.json");
    let Ok(text) = fs::read_to_string(&cfg_path) else {
        return defaults;
    };
    let Ok(cfg) = serde_json::from_str::<Value>(&text) else {
        return defaults;
    };
    let fractal = cfg.get("eda_fractal");
    let tele = fractal
        .and_then(|f| f.get("telemetry"))
        .and_then(|v| v.as_str())
        .unwrap_or(&defaults.0);
    let orch = fractal
        .and_then(|f| f.get("orchestration"))
        .and_then(|v| v.as_str())
        .unwrap_or(&defaults.1);
    let dom = fractal
        .and_then(|f| f.get("domain"))
        .and_then(|v| v.as_str())
        .unwrap_or(&defaults.2);
    let prog = fractal
        .and_then(|f| f.get("progress"))
        .and_then(|v| v.as_str())
        .unwrap_or(&defaults.3);
    (
        tele.trim().replace('\\', "/"),
        orch.trim().replace('\\', "/"),
        dom.trim().replace('\\', "/"),
        prog.trim().replace('\\', "/"),
    )
}