//! Resolución de inputs CLI para `--seal-capsules` (AUT-332).
//!
//! Paridad `--inputs` / `--inputs-file`, fail-closed de fichero y rechazo mutuo.

use serde_json::Value;
use std::fs;

const FLAG_INPUTS: &str = "--inputs";
const FLAG_INPUTS_FILE: &str = "--inputs-file";

fn flag_present(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn require_flag_value<'a>(args: &'a [String], flag: &str) -> Result<&'a str, String> {
    let idx = args
        .iter()
        .position(|a| a == flag)
        .ok_or_else(|| format!("{flag} requiere valor"))?;
    args.get(idx + 1)
        .map(|s| s.as_str())
        .ok_or_else(|| format!("{flag} requiere valor"))
}

/// Lee JSON de `--inputs-file` con el mismo algoritmo que `parse_args`:
/// `read_to_string`, strip BOM `U+FEFF`, `serde_json::from_str`.
/// Fail-closed si la ruta falta, es ilegible, el fichero está vacío o el JSON es inválido.
pub fn read_inputs_file(path: &str) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("--inputs-file {path}: {e}"))?;
    let text = text.trim_start_matches('\u{feff}');
    serde_json::from_str(text).map_err(|e| format!("JSON inválido: {e}"))
}

/// Resuelve el `Value` de `--seal-capsules` a partir de `args` (hermético para `--lib`).
///
/// 1. Detecta `--inputs` y `--inputs-file` (tokens exactos).
/// 2. Ambos presentes → error mutuo, sin I/O de sellado.
/// 3. Sólo `--inputs-file` → exige valor y lee el fichero.
/// 4. Sólo `--inputs` → exige valor y parsea el token JSON.
/// 5. Ninguno → fallback cápsula (`read_capsule_json_from_args`).
pub fn resolve_seal_capsule_inputs(args: &[String]) -> Result<Value, String> {
    let has_inputs = flag_present(args, FLAG_INPUTS);
    let has_inputs_file = flag_present(args, FLAG_INPUTS_FILE);

    if has_inputs && has_inputs_file {
        return Err(
            "--inputs y --inputs-file son mutuamente excluyentes en --seal-capsules".into(),
        );
    }

    if has_inputs_file {
        let path = require_flag_value(args, FLAG_INPUTS_FILE)?;
        return read_inputs_file(path);
    }

    if has_inputs {
        let raw = require_flag_value(args, FLAG_INPUTS)?;
        return serde_json::from_str(raw).map_err(|e| format!("JSON inválido: {e}"));
    }

    sddia_io::read_capsule_json_from_args(args, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;
    use tempfile::TempDir;

    const PAYLOAD: &str = r#"{"dry_run":true,"names":["x"]}"#;

    fn argv(parts: &[&str]) -> Vec<String> {
        std::iter::once("execute-process")
            .chain(parts.iter().copied())
            .map(str::to_string)
            .collect()
    }

    fn expected_payload() -> Value {
        json!({"dry_run": true, "names": ["x"]})
    }

    #[test]
    fn aut332_seal_inputs_from_inputs_flag() {
        let args = argv(&["--seal-capsules", "--inputs", PAYLOAD]);
        let v = resolve_seal_capsule_inputs(&args).expect("--inputs debe parsear");
        assert_eq!(v, expected_payload());
    }

    #[test]
    fn aut332_seal_inputs_from_inputs_file() {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("inputs.json");
        fs::write(&path, PAYLOAD).unwrap();
        let path_s = path.to_str().unwrap();
        let from_file = resolve_seal_capsule_inputs(&argv(&[
            "--seal-capsules",
            "--inputs-file",
            path_s,
        ]))
        .expect("--inputs-file debe cargar el JSON");
        let from_flag =
            resolve_seal_capsule_inputs(&argv(&["--seal-capsules", "--inputs", PAYLOAD]))
                .expect("--inputs de control");
        assert_eq!(from_file, from_flag);
        assert_eq!(from_file, expected_payload());
    }

    #[test]
    fn aut332_seal_inputs_file_missing_fail_closed() {
        let missing = "/no/existe/aut332-missing-inputs.json";
        let err = resolve_seal_capsule_inputs(&argv(&[
            "--seal-capsules",
            "--inputs-file",
            missing,
        ]))
        .expect_err("ruta ausente debe fallar");
        assert!(
            err.contains("--inputs-file"),
            "mensaje debe nombrar --inputs-file: {err}"
        );
        assert!(err.contains(missing), "mensaje debe incluir la ruta: {err}");
    }

    #[test]
    fn aut332_seal_inputs_file_invalid_json_fail_closed() {
        let tmp = TempDir::new().unwrap();
        let invalid = tmp.path().join("invalid.json");
        fs::write(&invalid, "not-json").unwrap();
        let err = resolve_seal_capsule_inputs(&argv(&[
            "--seal-capsules",
            "--inputs-file",
            invalid.to_str().unwrap(),
        ]))
        .expect_err("JSON inválido debe fallar");
        assert!(
            err.contains("JSON inválido"),
            "esperado JSON inválido: {err}"
        );

        let empty = tmp.path().join("empty.json");
        fs::write(&empty, "").unwrap();
        let err_empty = resolve_seal_capsule_inputs(&argv(&[
            "--seal-capsules",
            "--inputs-file",
            empty.to_str().unwrap(),
        ]))
        .expect_err("fichero vacío debe fallar");
        assert!(
            err_empty.contains("JSON inválido"),
            "vacío debe ser JSON inválido: {err_empty}"
        );
    }

    #[test]
    fn aut332_seal_inputs_file_unreadable_fail_closed() {
        let tmp = TempDir::new().unwrap();
        let dir_path = tmp.path().to_str().unwrap();
        let err = resolve_seal_capsule_inputs(&argv(&[
            "--seal-capsules",
            "--inputs-file",
            dir_path,
        ]))
        .expect_err("directorio debe fallar I/O");
        assert!(
            err.contains("--inputs-file"),
            "mensaje debe nombrar --inputs-file: {err}"
        );
        assert!(
            err.contains(dir_path),
            "mensaje debe incluir la ruta: {err}"
        );
    }

    #[test]
    fn aut332_seal_inputs_both_flags_rejected() {
        let missing = "/no/existe/aut332-both-flags.json";
        let err = resolve_seal_capsule_inputs(&argv(&[
            "--seal-capsules",
            "--inputs",
            "{}",
            "--inputs-file",
            missing,
        ]))
        .expect_err("ambos flags deben rechazarse");
        assert!(
            err.contains("--inputs") && err.contains("--inputs-file"),
            "mensaje mutuo debe nombrar ambos flags: {err}"
        );
        assert!(
            err.contains("mutuamente excluyentes"),
            "mensaje mutuo estable: {err}"
        );
    }

    #[test]
    fn aut332_seal_inputs_flag_requires_value() {
        let err_inputs = resolve_seal_capsule_inputs(&argv(&["--seal-capsules", "--inputs"]))
            .expect_err("--inputs sin valor");
        assert!(
            err_inputs.contains("requiere valor"),
            "--inputs: {err_inputs}"
        );
        assert!(err_inputs.contains("--inputs"), "{err_inputs}");

        let err_file = resolve_seal_capsule_inputs(&argv(&["--seal-capsules", "--inputs-file"]))
            .expect_err("--inputs-file sin valor");
        assert!(
            err_file.contains("requiere valor"),
            "--inputs-file: {err_file}"
        );
        assert!(err_file.contains("--inputs-file"), "{err_file}");
    }

    #[test]
    fn aut332_seal_inputs_file_strips_utf8_bom() {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("bom.json");
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(PAYLOAD.as_bytes());
        fs::write(&path, bytes).unwrap();
        let v = resolve_seal_capsule_inputs(&argv(&[
            "--seal-capsules",
            "--inputs-file",
            path.to_str().unwrap(),
        ]))
        .expect("BOM UTF-8 debe striparse");
        assert_eq!(v, expected_payload());
    }
}
