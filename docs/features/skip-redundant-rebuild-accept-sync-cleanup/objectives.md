---
feature_name: skip-redundant-rebuild-accept-sync-cleanup
created: "2026-12-21"
updated: "2026-12-21"
process: feature
branch_name: feat/skip-redundant-rebuild-accept-sync-cleanup
persist_ref: docs/features/skip-redundant-rebuild-accept-sync-cleanup
pbi_ref: AUT-311
document_id: AUT-311
execution_id: "1daebd12-d4b0-4a53-9683-bc321919bc4e"
refinement_execution_id: "89b2912f-2d1c-4bbf-8f1f-22127883daf2"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: skip-redundant-rebuild-accept-sync-cleanup-ka-tor-01-fresh-skip
phase: Estabilización de Requisitos
agents: mayeuta
baseline_sha: "8ef775ac"
depends_on: []
---

# Objetivos — skip-redundant-rebuild-accept-sync-cleanup

## Misión

Omitir `cargo build --release` en el reciclado post-merge de `accept-sync-cleanup` cuando los binarios release y sus witness `.sha256` ya están frescos según **KA-TOR-01**, recompilando y resellando **solo** targets `stale`/`missing`.

**Por qué:** `runtime_recycle::maybe_recycle_after_merge` construye incondicionalmente todos los `plan.targets` tras el merge, aunque la rama ya llegó con ELF+witness sellados. Eso duplica ~24–27 minutos en merges pesados (`AUT-303`, `AUT-304`) y eleva el p90 de `accept-pr` (~1,439,224 ms) sin ganar frescura.

## Punto objetivo

> **O-AUT-311:** Tras `compute_recycle_targets`, filtrar por frescura KA-TOR-01; si todos están frescos, 0× `cargo build`; si hay parciales, build+resello solo del subconjunto no fresco; daemon restart sigue sobre el plan de impacto; invariante cápsulas intacta.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Filtro de frescura en `maybe_recycle_after_merge` (post-`compute_recycle_targets`) | Reabrir inventario/genoma de `capsule_seal` |
| Skip de `cargo build --release` cuando todos los targets están frescos | Cambiar selección path-based de `compute_recycle_targets` (salvo enganche del filtro) |
| Build+`run_batch` solo sobre `stale`/`missing` | Otros handlers de `accept-pr` / perfiles distintos de `release` |
| Daemon restart sobre `plan.targets` de impacto | Relajar fail-closed ante witness ausente/mismatch |
| Telemetría machine-readable del skip/parcial | Materializar PBI en `docs/todos/` |
| Invariante KA-TOR-01 post-recycle | Contar binarios con número mágico en ACs |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Clasificar frescura por target | AC-1 |
| **O2** | Skip total de build si todo fresco | AC-2 |
| **O3** | Build/resello solo no-frescos | AC-3 |
| **O4** | Daemon restart preservado | AC-4 |
| **O5** | Fail-closed ante gap/mismatch | AC-5 |
| **O6** | Invariante cápsulas | AC-6 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | Tras `compute_recycle_targets`, cada target se clasifica fresco / `stale` / `missing` contrastando ELF release + witness `.sha256` con el digest actual de fuentes (KA-TOR-01). |
| **AC-2** | Si todos los targets del plan están frescos, no se invoca `cargo build --release` y el resultado declara skip por frescura. |
| **AC-3** | Solo targets `stale`/`missing` entran en `cargo build --release -p …` y en `run_batch` de resello. |
| **AC-4** | Con targets frescos que intersectan órganos systemd, el reinicio de daemons sigue evaluándose sobre el plan de impacto. |
| **AC-5** | ELF/witness ausente o mismatch de `source_sha256` nunca se clasifica como fresco. |
| **AC-6** | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido conteo numérico mágico de binarios. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-311** (Linear; canal `.SddIA/state/tracker-outbound/AUT-311.jsonl`) |
| Semilla | Kaizen refinada (`refine-item` `89b2912f-…`, verdict `refined`) |
| Hueco vivo | `maybe_recycle_after_merge` hace `cargo build` incondicional sobre `plan.targets` |
| Call site | `accept_pr.rs` handler `accept-sync-cleanup` L552–L580 |
| Anclas código | `runtime_recycle.rs` (`compute_recycle_targets`, `maybe_recycle_after_merge`) |
| Baseline DoR | `8ef775ac` |
| Métrica semilla | 0 rebuilds redundantes; p90 `accept-pr` `< 120,000 ms` si la rama llega sellada |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `1daebd12-d4b0-4a53-9683-bc321919bc4e` |

## No objetivos

- Saltar el reinicio de daemons cuando los ELF están frescos.
- Reabrir el diseño del inventario sellable o del patch de genoma.
- Extender el skip a perfiles `debug` u otros pasos de `accept-pr`.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- Ninguna bloqueante (`depends_on: []`).
- SSOT: `runtime_recycle.rs`, `accept_pr.rs` (`accept-sync-cleanup`), digest/witness de cápsulas (`capsule_seal` / `capsule_paths`).
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
