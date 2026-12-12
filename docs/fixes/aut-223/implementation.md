---
feature_name: aut-223
created: "2026-12-12"
process: bug-fix
phase: execution
branch_name: fix/aut-223
persist_ref: docs/fixes/aut-223
tracker_ref: AUT-223
document_id: PBI-FIX-EDA-CONTRACT-CATALOG-PARITY
execution_id: "d946e1ad-efcd-488b-90aa-aa9a429dd079"
agent: tekton
---

# Implementation — AUT-223

## H1 — `capability-taxonomy.md` (entity-manager)

- Invocación gobernada: `./sddia-run.sh --process entity-manager --inputs-file docs/fixes/aut-223/entity-manager-seed-taxonomy-2.1.0.json`.
- Resultado: `handoff_entity_uuid` `e9c66ec6-5b59-4aae-b9f2-91cc313fe295`, `handoff_version` `1.0.1`, `Domain_Entity_Updated` (idempotente).
- `eda:event-manager` → **2.1.0** en YAML `catalog`, tabla legible y «Rigor eda 2.1»; fila índice `SddIA/library/norms/index.md` en `1.0.1`.

## H2 — `capability-contracts-contract.md` + resolver anidado

- Parche mínimo `resolve_meta_contract_path` en `SddIA/engine/execute-process/src/forges/factory.rs`: tras el escaneo 1-nivel, basename match sobre `cumulo.paths.json` → `contracts.*`.
- Test `--lib`: `resolve_meta_contract_path_via_cumulo_contracts_basename` (verde).
- Semillas: `entity-manager-seed-contracts-contract-2.1.0.json` / refresh idempotente; path resuelto `SddIA/library/norms/capability-contracts/capability-contracts-contract.md`.
- §3 mapeo explícito: «actualmente `2.1.0`» (AC-2); `skip_domain_seal: true`.

## Fuera de alcance (sin tocar)

- `eda.event_manager.v1.schema.json` / `index.md` de contratos (ya 2.1.0).
- `capability-bindings.md` residual.
- Semillas Kaizen / `docs/todos/`.
