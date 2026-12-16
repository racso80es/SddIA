---
feature_name: kaizen-execute-process-accept-pr-hidratar-author-desde-qa
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Especificación — hidratar author de accept-pr desde qa-attestation/1.0
branch_name: feat/kaizen-execute-process-accept-pr-hidratar-author-desde-qa
persist_ref: docs/features/kaizen-execute-process-accept-pr-hidratar-author-desde-qa
document_id: AUT-276
tracker_ref: AUT-276
base: main
scope: SddIA/engine/execute-process
norm_ref: features-documentation-pattern
execution_id: "479be183-10e1-4876-93c0-acae56163b76"
agent: dedalo
phase: diseno-blueprint
---

# Spec — kaizen-execute-process-accept-pr-hidratar-author-desde-qa

## Contrato

1. `author` entra en `DEFAULTABLE` del resolver. Solo `accept-pr` lo declara.
2. Tras validar la atestación en «Auditoría Genómica», el motor lee `author` del fichero validado y lo guarda en el estado de fase.
3. «Sello Criptográfico de Fusión» resuelve el autor con `hydrate_merged_event_author`: entrada informada, luego atestación, luego `integration-operator`.
4. `resolve_accept_pr_author` (emisión de la atestación, AUT-267) permanece: inputs, estado, `emitter_agent`, default.

## Oráculos

| AC | Oráculo |
|----|---------|
| AC-1 | `validate_process_inputs` sobre definición con clave `author` y payload sin `author` → ok. |
| AC-2 | `hydrate_merged_event_author` + lectura de fixture `att.json` (≤ 128 B) con `author` de atestación. |
| AC-3 | Frontmatter `accept-pr` `version: 2.2.1` y descripción de `author` opcional. |
| AC-4 | `cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib` y `sddia-qa verify-compiled-capsules --json`. |

## Fuera de alcance

Merge real, push y edición manual de `validacion.md`.
