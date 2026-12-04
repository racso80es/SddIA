---
feature_name: aut-167-cosmetic-md-mutation
created: "2026-12-04"
process: bug-fix
branch_name: fix/aut-167-cosmetic-md-mutation
persist_ref: /home/racso/Proyectos/SddIA/docs/fixes/aut-167-cosmetic-md-mutation
execution_id: "e607c45b-eed5-4ab8-8931-b11cca5daeba"
---

# Objetivos — aut-167-cosmetic-md-mutation

## Misión

```yaml document_id: PBI-CORE-FIX-COSMETIC-MD-MUTATION title: '[FIX] start-sddia.sh muta 4 genomas .md (hash_signature sin comillas y source_sha256) vía --seal-capsules write_genome:true' format: markdown version: 1.0.0 created: 2026-12-03 related: - start-sddia.sh - SddIA/engine/execute-process/src/engine/capsule_seal.rs - SddIA/engine/execute-process/src/forges/common.rs - SddIA/engine/execute-p

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
