use crate::cli::CliRequest;
use sddia_io::read_capsule_json_from_args;
use serde_json::Value;
use std::fs;

pub fn resolve_payload(cli: &CliRequest, argv: &[String]) -> Result<Value, String> {
    if cli.inputs_file.is_some() && cli.inputs_raw.is_some() {
        return Err("--inputs y --inputs-file son mutuamente excluyentes".into());
    }
    if let Some(path) = &cli.inputs_file {
        let text = fs::read_to_string(path).map_err(|e| format!("--inputs-file {path}: {e}"))?;
        let text = text.trim_start_matches('\u{feff}');
        let v: Value = serde_json::from_str(text).map_err(|e| format!("JSON inválido: {e}"))?;
        return ensure_object(v);
    }
    if let Some(raw) = &cli.inputs_raw {
        let v: Value = serde_json::from_str(raw).map_err(|e| format!("JSON inválido: {e}"))?;
        return ensure_object(v);
    }
    let v = read_capsule_json_from_args(argv, true)?;
    ensure_object(v)
}

fn ensure_object(v: Value) -> Result<Value, String> {
    if v.is_object() {
        Ok(v)
    } else {
        Err("--inputs debe ser objeto JSON".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::parse_cli;
    use sddia_aduana::CapabilityKind;
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn argv(parts: &[&str]) -> Vec<String> {
        std::iter::once("sddia-invoke")
            .chain(parts.iter().copied())
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn inputs_file_object() {
        let mut f = NamedTempFile::new().unwrap();
        write!(f, r#"{{"a":1}}"#).unwrap();
        let path = f.path().to_string_lossy().to_string();
        let cli = CliRequest {
            kind: CapabilityKind::Tool,
            name: "t".into(),
            prefer_native: false,
            inputs_raw: None,
            inputs_file: Some(path),
        };
        let p = resolve_payload(&cli, &argv(&["--tool", "t"])).unwrap();
        assert_eq!(p["a"], 1);
    }

    #[test]
    fn reject_non_object() {
        let cli = CliRequest {
            kind: CapabilityKind::Tool,
            name: "t".into(),
            prefer_native: false,
            inputs_raw: Some("[]".into()),
            inputs_file: None,
        };
        assert!(resolve_payload(&cli, &argv(&[])).is_err());
    }

    #[test]
    fn inline_inputs_via_parser() {
        let a = argv(&["--skill", "s", "--inputs", r#"{"k":true}"#]);
        let cli = parse_cli(&a).unwrap();
        let p = resolve_payload(&cli, &a).unwrap();
        assert_eq!(p["k"], true);
    }
}