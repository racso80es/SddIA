//! Normalización compartida Pareto / clúster (AUT-260).
//! Unclassified se reclasifica con `map_friction_code` antes de agrupar.

use sddia_io::{map_friction_code, FrictionCodeDto, FrictionCodeEntryDto};

pub(crate) fn normalize_friction_entry(f: &FrictionCodeEntryDto) -> FrictionCodeEntryDto {
    if f.code != FrictionCodeDto::Unclassified {
        return f.clone();
    }
    map_friction_code(&f.raw_code)
}

pub(crate) fn code_key(code: FrictionCodeDto, raw: &str) -> (String, Option<String>) {
    let code_s = serde_json::to_value(code)
        .ok()
        .and_then(|v| v.as_str().map(|s| s.to_string()))
        .unwrap_or_else(|| format!("{code:?}"));
    if code == FrictionCodeDto::Unclassified {
        (code_s, Some(raw.to_string()))
    } else {
        (code_s, None)
    }
}
