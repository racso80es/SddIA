---
feature_name: kaizen-execute-process-accept-pr-hidratar-author-desde-qa
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Touchpoints de forja AUT-276
branch_name: feat/kaizen-execute-process-accept-pr-hidratar-author-desde-qa
persist_ref: docs/features/kaizen-execute-process-accept-pr-hidratar-author-desde-qa
tracker_ref: AUT-276
document_id: AUT-276
execution_id: "479be183-10e1-4876-93c0-acae56163b76"
items:
  - SddIA/engine/execute-process/src/core/resolver.rs
  - SddIA/engine/execute-process/src/engine/accept_pr.rs
  - SddIA/engine/execute-process/src/engine/pull_request_review.rs
  - SddIA/library/codexes/codex-software-engineering/process/accept-pr.md
norm_ref: features-documentation-pattern
agent: tekton
phase: execution
---

# Implementación — AUT-276

- `author` es entrada opcional en el resolver.
- Fase 1 guarda `qa_attestation_author` leído del fichero de atestación ya validado.
- El sello usa `hydrate_merged_event_author`.
- Contrato `accept-pr` 2.2.1 sellado con `entity-manager` (hash de fases estable).
