---
feature_name: kaizen-execute-process-accept-pr-hidratar-author-desde-qa
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Objetivos estabilizados — hidratar author de accept-pr desde qa-attestation/1.0
branch_name: feat/kaizen-execute-process-accept-pr-hidratar-author-desde-qa
persist_ref: docs/features/kaizen-execute-process-accept-pr-hidratar-author-desde-qa
document_id: AUT-276
tracker_ref: AUT-276
status: requisitos-estabilizados
mayeuta_verdict: ok
phase: mayeuta-stabilization
norm_ref: features-documentation-pattern
agents: mayeuta
execution_id: "479be183-10e1-4876-93c0-acae56163b76"
anchor_sha: "a6270838"
effort_est: S
---

# Objetivos — kaizen-execute-process-accept-pr-hidratar-author-desde-qa

## Misión

`accept-pr` rechaza la invocación con `INPUT_VALIDATION` si el operador omite `author`, aunque la atestación `qa-attestation/1.0` validada en Fase 1 ya trae `author` no nulo (AUT-267). El sello `PullRequest_Merged` debe hidratar ese autor y conservar el fallback `integration-operator`.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Invocar `accept-pr` sin `author` no produce `INPUT_VALIDATION` cuando el resto de entradas obligatorias está presente. |
| AC-2 | El `author` del sello sale de `inputs.author` si viene informado; si no, del `author` de la atestación vigente; si tampoco, `integration-operator`. |
| AC-3 | Contrato `accept-pr` marca `author` como opcional (`version` 2.2.1) sin alterar el hash de fases. |
| AC-4 | Vacuna `--lib` en verde y KA-TOR-01 en paridad (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |
