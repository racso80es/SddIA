---
feature_name: aut-279-hydrate-resume
created: "2026-12-17"
updated: "2026-12-17"
process: feature
purpose: Plan — hidratar persist_ref en resume desde active-executions (AUT-279)
branch_name: feat/aut-279-hydrate-resume
persist_ref: docs/features/aut-279-hydrate-resume
document_id: AUT-279
tracker_ref: AUT-279
execution_id: "9ce57ea3-7715-485f-b41a-13a54ceabf20"
anchor_sha: "31117cb0"
effort_est: S
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
version_plan: "1.0.0"
phases:
  - id: H0
    status: done
    intent: Baseline hermético + oráculos en rojo (KZ-PRM-01 / KZ-PRM-03)
  - id: H1
    status: done
    intent: Implementar hydrate + dual call-site + vacunas AC-1…AC-4
  - id: H2
    status: done
    intent: Suite lib + KA-TOR-01 + implementation/execution
---

# Plan — aut-279-hydrate-resume

Consumir `spec.md` + `clarify.md` + `objectives.md` (solo lectura). Orden **H0 → H1 → H2**.
Git solo vía `skill:git-manager`. Talla **S**.

## H0 — Ola 0 (oráculo primero + baseline)

| # | Acción | Criterio |
|---|--------|----------|
| 0.1 | Baseline hermético en `execution.md`: `git status --porcelain` vacío; ausencia raíz `.events`/`orchestration`/`telemetry`/`_lab`; `systemctl --user list-units 'sddia-*'`; baseline `env -u SDDIA_EVENT_STORE -u SDDIA_EXECUTE_PROCESS_BIN cargo test …` | Registrado antes de mutar productivo |
| 0.2 | Escribir tests AUT-279 (AC-1…AC-3) **antes** del helper productivo; ejecutar y capturar fallo → `{persist_ref}/oracle-red.log` | Rojo reproducible; ACs con oráculo ejecutable |
| 0.3 | Confirmar tip call-sites (`executor` ~L1133, `residual_runner` ~L1138) | Anotar en `implementation.md` |

**Gate H0:** `oracle-red.log` materializado; baseline en `execution.md`; **0** cambio productivo aún (salvo stubs de test que fallen).

## H1 — Precuela + dual path

| # | Acción | Paths |
|---|--------|-------|
| 1.1 | Implementar `hydrate_persist_ref_from_active_execution` (D-HYDRATE / D-FAIL / D-OVERRIDE) | `SddIA/engine/execute-process/src/engine/execution_registry.rs` |
| 1.2 | Invocar precuela **antes** de `apply_deterministic_process_defaults` | `executor.rs` `run_generic`, `residual_runner.rs` `run_generic` |
| 1.3 | Export/use limpio desde ambos orquestadores (mismo símbolo) | imports existentes `execution_registry` |
| 1.4 | Vacunas unitarias AC-1…AC-3 verdes; cobertura AC-4 (ambos call-sites / orden) | tests en crate `execute-process` |
| 1.5 | Un commit vía git-manager anotando H1 | `execution.md` marca H1 forjada |

**Gate H1:** AC-1…AC-4 con tests verdes; sin invención; overrides intactos.

## H2 — Integridad + docs de forja

| # | Acción | Criterio |
|---|--------|----------|
| 2.1 | `cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib` (filtro AUT-279 + regresión defaults/registry) | Verde |
| 2.2 | `KA-TOR-01`: `sddia-qa verify-compiled-capsules --json` | `success: true`, paridad binarios, `stale_count: 0`, `missing_count: 0` |
| 2.3 | Materializar `implementation.md` + completar `execution.md` con evidencia real | Frontmatter válido |
| 2.4 | Handoff Argos: ACs mapeados a checks | Listo verificación |

**Gate H2:** AC-5; blueprint cerrado para Argos.

## Matriz AC ↔ fases

| AC | Fase | Oráculo |
|----|------|---------|
| AC-1 | H0 rojo → H1 verde | hydrate + defaults → tres anclas |
| AC-2 | H0/H1 | override preservado |
| AC-3 | H0/H1 | fail-closed sin invención |
| AC-4 | H1 | dual `run_generic` pre-defaults |
| AC-5 | H2 | lib tests + KA-TOR-01 |

## No hacer

- Ampliar `active_execution_entry` con branch/base.
- Gate `process_name == "bug-fix"` en la precuela (D-SCOPE).
- Tocar AUT-283 / `workspace_init` hydrate PBI.
- Escribir bajo `docs/todos/`.
- `global: APTO` (jurisdicción Argos).
