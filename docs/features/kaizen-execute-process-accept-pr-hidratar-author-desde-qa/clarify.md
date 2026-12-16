---
feature_name: kaizen-execute-process-accept-pr-hidratar-author-desde-qa
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Estabilización — author opcional en accept-pr e hidratación desde qa-attestation/1.0
branch_name: feat/kaizen-execute-process-accept-pr-hidratar-author-desde-qa
persist_ref: docs/features/kaizen-execute-process-accept-pr-hidratar-author-desde-qa
document_id: AUT-276
tracker_ref: AUT-276
phase: mayeuta-stabilization
mayeuta_verdict: ok
norm_ref: features-documentation-pattern
agents: mayeuta
execution_id: "479be183-10e1-4876-93c0-acae56163b76"
anchor_sha: "a6270838"
effort_est: S
---

# Clarificación — kaizen-execute-process-accept-pr-hidratar-author-desde-qa

Relevo IDE tras bloqueo del piloto Mayeuta (`agent-runtime` / MCP `--root` distinto de la instancia). Semilla: refine-item `22d382f9-7ae6-44c4-8f3f-5bf60b21efc3`.

## Laudos

| ID | Laudo |
|----|-------|
| L-OPT | `author` deja de ser obligatorio en `INPUT_VALIDATION` de `accept-pr` (`DEFAULTABLE` en el resolver). |
| L-HYDRATE | Cascada del sello `PullRequest_Merged`: `inputs.author` informado → `author` de la atestación `qa-attestation/1.0` validada en Fase 1 → `integration-operator`. |
| L-COMPAT | Si `inputs.author` viene informado, gana. La cascada AUT-267 al **emitir** la atestación no cambia. |
| L-TEST | Vacuna `--lib` sin literales de store y con nombre de fichero de fixture ≤ 128 B. |
| L-KA | Paridad KA-TOR-01: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| L-DOC | Artefactos bajo `persist_ref`. Sin ficheros nuevos en `docs/todos/`. |
