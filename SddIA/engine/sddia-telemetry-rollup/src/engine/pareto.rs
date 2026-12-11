//! Pareto fricciones — L-PARETO.
//! score = frequency * duration_ms_impacted; orden score desc, code asc, raw_code asc.

use crate::types::report::FrictionParetoEntryDto;
use sddia_io::{map_friction_code, FrictionCodeDto, FrictionCodeEntryDto, ProcessExecutionTelemetryDto};
use std::collections::BTreeMap;

fn normalize_friction_entry(f: &FrictionCodeEntryDto) -> FrictionCodeEntryDto {
    if f.code != FrictionCodeDto::Unclassified {
        return f.clone();
    }
    map_friction_code(&f.raw_code)
}

fn code_key(code: FrictionCodeDto, raw: &str) -> (String, Option<String>) {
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

pub fn friction_pareto(runs: &[ProcessExecutionTelemetryDto]) -> Vec<FrictionParetoEntryDto> {
    // key → (frequency, set of execution_ids for duration sum)
    let mut freq: BTreeMap<(String, Option<String>), u64> = BTreeMap::new();
    let mut impacted: BTreeMap<(String, Option<String>), BTreeMap<String, i64>> = BTreeMap::new();

    for r in runs {
        for f in &r.friction_codes {
            let norm = normalize_friction_entry(f);
            let key = code_key(norm.code, &norm.raw_code);
            *freq.entry(key.clone()).or_insert(0) += 1;
            impacted
                .entry(key)
                .or_default()
                .insert(r.execution_id.clone(), r.duration_ms);
        }
    }

    let mut out: Vec<FrictionParetoEntryDto> = freq
        .into_iter()
        .map(|(key, frequency)| {
            let duration_ms_impacted: i64 = impacted
                .get(&key)
                .map(|m| m.values().copied().sum())
                .unwrap_or(0);
            let score = (frequency as i64).saturating_mul(duration_ms_impacted);
            FrictionParetoEntryDto {
                code: key.0,
                raw_code: key.1,
                frequency,
                duration_ms_impacted,
                score,
            }
        })
        .collect();

    out.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.code.cmp(&b.code))
            .then_with(|| a.raw_code.cmp(&b.raw_code))
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_io::{
        FrictionCodeEntryDto, LlmUsageDto, LlmUsageSourceDto, ProcessExecutionStatusDto,
    };

    fn run(
        id: &str,
        duration: i64,
        frictions: Vec<(&str, FrictionCodeDto)>,
    ) -> ProcessExecutionTelemetryDto {
        ProcessExecutionTelemetryDto {
            event_id: format!("e-{id}"),
            execution_id: id.into(),
            correlation_id: None,
            tracker_ref: None,
            process_name: "p".into(),
            started_at_utc: "2026-01-01T00:00:00Z".into(),
            finished_at_utc: "2026-01-01T00:01:00Z".into(),
            duration_ms: duration,
            exit_code: 0,
            status: ProcessExecutionStatusDto::Completed,
            phases: vec![],
            friction_codes: frictions
                .into_iter()
                .map(|(raw, code)| FrictionCodeEntryDto {
                    code,
                    raw_code: raw.into(),
                })
                .collect(),
            llm_usage: LlmUsageDto {
                source: LlmUsageSourceDto::Unavailable,
                input_tokens: None,
                output_tokens: None,
                total_tokens: None,
                cached_tokens: None,
                model: None,
                provider: None,
                cost_usd: None,
            },
        }
    }

    #[test]
    fn orders_by_score_desc() {
        let runs = vec![
            run("a", 10, vec![("loop_detected", FrictionCodeDto::ProcessFracturedLoop)]),
            run("b", 100, vec![("COSMETIC_MD_DIRTY", FrictionCodeDto::CosmeticMdDirty)]),
            run(
                "c",
                100,
                vec![("COSMETIC_MD_DIRTY", FrictionCodeDto::CosmeticMdDirty)],
            ),
        ];
        let p = friction_pareto(&runs);
        // cosmetic: freq=2, impact=200, score=400; loop: freq=1, impact=10, score=10
        assert_eq!(p[0].code, "COSMETIC_MD_DIRTY");
        assert_eq!(p[0].score, 400);
        assert_eq!(p[1].code, "PROCESS_FRACTURED_LOOP");
        assert_eq!(p[1].score, 10);
    }

    #[test]
    fn aut209_reclassifies_unclassified_corpus() {
        use sddia_io::map_friction_code;
        let runs = vec![run(
            "a",
            50,
            vec![(
                "diff material sin evolution correlacionada",
                FrictionCodeDto::Unclassified,
            )],
        )];
        let p = friction_pareto(&runs);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].code, "EVOL_MATERIAL_UNREGISTERED");
        let mapped = map_friction_code("diff material sin evolution correlacionada");
        assert_eq!(mapped.code, FrictionCodeDto::EvolMaterialUnregistered);
    }
}
