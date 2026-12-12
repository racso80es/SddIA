---
feature_name: aut-223
created: "2026-12-12"
process: bug-fix
phase: design
branch_name: fix/aut-223
persist_ref: docs/fixes/aut-223
document_id: PBI-FIX-EDA-CONTRACT-CATALOG-PARITY
tracker_ref: AUT-223
execution_id: "d946e1ad-efcd-488b-90aa-aa9a429dd079"
priority: high
effort_est: S
value_class: BLINDAJE
contract: "eda.event_manager"
contract_version_target: "2.1.0"
agent: dedalo
---

# Spec — AUT-223 paridad catálogo eda.event_manager 2.1.0

Entrada: `objectives.md` + semilla `PBI-FIX-EDA-CONTRACT-CATALOG-PARITY` (canal; cuerpo no volcado en prompt).
Evidencia viva revalidada 2026-12-12 vía MCP `sddia-workspace-server`.

## 0. Diagnóstico (rojo)

| Artefacto | Versión observada | Rol |
|-----------|-------------------|-----|
| `SddIA/library/norms/capability-contracts/eda.event_manager.v1.schema.json` (`x-sddia.version`) | **2.1.0** | SSOT contrato (AUT-219) |
| `SddIA/library/norms/capability-contracts/index.md` (fila `eda.event_manager.v1`) | **2.1.0** | Índice familia |
| `SddIA/sddia-core/.../contract.rs` `CONTRACT_VERSION` | **2.1.0** | Puerto Rust |
| `SddIA/library/norms/capability-taxonomy.md` `catalog[]` + tabla legible (`eda:event-manager`) | **2.0.0** | **Desalineado** |
| `SddIA/library/norms/capability-contracts/capability-contracts-contract.md` §3 (texto «actualmente») | **2.0.0** | **Desalineado** |

La aduana `sddia-qa verify-capability-contracts` exige `catalog[].version == x-sddia.version` (mapeo `eda.event_manager` → stem `eda.event_manager.v1`). Con taxonomía en 2.0.0 el oráculo falla con:

`eda.event_manager.v1: x-sddia.version (2.1.0) != capability-taxonomy (2.0.0)`.

## 1. Misión

Alinear **solo** `capability-taxonomy` y `capability-contracts-contract` a **2.1.0** para `eda.event_manager`, en paridad con schema + `index.md` (post AUT-219). Sin reabrir el diseño del puerto ni mutar el schema (ya en 2.1.0).

## 2. Criterios de cierre

| ID | Criterio | Fase |
|----|----------|------|
| AC-1 | `catalog` YAML + tabla legible de `capability-taxonomy.md`: `eda:event-manager` → version **2.1.0**; descripción refleja EventManagerPort 2.1 (ops efímeras AUT-219) | `verification` |
| AC-2 | `capability-contracts-contract.md` §3 mapeo explícito cita **2.1.0** (no «actualmente 2.0.0») | `verification` |
| AC-3 | `sddia-qa verify-capability-contracts --json` → `ok: true` (paridad taxonomy ↔ disco ↔ index) | `verification` |
| AC-4 | Mutaciones Genoma **solo** vía `entity-manager` (MAN-30 / DA-2); 0 Write crudo de normas; Git vía `skill:git-manager` | `verification` |
| AC-5 | KA-TOR-01: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (si el corte DCC lo exige; sin regressiones de cápsulas) | `verification` |

Anti-deadlock: AC-1…AC-5 evaluables en `verification` sin artefactos de `delivery_close`.

## 3. Diseño del fix

### 3.1 `capability-taxonomy.md` (entity_class `norm`)

Patrón forja: `docs/features/man-43-event-manager-desacople-total/_lab/o12-norm-c4.json`.

Semilla canónica en persist: `entity-manager-seed-taxonomy-2.1.0.json`.

Reemplazos mínimos:

1. **YAML `catalog`:** bloque `eda:event-manager` `version: "2.0.0"` → `"2.1.0"`; descripción → EventManagerPort **2.1** (ciclo de vida + `sweep_expired`/`maintain`; host Redb; AUT-219/MAN-43).
2. **Tabla legible:** fila `| \`eda:event-manager\` | ... | 2.0.0 | ... |` → **2.1.0** + texto 2.1.
3. **Rigor eda:** sustituir «Rigor eda 2.0 / **2.0.0**» por **Rigor eda 2.1 / **2.1.0**** alineado a schema `x-sddia.version` + `index.md` (AUT-219/AUT-223) y `CONTRACT_VERSION` en core; el corte se sella por `entity-manager`.
4. **Versión de la norma:** bump patch de `version` top-level (p.ej. `1.0.0` → `1.0.1` vía `tactical_norm_version`); la forja recalcula `hash_signature` y sincroniza fila en `SddIA/library/norms/index.md`.

UUID conservar: `e9c66ec6-5b59-4aae-b9f2-91cc313fe295`.

### 3.2 `capability-contracts-contract.md`

Cambio documental único en §3:

- De: `… actualmente \`2.0.0\``.
- A: `… actualmente \`2.1.0\``.

**Vía de forja:** el nombre termina en `-contract` → `run_norm_forge` despacha a `update_meta_contract_artifact`. El resolver actual solo mira `SddIA/{subdir}/{name}.md` (1 nivel) y **no** alcanza `SddIA/library/norms/capability-contracts/capability-contracts-contract.md`.

Orden prescrito:

1. Intentar `entity-manager` update con `tactical_norm_name: capability-contracts-contract` + `markdown_body_replacements`.
2. Si falla «meta-contract no encontrado»: parche mínimo en `resolve_meta_contract_path` (`factory.rs`) para resolver también el path de `cumulo.paths.json` → `contracts.capability_contracts` (basename match), con test `--lib` de resolución; reintentar el update.
3. Prohibido Write crudo del `.md`.

### 3.3 Fuera de alcance

- Mutar `eda.event_manager.v1.schema.json` / `index.md` de contratos (ya 2.1.0).
- Reabrir trait/adapters/suite AUT-219.
- `SddIA/core/capability-bindings.md` (`contract_version: "2.0.0"`) — residual documentado; **no** bloquea AC-3 de `verify-capability-contracts` (esa aduana no contrasta bindings).
- Semillas Kaizen / `docs/todos/` desde Tekton/Argos.
- Reescribir `_agent_handoff.md` entero.

## 4. Touchpoints

| Path | Rol |
|------|-----|
| `SddIA/library/norms/capability-taxonomy.md` | Catalog + tabla + rigor → 2.1.0 |
| `SddIA/library/norms/index.md` | Sync versión norma (forja) |
| `SddIA/library/norms/capability-contracts/capability-contracts-contract.md` | Texto «actualmente 2.1.0» |
| `SddIA/engine/execute-process/src/forges/factory.rs` | Solo si hace falta resolver meta-contract anidado |
| `docs/fixes/aut-223/entity-manager-seed-taxonomy-2.1.0.json` | Semilla Tekton |

## 5. Oráculos

| ID | Superficie | Expectativa |
|----|------------|-------------|
| AC-3 | `sddia-qa verify-capability-contracts --json` | `ok: true`; sin error taxonomy≠x-sddia |
| AC-1/2 | Inspección / diff gobernado | literales 2.1.0 en taxonomy + contracts-contract |
| AC-5 | KA-TOR-01 (gate documentado) | paridad cápsulas verde |

Prescripción: sin `--workspace` bash crudo bajo Cerbero; Git solo `skill:git-manager`.

## 6. Remisiones

| Ítem | Destino |
|------|---------|
| Objetivos | `objectives.md` |
| Plan | `plan.md` |
| Antecedente contrato 2.1.0 | `docs/features/aut-219-event-manager-ephemeral-contract-v21/` |
| Tracker | Linear **AUT-223** |
