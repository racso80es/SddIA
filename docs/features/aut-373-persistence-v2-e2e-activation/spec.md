---
feature_name: aut-373-persistence-v2-e2e-activation
created: "2027-01-01"
updated: "2027-01-01"
process: feature
phase: Diseño de Blueprint
agent: dedalo
branch_name: feat/aut-373-persistence-v2-e2e-activation
persist_ref: docs/features/aut-373-persistence-v2-e2e-activation
pbi_ref: AUT-373
tracker_ref: AUT-373
norm_ref: features-documentation-pattern
depends_on:
  - AUT-372
enables:
  - PBI-5
status: ready_for_execution
dedalo_verdict: ok
execution_id: "bb169870-1af0-4d82-ad3a-5bfc23e6ac2d"
base: "a54f8722"
scope: "PBI-4e suite E2E convivencia V1ReadOnly/V2Strict, default v2, escritores duales plan/execution, grant Cerbero R2 seal"
effort_declared: M
effort_pbi: S
---
# Spec — AUT-373 (PBI-4e): suite E2E de convivencia v1 RO / v2 estricto, activación v2 y validación Cerbero R2 seal

Entradas: `objectives.md`, `clarify.md` (D0–D6, AC-1…AC-4), semilla refinada `AUT-373` (`refine-item` `8e83cb6e-b981-4e8c-9213-2382e097cc80`, verdict `refined`, hallazgos `WZ-E1-02`, `WZ-E2-04` y `WZ-E3-01`, acta `9c8b5eb8`). Canal tracker: `.SddIA/state/tracker-outbound/AUT-373.jsonl` (solo operaciones).

Abreviaturas de ruta:
- `EP = SddIA/engine/execute-process/src/engine`
- `SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src`
- `WSS = SddIA/tools/sddia-workspace-server`

Línea base verificada en diseño: rama `feat/aut-373-persistence-v2-e2e-activation`, `HEAD @ a54f8722`, `head_eq_main_eq_origin: true`. Oráculo `aut354_ac3_p7_line_budget` verde. `sddia-qa verify-contracts-parity --json` → `ok: true`, 19 schemas. `verify-compiled-capsules --json` → `success: true`, `binary_count: 43`, `crate_count: 43`, `stale_count: 0`, `missing_count: 0`. `sddia-aduana --lib cerbero_di_rbac` → **26 passed**. AUT-372 cerró implementación en `106634 / 109000`.

Este `persist_ref` permanece **V1** (`PersistKind::Feature`): esta fase escribe solo `spec.md` y `plan.md` (slots no pareados). No se emite `plan.json`.

Esfuerzo: el PBI declara `effort_est: S`. El delta real (default + escritores duales + intercept MCP + cierre de criteria + suite E2E) es **M**. No se recorta ningún AC.

---

## 1. Evidencia verificada (Filtro A)

| Hecho verificado | Impacto de diseño | Fuente |
|---|---|---|
| `resolve_genesis_schema_from`: input `cycle_schema` (`v2`/`v1`) gana; si ausente, `env_truthy` → V2; si no, **V1** | Default productivo sigue V1. AC-2 exige invertir el default | `SWCP/ops/epoch_io.rs`; test `optin_precedence_input_over_env` (`None, false` → V1) |
| `workspace_init` llama `resolve_genesis_schema_from(inputs.cycle_schema, env_truthy("SDDIA_CYCLE_PERSIST_V2"))` | El caller pasa un `bool`; hay que distinguir env ausente / truthy / falsy explícito | `EP/workspace_init.rs` |
| `census`: `New` si no hay ningún `{slot}.{md,json}` de `PAIRED_SLOTS`; si no, `detect_epoch` | El default nuevo solo aplica en `New`. Históricos no se convierten (**L-AUTH**, **L-V1RO**) | `SWCP/ops/epoch_io.rs` `census` |
| `detect_epoch`: `V2Strict` si hay algún `{slot}.json`; `V1ReadOnly` si solo `.md`; `.json` + `.md` huérfano de otro slot → `MixedSchemaVersion` | Un `plan.md` o `execution.md` sin `.json` en directorio v2 aborta el ciclo | `SWCP/epoch.rs` |
| `PAIRED_SLOTS = [objectives, plan, execution, validacion]`. `clarify` / `spec` / `implementation` permanecen solo `.md` | Escritores duales cubren `plan` y `execution`. Mayeuta que reescribe `objectives.md` en V2 también debe pasar por el store dual | `SWCP/slots.rs`; `features-documentation-pattern` 1.3.0 |
| `DESIGN_PROJECTION_FILES = ["spec.md", "plan.md"]`. La proyección hace `fs::copy` de `plan.md` y **no** menciona `plan.json` | En V2 la copia solo-`.md` deja el par incompleto o mixto. La proyección debe rematerializar el par | `EP/agent_runtime.rs` |
| MCP `fs_write` / `fs_patch` delegan en `filesystem-manager` sin censo de época. `WSS/Cargo.toml` no depende de `sw-cycle-persist` | Interceptar escrituras de slots pareados en V2. Añadir dep en `WSS` (fuera de P7) | `WSS/src/server.rs`; `WSS/Cargo.toml` |
| `write_pair` ya escribe par vía `FsDualArtifactStore::write`. `directory_write_gate` rechaza mixto y directorio legacy v1 | Escritores de agentes reutilizan `write_pair`. En V1 el intercept **no** llama `write_pair` | `SWCP/ops/epoch_io.rs`; `SWCP/fs_dual_store.rs` |
| `PlanPayloadV2`: `feature_name` + `phases[{id,name,intent,delegates_to,status}]`. `validate_plan_payload` exige `phases` no vacío | Extractor determinista desde `plan.md` (frontmatter `phases` + tabla) | `SWCP/dto_v2/plan.rs` |
| `ExecutionPayloadV2`: `feature_name`, `items_applied[{id,task_id,status,commit_sha}]`, `phases_closed` | Extractor desde `execution.md`. `apto_coherence` v2 cierra fase `in_progress` si `phases_closed` contiene el id | `SWCP/dto_v2/execution.rs`; `SWCP/ops/epoch_gates.rs` `check_phases` |
| `check_open_acs` / `open_acs_v2` tratan `criteria.status == open` como AC abierto. Génesis deja todos `open` | Sin cierre de criteria, `evaluate_apto_coherence_v2` falla `AcPartial` aunque validacion sea APTO | `SWCP/ops/check_open_acs.rs`; `epoch_gates.rs` |
| PPR v2 escribe par `validacion` y **no** cierra criteria | Tras PPR APTO hay que `patch_state` de `objectives` | `EP/ppr_review_verdict.rs`; `ppr_v2_apply_after_verdict` |
| Productores AUT-370 ya emiten pares `objectives` y `validacion` en V2. Gates AUT-371 y sello AUT-372 ya son epoch-aware | Este PBI no reabre digest, CI ni DCC salvo el cierre de criteria post-PPR | `validacion.md` APTO de AUT-370/371/372 |
| DCC sella vía helper in-process `seal_or_reseal_validacion_v2`, no vía ELF `op: seal` | DCC **no** necesita el grant. El grant vive en invocaciones ELF/MCP de `seal` | AUT-372 `spec.md` §4; `SWCP/ops/seal_validacion_v2.rs` |
| Cerbero R2: `filesystem-ops` autoriza ops ordinarias; `seal` exige `tool:sw-cycle-persist#seal` o `allowed_ops`; sin grant → `CERBERO_RBAC_DENIED` / `seal-grant-missing` | AC-3 reutiliza tests existentes y añade aserción contractual de procesos de ciclo | `SddIA/engine/sddia-aduana/src/engine/cerbero_di_rbac.rs` |
| Workspace-server: `PersistServerProfile::default().allow_seal == false`; `seal` denegado salvo perfil explícito | MCP de agentes de ciclo no sella | `WSS/src/cerbero.rs`; test `ac_aut328_mcp_denies_seal_by_default` |
| Contratos `feature`, `bug-fix`, `refactorization` declaran `filesystem-ops` y **no** declaran `tool:sw-cycle-persist#seal`. `delivery-close-cycle` declara solo `ecosystem-evolution`. Tool `sw-cycle-persist.md` declara `context: filesystem-ops` | No se concede `seal` a agentes de ciclo. No se amplía `execution-contexts.md` | frontmatter de esos `.md` |
| `PersistRef::parse_existing("docs/refactor/<slug>")` acepta alias, conserva `relative_path` y no renombra. Fixture `docs/refactor/man-59-capsule-json-io-v2-defaults/` solo `.md` | Suite E2E lee el alias; escritura canónica nueva permanece `docs/refactors/` | `SWCP/persist_ref.rs`; `fs_list` |
| Fixture `docs/features/fixture-lab-done-gate-lab/` solo `objectives.md` + `validacion.md` | Regresión V1ReadOnly de solo lectura | `fs_list` |
| Este persist, AUT-370/371/372: solo `.md`, sin `.json` de slot | **L-V1RO**: no convertir | `fs_list` |
| Barrera P7 viva: `aut354_ac3_p7_line_budget` verde; `sw-cycle-persist` ya es dependencia de `execute-process` | Helpers en `SWCP`; tests largos en `execute-process/tests/`; `0` deps nuevas en `execute-process/Cargo.toml` | `run_check`; `execute-process/Cargo.toml` |
| `sddia-qa run-cargo-test` deniega `--test` (hallazgo AUT-372) | Suite de integración se oracula con filtros de nombre (`ac1_`, `ac2_`, …) | AUT-372 `validacion.md` |

---

## 2. Decisiones de diseño vinculantes (cierran `clarify.md` D5/D6)

| ID | Regla normativa |
|---|---|
| **DD-DEFAULT** (`L-DEFAULT`) | En censo `New`, génesis productiva emite **V2** sin exigir `SDDIA_CYCLE_PERSIST_V2` ni `cycle_schema: v2`. Precedencia exacta en §3. Escape de laboratorio: `cycle_schema: v1` **o** `SDDIA_CYCLE_PERSIST_V2` falsy explícito (`0`/`false`/`no`/`off`). CI y runtime de producto, sin input, nacen v2. |
| **DD-AUTH** (`L-AUTH`) | En expedientes existentes la autoridad sigue siendo censo / `detect_epoch`. El default nuevo **no** convierte históricos. |
| **DD-V1RO** (`L-V1RO`) | Este `persist_ref`, fixtures `fixture-lab-*`, alias `docs/refactor/man-59-…` y persist AUT-370/371/372 permanecen v1. Esta fase escribe solo `spec.md` y `plan.md`. |
| **DD-WRITERS** (`L-WRITERS`) | En `V2Strict`, escritores de `plan` (Dedalo / proyección MCP / `fs_write`) y `execution` (Tekton / `fs_write`) emiten el **par** `{slot}.json` + `{slot}.md` vía `write_pair`. Un `.md` pareado sin `.json` es `MixedSchemaVersion` fail-closed. En `V1ReadOnly` se conserva escritura solo-`.md`. `spec.md`, `clarify.md` e `implementation.md` siguen solo `.md`. Mecanismo exacto en §4. |
| **DD-OBJECTIVES-REWRITE** | Si Mayeuta (u otro agente) reescribe `objectives.md` en V2, el intercept **no** deja el `.md` huérfano: `write_pair` con payload leído `Full` del `objectives.json` existente y narrativa nueva. Los `status` de criteria se preservan. |
| **DD-VALIDACION-REWRITE** | Si un agente reescribe `validacion.md` en V2 y ya existe `validacion.json`, `write_pair` conserva el payload `Full` y actualiza solo la narrativa. Si `validacion.json` está ausente, fail-closed (PPR es el productor). |
| **DD-CRITERIA-CLOSE** | Tras PPR v2 con `global == apto`, helper `close_objectives_criteria_from_validacion` hace `patch_state` de `objectives`: cada criterion cuyo `id` coincide con un check cerrado (`apto` / `not_applicable`) pasa a `closed`. Criteria sin check cerrado permanecen `open`. `narrative_sha256` de `objectives.md` intacto. |
| **DD-E2E** (`L-E2E`) | Oráculo preferente: tests de integración `SddIA/engine/execute-process/tests/aut373_persistence_v2_e2e.rs` (fuera de P7) más vacunas `--lib`. **No** se exige smoke de proceso `execute-process --process feature` en vivo (DCC/`accept_pr` dependen de git/gh). El ciclo se recorre por API pública sobre `TempDir` + fixtures de repo en solo lectura. |
| **DD-ALIAS** (`L-ALIAS`) | `PersistRef::parse_existing("docs/refactor/<slug>")` sigue aceptando el alias. La regla binaria v1/v2 aplica igual que en `docs/refactors/`. Escritura canónica nueva permanece plural. |
| **DD-SEAL-E2E** (`L-SEAL-E2E`) | En el ciclo v2 de la suite, `validacion` se sella (`validated_*_sha`, `diff_digest`, `sealed.payload_sha256 == integrity.state_sha256`) y los gates AUT-371 / sello AUT-372 quedan verdes. |
| **DD-GRANT** (`L-GRANT`) | AC-3 verifica el grant R2 con pruebas deterministas ya existentes (`ac_aut328_deny_seal_without_grant`, `ac_aut328_allow_seal_with_hash_token`, `ac_aut328_allow_seal_with_allowed_ops`, `ac_aut328_mcp_denies_seal_by_default`) y añade aserción contractual: `feature` / `bug-fix` / `refactorization` / `delivery-close-cycle` **no** declaran `tool:sw-cycle-persist#seal`. `filesystem-ops` solo **no** sella. No se amplía `execution-contexts.md`. DCC no invoca ELF `seal`. |
| **DD-P7** (`L-P7`) | `0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/` (incl. `imprenta.rs`), `0` handlers y `0` dependencias nuevas en `execute-process/Cargo.toml`. Techo `109_000` LOC. Helpers en `SWCP`. Tests largos en `execute-process/tests/`. `WSS` puede añadir dep a `sw-cycle-persist` (fuera de `walkdir_rs`). |
| **DD-CAPSULE** (`L-CAPSULE`) | `KA-TOR-01`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. Blast radius: recompilar y sellar `sw-cycle-persist-capsule`, `execute-process`, `sddia-qa`, `sddia-artifacts` **y** `sddia-workspace-server` en `release`+`debug`. |
| **DD-TEL** (`L-TEL`) | `WZ-TEL-01` fuera de Bloque 2. |
| **DD-TEST** (`L-TEST`) | Vacunas `--lib` vía `sddia-qa run-cargo-test` para `sw-cycle-persist`, `sw-cycle-persist-capsule`, `execute-process` y `sddia-qa`. `--lib` de `execute-process` **siempre filtrado**. Suite E2E por filtros de nombre. Prohibido pipe sin `set -o pipefail`. |
| **DD-GIT** (`L-GIT`) | Git de producto vía `skill:git-manager`. Esta fase Dedalo no muta git. |

---

## 3. Default de génesis (D6.1 / DD-DEFAULT)

Sustituir la firma actual `resolve_genesis_schema_from(input, env_truthy: bool)` por un flag de tres estados. El `bool` actual no distingue env ausente de env falsy.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CyclePersistEnv {
    Absent,
    Truthy, // 1|true|yes|on
    Falsy,  // 0|false|no|off
}

pub fn classify_cycle_persist_env(raw: Option<&str>) -> CyclePersistEnv;

pub fn resolve_genesis_schema_from(
    input: Option<&str>,
    env: CyclePersistEnv,
) -> Result<GenesisSchema, String>;
```

Precedencia:
1. `cycle_schema` trim + minúsculas: `v2` → V2; `v1` → V1; otro no vacío → `CYCLE_SCHEMA_INVALID`. El input **gana** sobre el env.
2. Input ausente o vacío + `CyclePersistEnv::Falsy` → **V1** (escape de laboratorio).
3. Cualquier otro caso (env ausente, truthy, o valor no reconocido) → **V2**.

`workspace_init` deja de pasar `env_truthy(...)`. Clasifica `std::env::var("SDDIA_CYCLE_PERSIST_V2").ok()` con `classify_cycle_persist_env`.

Tests a actualizar / añadir en `SWCP` `--lib`:
- `default_absent_env_is_v2`: `resolve_genesis_schema_from(None, Absent) == V2`
- `explicit_env_falsy_is_v1`: `Falsy` → V1
- `input_v1_wins_over_default_v2`: `Some("v1"), Absent` → V1
- `input_v2_still_v2`; `Some("x")` sigue `Err`
- El test histórico `optin_precedence_input_over_env` se reescribe a la nueva firma; `None + false → V1` **deja de ser** el oráculo.

Tests AUT-370 `genesis_without_optin_is_v1_byte_identical` y `reentry_v1_with_optin_stays_v1` siguen válidos: pasan `GenesisSchema::V1` explícito al writer, no consultan el default.

Censo `V1` existente + default V2 → sigue V1 (**L-V1RO**). Reentrada V2 no reescribe.

---

## 4. Escritores duales de `plan` / `execution` (D6.2 / DD-WRITERS)

### 4.1 Helpers de dominio (`SWCP`, 0 LOC P7)

Nuevo módulo `SWCP/ops/agent_writers.rs`, exportado en `ops/mod.rs`:

```rust
pub fn extract_plan_payload_from_md(narrative_md: &str, feature_name: &str)
    -> Result<PlanPayloadV2, String>;
pub fn extract_execution_payload_from_md(narrative_md: &str, feature_name: &str)
    -> Result<ExecutionPayloadV2, String>;

/// Si census V1: escribe solo `{slot}.md` (comportamiento actual).
/// Si census V2: extrae payload y `write_pair`.
/// Si Mixed: Err fail-closed.
/// slots admitidos: objectives | plan | execution | validacion.
pub fn materialize_agent_slot_epoch_aware(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    slot: &str,
    narrative_md: &str,
    agent: &str,
    execution_id: &str,
) -> Result<(), String>;

pub fn close_objectives_criteria_from_validacion(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    agent: &str,
    execution_id: &str,
) -> Result<usize, String>; // número de criteria cerrados
```

Reglas de extracción (std puro, sin `regex`, deterministas):

**plan.md**
1. `feature_name` = argumento, o frontmatter `feature_name`.
2. Fases: frontmatter `phases` si es lista de ids (`T0`, `T1`, …) **o** lista de mapas con `id`. Completar `name`/`intent` desde la tabla del cuerpo cuya primera celda es el id (`**T0**` o `T0`).
3. `delegates_to`: columna homónima si existe; si no, `[]`.
4. `status`: frontmatter/tabla (`pending`/`in_progress`/`done`/`blocked`, case-insensitive; `done`/`hecho` → `Done`). Default `Pending` en diseño; `Done` si la celda de estado es `done`.
5. `phases` vacío → `PLAN_PHASES_EMPTY` (fail-closed; no se inventa fase).

**execution.md**
1. `items_applied`: frontmatter `items_applied` si es lista de mapas; si no, filas de tabla con id de tarea (`T0`…) y estado `applied`/`skipped`/`blocked`. `commit_sha` si hay SHA-40; si no, `None`.
2. `phases_closed`: frontmatter `phases_closed`, o ids de fase con estado `done` en la tabla, o ids de `items_applied` con `applied` cuyo `task_id` coincide con una fase.
3. Lista `items_applied` vacía es válida (el DTO no la exige); `feature_name` no vacío.

**objectives / validacion en V2** (DD-OBJECTIVES-REWRITE / DD-VALIDACION-REWRITE): no se re-extrae el payload desde la narrativa; se lee `Full` el `.json` existente y se `write_pair` con narrativa nueva.

### 4.2 Intercept MCP (`WSS`, 0 LOC P7)

`WSS/Cargo.toml` añade `sw-cycle-persist` (path relativo). Adaptador local `WorkspaceArtifactFs` implementa `ArtifactFsPort` con `write_bytes_atomic` (mismo contrato que `RepoArtifactFs`).

En `fs_write` y `fs_patch`, tras validar args y **antes** de `filesystem-manager`:
1. Si `target_path` no casa `docs/{features,fixes,refactor,refactors}/<slug>/{objectives,plan,execution,validacion}.md` → ruta actual intacta.
2. `PersistRef::parse_existing` del directorio. Parse fallido → ruta actual.
3. `census`. `Err` (mixto) → tool error fail-closed, sin escritura.
4. `V1` o `New` → ruta actual (solo `.md`). Génesis New de objectives sigue siendo `workspace_init`, no el agente.
5. `V2` → **no** llamar `filesystem-manager`. Invocar `materialize_agent_slot_epoch_aware`. `execution_id` = env `SDDIA_EXECUTION_ID` si presente; si no, `mcp-workspace-server`. `agent` = `mcp:fs_write` / `mcp:fs_patch`.
6. `fs_patch` en V2: leer narrativa actual, aplicar el parche en memoria, materializar el par. Si el parche no produce narrativa válida → error, sin escritura parcial.

`spec.md` / `clarify.md` / `implementation.md` / `_agent_handoff.md` no entran al intercept.

### 4.3 Proyección MCP de diseño (`EP/agent_runtime.rs`, P7)

`project_mcp_design_artifacts_from_root`:
- `spec.md`: copia actual intacta.
- `plan.md`: si `census == V2`, **no** `fs::copy` aislado. Leer narrativa origen y `materialize_agent_slot_epoch_aware(..., "plan", ...)`. Si `census == V1`, copia actual. Mixto → error (hoy se ignora con `let _ =`; en V2 el error debe registrarse; no se degrada a copia solo-`.md`).

Tras la fase de Ejecución, si el runtime proyecta `execution.md` por el mismo canal de caché, aplicar la misma bifurcación. Si hoy no hay proyección de `execution.md`, el intercept MCP cubre la escritura del agente.

### 4.4 Cierre de criteria (DD-CRITERIA-CLOSE)

Tras `ppr_v2_apply_after_verdict` exitoso y `global` APTO:
`close_objectives_criteria_from_validacion`:
1. `read_payload` Full de `objectives` y `validacion`.
2. Check cerrado = `outcome` apto o not_applicable (misma noción que `CheckOutcome::is_closed` si existe; si no, apto/not_applicable).
3. `patch_state` de objectives con criteria actualizados. Producer `execute-process:ppr-review-verdict`.
4. No mutar `objectives.md`.

Sin este paso, AC-2 no cierra: `evaluate_apto_coherence_v2` exige `open_ids` vacío.

### 4.5 Fail-closed

- Mixto → error, cero fallback v1.
- Extractor de plan sin fases → error, no se escribe `.md` solo.
- V2 + `execution_id` ausente en writers de productor de motor → `V2_PRODUCER_EXECUTION_ID_MISSING`. En intercept MCP se admite el fallback `mcp-workspace-server` porque el agente IDE no siempre inyecta el id; el envelope queda trazable.

---

## 5. Suite E2E (D6.3 / DD-E2E)

Fichero: `SddIA/engine/execute-process/tests/aut373_persistence_v2_e2e.rs`.

No se invoca el proceso `feature`/`bug-fix` completo (git, DCC, `gh`). El arco AC-1 se cubre encadenando APIs ya públicas sobre fixtures:

| Paso del arco | API / oráculo |
|---|---|
| Génesis v2 default | `resolve_genesis_schema_from(None, Absent)` + `wire_objectives_relative(..., V2, ...)` |
| `spec.md` | escritura solo `.md` (slot no pareado) |
| `plan` | `materialize_agent_slot_epoch_aware` → par `{json,md}`; `detect_epoch == V2Strict` |
| `execution` | igual para `execution`; `lifecycle_forge_artifacts_ready_v2` |
| `validacion` | `write_validacion_v2` / PPR v2 |
| Cierre criteria | `close_objectives_criteria_from_validacion`; `check_open_acs` vacío |
| Gates | `inspect_gate_epoch` + `evaluate_apto_coherence_v2` |
| `diff_seal` | `seal_or_reseal_validacion_v2` + `verify_diff_seal_v2_strict` (FakeGit o TempDir git mínimo, mismo estilo AUT-372) |
| `delivery_close` / `accept_pr` | `validacion_ready_for_seal` epoch-aware + `validate_for_accept_pr_merge` / `verify_diff_seal_epoch_aware` sobre el fixture v2 |

Casos mínimos (nombres = filtros `run-cargo-test`):

| Caso | Cubre |
|---|---|
| `ac1_feature_v2_full_cycle_pairs_and_seal` | AC-1 feature V2Strict |
| `ac1_bugfix_v2_full_cycle_pairs_and_seal` | AC-1 bug-fix (`PersistKind::Fix`, raíz `docs/fixes/`) |
| `ac1_v1_fixture_lab_done_gate_lab_readonly` | AC-1 fixture V1; `detect_epoch == V1ReadOnly`; no aparece `.json` |
| `ac1_v1_alias_docs_refactor_man59_readonly` | AC-1 alias; `is_legacy_alias`; path histórico intacto |
| `ac1_orphan_plan_md_in_v2_is_mixed_fail_closed` | L-WRITERS |
| `ac2_default_genesis_without_env_writes_objectives_pair` | AC-2 |
| `ac2_explicit_v1_escape_stays_md_only` | DD-DEFAULT escape |
| `ac2_existing_v1_persist_not_converted_by_default` | L-AUTH / L-V1RO |
| `ac2_ppr_apto_closes_matching_criteria` | DD-CRITERIA-CLOSE |
| `ac2_seal_converges_payload_sha` | L-SEAL-E2E |
| `ac3_cycle_process_contracts_omit_seal_grant` | AC-3 contractual (lee frontmatter de `feature.md`, `bug-fix.md`, `refactorization.md`, `delivery-close-cycle.md`) |
| `ac3_filesystem_ops_alone_does_not_authorize_seal` | reusa `authorize_persist_operation` |

Fixtures de repo: lectura de `docs/features/fixture-lab-done-gate-lab/` y `docs/refactor/man-59-capsule-json-io-v2-defaults/` **sin mutar**. El resto en `tempfile::TempDir`.

Prohibido smoke de proceso como único oráculo de AC-1.

---

## 6. Grant Cerbero R2 (D6.4 / DD-GRANT)

Superficie exacta:
- Invocación ELF/MCP `tool:sw-cycle-persist` `op=seal`: exige `filesystem-ops` **y** grant `tool:sw-cycle-persist#seal` o `allowed_ops` con `seal`.
- MCP workspace-server: `allow_seal` default `false`.
- DCC / reseal pre-push: helper in-process; **no** pasan por Cerbero DI de `seal`; **no** se añade el grant a `delivery-close-cycle`.
- Agentes Mayeuta/Dedalo/Tekton/Argos: sin grant. Intercept MCP usa `write`/`patch_state` (ops ordinarias), nunca `seal`.

Cambios de contrato de proceso: **0**. `verify-contracts-parity --json` debe seguir `ok: true`.

Tests nuevos solo si falta la aserción contractual (`ac3_cycle_process_contracts_omit_seal_grant`). Los 26 tests `cerbero_di_rbac` y los tests MCP `ac_aut328_*` se reejecutan como regresión.

---

## 7. Barrera P7 y presupuesto delta LOC (D6.5)

Restricciones:
- `0` ficheros en `SddIA/sddia-core/`.
- `0 B` en `SddIA/sddia-io/`.
- `0` handlers nuevos en `EP/handlers/`.
- `0` deps nuevas en `execute-process/Cargo.toml` ni `sw-cycle-persist/Cargo.toml`.
- `0` cambios de esquema DTO v2.

Línea base: AUT-372 cerró **`106634 / 109000`**. Colchón `2366` LOC. Tekton mide el total exacto en T0 (el oráculo no imprime el total).

| Fichero en ámbito `walkdir_rs` (`execute-process`) | Delta objetivo | Delta máx | Propósito |
|---|---:|---:|---|
| `SddIA/engine/execute-process/Cargo.toml` | `0` | `0` | 0 deps nuevas |
| `EP/workspace_init.rs` | `+6` | `+12` | Clasificar env de tres estados |
| `EP/agent_runtime.rs` | `+35` | `+70` | Proyección `plan.md` epoch-aware |
| `EP/ppr_review_verdict.rs` | `+8` | `+16` | Cierre de criteria post-PPR APTO |
| `EP/cycle_persist/mod.rs` | `+6` | `+12` | Reexports de writers |
| `EP/handlers/*` | `0` | `0` | Inmutables |
| **Total `execute-process` (`walkdir_rs`)** | **`+55`** | **`+110`** | **`~106_689` obj / `<= 106_744` máx (`>= 2_256` LOC libres)** |

| Fuera de `walkdir_rs` (0 LOC P7) | Delta estimado | Propósito |
|---|---:|---|
| `SWCP/ops/agent_writers.rs` + `epoch_io.rs` (firma default) + `ops/mod.rs` | `+280..+420` | Default, extractores, intercept helpers, cierre criteria, tests `--lib` |
| `WSS/Cargo.toml` + `src/server.rs` + adaptador FS | `+80..+140` | Intercept `fs_write`/`fs_patch`; dep `sw-cycle-persist` |
| `SddIA/engine/execute-process/tests/aut373_persistence_v2_e2e.rs` | `+450..+700` | Suite AC-1..AC-3 |
| Contratos de proceso / `execution-contexts.md` / workflow YAML | `0` | Grant no se declara en agentes |

---

## 8. Matriz de pruebas y oráculos mecánicos (L-TEST / KZ-PRM-01)

Cada AC tiene oráculo ejecutable. Ola 0 captura rojo **antes** de cambios productivos (`oracle-red.log` bajo `persist_ref`).

| AC | Oráculo mecánico |
|---|---|
| **AC-1** | `ac1_feature_v2_full_cycle_pairs_and_seal` + `ac1_bugfix_v2_full_cycle_pairs_and_seal` + `ac1_v1_fixture_lab_done_gate_lab_readonly` + `ac1_v1_alias_docs_refactor_man59_readonly` + `ac1_orphan_plan_md_in_v2_is_mixed_fail_closed` |
| **AC-2** | `ac2_default_genesis_without_env_writes_objectives_pair` + `ac2_ppr_apto_closes_matching_criteria` + `ac2_seal_converges_payload_sha` + `--lib` `default_absent_env_is_v2` |
| **AC-3** | `sddia-qa run-cargo-test --json -- -p sddia-aduana --lib cerbero_di_rbac` (26) + tests MCP `ac_aut328_mcp_denies_seal_by_default` + `ac3_cycle_process_contracts_omit_seal_grant` + `sddia-qa verify-contracts-parity --json` → `ok: true` |
| **AC-4** | `git diff` vía `skill:git-manager` / `gate-evolution --range`: `0` `sddia-core/`, `0 B` `sddia-io/`, `0` handlers/deps `execute-process`; `aut354_ac3_p7_line_budget`; `verify-compiled-capsules --json` invariante `KA-TOR-01` |

### 8.1 Unitarias `sw-cycle-persist --lib`

- `default_absent_env_is_v2`
- `explicit_env_falsy_is_v1`
- `input_v1_wins_over_default_v2`
- `extract_plan_from_frontmatter_phase_ids_and_table`
- `extract_plan_empty_phases_is_err`
- `extract_execution_phases_closed_from_done_rows`
- `materialize_plan_v2_writes_pair`
- `materialize_plan_v1_writes_md_only`
- `materialize_mixed_is_err`
- `close_criteria_matches_closed_checks_preserves_narrative_hash`

### 8.2 Workspace-server

`sddia-workspace-server` no expone target `--lib` usable desde `run-cargo-test` de la misma forma; Tekton ejecuta `cargo test -p sddia-workspace-server` vía `sddia-qa run-cargo-test --json -- -p sddia-workspace-server` (paquete binario: tests en `src/`). Casos:
- `fs_write_plan_md_on_v2_emits_pair`
- `fs_write_plan_md_on_v1_md_only`
- `fs_write_spec_md_on_v2_unpaired`
- regresión `ac_aut328_mcp_denies_seal_by_default`

---

## 9. Oráculos de cierre y KA-TOR-01

1. Tests vía `sddia-qa run-cargo-test`, `RUSTFLAGS="-Dwarnings"`, volcado a `/tmp/*.log` + `rc=$?`.
2. `sddia-qa verify-contracts-parity --json` → `ok: true`.
3. Compilar y sellar en `release`+`debug` (`CARGO_TARGET_DIR=SddIA/target`, sin `--workspace`) `sw-cycle-persist-capsule`, `execute-process`, `sddia-qa`, `sddia-artifacts`, `sddia-workspace-server`. `verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
4. Barrera P7: `0` cambios en `sddia-core/`, `0 B` en `sddia-io/`, `0` handlers/deps nuevas, `aut354_ac3_p7_line_budget` ≤ `109_000`.

---

## 10. Fuera de alcance y riesgos

- **Fuera:** PBI-5 (retirada de scraping); `WZ-TEL-01`; conversión de históricos (incluido este persist); cambios de esquema DTO v2; `sddia-core/` / `sddia-io/`; handlers/deps nuevas en `execute-process`; semillas Kaizen en `docs/todos/`; grant `seal` implícito o a agentes de ciclo; smoke de proceso como gate de AC-1.
- **Riesgos:**
  - Activar default v2 antes de escritores duales → `MixedSchemaVersion` en el primer `plan.md`. Orden de plan: T1 default+writers de lib, T2 intercept+proyección, **después** no hay génesis productiva huérfana. T1 puede cambiar el default en lib; `workspace_init` se cablea en T2 junto con intercept.
  - Este ciclo AUT-373 es V1: la suite usa TempDir/fixtures; no se convierte este persist.
  - Proyección que copie solo `plan.md` tras intercept MCP rompería `narrative_sha256`: la proyección V2 rematerializa el par.
  - Tests AUT-370 que asumen default V1 en `resolve_genesis_schema_from(None, false)` deben actualizarse; los que pasan `GenesisSchema::V1` explícito no.
  - Esfuerzo M vs PBI S: declarado arriba; AC intactos.
  - `run-cargo-test` deniega `--test`: oráculos de suite por filtro de nombre.

## Ley aplicada

- `features-documentation-pattern`; proceso `feature`; `CONSTITUTION_CORE`.
- Git exclusivamente vía `skill:git-manager`; Barrera P7; `KA-TOR-01`; aduana MCP `sddia-workspace-server`.
- KM solo `agent:cumulo` o `Kaizen_Alert_Required`.
- Este expediente V1 no emite `plan.json`.
