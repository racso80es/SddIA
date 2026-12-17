---
feature_name: aut-281
created: "2026-12-17"
process: bug-fix
branch_name: fix/aut-281
persist_ref: docs/fixes/aut-281
execution_id: "6b4ddc7e-17f8-4d34-a0ae-3d70563344ca"
---

# Objetivos — aut-281

## Misión

Tras fusiones en main mediante accept-pr que modifican crates compartidos (SddIA/sddia-io/, SddIA/engine/sddia-telemetry-rollup/, SddIA/Cargo.lock), verify_compiled_capsules.rs reporta cápsulas en estado stale (source_newer_than_binary o elf_drift) en binarios fuera de LIVE_ORGANS (ocurrido en 2/6 PBIs del ciclo 2026-12-K: AUT-261 y AUT-264), rompiendo KA-TOR-01 y exigiendo compilación/sellado man

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
