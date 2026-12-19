---
feature_name: aut-296
created: "2026-12-19"
process: bug-fix
phase: design
branch_name: fix/aut-296
persist_ref: docs/fixes/aut-296
pbi_ref: AUT-296
tracker_ref: AUT-296
execution_id: "23f8188d-e7c5-4ee5-bf88-fcadfc9423c4"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-116
  - AUT-146
  - AUT-284
  - AUT-292
friction:
  - GATE_NO_ENV_BYPASS
---

# Spec — AUT-296: sanear `gate-no-env-bypass` en `pr_ci_status.rs` (DI residual AUT-284)

Entrada: `objectives.md` + semilla orquestador + código vivo en `SddIA/tools/sddia-qa/src/pr_ci_status.rs` + precedente AUT-284 (frontera `accept_pr_remote_ci` ya DI).
Fix quirúrgico **solo** en `pr_ci_status.rs` (sddia-qa). **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; `bug-fix` no exige plan; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / `persist_ref` / `execution_id` / `branch_name` / proceso alineados |
| Semilla orquestador | OK — sanear rojo `gate-no-env-bypass` en `pr_ci_status.rs:26` por `env_truthy("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE")`; acotado a L15–27; sin tocar `sddia-io`, `sddia-core` ni AUT-297 |
| Código vivo | OK — anclas abajo; violación en código productivo del módulo QA |
| Precedentes | OK — AUT-116 (política + lista decreciente); AUT-284 (DI `skip_lab: bool` en `assess_*`); AUT-292 (CLI `pr-ci-status --json`) |
| `plan.md` | **No emitido** — un touchpoint de producto en un fichero; sin L-olas de proceso |

Nota MCP 1×N: `fs_*` materializa bajo el `project_root` del piloto. Este `spec.md` vive en `docs/fixes/aut-296/` (PersistKind::Fix). No editar `_agent_handoff.md`.

## Problema

`sddia-qa gate-no-env-bypass` (AUT-116) prohíbe literales `SDDIA_LAB_SKIP_*` en código productivo fuera de `#[cfg(test)]` y fuera de `LEGACY_SKIP_PENDING_DI` (lista **decreciente**; prohibido añadir paths nuevos).

Estado tipado (diseño / Ola 0 esperada):

```text
gate-no-env-bypass: KO
  SddIA/tools/sddia-qa/src/pr_ci_status.rs:26
    env_truthy("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE")
```

Causa: AUT-284 migró la frontera `accept_pr_remote_ci` a DI (`assess_for_accept_merge(..., skip_lab: bool)`), pero el consumidor QA `pr_ci_status` (AUT-292) **sigue resolviendo el skip vía env** en producción y lo pasa al assess. Ese path **no** está en `LEGACY_SKIP_PENDING_DI` → el gate marca rojo.

Cadena:

```text
collect_pr_ci_status
  → skip_lab_gate()                         ★ L24–26: env_truthy("SDDIA_LAB_SKIP_…")
  → assess_for_accept_merge(..., skip_lab)  // frontera ya DI (AUT-284)

gate_no_env_bypass::scan_file(pr_ci_status.rs)
  → violación L26 (literal fuera de cfg(test) / legacy)
```

Helpers productivos implicados (mismo fichero):

| Zona | Rol |
|------|-----|
| `env_truthy` L15–22 | Lee env truthy genérico — solo usado por `skip_lab_gate` |
| `skip_lab_gate` L24–26 | ★ Literal `SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE` — **eliminar** de prod |
| `collect_pr_ci_status` ~L96–110 | Pasa `skip_lab_gate()` al assess |
| `run` (CLI) | Debe fijar `skip_lab = false` (sin env) |
| Test `aut292_lab_simulated_pr_ci_green_without_gh` | Hoy `set_var` + depende del puente env; migrar a flag inyectado |

## Reproducción (locked)

```text
# Desde raíz del repo piloto
sddia-qa gate-no-env-bypass --json
# Pre-fix (rojo): ok=false; violations contiene
#   path=SddIA/tools/sddia-qa/src/pr_ci_status.rs line=26
#   snippet con SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE
# Post-fix (verde): ok=true, violation_count=0 (o sin este path)
```

Anclas (Tekton ancla a símbolos; líneas = tipado al diseño):

```text
pr_ci_status.rs::env_truthy                 L15–22   // eliminar si queda huérfano
pr_ci_status.rs::skip_lab_gate              L24–26   // ★ eliminar
pr_ci_status.rs::collect_pr_ci_status       ~pasa skip_lab_gate()
pr_ci_status.rs::run                        // CLI → skip_lab=false
accept_pr_remote_ci::assess_for_accept_merge // firma DI intacta (no tocar)
gate_no_env_bypass::LEGACY_SKIP_PENDING_DI   // no añadir pr_ci_status.rs
```

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Política AUT-116 | Fronteras migradas = 0 literales `SDDIA_LAB_SKIP_*` fuera de test/legacy. |
| Residual AUT-284→QA | `pr_ci_status` reintrodujo el puente env al componer el assess DI. |
| Remedio incorrecto | Añadir `pr_ci_status.rs` a `LEGACY_SKIP_PENDING_DI` (crece la lista; prohibido). |
| Remedio correcto | DI local: flag `skip_lab` inyectado; CLI siempre `false`; tests pasan `true` sin env. |

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1** | En `pr_ci_status.rs` productivo: **cero** literales `SDDIA_LAB_SKIP_` y cero lecturas de ese env. Eliminar `skip_lab_gate` y `env_truthy` si quedan sin usos productivos. |
| **D2** | DI mínima: ampliar `collect_pr_ci_status` con `skip_lab: bool` (o overload/`collect_pr_ci_status_with_skip` si se prefiere no romper callers internos). Propagar el bool a `assess_for_accept_merge(..., skip_lab)`. Semántica lab idéntica a AUT-284 (`ci_green=true`, `blocked=false` cuando skip). |
| **D3** | CLI `run`: siempre `skip_lab = false`. No exponer flag CLI ni env para saltar el gate remoto desde `pr-ci-status`. |
| **D4** | Tests: `aut292_lab_simulated_pr_ci_green_without_gh` deja de `set_var`/`remove_var` del env; llama con `skip_lab=true`. Literales `SDDIA_LAB_SKIP_` solo permitidos bajo `#[cfg(test)]` (el gate ya los ignora); preferible **cero** literales también en test si el flag basta. Vacuna opcional `aut296_*`: skip=false sin PR → assessment blocked / fail-closed coherente. |
| **D5** | `gate_no_env_bypass.rs`: **no** modificar `LEGACY_SKIP_PENDING_DI`. No tocar `accept_pr_remote_ci.rs`, `accept_pr.rs`, `pull_request_review.rs`, `sddia-io`, `sddia-core`, ni trabajo AUT-297. |

## Contrato de cambio (Tekton)

### L1 — DI en `pr_ci_status.rs` (único fichero de producto)

1. Eliminar `fn skip_lab_gate` y el literal `SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE` de código no-test.
2. Eliminar `fn env_truthy` si queda sin callers.
3. Firmar `collect_pr_ci_status(..., skip_lab: bool)` (o API equivalente) y pasar el bool al assess.
4. `run` → `collect_*(..., false)`.
5. Actualizar tests del módulo: inyección `true`/`false` sin puente env.

### L2 — Oráculos

1. Ola 0: capturar JSON rojo en `{persist_ref}/oracle-red.log` **antes** del parche (KZ-PRM-01).
2. Post-fix: `sddia-qa gate-no-env-bypass --json` → `ok: true` y sin violación en `pr_ci_status.rs`.
3. `sddia-qa run-cargo-test` / `cargo test -p sddia-qa` filtrado a `aut292` / `aut296` / `pr_ci_status`.

### Fuera de alcance

- Ampliar o reducir `LEGACY_SKIP_PENDING_DI`.
- Reabrir AUT-284 / cambiar firma de `assess_*` (ya DI).
- Mutar `sddia-io`, `sddia-core`, ni cualquier alcance AUT-297.
- Exponer skip lab por argv/env en el CLI `pr-ci-status`.
- Blueprint de proceso / Forja / seeds `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).
- Editar `{persist}/_agent_handoff.md` (runtime).

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | Código productivo de `pr_ci_status.rs` sin literal `SDDIA_LAB_SKIP_` ni `env_truthy`/`skip_lab_gate` basados en ese env | `gate-no-env-bypass --json` + review diff |
| **AC-2** | CLI `pr-ci-status` siempre evalúa CI remoto con `skip_lab=false` | inspección `run` + test sin env |
| **AC-3** | Test lab (ex-`aut292_lab_simulated_*`) obtiene `success`/`blocked=false` vía flag inyectado `true`, sin `set_var` del env | `cargo test -p sddia-qa` filtro aut292/aut296 |
| **AC-4** | `LEGACY_SKIP_PENDING_DI` **no** incluye `pr_ci_status.rs`; `gate_no_env_bypass.rs` sin diff de lista | `git diff` acotado |
| **AC-5** | Diff de producto acotado a `SddIA/tools/sddia-qa/src/pr_ci_status.rs` (+ docs bajo este `persist_ref`) | review |
| **AC-6** | `sddia-qa gate-no-env-bypass --json` → `ok: true` (sin violación AUT-296) | CLI JSON / `oracle-green.log` |

## Orden de forja sugerido

1. Ola 0: `oracle-red.log` (JSON gate rojo con path L26).
2. L1 firma DI + borrar puente env; actualizar tests.
3. Oráculo gate verde + tests `aut292`/`aut296`.
4. `implementation.md` / `execution.md` / `validacion.md` bajo este `persist_ref`.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Añadir el path a LEGACY «para verde rápido» | D5 / AC-4 lo prohíben |
| Olvidar actualizar `run` → default incorrecto | CLI fija `false` explícito (AC-2) |
| Test sigue dependiendo de env y reintroduce literal en prod helper | Test solo usa parámetro; helpers env fuera de prod |
| Alcance creep a AUT-297 / otros crates | AC-5 + semilla: un fichero |

## Entrega Dedalo

| Artefacto | Acción |
|-----------|--------|
| `docs/fixes/aut-296/spec.md` | **Materializado** (este documento) |
| `docs/fixes/aut-296/plan.md` | **No emitido** (sin blueprint de proceso) |
| Veredicto diseño | **ok** — listo para Tekton (Implementación) |
