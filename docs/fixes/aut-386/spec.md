---
feature_name: aut-386
created: "2027-01-02"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-386
persist_ref: docs/fixes/aut-386
pbi_ref: AUT-386
tracker_ref: AUT-386
base: "e4820dcc"
head: "89dd4df3"
status: ready_for_execution
norm_ref: features-documentation-pattern
dedalo_verdict: ok
execution_id: "f633d27f-f692-4363-a834-05055114b963"
scope: "CODE_KEYS prioriza friction_id; map_friction_code clasifica plan NarrativeIntegrityMismatch y apto_coherence_v2_narrative_integrity a DocCoherence; strip_prefix en strip_initial_bullet; higiene unused en test aut383; 0 LOC execute-process/src"
---
# Spec — AUT-386: clasificar friction_id v2 y prosa NarrativeIntegrityMismatch

Entrada: `docs/fixes/aut-386/objectives.md` + `objectives.json` + `async_inputs.json`. Canal tracker: `.SddIA/state/tracker-outbound/AUT-386.jsonl` (solo operaciones). Fichero local `AUT-386` ausente. Workspace refine-item de AUT-386 no localizado en esta sesión. `docs/audits/AUT-386.md` ausente. Cuerpo SSOT tomado de objectives + semilla `bug_summary`; no se inventa el cuerpo Linear.

Dedalo no produce código. Se emite `plan.md` porque el fix tiene Ola 0, varias superficies y oráculos `--lib` / test aut383. Persistencia de este expediente: **V2** (`objectives.json` presente). `spec.md` permanece solo `.md`. `plan.md` es slot pareado: el intercept MCP debe emitir el par.

Raíces: `SIB = SddIA/sddia-io/src/execution_telemetry_build.rs`; `SIO = SddIA/sddia-io/src/execution_telemetry_contracts.rs`; `SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src`; `EP = SddIA/engine/execute-process`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión telemetría + AC-1..AC-4 (`open`) |
| `objectives.json` | OK — mismos AC `open`; `derived.open_ids` = AC-1..AC-4 |
| Semilla `async_inputs.bug_summary` | OK — `friction_id` en `CODE_KEYS`; plan `NarrativeIntegrityMismatch` y `apto_coherence_v2_narrative_integrity` → `DocCoherence`; clippy `strip_prefix`; unused aut383 |
| PBI refinado AUT-386 | **No localizado** — fichero `AUT-386` ausente; refine-item no hallado |
| Canal `AUT-386.jsonl` | OK — refine-item @ `2027-01-02T17:15:00Z`; bug-fix @ `2027-01-02T17:23:03Z`; sin cuerpo SSOT |
| Fichero PBI `AUT-386` | **Ausente** |
| Código vivo (worktree `fix/aut-386`) | OK — anclas abajo |
| Baseline git (MCP `git_status` + refs + reflog de rama) | Rama `fix/aut-386`; HEAD = `89dd4df3b26e66675050b44bdaeeb8dc98befe54`; `main` = `origin/main` = `e4820dccaa77dbeaa81d7a0a04c4a989ee0ea814` |
| Porcelain MCP | `?? docs/fixes/aut-386/objectives.json` y `objectives.md` |
| Oráculos de diseño (esta sesión, worktree live) | Ver tabla de baseline |
| `oracle-green.log` preexistente | Presente; **no** es éxito de esta fase de diseño |
| `plan.md` | **Emitido** (blueprint Tekton) |

### Baseline de diseño (live, sin inventar)

Oráculos corridos sobre el worktree live (`HEAD 89dd4df3`), no sobre un checkout de `main`.

| Oráculo | Resultado |
|---------|-----------|
| `sddia-qa verify-process-integrity` | `verify-process-integrity: OK` |
| `sddia-qa run-cargo-test --json -- -p sddia-io --lib` | **70 passed / 0 failed** (incluye `aut384_*` y `aut386_*`) |
| `sddia-qa run-cargo-test --json -- -p sddia-io --lib aut386` | **3 passed / 0 failed** |
| `sddia-qa run-cargo-test --json -- -p execute-process aut383` | **8 passed / 0 failed** (`aut383_ppr_attestation_order`) |
| `sddia-qa run-cargo-test --json -- -p execute-process --lib aut354_ac3_p7_line_budget` | ok |
| `sddia-qa verify-contracts-parity --json` | `ok: true`, `checked_schemas: 19` |
| `sddia-qa verify-compiled-capsules --json` | `binary_count == crate_count == 43`, `stale_count: 0`, `missing_count: 0`, `success: true` |

`cargo` directo y `rg` no están en la whitelist de `run_check`; los tests se oracularon vía `SddIA/target/release/sddia-qa`. `run-cargo-test` rechaza `--test`.

Reentrada: `workspace_init` registró `git_reentry` `already_on_branch_no_dirty_outside_scope`. El reflog de `fix/aut-386` muestra creación desde `e4820dcc` y el commit `89dd4df3` `fix(sddia-io): priorizar friction_id y clasificar plan NarrativeIntegrityMismatch`. Dedalo **no** inspeccionó el árbol de `main` (sin checkout; cápsula `git-manager` no se invocó como tool; no se invocó git raw).

## Problema

El rollup `.SddIA/telemetry/rollups/2027-01-02.json` (`generated_at_utc: 2027-01-02T15:16:00Z`) registra `UNCLASSIFIED` con `raw_code` exacto `plan: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256` (frecuencia 1, score 2071). Ese Display es el de `V2SlotError` (`{slot}: {variant}: {error}`) cuando el slot `plan` falla integridad narrativa.

AUT-384 mapeó seis literales de Persistencia v2, entre ellos `plan: StateIntegrityMismatch: …`, `objectives: NarrativeIntegrityMismatch: …` y `execution: NarrativeIntegrityMismatch: …`. El Display de **plan** + `NarrativeIntegrityMismatch` no formaba parte de esos seis y sigue siendo el raw UNCLASSIFIED del rollup `2027-01-02`.

Además, el productor de coherencia APTO emite un identificador estructurado: `AptoV2FaultKind::Integrity` → `V2SlotError::friction_id("apto_coherence")` = `{gate_prefix}_v2_{variant_tag}`. Para integridad narrativa, `variant_tag` = `narrative_integrity`, luego `friction_id` = `apto_coherence_v2_narrative_integrity`. `extract_raw_codes` recorre `CODE_KEYS` y `project_phase_telemetry` clasifica `raw_codes.first()`. Si `friction_id` no está en `CODE_KEYS`, el builder ignora el id de origen y cae a la prosa de `message` en fase `blocked`.

Higiene asociada a la semilla: `strip_initial_bullet` usaba `starts_with` + slicing (clippy); el test `aut383_ppr_attestation_order` arrastraba un binding unused (`argos_on_disk` según el `oracle-green.log` preexistente y la semilla).

Consecuencia: `friction_pareto` fragmenta fallos de integridad narrativa de `plan` y el id estructurado v2 como ruido no clasificado, o clasifica prosa en lugar del id de origen.

## Causa raíz (defecto anclado a objectives / semilla; contraste live)

El defecto de producto se ancla a `main @ e4820dcc` y a los AC de `objectives.md`. El worktree live ya contiene el commit de producto `89dd4df3`. La tabla describe el contrato del fix y el estado live verificado.

| Pieza | Hecho verificado |
|-------|------------------|
| `CODE_KEYS` live (`SIB` L9–L16) | Primera clave = `"friction_id"`, luego `cerbero_di_code` … `failed_phase_code`. AC-1 exige esa prioridad. |
| `extract_raw_codes` | Recorre `CODE_KEYS` en orden; `project_phase_telemetry` usa `raw_codes.first()`. El id estructurado debe ganar a la prosa `blocked`. |
| Productor `friction_id` | `EP/apto_coherence.rs`: `Integrity(e) => e.friction_id("apto_coherence")`. `SWCP/ops/epoch_gates.rs`: `friction_id` = `{gate_prefix}_v2_{variant_tag}`; `NarrativeIntegrityMismatch` → tag `narrative_integrity`. |
| Display integridad | `V2SlotError` Display = `{slot}: {variant}: {error}`. Rollup: `plan: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256`. |
| `map_friction_code` live | Igualdad exacta `apto_coherence_v2_narrative_integrity` → `DocCoherence`; igualdad exacta del Display de plan → `DocCoherence`. Prefijo `apto_coherence` ya mapeaba ids que empiezan por ese token; el PBI pide el id estructurado y el Display de plan. |
| AUT-384 en live | Los seis literales AUT-384 siguen clasificados (`aut384_six_persistence_v2_literals_are_classified` ok). El hueco AUT-386 es el Display de **plan** `NarrativeIntegrityMismatch` y la prioridad de `friction_id`. |
| `strip_initial_bullet` live | Usa `strip_prefix` sobre `"- "`, `"* "`, `"> "`. AC-2 exige sustituir `starts_with` + slicing. |
| Test aut383 live | 8 tests; el fichero actual no contiene `argos_on_disk`. Semilla + `oracle-green.log` preexistente: eliminar unused. |
| Tests `aut386_*` live | Tres tests `--lib` verdes: prioridad `friction_id`, fallback textual NarrativeIntegrityMismatch, mapper del id v2. |
| Rollup histórico | El JSON `2027-01-02` sigue mostrando UNCLASSIFIED del Display de plan. Eso es evidencia de origen, no prueba de que el mapper live siga fallando. |
| ABI | `SCHEMA_VERSION` 1.1.0; `FrictionCodeDto::DocCoherence` ya existe. Cero variantes nuevas. |

## Directrices (D1–D12)

| ID | Decisión |
|----|----------|
| **D1** | `CODE_KEYS` incluye `"friction_id"` como **primera** clave. `extract_raw_codes` prioriza el identificador estructurado emitido por el origen frente a `error_code` y a la prosa `message` de fase `blocked`. |
| **D2** | `map_friction_code` clasifica `apto_coherence_v2_narrative_integrity` → `DocCoherence`. Matching exacto tras `trim`. El prefijo histórico `apto_coherence` se conserva; no se elimina. |
| **D3** | `map_friction_code` clasifica el Display exacto `plan: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256` → `DocCoherence`. Conservar los mapeos AUT-384. No ampliar a hermanos de slot no pedidos. |
| **D4** | Si la fase `blocked` no trae `friction_id`, el fallback textual del Display de plan (D3) sigue clasificando `DocCoherence` y conserva `raw_code`. |
| **D5** | `strip_initial_bullet` usa `strip_prefix` para `"- "`, `"* "` y `"> "`. Cero `starts_with` + slicing de prefijo en esa función. Semántica AUT-365 de viñetas intacta. |
| **D6** | En `EP/tests/aut383_ppr_attestation_order.rs`, eliminar el binding unused (semilla: unused aut383; evidencia previa: `argos_on_disk`). Cero cambio de aserciones ni de comportamiento del test. |
| **D7** | `SCHEMA_VERSION` permanece `1.1.0`. Cero variantes nuevas en `FrictionCodeDto`. `raw_code` conserva el input original. |
| **D8** | Superficie de producto: `SIB`, `SIO` y `EP/tests/aut383_ppr_attestation_order.rs`. `0` LOC en `EP/src/`. `0` en `sddia-core/`, `0` en `execute-process/Cargo.toml`, `0` gates v2, `0` reescritura del rollup. |
| **D9** | Tests `--lib` en `sddia-io` con prefijo `aut386_*`: prioridad de `friction_id` estructurado; fallback textual NarrativeIntegrityMismatch sin `friction_id`; mapper del id v2 → `DocCoherence`. |
| **D10** | Ola 0: añadir tests `aut386_*` **antes** de mutar producto **si HEAD aún no los contiene**; capturar rojo en `docs/fixes/aut-386/oracle-red.log`. **Prohibido inventar rojo** si el test ya pasa. En reentrada con `89dd4df3` ya aplicado, L0 registra verde live y no reescribe producto. |
| **D11** | Reentrada: si el worktree ya cumple D1–D9, Tekton verifica oráculos, no duplica el diff y persiste `implementation.md` + `execution.md` de **este** `execution_id`. No tratar `oracle-green.log` preexistente como cierre de esta ejecución. |
| **D12** | Dedalo / Tekton / Argos **no** cierran a mano `objectives.*`. Git de producto solo `skill:git-manager`. KM: `0` writes `docs/todos/**`. No mutar genoma `bug-fix.md`. |

## Solución (Tekton)

### L0 — Ola 0 (oráculo)

1. Si HEAD de producto aún no contiene los tests `aut386_*`, añadirlos y capturar rojo en `docs/fixes/aut-386/oracle-red.log` **antes** de mutar `CODE_KEYS` / mapper / `strip_initial_bullet`.
2. Si HEAD ya es `89dd4df3` y los tests `aut386_*` pasan, **no inventar rojo**. Registrar baseline live (tabla de diseño) y continuar a verificación de contrato.
3. Reejecutar baseline de diseño y anexar.

### L1 — `friction_id` en `CODE_KEYS`

En `SIB`, `CODE_KEYS` queda:

```text
friction_id
cerbero_di_code
cerbero_envelope_di_code
di_gate_code
di_resolve_code
error_code
failed_phase_code
```

No cambiar el fallback de `message` en fase `blocked` cuando no hay claves estructuradas.

### L2 — Mapper DocCoherence

En `SIO` `map_friction_code`, tras `trim`, igualdades exactas (pueden vivir junto a las ramas AUT-384):

```text
"apto_coherence_v2_narrative_integrity"
  -> DocCoherence
"plan: NarrativeIntegrityMismatch: narrative integrity mismatch: narrative_sha256"
  -> DocCoherence
```

Conservar prefijo `apto_coherence` → `DocCoherence`. Conservar mapeos AUT-384. No inflar `FrictionCodeDto`.

### L3 — Clippy `strip_prefix` + unused aut383

Sustituir en `strip_initial_bullet` el patrón `starts_with` + slicing por `strip_prefix`.

En `EP/tests/aut383_ppr_attestation_order.rs`, eliminar el unused (`argos_on_disk` si reaparece). `0` ediciones bajo `EP/src/`.

### L4 — Tests `--lib` (AC-3)

Filtro `aut386` en `sddia-qa run-cargo-test --json -- -p sddia-io --lib aut386`.

| Test | Esperado |
|------|----------|
| `aut386_structured_friction_id_before_blocked_message_prose` | Fase `blocked` con `friction_id=apto_coherence_v2_narrative_integrity` y `message` de prosa → `DocCoherence`; `raw_code` = el id estructurado |
| `aut386_blocked_message_narrative_integrity_fallback_when_no_friction_id` | Sin `friction_id`; `message` = Display de plan NarrativeIntegrityMismatch → `DocCoherence`; `raw_code` intacto |
| `aut386_apto_coherence_v2_narrative_integrity_friction_id_maps_doc_coherence` | `map_friction_code("apto_coherence_v2_narrative_integrity")` → `DocCoherence` |

Regresión: `aut384_*`, `aut365_*`, `aut225_*`, `aut227_*`, `schema_version_is_v110`, `friction_unclassified_preserves_raw`, `aut365_normalize_prose_strips_markdown_and_bullets`. Suite aut383: 8 passed.

### L5 — Higiene

| Gate | Criterio |
|------|----------|
| Tests | `sddia-io --lib` verde; filtro `aut386` cubre L4; aut383 8 passed |
| ABI | schema `sddia.process.execution-telemetry` 1.1.0 sin edición; `verify-contracts-parity --json` → `ok: true` |
| P7 | `0` LOC en `EP/src/`; `aut354_ac3_p7_line_budget` ≤ `109000`; diff de producto limitado a `sddia-io/` + test aut383 |
| KA-TOR-01 | Recompilar dependientes de `sddia-io` (`execute-process`, `sddia-qa`, `sddia-telemetry-rollup` y el resto stale) release+debug. `verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| Genoma | `0` mutación `bug-fix.md` / agents / norms |
| KM | `0` writes `docs/todos/**` |
| Persist | `implementation.md` + `execution.md` (+ json V2) + `oracle-green.log` de **este** `execution_id` |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico ejecutable (Ola 0) |
|----|----------|-------------------------------------|
| **AC-1** | `CODE_KEYS` incluye `friction_id` y prioriza el id estructurado de origen frente a la prosa `blocked` | `sddia-qa run-cargo-test --json -- -p sddia-io --lib aut386_structured_friction_id_before_blocked_message_prose` |
| **AC-2** | `strip_initial_bullet` usa `strip_prefix`; clippy sin `starts_with` + slicing en esa función | Inspección de `SIO` `strip_initial_bullet` + regresión `--lib aut365_normalize_prose_strips_markdown_and_bullets` |
| **AC-3** | Tests `--lib` cubren prioridad de `friction_id`, fallback textual NarrativeIntegrityMismatch y mapper del id v2 | `--lib aut386_structured_friction_id_before_blocked_message_prose` + `aut386_blocked_message_narrative_integrity_fallback_when_no_friction_id` + `aut386_apto_coherence_v2_narrative_integrity_friction_id_maps_doc_coherence` |
| **AC-4** | `0` LOC en `EP/src/`; alcance `sddia-io/` + test aut383; unused aut383 eliminado; P7 + KA-TOR-01 | `aut354_ac3_p7_line_budget`; `run-cargo-test --json -- -p execute-process aut383`; `verify-compiled-capsules --json`; diff 0 en `EP/src/` |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SIB` (`execution_telemetry_build.rs`) | `friction_id` primero en `CODE_KEYS`; tests `aut386_*` de builder |
| `SIO` (`execution_telemetry_contracts.rs`) | Mapper D2/D3; `strip_prefix` en `strip_initial_bullet`; test mapper `aut386_*` |
| `EP/tests/aut383_ppr_attestation_order.rs` | Eliminar unused; cero cambio de aserciones |
| `EP/src/` | `0` |
| `SddIA/contracts/sddia.process.execution-telemetry.schema.json` | `0` |
| `FrictionCodeDto` / DTOs telemetry | `0` |
| `sddia-core/`, `sw-cycle-persist`, gates v2 | `0` |
| `execute-process/Cargo.toml` | `0` |
| `.SddIA/telemetry/rollups/2027-01-02.json` | `0` (evidencia histórica) |
| `docs/fixes/aut-386/` | artefactos de ciclo; Dedalo escribe `spec.md` + `plan.md` |

## Fuera de alcance

- Inflar `FrictionCodeDto` o subir `SCHEMA_VERSION`.
- Reescribir gates Persistencia v2, productores de `friction_id` o el rollup.
- Mapear hermanos de integridad no pedidos (`validacion: NarrativeIntegrityMismatch: …`, etc.).
- Rehacer el alcance AUT-384.
- Cierre manual de `objectives.*` de AUT-386.
- Semillas Kaizen bajo `docs/todos/`.
- Push / force-push / edición de `_agent_handoff.md`.
- Mutar `sddia-core`, `EP/src/` o genoma.

## Riesgos / no-regresión

- Prefijo `apto_coherence` debe seguir clasificando ids históricos (`apto_coherence_open_phases` → `DocCoherence`, test AUT-225/227).
- `custom_noise` sigue `Unclassified`.
- Fallback `message` en fase `blocked` se conserva cuando no hay `friction_id`.
- Normalización AUT-365 de viñetas (`- `, `* `, `> `) debe seguir verde tras `strip_prefix`.
- Tests aut383: 8 passed; no relajar fail-closed.
- Porcelain `?? docs/fixes/aut-386/` es persist in-scope.
- PBI local ausente y refine no localizado: no inventar Linear.
- Rollup `2027-01-02` UNCLASSIFIED histórico no se reescribe en este fix.
- Reentrada: no duplicar el commit `89dd4df3`; no inventar Ola 0 rojo.
- `oracle-green.log` preexistente no cierra esta ejecución.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-225 / AUT-227 | prefijo `apto_coherence` → `DocCoherence` |
| AUT-365 | normalización de prosa y viñetas |
| AUT-371 | gates v2; `V2SlotError` Display e integridad |
| AUT-383 | test `aut383_ppr_attestation_order` |
| AUT-384 | seis literales Persistencia v2; dejó fuera el Display de plan `NarrativeIntegrityMismatch` |
| AUT-163 | schema telemetry 1.1.0 |
| AUT-354 | P7 line budget 109000 |

## Remisiones

| Ítem | Destino |
|------|---------|
| `CODE_KEYS` / builder | `SIB` `CODE_KEYS`, `extract_raw_codes`, `project_phase_telemetry` |
| Mapper | `SIO` `map_friction_code` |
| Viñetas | `SIO` `strip_initial_bullet` |
| Productor id v2 | `EP/apto_coherence.rs` `From<AptoV2Fault>`; `SWCP/ops/epoch_gates.rs` `V2SlotError::friction_id` |
| Display integridad | `SWCP/ops/epoch_gates.rs` `V2SlotError` Display |
| Test unused | `EP/tests/aut383_ppr_attestation_order.rs` |
| Rollup evidencia | `.SddIA/telemetry/rollups/2027-01-02.json` `friction_pareto` |
| Schema | `SddIA/contracts/sddia.process.execution-telemetry.schema.json` version `1.1.0` |

## Nota blueprint

Se emite `plan.md`: Ola 0 + L1–L5, oráculos y superficies. Tekton lo consume como contrato de ejecución.

## Ley aplicada

- `features-documentation-pattern`; proceso `bug-fix` v1.4.4; Dedalo no produce código de producto.
- Git de producto exclusivamente vía `skill:git-manager`. Evidencia de esta fase: MCP `git_status` + refs `.git` materializadas + reflog de rama (cápsula `git-manager` no se invocó como tool; no se invocó git raw).
- KM / `docs/todos/`: esta fase no escribe semillas.
- Aduana MCP `sddia-workspace-server` para artefactos bajo `persist_ref` (`PersistKind::Fix` → `docs/fixes/aut-386`).
