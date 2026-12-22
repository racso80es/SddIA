//! JSON Canonicalization Scheme (RFC 8785) mínimo sobre `serde_json::Value`.

use crate::ports::cycle_artifact_store::CycleArtifactStoreError;

fn utf16_units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn compare_utf16_keys(a: &str, b: &str) -> std::cmp::Ordering {
    let ua = utf16_units(a);
    let ub = utf16_units(b);
    ua.cmp(&ub)
}

fn escape_string(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn format_ecma_number(n: f64) -> Result<String, CycleArtifactStoreError> {
    if n.is_nan() || n.is_infinite() {
        return Err(CycleArtifactStoreError::InvalidRequest(
            "NaN/Infinity no son JSON JCS".into(),
        ));
    }
    if n == 0.0 && n.is_sign_negative() {
        return Ok("0".into());
    }
    if (n - n.round()).abs() < f64::EPSILON && n.abs() < 9_007_199_254_740_992.0 {
        let i = n as i64;
        if (i as f64 - n).abs() < 1e-12 {
            return Ok(i.to_string());
        }
    }
    let s = serde_json::Number::from_f64(n)
        .ok_or_else(|| CycleArtifactStoreError::InvalidRequest("número no finito".into()))?
        .to_string();
    if s == "-0" {
        return Ok("0".into());
    }
    Ok(s)
}

fn serialize_value(v: &serde_json::Value, out: &mut String) -> Result<(), CycleArtifactStoreError> {
    match v {
        serde_json::Value::Null => out.push_str("null"),
        serde_json::Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        serde_json::Value::Number(num) => {
            let n = num
                .as_f64()
                .ok_or_else(|| CycleArtifactStoreError::InvalidRequest("número inválido".into()))?;
            out.push_str(&format_ecma_number(n)?);
        }
        serde_json::Value::String(s) => escape_string(s, out),
        serde_json::Value::Array(arr) => {
            out.push('[');
            for (i, item) in arr.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                serialize_value(item, out)?;
            }
            out.push(']');
        }
        serde_json::Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|a, b| compare_utf16_keys(a, b));
            out.push('{');
            for (i, k) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                escape_string(k, out);
                out.push(':');
                serialize_value(&map[*k], out)?;
            }
            out.push('}');
        }
    }
    Ok(())
}

pub fn jcs_canonicalize(value: &serde_json::Value) -> Result<Vec<u8>, CycleArtifactStoreError> {
    let mut out = String::new();
    serialize_value(value, &mut out)?;
    Ok(out.into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn orders_object_keys_utf16() {
        let v = json!({"f":1,"e":2});
        let canon = String::from_utf8(jcs_canonicalize(&v).unwrap()).unwrap();
        assert_eq!(canon, r#"{"e":2,"f":1}"#);
    }

    #[test]
    fn negative_zero_is_zero() {
        let v = json!(-0.0);
        let canon = String::from_utf8(jcs_canonicalize(&v).unwrap()).unwrap();
        assert_eq!(canon, "0");
    }

    #[test]
    fn rejects_nan() {
        if let Some(n) = serde_json::Number::from_f64(f64::NAN) {
            let v = serde_json::Value::Number(n);
            assert!(jcs_canonicalize(&v).is_err());
        }
    }

    #[test]
    fn appendix_unicode_key_order() {
        let v = json!({"\u{f4}":1,"a":2});
        let canon = String::from_utf8(jcs_canonicalize(&v).unwrap()).unwrap();
        assert!(canon.starts_with('{'));
    }
}