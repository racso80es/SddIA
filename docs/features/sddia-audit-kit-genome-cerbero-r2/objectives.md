---
feature_name: sddia-audit-kit-genome-cerbero-r2
created: "2026-12-30"
updated: "2026-12-30"
process: feature
branch_name: feat/sddia-audit-kit-genome-cerbero-r2
persist_ref: docs/features/sddia-audit-kit-genome-cerbero-r2
pbi_ref: AUT-357
tracker_ref: AUT-357
document_id: PBI-AUD-3
execution_id: "fa30c670-6a24-49b4-83a2-414d2d998792"
refinement_execution_id: "529c8ea7-b739-4de5-92a8-b68d1ddd4c60"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: audit-genome-declarative-cerbero-r2-generic-gates-p7
phase: Estabilización de Requisitos
agents: mayeuta
effort_est: S
effort_reestimate: M
value_class: BLINDAJE
depends_on:
  - AUT-356
---

# Objetivos — sddia-audit-kit-genome-cerbero-r2

## Misión

Dar de alta, vía `entity-manager`, el genoma declarativo de auditoría solo-lectura sobre `tool:sddia-audit-kit` (AUT-356): **3 acciones** (`audit-deterministic-snapshot`, `cognitive-readonly-audit`, `audit-report-persist`) y **2 procesos** (`system-deep-audit`, `wave-zero-probe`), proyectados en F5, con **RBAC Cerbero Opción R2** por operación (`tool:sddia-audit-kit#snapshot`, `tool:sddia-audit-kit#persist`) efectivo tanto en `sddia-invoke` como en el camino de fases de `execute-process`, Fase 2 cognitiva `read_only` por defecto y fail-closed ante cuota.

**Por qué:** sin estas entidades no hay forma gobernada de ejecutar auditorías; y el Filtro A demuestra que hoy el camino declarativo de fases no inyecta `meta`/`op` por fase ni aplica Cerbero sobre `tool:*`, por lo que una alta «solo `.md`» sería no ejecutable y con RBAC decorativo.

## Punto objetivo

> **O-AUD-3:** `execute-process system-deep-audit` / `wave-zero-probe` ejecutan Fase 1 (`snapshot`) y Fase 3 (`persist`) contra `tool:sddia-audit-kit` con payload por fase y R2 aplicado; Fase 2 es `agent:*` read_only mecánico y quota fail-closed; 5 entidades sin anemia y visibles en F5; P7 intacta; `worktree_clean: true`.

## Alcance

| Dentro | Fuera |
|--------|-------|
| 3 `SddIA/actions/*.md` + 2 `SddIA/process/*.md` vía `entity-manager` (índices + `SddIA/evolution/`) | Binarios Rust para las acciones |
| Gate por-op tabulado en `sddia-aduana/src/engine/cerbero_di_rbac.rs` (generaliza `sw-cycle-persist` sin regresión) | Cambios en `SddIA/tools/sddia-audit-kit/` o `sddia-audit-contracts` |
| Extensión **genérica** de `try_invoke_delegates`: `phase_invocations.stdin_json`/`stdin_spec.from_process_inputs` (process-contract §3.1) + gate R2 pre-spawn | Handlers nuevos, `match process_name`, literales de proceso/tool, deps nuevas en `execute-process` |
| Guardia genérica read_only post-fase agente (porcelana Git sin cambios fuera de `workspace_path`) | Sandbox de proveedor LLM; failover/retry de cuota |
| `.SddIA/audits/` en `.gitignore` | Versionar informes de auditoría de instancia |
| Proyección F5 en `capabilities-manifest --json` | Hallazgos analíticos reales de auditoría |
| Relevo Fase 2→Fase 3 por `resume` + inputs | Binder automático fichero→stdin |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Genoma de 5 entidades gobernado | AC-1 |
| **O2** | Procesos con perfiles/ejes cerrados y fases tipadas | AC-2 |
| **O3** | Payload por fase ejecutable | AC-3 |
| **O4** | Cerbero R2 efectivo en ambos caminos | AC-4 |
| **O5** | Fase 2 read_only + quota fail-closed + agnóstica | AC-5 |
| **O6** | Proyección F5 y QA genoma verde | AC-6 |
| **O7** | Cold test Fase 1 + Fase 3 limpio | AC-7 |
| **O8** | Binarios forjados/resellados y tests verdes | AC-8 |
| **O9** | Barrera P7 intacta | AC-9 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `audit-deterministic-snapshot`, `cognitive-readonly-audit`, `audit-report-persist` (`actions-contract v1.3.0`, `context: quality-assurance`, `capabilities[]`, `inputs`/`outputs`, sin binario nuevo, `cognitive-readonly-audit` sin invocación LLM/agente) y `system-deep-audit`, `wave-zero-probe` (`process-contract v1.5.0`) creados vía `entity-manager` con UUIDv4, filas en índices, entrada en `SddIA/evolution/` y evento `Domain_Entity_*`. |
| **AC-2** | Ambos procesos: `workspace_template`, `context: [quality-assurance]`, inputs base `stop_after`/`resume`/`execution_id`, fases `snapshot` → `cognitive_audit` → `persist` con `id` snake_case; Fase 1/3 `delegates_to: ["tool:sddia-audit-kit"]`, Fase 2 solo `agent:*`. `profile` ∈ {`red-team-security`, `constitutional-drift`, `pruning-man30`, `lab-meta-telemetry`}; `axes` = 4 elementos, permutación sin duplicados del mismo enum; fuera de enum/cardinalidad → rechazo pre-ignición. |
| **AC-3** | `try_invoke_delegates` construye `{meta:{schemaVersion:"2.0",entityKind:"tool",entityId}, request:{op,…}}` desde `phase_invocations` (§3.1) de forma genérica; Fase 1 envía `op: snapshot` y Fase 3 `op: persist` con `audit_report_payload` + `narrative_md` de inputs; fases sin `phase_invocations` conservan el comportamiento actual (sin regresión). |
| **AC-4** | Gate por-op tabulado: `#snapshot` exige `quality-assurance`; `#persist` exige `quality-assurance` + grant `tool:sddia-audit-kit#persist`; op desconocida/vacía/`seal` → `CERBERO_RBAC_DENIED` + dead-letter; aplicado en `invoke_capability` y en `try_invoke_delegates`; tests AUT-328 de `sw-cycle-persist` verdes sin cambiar aserciones. |
| **AC-5** | Fase 2 `read_only` por defecto con guardia mecánica post-fase (mutación fuera de `workspace_path` → `failed`); `PROVIDER_QUOTA_EXCEEDED` → fase y ejecución `failed` sin failover; 0 menciones a proveedores/modelos comerciales y 0 `tracker-operations` en las 5 entidades. |
| **AC-6** | Las 5 entidades aparecen en `sddia-qa capabilities-manifest --json` (F5); verdes `gate-entity-no-anemia`, `verify-process-integrity`, `verify-tools-index --json`, `verify-capability-contracts`. |
| **AC-7** | Cold test Fase 1 + Fase 3 (`stop_after`/`resume`, mismo `execution_id`) con par `audit-report.{md,json}` bajo `.SddIA/audits/<YYYY-MM>/<execution_id>/`, `.SddIA/audits/` ignorado, `git_status` vía git-manager sin cambios fuera del diff de rama (`worktree_clean: true`) y 0 escrituras Linear. |
| **AC-8** | Compilación selectiva `-p` (sin `--workspace`) `release` + `debug` con `CARGO_TARGET_DIR=SddIA/target`, resellado en ambos perfiles; `RUSTFLAGS="-Dwarnings"` tests `--lib` de crates tocados verdes; `verify-compiled-capsules --json` por invariante (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, sin número mágico). |
| **AC-9** | Barrera P7: 0 cambios en `execute-process/src/engine/handlers/`; 0 nuevos `match process_name` ni literales de proceso/tool en `execute-process`; 0 deps nuevas en `execute-process/Cargo.toml`; 0 cambios en `SddIA/tools/sddia-audit-kit/` y `SddIA/crates/sddia-audit-contracts/` (verificado con `git-manager diff_name_only`). |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-357** (Linear) |
| Semilla | **PBI-AUD-3** refinada (`refine-item` `529c8ea7-…`, verdict `refined`) |
| Dependencia | **AUT-356** / PBI-AUD-2 — `Done` (`accept-pr`), Argos APTO |
| Payload de fase = `inputs` crudos; sin `meta`/`op` | **L-GEN** (a) |
| `try_invoke_delegates` no pasa por Cerbero | **L-GEN** (b) / **L-R2** |
| `phase_invocations` (§3.1) no implementado en Rust | **L-GEN** (paridad contractual) |
| Sin modo `read_only` en `agent_runtime` | **L-RO** |
| `PROVIDER_QUOTA_EXCEEDED` ya fail-closed (AUT-352) | **L-QUOTA** (reutilizar) |
| `.SddIA/audits/` no ignorado | **L-WORKTREE** |
| HEAD de referencia DoR | `aeddafa1b27624ede3bfa5e342165d8e829e3187` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dédalo: `spec.md` / `plan.md` |
| `execution_id` | `fa30c670-6a24-49b4-83a2-414d2d998792` |

## No objetivos

- Generar hallazgos analíticos de auditoría reales o PBI candidatos.
- Modificar `tool:sddia-audit-kit` o `sddia-audit-contracts`.
- Resolver `action:` en `delegate_prefix`.
- Binder automático Fase 2→Fase 3 por fichero.
- Sellado/publicación inmutable del informe (IOTA/NFT).
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-356** (PBI-AUD-2) — `Done`; `tool:sddia-audit-kit`.
- **AUT-355** (PBI-AUD-1) — contrato `AuditReportPayload` (transitiva).
- **AUT-328** — gate granular `sw-cycle-persist` (no regresión).
- **AUT-352** — quota fail-closed. **AUT-354** — RBAC de contexto de cápsula.
- Norma `features-documentation-pattern`; clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Barrera P7 «Cero Engorde» (definición de la semilla AUT-357)
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
