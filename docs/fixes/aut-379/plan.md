---
feature_name: aut-379
created: "2027-01-01"
process: bug-fix
phase: execution
agent: tekton
status: phases_done
branch_name: fix/aut-379
persist_ref: docs/fixes/aut-379
pbi_ref: AUT-379
tracker_ref: AUT-379
execution_id: "2a98a4f8-9cbf-493a-8b73-6522eefddb4e"
phases: [L0, L1, L2, L3, L4]
---

# Plan — AUT-379

Orden estricto: **L0 → L1 → L2 → L3 → L4**. Ola 0 captura rojo **antes** de mutar producto. Contrato: `docs/fixes/aut-379/spec.md`.

| Fase | Nombre | Intent | Delegates | Estado |
|------|--------|--------|-----------|--------|
| L0 | Ola 0 oráculo rojo | Añadir tests `aut379_*` que fallen en HEAD; volcar `oracle-red.log`; reejecutar baseline de diseño | tekton | done |
| L1 | Contrato DTO + schema | `LlmPhaseUsageDto` + `by_phase` en `LlmUsageDto`; schema `1.1.0`; literales; `verify-contracts-parity` | tekton | done |
| L2 | Peaje Aduana | Extractor de usage en data.usage, result.data.usage y result.usage; sello Filtro A; desglose determinista; eliminar last-wins del par plano | tekton | done |
| L3 | Rollup + tests `--lib` | `aggregate_llm` desde desglose con fallback al par plano; filtros `aut379`; regresión AUT-346 | tekton | done |
| L4 | Higiene P7 / KA-TOR-01 | `--lib` verde; P7; recompilar dependientes; `verify-compiled-capsules`; persist `implementation.md` + `execution.md` + `oracle-green.log` | tekton | done |

## Oráculos por fase

| Fase | Oráculo |
|------|---------|
| L0 | tests `aut379_*` en rojo; `oracle-red.log`; baseline de `spec.md` |
| L1 | `sddia-qa verify-contracts-parity --json` → `ok: true`; `-p sddia-io --lib` |
| L2 | `-p sddia-aduana --lib aut379` (CC-1, CC-2, CC-4) |
| L3 | `-p sddia-telemetry-rollup --lib aut379` (CC-3); `-p execute-process --lib aut346` |
| L4 | suites `--lib`; `aut354_ac3_p7_line_budget`; `verify-compiled-capsules --json` |

## Superficies

Ver tabla Superficies de `spec.md`. Fuera de alcance: `refine-item` / AUT-377; `0` genoma; `0` `docs/todos/**`.
