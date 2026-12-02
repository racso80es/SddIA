---
feature_name: man-60-sw-cycle-persist-architecture
created: "2026-12-02"
process: feature
branch_name: feat/man-60-sw-cycle-persist-architecture
persist_ref: docs/features/man-60-sw-cycle-persist-architecture
tracker_ref: MAN-60
document_id: PBI-SW-PERSIST-ARCHITECTURE
execution_id: "e38f81d1-c303-4be6-b2f5-66db39c4b0df"
norm_ref: features-documentation-pattern
---

# Objetivos — man-60-sw-cycle-persist-architecture

## Misión

Estabilizar la arquitectura híbrida Core vs. dominio `codex-software-engineering` para la persistencia documental de ciclo: Core permanece `DOMAIN_BLIND` (`ArtifactRef`, estado de criterios, veredicto, `CycleArtifactStorePort` + contratos Draft 2020-12); el dominio concentra `PersistRef`, `GitSha40`, `ValidacionManifest`, `ObjectivesManifest` y puertos DI (`ArtifactFsPort`, `GitRevResolverPort`) en el crate librería `sw-cycle-persist`, expuesto por la cápsula ejecutable homónima bajo `capsule-json-io` v2, sin filtrar rutas `./docs/`, Markdown/YAML, Git ni SHAs hacia Core.

## Alcance

- **Core** (`SddIA/contracts/` + `SddIA/sddia-core/src/ports/`): semántica universal agnóstica — `ArtifactRef` opaco, estado de criterios, veredicto de validación, evidencia de recorte de alcance; puerto `CycleArtifactStorePort` (paralelo a `ports::event_manager`); schemas Draft 2020-12 con paridad `sddia-qa verify-contracts-parity`. Cero filtración de `./docs/`, Markdown/YAML, Git, ramas o SHAs.
- **Dominio** `codex-software-engineering`: crate `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist` registrado en `SddIA/Cargo.toml` (`members` / `default-members`) con:
  - `PersistRef` — escritura canónica plural `docs/{features,fixes,refactors}/<slug>`; lectura retrocompatible `docs/refactor/<slug>` sin mutar histórico.
  - `GitSha40` — exactamente 40 hex; imposibilita `"HEAD"` / refs simbólicas por tipo.
  - `ValidacionManifest` — `checks` canónicos como secuencia `[{id, name, result}]`; lectura mapa legacy.
  - `ObjectivesManifest` — tipado de criterios/metadatos de ciclo.
  - Puertos DI sin `std::fs` / `std::process` en lógica de dominio: `ArtifactFsPort`, `GitRevResolverPort`.
- **Cápsula** `SddIA/tools/sw-cycle-persist/` (+ `.md`, alta en `tools/index.md` y `Cargo.toml` `default-members`), conforme a `tools-contract.md` y `capsule-json-io` v2: operaciones cerradas `resolve_persist_ref`, `read_validacion`, `check_open_acs`, `verify_diff_seal`, `reseal_validacion`.
- **Fase 1:** cero migración de clientes existentes; migración en `PBI-SW-PERSIST-CLIENTS-MIGRATION`.

### Fuera de alcance

- Migración de `execute-process`, `sddia-qa`, hooks `pre-push` o scripts existentes.
- Desacople total de `execute-process` respecto a cápsulas ajenas a Core (`MAN-30` — deuda explícita).
- Reescritura masiva del histórico `docs/refactor/` → `docs/refactors/`.
- Reabrir `MAN-59` / contrato `capsule-json-io` v2.
- Semillas bajo `docs/todos/` por Tekton/Argos/Mayeuta.

## Criterios de aceptación

- **AC-1 (`K-PERSIST`):** `PersistRef` escribe canónicamente bajo `docs/{features,fixes,refactors}/` y lee el alias `docs/refactor/` sin mutar histórico.
  - **Oráculo:** suite en memoria con `FakeArtifactFs`: write plural → path canónico; read alias singular → OK; assert de no-rename del histórico.
- **AC-2 (`K-SHA`):** `GitSha40` rechaza en construcción `"HEAD"`, SHAs cortos y no-hexadecimales; solo acepta exactamente 40 hex.
  - **Oráculo:** tests unitarios de construcción/parse (< 1 ms) con casos válidos/inválidos; fallo tipado sin panics silenciosos.
- **AC-3 (`K-CHECKS`):** `ValidacionManifest.checks` serializa como secuencia `[{id, name, result}]` y deserializa el mapa legacy (`AC-1: APTO`).
  - **Oráculo:** round-trip + fixture legacy → forma canónica; tests en memoria.
- **AC-4 (`K-OPS`):** `ObjectivesManifest`, `check_open_acs`, `verify_diff_seal` y `reseal_validacion` operan sobre grafos Git simulados vía `FakeGitRevResolver` / `FakeArtifactFs`.
  - **Oráculo:** suite DI 100 % en memoria, < 1 ms/test; cobertura de merge-base / ancestralidad / digest simulados.
- **AC-5 (`K-CAPSULE`):** Cápsula `SddIA/tools/sw-cycle-persist/` cumple `capsule-json-io` v2 (envelope raíz, errores tipados, operaciones cerradas D-P7) y está registrada según `tools-contract.md` + `Cargo.toml` + `tools/index.md` + `sw-cycle-persist.md`.
  - **Oráculo:** tests de contrato de envelope/ops; assert de alta en `members`/`default-members` e índice de tools.
- **AC-6 (`K-BLIND`):** Core permanece ciego a dominio: cero rutas `./docs/`, Markdown/YAML, Git o SHAs en `sddia-core` / `SddIA/contracts/`; existe `CycleArtifactStorePort` + schemas Draft 2020-12 con paridad.
  - **Oráculo:** `sddia-qa verify-contracts-parity --json` exit 0 para schemas del puerto; gate/búsqueda determinista sin literales de dominio en `sddia-core`/`contracts`.
- **AC-7 (`K-PHASE1`):** Fase 1 no migra `execute-process`, `sddia-qa`, `pre-push` ni scripts existentes.
  - **Oráculo:** diff de la feature sin cambios funcionales de cableado en esos clientes; deuda / migración diferida documentada hacia `PBI-SW-PERSIST-CLIENTS-MIGRATION`.

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Documentación de fase: un `.md` por acción con frontmatter (`features-documentation-pattern`).
- Materialización de artefactos del piloto solo vía MCP `sddia-workspace-server`.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Jerarquía: Acción → Agente → Skill → Tools.
