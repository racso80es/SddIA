---
feature_name: aut-176-argos-validacion-handoff-ppr
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-176-argos-validacion-handoff-ppr
persist_ref: docs/fixes/aut-176-argos-validacion-handoff-ppr
tracker_ref: AUT-176
execution_id: "3dabf86a-2a0f-480d-93bc-d947c0c11330"
priority: medium
effort_est: M
value_class: HIGIENE
---

# Spec — AUT-176: contrato `global: APTO`, higiene pre-DCC de `_agent_handoff.md` y limpieza post-PPR

## 1. Misión y Línea Base

Cerrar las tres brechas vivas verificadas sobre `main @ 68d37258` tras `AUT-193` (`42d7aefd`, `df68e209`), `AUT-215` (`c394af13`) y `AUT-246` (`f4f7d87d`):

1. **Frente 1 — Higiene pre-DCC de `_agent_handoff.md` (causa raíz PR `#567` / commit `7bc63955`):** evitar que `<persist_ref>/_agent_handoff.md` untracked (o mutado por runtime) entre en `delivery-close: snapshot final consolidado`, saneándolo antes del snapshot y eliminando el eco de prompt `- _agent_handoff.md no reescrito`.
2. **Frente 2 — Contrato fail-closed `global: APTO | NO_APTO` en `validacion.md`:** cerrar la omisión silenciosa `skipped: true, reason: global=?` en `doc_closure` / `apto_coherence` cuando `validacion.md` existe pero omite `global`, usa un valor no canónico o contradice `verdict`, con código de fricción clasificado (`0 UNCLASSIFIED`, cláusula `AUT-245`).
3. **Frente 3 — Limpieza post-PPR en `residual_runner.rs`:** asegurar resolución de `persist_ref` con fallback a `state.workspace.persist_ref` en cierre de `pull-request-review` (éxito y fallo) y cubrir con tests de regresión `0` dirty en `<persist_ref>/_agent_handoff.md` y `docs/audits/<ID>.md`.

### Fuera de alcance (estricto)

- `AUT-232` (barrera relay `AwaitingAgents`), `AUT-234` (pipes/streaming NDJSON), `AUT-174` (stash/rama `resume`).
- `ARGOS_SHELL_REJECTED_NO_LIVE_GIT_PORCELAIN` y `git-manager` ELF nativo (`operation_type`).
- `AUT-143` (rediseño `qa-attestation/1.0` en `delivery-close-cycle`) y lógica de fusión / Fase 7 de `pull-request-review`.

---

## 2. Decisiones Arquitectónicas Cerradas

### D-1. Superficie de cápsulas — **Opción A elegida** (sin modificar `sw-cycle-persist` ni `sddia-io`)

| Criterio | Opción A (Elegida): `read_frontmatter_map` en `apto_coherence.rs` | Opción B (Descartada): extender `ValidacionManifest` en `sw-cycle-persist` |
|---|---|---|
| Cápsulas impactadas | **1 cápsula** (`execute-process`) | **4 cápsulas** (`execute-process`, `sddia-artifacts`, `sddia-qa`, `sw-cycle-persist-capsule`) |
| Cohesión de contrato | `ValidacionManifest` permanece mínimo y canónico (`global`, `checks`, `validated_*_sha`, `diff_digest`); `verdict` (clave auxiliar/legada) se audita en la aduana de coherencia junto a `resolution`/`milestone`. | Promovería `verdict` al esquema canónico compartido por 4 cápsulas sin necesidad funcional. |
| Coste y riesgo `KA-TOR-01` | Mínimo: 1 paquete `-p execute-process` y 1 sellado de cápsula. | 4 compilaciones release + 4 sellados + mayor superficie de regresión. |

### D-2. Frente 1 — Política exacta pre-snapshot de `_agent_handoff.md`

- **Archivo:** `SddIA/engine/execute-process/src/engine/phase_capsules.rs`
  1. Añadir predicado `fn is_agent_handoff_path(path: &str) -> bool`: normaliza `\` → `/`, recorta `./` inicial y devuelve `true` si `norm == "_agent_handoff.md"` o `norm.ends_with("/_agent_handoff.md")`.
  2. Incluir `|| is_agent_handoff_path(path)` en `should_omit_from_snapshot(path: &str, pbi_ref: Option<&str>) -> bool` (L277). Esto cubre automáticamente tanto `filter_snapshot_commit_files` (L339–355) como `porcelain_excluding_preserved_untracked_todos` (L400–418): ningún `_agent_handoff.md` untracked será staged en `files` ni provocará `SNAPSHOT_DIRTY_SKIPPED` si es el único archivo sin seguimiento.
  3. En `capsule_delivery_snapshot_final_with_repo` (L1049, inmediatamente tras `flush_lifecycle_peaje_pre_snapshot` y **antes** de `invoke_git_manager(repo, "status", ...)`): resolver `persist_ref` (`inputs.persist_ref` → fallback `state.workspace.persist_ref`) e invocar `super::pull_request_review::sanitize_persist_handoff(repo, p)` (best-effort, registrando resultado en `state["snapshot_handoff_hygiene"]`).
     - Si `<persist_ref>/_agent_handoff.md` es **untracked** (`??`/`!!`): se elimina antes de `git status`/commit.
     - Si `<persist_ref>/_agent_handoff.md` ya estaba **tracked** y modificado: se restaura a `HEAD` para no contaminar el commit de snapshot.
     - `validacion.md`, `execution.md`, `implementation.md`, `spec.md`, `plan.md` y `objectives.md` permanecen **intactos**.
- **Archivo:** `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` (L1206)
  - Reformular la instrucción para indicar que el runtime gestiona `<persist_ref>/_agent_handoff.md` automáticamente y que el agente no debe editarlo ni reportarlo como error/aviso en el resumen final (elimina el eco `- _agent_handoff.md no reescrito`).

### D-3. Frente 2 — Contrato fail-closed `global: APTO | NO_APTO` y clasificación `0 UNCLASSIFIED`

- **Código de fricción elegido:** `pub const FRICTION_VALIDACION_SCHEMA: &str = "apto_coherence_validacion_schema";` en `SddIA/engine/execute-process/src/engine/apto_coherence.rs`.
- **Verificación en clasificador (`AUT-245` — `0 UNCLASSIFIED`):** en `SddIA/sddia-io/src/execution_telemetry_contracts.rs` L138, `map_friction_code` clasifica todo prefijo `trimmed.starts_with("apto_coherence")` como **`FrictionCodeDto::DocCoherence`** sin requerir cambios en `sddia-io`. Además, `accept_pr.rs` L327 ya detecta `e.contains("apto_coherence_")`.
- **Supresión de falsa fractura en DCC:** añadir `Some(apto_coherence::FRICTION_VALIDACION_SCHEMA)` en `dcc_pre_pr_qa_block_suppresses_fracture` (`SddIA/engine/execute-process/src/engine/delivery_close.rs` L756–762).
- **Reglas fail-closed en `apto_coherence.rs` (`check_validacion_global_schema` invocado desde `validate_doc_closure_coherence` siempre que `validacion.md` exista):**
  1. Frontmatter YAML de `validacion.md` ilegible o con claves YAML duplicadas → bloqueo (`FRICTION_VALIDACION_SCHEMA` / `FRICTION_YAML_DUPLICATE`).
  2. `global` ausente o vacío en `validacion.md` → bloqueo con `friction_id: FRICTION_VALIDACION_SCHEMA`, `reasons: ["validacion_global_missing"]` (añadiendo `"verdict_without_global"` si existe clave `verdict`).
  3. `global` presente pero fuera del conjunto canónico `{APTO, NO_APTO}` (normalizado `trim().to_ascii_uppercase()`) → bloqueo con `friction_id: FRICTION_VALIDACION_SCHEMA`, `reasons: ["validacion_global_non_canonical"]`.
  4. Contradicción entre `global` y `verdict` (si `verdict` está presente en `read_frontmatter_map`):
     - `global == "APTO"` con `verdict` negativo (`no_apto`, `no-apto`, `fail`, `failed`, `error`, `blocked`, `rejected`, `rechazado`) → bloqueo `reasons: ["validacion_global_verdict_contradiction"]`.
     - `global == "NO_APTO"` con `verdict` positivo (`ok`, `apto`, `pass`, `passed`, `approved`, `aprobado`) → bloqueo `reasons: ["validacion_global_verdict_contradiction"]`.
  5. Si `global == "NO_APTO"` sin contradicción con `verdict`: `validate_doc_closure_coherence` pasa el chequeo de esquema (no rompe `apto_coherence_noop_without_apto`) y `capsule_feature_pbi_archive` omite el archivado con `reason: "global=NO_APTO"` (nunca `global=?`).
- **Prompt Argos (`SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` L588):** exigir explícitamente frontmatter YAML con `global: APTO` o `global: NO_APTO` coherente con `verdict` (`ok` ↔ `APTO`, `fail`/`blocked` ↔ `NO_APTO`), `checks`, `git_changes` y `branch`.

### D-4. Frente 3 — Fallback `state.workspace.persist_ref` en `residual_runner.rs`

- **Archivo:** `SddIA/engine/execute-process/src/engine/residual_runner.rs` (L1319–1342)
  - Extraer helper `pub(crate) fn resolve_ppr_persist_ref(inputs: &Value, state: &Value) -> Option<String>` con orden de precedencia:
    1. `inputs.get("persist_ref")`
    2. `state.get("persist_ref")`
    3. `state.get("workspace").and_then(|w| w.get("persist_ref"))`
  - Usar `resolve_ppr_persist_ref(&inputs_mut, &state)` antes de `restore_persist_ref_worktree(repo, &persist)` tanto en éxito como en fallo de `pull-request-review`.
  - Mantener `llm_interaction_audit.rs` y `pull_request_review.rs` intactos (ya verificados: PPR no escribe `docs/audits/<ID>.md` y `sanitize_persist_handoff` ya cubre untracked/tracked `_agent_handoff.md`), respaldados por tests de regresión dedicados.

---

## 3. Matriz de Touchpoints y Cápsulas

| Superficie | Cambio previsto | Cápsula afectada |
|---|---|---|
| `SddIA/engine/execute-process/src/engine/phase_capsules.rs` | `is_agent_handoff_path`, `should_omit_from_snapshot`, pre-snapshot `sanitize_persist_handoff` + tests | `execute-process` |
| `SddIA/engine/execute-process/src/engine/apto_coherence.rs` | `FRICTION_VALIDACION_SCHEMA`, `check_validacion_global_schema` en `validate_doc_closure_coherence` + tests | `execute-process` |
| `SddIA/engine/execute-process/src/engine/delivery_close.rs` | Registrar `FRICTION_VALIDACION_SCHEMA` en `dcc_pre_pr_qa_block_suppresses_fracture` | `execute-process` |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | `resolve_ppr_persist_ref` con fallback `state.workspace.persist_ref` + tests | `execute-process` |
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | Refuerzo prompt Argos (L588) + clarificación handoff (L1206) | N/A (script Python) |

- **Paquetes `-p` a compilar `--release` (`RUSTFLAGS=-D warnings`, `CARGO_TARGET_DIR=SddIA/target`):** únicamente `-p execute-process`.
- **Cápsulas a sellar (`execute-process --seal-capsules`):** `["execute-process"]`.

---

## 4. Plan de Tests de Regresión (Paralelo, sin `--test-threads=1`)

1. **`phase_capsules.rs` (Frente 1):**
   - `aut176_filter_snapshot_omits_untracked_agent_handoff`: `filter_snapshot_commit_files` y `porcelain_excluding_preserved_untracked_todos` excluyen `<persist_ref>/_agent_handoff.md` untracked preservando `validacion.md` y otros ficheros del ciclo.
   - `aut176_snapshot_sanitizes_untracked_handoff_before_commit`: en repo git temporal con `<persist_ref>/_agent_handoff.md` untracked y `validacion.md` modificado, el saneamiento pre-snapshot elimina `_agent_handoff.md` y deja `validacion.md` intacto.
2. **`apto_coherence.rs` y `phase_capsules.rs` (Frente 2):**
   - `aut176_doc_closure_blocks_verdict_ok_without_global`: `validacion.md` con `verdict: ok` sin `global` bloquea con `FRICTION_VALIDACION_SCHEMA` y `reasons` con `validacion_global_missing` + `verdict_without_global`; `capsule_feature_pbi_archive` retorna `status: blocked` (no `skipped: true, reason: global=?`).
   - `aut176_doc_closure_blocks_non_canonical_global`: `global: OK` / `global: PARCIAL` bloquea con `validacion_global_non_canonical`.
   - `aut176_doc_closure_blocks_global_verdict_contradiction`: `global: APTO` + `verdict: fail` y `global: NO_APTO` + `verdict: ok` bloquean con `validacion_global_verdict_contradiction`.
   - `aut176_doc_closure_allows_canonical_no_apto_and_apto`: `global: NO_APTO` (sin contradicción) y `global: APTO` + `verdict: ok` pasan el gate de esquema.
   - `aut176_friction_validacion_schema_classified_no_unclassified`: `sddia_io::map_friction_code(FRICTION_VALIDACION_SCHEMA).code == FrictionCodeDto::DocCoherence`.
3. **`residual_runner.rs` / `pull_request_review.rs` (Frente 3):**
   - `aut176_resolve_ppr_persist_ref_falls_back_to_state_workspace`: verifica precedencia `inputs.persist_ref` → `state.persist_ref` → `state.workspace.persist_ref`.
   - `aut176_post_ppr_leaves_zero_dirty_handoff_and_audits`: verifica que tras PPR + `restore_persist_ref_worktree` ni `<persist_ref>/_agent_handoff.md` ni `docs/audits/<ID>.md` quedan dirty en `git status --porcelain`.

---

## 5. Criterios de Aceptación (Trazabilidad)

| ID | Criterio | Verificación |
|---|---|---|
| AC-1 | `_agent_handoff.md` untracked omitido/saneado pre-snapshot en DCC; prompt L1206 clarificado | `aut176_filter_snapshot_*`, `aut176_snapshot_sanitizes_*` |
| AC-2 | `validacion.md` sin `global` canónico o contradictorio con `verdict` bloquea fail-closed con `apto_coherence_validacion_schema` (`0 UNCLASSIFIED`); prompt L588 reforzado | `aut176_doc_closure_*`, `aut176_friction_validacion_schema_*` |
| AC-3 | `residual_runner.rs` usa fallback `state.workspace.persist_ref` post-PPR; `0` dirty en `_agent_handoff.md` y `docs/audits/<ID>.md` | `aut176_resolve_ppr_*`, `aut176_post_ppr_*` |
| AC-4 | Build `-p execute-process` release (`-D warnings`), sellado previo de cápsula `execute-process`, `execute-process --lib` en paralelo (`AUT-243`), `KA-TOR-01` `41/41 (stale: 0)`, `0` DA-2, cierre gobernado con validación en frío `sha256` de `AUT-248` | Oráculos Tekton + Argos + `pr-close-governed` |
