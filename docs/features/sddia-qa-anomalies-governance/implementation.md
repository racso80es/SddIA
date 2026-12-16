---
feature_name: sddia-qa-anomalies-governance
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Materialización Tekton — list-anomalies / resolve-anomaly (AUT-265)
branch_name: feat/sddia-qa-anomalies-governance
persist_ref: docs/features/sddia-qa-anomalies-governance
item_ref: "AUT-265"
tracker_ref: "AUT-265"
document_id: AUT-265
execution_id: "0a3b4599-1d2a-4072-9447-c48c4bd6ab16"
anchor_sha: "1351dd0f"
baseline_head: "1351dd0f"
agent: tekton
phase: execution
status: executed
verdict: ok
value_class: CAPACIDAD
norm_ref: features-documentation-pattern
---

# Implementación — sddia-qa-anomalies-governance (`AUT-265`)

## Superficie

| Pieza | Ruta |
|---|---|
| Motor puro | `SddIA/engine/sddia-telemetry-rollup/src/engine/anomaly_governance.rs` |
| Reexport | `SddIA/engine/sddia-telemetry-rollup/src/lib.rs` + `engine/mod.rs` |
| CLI listado | `SddIA/tools/sddia-qa/src/list_anomalies.rs` |
| CLI resolución | `SddIA/tools/sddia-qa/src/resolve_anomaly.rs` |
| Cliente Linear hoja | `SddIA/tools/sddia-qa/src/linear_anomaly_tracker.rs` |
| Despacho | `SddIA/tools/sddia-qa/src/main.rs` (`list-anomalies`, `resolve-anomaly`) |
| Mods lib | `SddIA/tools/sddia-qa/src/lib.rs` |
| Manifiesto | `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` (`cli_flags`) |

Cero mutación de `execute-process` ni de `cumulo.paths.json`. Wire `AnomalyRecord` / `AnomalyStatus` intacto.

## Contrato materializado

- `list-anomalies --json` con `--state`, `--sort pareto` (score desc, fingerprint asc), `--fingerprint` → detalle o `NOT_FOUND`.
- `output_schema` autocontenido: `$id` `sddia.qa.list-anomalies.output/1.0.0` y `sddia.qa.resolve-anomaly.output/1.0.0`.
- `record_rel` relativo al Cúmulo; DA-2 sin rutas absolutas de host.
- `resolve-anomaly`: elegibles `observed` / `pending_triage`; terminales + `recovered` → `ILLEGAL_TRANSITION` sin escritura.
- `dismiss` exige `--reason`; no llama tracker.
- `link_existing_pbi` exige `--tracker-ref`; sella `linked`; sin `create_issue`.
- `promote_to_pbi`: barrido `LIST_PAGE_CAP=50` × `first=20`; `list_truncated` / WIP `10` / fallo tracker → sin mutación; dedupe `fingerprint: <FP>` sella `promoted` sin create; create con `priority` `1..4` (default `2`) y sello solo con `issue_ref` no vacío.
- Basename `file_name.len() <= 128`.
- Vacunas `--lib`: TempDir / MemStore / tracker scriptado; cero literales de store real.

## Invariantes de aislamiento

- `AnomalyTrackerPort` + máquina de estados en `sddia-telemetry-rollup`.
- Spawn de `linear-tracker-adapter` solo en crate hoja `sddia-qa`.
- `create_issue` únicamente vía `promote_to_pbi` cuando el barrido no trunca, el WIP cabe y no hay dedupe.
