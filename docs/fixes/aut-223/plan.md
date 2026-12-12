---
feature_name: aut-223
created: "2026-12-12"
process: bug-fix
phase: design
branch_name: fix/aut-223
persist_ref: docs/fixes/aut-223
tracker_ref: AUT-223
document_id: PBI-FIX-EDA-CONTRACT-CATALOG-PARITY
execution_id: "d946e1ad-efcd-488b-90aa-aa9a429dd079"
agent: dedalo
status: blueprint-ready
target_executor: tekton
phases:
  - id: H1
    name: Taxonomía eda:event-manager → 2.1.0 (AC-1)
    status: forged
  - id: H2
    name: capability-contracts-contract «actualmente 2.1.0» (+ resolver si hace falta) (AC-2)
    status: forged
  - id: H3
    name: Oráculos verify-capability-contracts + KA-TOR-01 (AC-3/4/5)
    status: forged
---

# Plan — AUT-223

Esfuerzo **S**. Orden: **H1 → H2 → H3**. Una tarea ≈ un commit vía `skill:git-manager`.

## Fases

```yaml
phases:
  - id: H1
    name: "Taxonomía eda:event-manager → 2.1.0"
    status: forged
    intent: "entity-manager update capability-taxonomy (seed entity-manager-seed-taxonomy-2.1.0.json): catalog+tabla+rigor 2.1.0; bump patch norma; hash_signature vía forja."
    delegates_to: ["agent:tekton"]
  - id: H2
    name: "contracts-contract actualmente 2.1.0"
    status: forged
    intent: "entity-manager meta-contract update markdown_body_replacements; si path anidado falla, parche mínimo resolve_meta_contract_path + test --lib; reintentar."
    delegates_to: ["agent:tekton"]
  - id: H3
    name: "Oráculos y cierre"
    status: forged
    intent: "sddia-qa verify-capability-contracts --json ok; KA-TOR-01; implementation/execution; sin docs/todos/ desde Tekton."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Fase | Alcance | ACs |
|-------|------|---------|-----|
| **T1** | H1 | `./sddia-run.sh --process entity-manager` con seed taxonomy 2.1.0 | AC-1, AC-4 |
| **T2** | H2 | Update `capability-contracts-contract.md`; forge path solo si DENY resolver | AC-2, AC-4 |
| **T3** | H3 | `verify-capability-contracts --json`; KA-TOR-01; docs forja | AC-3, AC-5 |

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Pre-T1 (rojo) | `sddia-qa verify-capability-contracts --json` | error taxonomy 2.0.0 ≠ schema 2.1.0 |
| Post-T1/T2 | mismo | `ok: true` |
| Post-T3 | KA-TOR-01 | `success: true`, stale/missing 0 |

## Invariantes

- Materialización piloto solo MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git solo `skill:git-manager`.
- Genoma solo `entity-manager` (prohibido Write de normas).
- Sin mutar schema/`index` de capability-contracts (ya 2.1.0).
- `capability-bindings.md` fuera de alcance (residual).
- No reescribir `_agent_handoff.md` entero.
