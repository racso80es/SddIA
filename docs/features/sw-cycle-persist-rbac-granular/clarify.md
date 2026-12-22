---
feature_name: sw-cycle-persist-rbac-granular
created: "2026-12-22"
updated: "2026-12-22"
process: feature
purpose: Estabilización Mayeuta — AUT-328 Opción R2 RBAC granular por operación de sw-cycle-persist en Cerbero y entrada controlada en sddia-workspace-server
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/sw-cycle-persist-rbac-granular
persist_ref: docs/features/sw-cycle-persist-rbac-granular
pbi_ref: AUT-328
tracker_ref: AUT-328
execution_id: "5634b3b3-c628-4dc4-a61f-c78f49130752"
refinement_execution_id: "50a4e524-97e9-4814-9fd4-4dcacc373832"
norm_ref: features-documentation-pattern
architecture_ref: SDDIA-ARTIFACTS-ARCH-PRINCIPLES v1.3.0 (§6.4 Opción R2)
epic: FORJA-PERSISTENCIA-V2-BLOQUE1
mayeuta_verdict: ok
laudo: sw-cycle-persist-rbac-granular-r2
open_decisions: 0
depends_on:
  - AUT-324
  - AUT-327
---

# Clarificación — sw-cycle-persist-rbac-granular

Transcript Mayeuta (2026-12-22). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: tracker **AUT-328** (`refine-item` `50a4e524-97e9-4814-9fd4-4dcacc373832`, verdict `refined`, `open_questions: []`).
Dependencias cerradas: **AUT-324** / `docs/fixes/aut-324` (`validacion.md` global **APTO**) y **AUT-327** / `docs/features/sw-cycle-persist-v2` (`validacion.md` global **APTO**, 2026-12-22).
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: `.SddIA/state/tracker-outbound/AUT-328.jsonl`.
Baseline de semilla: `39bf78cb`. Workspace-init recreó rama `feat/sw-cycle-persist-rbac-granular` desde `main`; `git_status` vía `skill:git-manager` muestra únicamente `?? docs/features/sw-cycle-persist-rbac-granular/`.
Esta parada: `clarify.md` + `objectives.md` en patrón v1 vigente de este expediente (solo `.md`); diseño Dedalo después. La entrega R2 es producto de la feature, no licencia de esta fase para emitir pares `.json` aquí.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `sw-cycle-persist-rbac-granular` |
| Rama | `feat/sw-cycle-persist-rbac-granular` |
| `persist_ref` | `docs/features/sw-cycle-persist-rbac-granular` (`PersistKind::Feature`) |
| Tracker | **AUT-328** (Linear) |
| Épica | `FORJA-PERSISTENCIA-V2-BLOQUE1` |
| Spec constitucional | `SDDIA-ARTIFACTS-ARCH-PRINCIPLES` v1.3.0 (§6.4 Opción R2); persistencia de esa spec bajo `docs/` fuera de alcance |
| `execution_id` | `5634b3b3-c628-4dc4-a61f-c78f49130752` |
| Refine previo | `50a4e524-97e9-4814-9fd4-4dcacc373832` — DoR feature cerrado |
| Dependencias | **AUT-324** APTO — `context: filesystem-ops`, ELF canónico `sw-cycle-persist`. **AUT-327** APTO — ops v2 `read` / `write` / `patch_state` / `seal` / `validate` |
| Stop planning | esta parada: estabilización; Dedalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| Proceso `feature` reparte fases: estabilización → `agent:mayeuta` (`clarify.md`/`objectives.md`); diseño → `agent:dedalo` (consume cuerpo de `objectives.md` como `refined_requirements`) | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |
| `resolve_requester_policies` lee `target_executor_rbac.allowed_policies` o `context[]` del proceso. Ausente `allowed_ops` | `SddIA/engine/execute-process/src/engine/cerbero_di_rbac.rs` |
| `provider_allowed_for_requester` autoriza el proveedor completo: regla especial `action:crypto-broker` exige `cryptography-broker`; resto por intersección de `context`. Sin comprobación de operación ni de `tool:sw-cycle-persist#<op>` | mismo fichero, ancla semilla `:148-277` |
| `validate_di_rbac` recorre bindings; si el proveedor no está permitido emite `CerberoDiCode::RbacDenied` (`CERBERO_RBAC_DENIED`). `write_cerbero_di_dead_letter` publica `Cerbero_Di_Rbac_Failed` | mismo fichero |
| Tests vivos de Cerbero DI cubren deny por contexto (`ac_r5_gate_pass_cerbero_deny`) y allow por intersección (`ac_r5_allow_when_context_matches`). Ausentes casos de `seal` y de ops ordinarias de `sw-cycle-persist` | `cerbero_di_rbac.rs` módulo `tests` |
| Tool `sw-cycle-persist` declara `context: "filesystem-ops"`; índice replica ese contexto; hash `sha256:3712e44d…`; uuid `c4a8f2e1…` | `SddIA/tools/sw-cycle-persist.md`; `SddIA/tools/index.md` |
| Proceso `feature` declara `context`: `ecosystem-evolution`, `filesystem-ops`, `source-control`. Un solicitante con `filesystem-ops` hoy autoriza el proveedor completo | `process/feature.md`; `provider_allowed_for_requester` |
| Cápsula: envelope `meta` 2.0 obligatorio; `CapsuleOp` tipado con ops v1 (`resolve_persist_ref`, `read_validacion`, `check_open_acs`, `verify_diff_seal`, `reseal_validacion`) y v2 (`read`, `write`, `patch_state`, `seal`, `validate`). Dispatch no consulta Cerbero | `SddIA/tools/sw-cycle-persist/src/main.rs`; `capsule_ops.rs` |
| Package cápsula `sw-cycle-persist-capsule`; `[[bin]] name = "sw-cycle-persist"`. Librería package `sw-cycle-persist` | `SddIA/tools/sw-cycle-persist/Cargo.toml`; crate `crates/sw-cycle-persist/Cargo.toml` |
| En disco: ELF `SddIA/target/release/sw-cycle-persist` y `SddIA/target/debug/sw-cycle-persist`. En release coexisten residuales `sw-cycle-persist-capsule` (AUT-324: residual no es SSOT; `target/` no se versiona) | listados MCP `SddIA/target/{release,debug}` |
| `SERVER_CONTEXTS` = `filesystem-ops`, `source-control`, `system-operations`. `tool_context` solo reconoce prefijos `fs_`, `git_` y `run_check`. `cerbero_allow_tool` niega cualquier otro nombre | `SddIA/tools/sddia-workspace-server/src/cerbero.rs:3-7,37-55` |
| `validate_entity_manager_argv` rechaza `--tool` / `--tool=` con `CERBERO_DENY: --tool not authorized via run_check` (L115-117) | mismo fichero |
| `method_tools_list` publica `fs_*`, `git_status` y `run_check`. `method_tools_call` exige `cerbero_allow_tool` y despacha solo esas superficies; nombre desconocido → `CERBERO_DENY: tool not permitted` | `SddIA/tools/sddia-workspace-server/src/server.rs` |
| `resolve_native_capsule` busca ELF bajo `SddIA/target/{release,debug}/<name>`; `invoke_skill` lanza el ELF con stdin JSON. El servidor ya usa esa vía para `filesystem-manager`, `git-manager` y `shell-executor`. No hay invocación gobernada de `sw-cycle-persist` | `capsules.rs:8-65`; `server.rs` |
| AUT-324 `validacion.md` global **APTO** (contexto `filesystem-ops` + ELF canónico). AUT-327 `validacion.md` global **APTO** (ops duales v2). Canal tracker de ambas cierra con `accept-pr` | `docs/fixes/aut-324/validacion.md`; `docs/features/sw-cycle-persist-v2/validacion.md`; `.SddIA/state/tracker-outbound/AUT-324.jsonl`; `AUT-327.jsonl` |
| Spec `SDDIA-ARTIFACTS-ARCH-PRINCIPLES` no está materializada bajo `docs/` ni `SddIA/principles/` del piloto | listados MCP |
| Este `persist_ref` arranca con `objectives.md` mínimo de workspace-init; sin ninguno de los 4 `.json` → época v1 de este expediente | listado MCP + `git_status` |
| Canal tracker | `.SddIA/state/tracker-outbound/AUT-328.jsonl` (refine-item + lifecycle feature) |
| Semilla canónica | `.SddIA/workspaces/refine-item/50a4e524-97e9-4814-9fd4-4dcacc373832/item.refined.md` |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Bifurcar el ELF (`sw-cycle-persist-seal` u homólogo) para aislar el sellado | *Ruptura de binario único R2* | **L-ELF** — un único ELF canónico `sw-cycle-persist`; la segregación vive en Cerbero, no en binarios. |
| L-02 | Tratar `filesystem-ops` como permiso implícito de `seal` | *Escalada de privilegio* | **L-SEAL** — `filesystem-ops` por sí solo no autoriza `seal`; el sellado exige política explícita (`tool:sw-cycle-persist#seal` o `allowed_ops` equivalente). |
| L-03 | Abrir `--tool` genérico vía `run_check` para llegar a la cápsula | *Agujero de aduana MCP* | **L-DENY** — `--tool` sigue `CERBERO_DENY` (L115-117); la entrada nueva es superficie gobernada, no bypass de `run_check`. |
| L-04 | Dejar `cerbero_allow_tool` en `false` para todo lo que no sea `fs_*`/`git_*`/`run_check` y a la vez pretender invocar `sw-cycle-persist` | *Entrada inexistente* | **L-ENTRY** — se habilita entrada controlada al ELF único; herramientas arbitrarias siguen denegadas. |
| L-05 | Reabrir DTOs v2, `DualArtifactStore` o el contexto/ELF de AUT-324 | *Reapertura de dependencias* | **L-DEP** — AUT-324 y AUT-327 se consumen cerradas; este corte añade RBAC y aduana MCP. |
| L-06 | Clasificar `reseal_validacion` como ordinaria o como vía de sellado v2 | *Privilegio lateral* | **L-RESEAL** — `reseal_validacion` no entra en el conjunto ordinario R2; permanece prohibida en época v2 (`reseal_forbidden_in_v2`). |
| L-07 | Degradar el deny de `seal` a warn o fail-open | *Fail-open* | **L-CLOSED** — intento no autorizado: `CerberoDiCode::RbacDenied` / `CERBERO_RBAC_DENIED` (DI) o `CERBERO_DENY` (workspace-server) y dead-letter cuando el camino DI ya lo emite. |
| L-08 | Escribir pares `.json` en este expediente de estabilización | *Norma v2 opcional + fase solo narrativa* | **L-DOCS-NOW** — esta fase escribe solo `.md`. El expediente permanece v1 mientras no exista ninguno de los 4 `.json`. |
| L-09 | Fijar conteo mágico de binarios en ACs | *Oráculo frágil* | **L-CAPSULE** — `binary_count == crate_count`, `stale/missing: 0`, `success: true`. |
| L-10 | Materializar PBI en `docs/todos/` o emitir semilla Kaizen desde Mayeuta | *Provider Linear / KM* | **L-TRACKER** — `pbi_ref: AUT-328`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| L-11 | Cerrar ya la forma `tool:sw-cycle-persist#<op>` frente a `allowed_ops` y el nombre MCP | *Diseño prematuro* | **L-DESIGN** — invariantes aquí; forma de política y nombre de superficie los cierra Dedalo. |
| L-12 | Persistir `SDDIA-ARTIFACTS-ARCH-PRINCIPLES` bajo `docs/` o añadir un contexto Cerbero nuevo (`seal-ops`) | *Fuera de alcance de semilla / matriz vigente* | **L-SCOPE** — la spec constitucional no se materializa; la matriz `execution-contexts.md` no se amplía en este corte. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Implementar la Opción R2: RBAC granular por operación de `sw-cycle-persist` en Cerbero DI y entrada controlada en `sddia-workspace-server`, sobre un único ELF, apoyándose en AUT-324 y AUT-327. |
| **L-GRANULAR** | La autorización de `tool:sw-cycle-persist` deja de ser solo intersección de `context`. Cerbero resuelve políticas del solicitante y distingue la operación pedida (`tool:sw-cycle-persist#<op>` o `allowed_ops` equivalente). |
| **L-ORDINARY** | Conjunto ordinario R2: `read`, `write`, `patch_state`, `validate`. Allow con permiso ordinario (contexto `filesystem-ops` del proveedor, más la política de operación que fije Dedalo). |
| **L-SEAL** | `seal` es operación privilegiada. Exige permiso explícito de sellado. `filesystem-ops` solo no basta. |
| **L-V1OPS** | Ops v1 de solo lectura / resolución (`resolve_persist_ref`, `read_validacion`, `check_open_acs`, `verify_diff_seal`) no se tratan como `seal`. Su inclusión en la superficie MCP la fija Dedalo sin relajar **L-SEAL**. |
| **L-RESEAL** | `reseal_validacion` queda fuera del conjunto ordinario; v2 sigue prohibiendo reseal. |
| **L-CRYPTO** | Se conserva la regla especial de `action:crypto-broker` y el allow por intersección de `context` para el resto de proveedores. |
| **L-CLOSED** | Intento no autorizado falla cerrado: DI → `CerberoDiCode::RbacDenied` / `CERBERO_RBAC_DENIED` y dead-letter; workspace-server → `CERBERO_DENY` para `seal` sin autorización, herramientas arbitrarias y `--tool`. |
| **L-ENTRY** | `sddia-workspace-server` ofrece entrada gobernada al ELF único `sw-cycle-persist` reutilizando `resolve_native_capsule` e `invoke_skill`. El perfil del servidor permite las ops ordinarias declaradas y deniega `seal` por defecto, salvo autorización explícita. |
| **L-KEEP** | Se conservan `SERVER_CONTEXTS`, `tool_context` y `cerbero_allow_tool` para `fs_*` / `git_*` / `run_check`. `validate_entity_manager_argv` sigue denegando `--tool` (L115-117). |
| **L-ELF** | Un único binario ELF canónico `sw-cycle-persist`. Package cápsula permanece `sw-cycle-persist-capsule`. Residual `sw-cycle-persist-capsule` en `target/` no es SSOT. |
| **L-DEP** | Bloqueantes: **AUT-324** APTO y **AUT-327** APTO. MAN-60 permanece contexto de Piso 2; no se reabre. |
| **L-CAPSULE** | Post-forja: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| **L-SCOPE** | Fuera: bifurcar el ELF; abrir `--tool` genérico vía `run_check`; persistir la spec constitucional bajo `docs/`; semillas Kaizen en `docs/todos/`; reabrir AUT-324/AUT-327; ampliar la matriz de contextos. |
| **L-TRACKER** | Canal **AUT-328**; sin fichero nuevo en `docs/todos/`. |
| **L-GIT** | Git solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | Tests unitarios en `cerbero_di_rbac.rs` verifican allow para `read`/`write`/`patch_state`/`validate` con permiso ordinario. |
| **AC-2** | Tests unitarios en `cerbero_di_rbac.rs` verifican `CERBERO_RBAC_DENIED` al invocar `seal` sin permiso de sellado, y allow de `seal` con política explícita (`tool:sw-cycle-persist#seal` o `allowed_ops` equivalente). |
| **AC-3** | Intento no autorizado en DI mantiene fallo cerrado `CerberoDiCode::RbacDenied` y emisión a dead-letter. La regla `action:crypto-broker` y el allow por `context` del resto de proveedores permanecen. |
| **AC-4** | Tests unitarios en `sddia-workspace-server` verifican la entrada controlada al ELF único `sw-cycle-persist`, el allow de operaciones ordinarias del perfil del servidor, y el rechazo fail-closed de `seal` (salvo autorización explícita) y de `--tool` no autorizados (`CERBERO_DENY`, L115-117). |
| **AC-5** | La entrada MCP reutiliza `resolve_native_capsule` e `invoke_skill`; `fs_*` / `git_*` / `run_check` siguen gobernados; no se bifurca el ELF. |
| **AC-6** | `cargo test -p execute-process -p sddia-workspace-server` en verde. |
| **AC-7** | `sddia-qa verify-compiled-capsules --json` con `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`, con un único binario ELF canónico para `sw-cycle-persist`. |

Oráculos mecánicos (para Dedalo/plan, no implementación aquí): tests `--lib` de `execute-process` (`cerbero_di_rbac`) y de `sddia-workspace-server` (`cerbero.rs` / servidor); `verify-compiled-capsules --json`. Cada AC de `spec.md`/`plan.md` declara oráculo mecánico ejecutable y captura en rojo antes de cambios productivos (`KZ-PRM-01`).

---

## D5 — Preguntas abiertas

Ninguna. DoR feature ya cerrado en refine-item (`open_questions: []`); Filtro A confirma anclaje (AUT-324/AUT-327 APTO; Cerbero aún autoriza el proveedor completo; workspace-server aún no expone `sw-cycle-persist`). La forma concreta de declarar `tool:sw-cycle-persist#<op>` frente a `allowed_ops`, el nombre de la superficie MCP de entrada, cómo el perfil del servidor expresa autorización explícita de `seal`, y si las ops v1 de lectura entran en esa superficie, los fija Dedalo respetando **L-GRANULAR** / **L-ORDINARY** / **L-SEAL** / **L-V1OPS** / **L-RESEAL** / **L-ENTRY** / **L-KEEP** / **L-ELF** / **L-DESIGN**.

---

## D6 — Handoff a Dedalo

Entradas: semilla `item.refined.md` (AUT-328), este `clarify.md`, `objectives.md`, `process/feature.md`, `cerbero_di_rbac.rs`, `sddia-workspace-server` (`cerbero.rs`, `capsules.rs`, `server.rs`), cápsula `SddIA/tools/sw-cycle-persist/`, genoma `sw-cycle-persist.md` (`filesystem-ops`), custodia `docs/fixes/aut-324/` y `docs/features/sw-cycle-persist-v2/`, `execution-contexts.md`, norma `features-documentation-pattern` 1.3.0.

Restricciones no relajables: ELF único; `seal` privilegiado; `filesystem-ops` no sella; `--tool` denegado; fail-closed; reutilizar `resolve_native_capsule`/`invoke_skill`; no reabrir AUT-324/AUT-327; invariante cápsulas sin número mágico; 0 abs host; sin KM desde Mayeuta/Tekton/Argos; sin materializar `docs/todos/`; este expediente de estabilización permanece en `.md` v1.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter) — vigente v1.3.0; este expediente permanece v1 en esta parada
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
- Materialización del piloto solo vía MCP `sddia-workspace-server`
