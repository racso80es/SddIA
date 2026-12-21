---
feature_name: skip-redundant-rebuild-accept-sync-cleanup
created: "2026-12-21"
updated: "2026-12-21"
process: feature
purpose: Estabilización Mayeuta — omitir cargo build release en accept-sync-cleanup cuando ELF+witness KA-TOR-01 ya son frescos
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/skip-redundant-rebuild-accept-sync-cleanup
persist_ref: docs/features/skip-redundant-rebuild-accept-sync-cleanup
pbi_ref: AUT-311
document_id: AUT-311
execution_id: "1daebd12-d4b0-4a53-9683-bc321919bc4e"
refinement_execution_id: "89b2912f-2d1c-4bbf-8f1f-22127883daf2"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: skip-redundant-rebuild-accept-sync-cleanup-ka-tor-01-fresh-skip
open_decisions: 0
baseline_sha: "8ef775ac"
depends_on: []
---

# Clarificación — skip-redundant-rebuild-accept-sync-cleanup

Transcript Mayeuta (2026-12-21). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **AUT-311** (Kaizen; `refine-item` `89b2912f-2d1c-4bbf-8f1f-22127883daf2`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-311.jsonl`.
Baseline DoR: `8ef775ac` (ancla de la semilla; workspace-init recreó `feat/skip-redundant-rebuild-accept-sync-cleanup` desde `main`).
Esta parada: `clarify.md` + `objectives.md`; diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `skip-redundant-rebuild-accept-sync-cleanup` |
| Rama | `feat/skip-redundant-rebuild-accept-sync-cleanup` |
| `persist_ref` | `docs/features/skip-redundant-rebuild-accept-sync-cleanup` |
| Tracker | **AUT-311** (Linear; labels Pbi + Kaizen) |
| `execution_id` | `1daebd12-d4b0-4a53-9683-bc321919bc4e` |
| Refine previo | `89b2912f-2d1c-4bbf-8f1f-22127883daf2` — DoR kaizen cerrado |
| Dependencias | ninguna bloqueante (`depends_on: []`) |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| Fase `Sincronización y Limpieza` de `accept-pr` invoca `runtime_recycle::maybe_recycle_after_merge` cuando hay `merge_commit_hash` | `accept_pr.rs` L552–L580 — handler `accept-sync-cleanup` |
| `maybe_recycle_after_merge` calcula `plan = compute_recycle_targets(...)` y, si no está `skipped`, ejecuta **incondicionalmente** `cargo build --release -p <todos los plan.targets>` + `capsule_seal::run_batch` + reinicio de daemons si aplica | `runtime_recycle.rs` — cuerpo de `maybe_recycle_after_merge` tras el early-return de `plan.skipped` |
| `compute_recycle_targets` selecciona por impacto de paths (directo + deps path inversas + fan-out de manifiesto); **no** clasifica frescura ELF/witness | `runtime_recycle.rs` — `compute_recycle_targets` / `fanout_manifest_targets` |
| Sellado operativo escribe witness con `source_sha256` del digest de fuentes; no hay filtro pre-build de `stale`/`missing` en el camino recycle | `capsule_seal.rs` — `seal_one` / `write_capsule_witness` |
| Invariante cápsulas post-forja esperado por la métrica: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (KA-TOR-01) | Semilla + métrica locked; contraste con merges `AUT-303` / `AUT-304` (~24–27 min duplicados) |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-311.jsonl` (refine-item + lifecycle feature) |
| Semilla canónica | `.SddIA/workspaces/refine-item/89b2912f-2d1c-4bbf-8f1f-22127883daf2/item.refined.md` |
| Baseline DoR | `8ef775ac` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Saltar el recycle completo (también daemon restart) cuando los ELF están frescos | *Regresión de órganos vivos* | **L-DAEMON** — omitir solo `cargo build` (+ resello de targets frescos); el chequeo/reinicio de daemons sigue si `targets_require_daemon_restart(plan.targets)`. |
| L-02 | Tratar “path tocado” como sinónimo de “debe recompilar” | *Fricción termodinámica* | **L-FRESH** — tras `compute_recycle_targets`, filtrar a `stale`/`missing` vía contraste digest fuentes vs witness `.sha256` (KA-TOR-01). |
| L-03 | Reescribir el inventario de cápsulas o el sello batch | *Acreción* | **L-SCOPE** — tocar el filtro en `maybe_recycle_after_merge` (y helpers locales de frescura si hace falta); no reabrir genoma/inventario salvo consumo. |
| L-04 | Fijar conteo mágico de binarios en ACs/docs | *Oráculo frágil* | **L-CAPSULE** — invariante `binary_count == crate_count`, `stale/missing: 0`, `success: true`; prohibido número mágico. |
| L-05 | Soft-skip silencioso sin telemetría en el JSON de recycle | *Observabilidad rota* | **L-TELEM** — cuando se omite build por frescura, el resultado declara skip/razón y conteos (frescos vs recompilados); Dedalo fija el schema exacto. |
| L-06 | Relajar fail-closed si el witness está ausente o el digest no cuadra | *KA-TOR-01 roto* | **L-FAILCLOSED** — witness ausente o mismatch ⇒ target `missing`/`stale` ⇒ build + resello; nunca asumir fresco. |
| L-07 | Materializar PBI en `docs/todos/` | *Provider Linear* | **L-TRACKER** — `pbi_ref: AUT-311`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-08 | Ampliar a otros handlers de `accept-pr` o a perfiles `debug` | *Alcance* | **L-ACCEPT** — solo camino `accept-sync-cleanup` → `maybe_recycle_after_merge` / profile `release`. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | En `accept-sync-cleanup`, omitir `cargo build --release` (y el resello asociado) para targets cuyo ELF release + witness `.sha256` ya cumplen frescura KA-TOR-01 frente al digest actual de fuentes; solo compilar/resellar `stale`/`missing`. |
| **L-GATE** | El filtro de frescura corre **después** de `compute_recycle_targets` y **antes** de invocar `cargo build`. |
| **L-FRESH** | Fresco = ELF presente + witness presente + `source_sha256` del witness alineado con el digest actual de fuentes (misma invariante KA-TOR-01). |
| **L-FAILCLOSED** | Ausencia de ELF, ausencia de witness o mismatch de digest ⇒ no fresco ⇒ entra en el conjunto a construir/resellar. |
| **L-ALL-FRESH** | Si todos los `plan.targets` están frescos ⇒ **0** invocaciones a `cargo build`; no resellar esos targets; devolver resultado con skip por frescura. |
| **L-PARTIAL** | Si un subconjunto está fresco y otro no ⇒ `cargo build -p` solo sobre el subconjunto no fresco + `run_batch` solo sobre ese subconjunto. |
| **L-DAEMON** | El reinicio de daemons se evalúa sobre `plan.targets` (impacto de merge), no solo sobre el subconjunto recompilado. |
| **L-LAB** | El early-return existente `SDDIA_LAB_SKIP_RUNTIME_RECYCLE` permanece intacto. |
| **L-METRIC** | Éxito observable: `0` recompilaciones redundantes para binarios ya frescos; p90 `accept-pr` `< 120,000 ms` cuando la rama llega sellada (métrica de semilla; oráculo Dedalo). |
| **L-CAPSULE** | Tras el merge, invariante cápsulas: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| **L-SCOPE** | Dentro: `runtime_recycle` (+ helper de frescura si Dedalo lo extrae); fuera: reabrir `capsule_seal` inventario, otros perfiles, otros handlers accept-pr, cambio de política de genoma. |
| **L-TRACKER** | Canal **AUT-311**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | Tras `compute_recycle_targets`, `maybe_recycle_after_merge` clasifica cada target como fresco / `stale` / `missing` contrastando ELF release + witness `.sha256` con el digest actual de fuentes (KA-TOR-01). |
| **AC-2** | Si **todos** los targets del plan están frescos, **no** se invoca `cargo build --release` y el resultado declara skip por frescura (razón machine-readable). |
| **AC-3** | Solo los targets `stale`/`missing` entran en `cargo build --release -p …` y en el `run_batch` de resello. |
| **AC-4** | Con targets frescos que intersectan órganos systemd, el chequeo/reinicio de daemons **sigue** evaluándose (`targets_require_daemon_restart` sobre el plan de impacto). |
| **AC-5** | Fail-closed: ELF o witness ausente, o mismatch de `source_sha256`, nunca se clasifica como fresco. |
| **AC-6** | Post-merge / post-recycle: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido fijar un conteo numérico mágico de binarios. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): unit tests en `runtime_recycle` con fixtures ELF+witness frescos vs stale vs missing (assert de ausencia de spawn `cargo` / de `-p` filtrado); caso parcial; caso daemon-restart con skip de build; suite cápsulas / KA-TOR-01 cuando aplique.

---

## D5 — Preguntas abiertas

Ninguna bloqueante. DoR kaizen ya cerrado en refine-item; Filtro A confirma anclaje (invocación incondicional de `cargo build` en `maybe_recycle_after_merge`; selección de targets solo por paths; call site `accept-sync-cleanup` L552–L580).

Dedalo fija sin reabrir laudo: (1) helper exacto de frescura (reuso de digest/witness existente vs función nueva en `runtime_recycle`); (2) schema JSON del resultado cuando `skipped` por frescura o parcial; (3) captura de oráculo rojo Ola 0.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (AUT-311), este `clarify.md`, `objectives.md`, `runtime_recycle.rs`, `accept_pr.rs` (handler `accept-sync-cleanup`), `capsule_seal.rs` / digest+witness, baseline `8ef775ac`.

Restricciones no relajables: filtro post-`compute_recycle_targets`; skip build solo si KA-TOR-01 fresco; fail-closed en ausencia/mismatch; daemon restart sobre plan de impacto; invariante cápsulas sin número mágico; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`; Git vía `skill:git-manager`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
