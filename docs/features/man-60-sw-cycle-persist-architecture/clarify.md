---
feature_name: man-60-sw-cycle-persist-architecture
created: "2026-12-02"
process: feature
purpose: Estabilización de decisiones D-P1..D-P8 para arquitectura híbrida Core DOMAIN_BLIND vs dominio sw-cycle-persist (persistencia documental de ciclo)
branch_name: feat/man-60-sw-cycle-persist-architecture
persist_ref: docs/features/man-60-sw-cycle-persist-architecture
tracker_ref: MAN-60
document_id: PBI-SW-PERSIST-ARCHITECTURE
execution_id: "e38f81d1-c303-4be6-b2f5-66db39c4b0df"
status: clarificado
norm_ref: features-documentation-pattern
---

# Clarificación — man-60-sw-cycle-persist-architecture

## Origen y refinamiento

- Semilla: `PBI-SW-PERSIST-ARCHITECTURE` / tracker `MAN-60`.
- Refine previo: `.SddIA/workspaces/refine-item/857c8264-f3b7-4657-929f-e7545579914d/` (`verdict: refined`, `open_questions: []`).
- Fricción a cerrar: atomización de persistencia documental (~52 fuentes), divergencia `docs/refactor/` vs `docs/refactors/`, parsers YAML ad-hoc de `validacion.md`, literales `validated_head_sha: HEAD`, consumidores/`Local_QA_Requested` asumiendo `docs/features/` en ramas `refactor/`, y `sddia-qa verify-diff-digest` con `checked: []` al no resolver `persist_ref`.
- Dependencias:
  - `MAN-59` — envelope `capsule-json-io` v2 / `sddia-io` que consume la cápsula `sw-cycle-persist` (evidencia: `docs/refactor/man-59-capsule-json-io-v2-defaults/`).
  - `MAN-30` — adelgazamiento `execute-process` / aislamiento Core; el desacople total de cápsulas de dominio queda **fuera** de este PBI como deuda trazada.
- Secuencia posterior (no Fase 1): `PBI-SW-PERSIST-CLIENTS-MIGRATION`.

## Decisiones estabilizadas (`D-P1` .. `D-P8`)

- **D-P1 (Core `DOMAIN_BLIND`):** En `SddIA/sddia-core/src/ports/` (paralelo a `ports::event_manager`) se expone `CycleArtifactStorePort` con semántica universal agnóstica: `ArtifactRef` opaco, estado de criterios abiertos/cerrados, veredicto de validación y evidencia de recorte de alcance. Contratos JSON Schema Draft 2020-12 viven en `SddIA/contracts/` con paridad `sddia-qa verify-contracts-parity`. **Prohibición estricta:** cero literales/tipos de rutas `./docs/`, Markdown/YAML, Git, ramas o SHAs en `sddia-core` / `SddIA/contracts/`.
- **D-P2 (crate librería de dominio):** El dominio `codex-software-engineering` concentra value objects, DTOs y puertos DI en el crate librería `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist` (DI por constructor). Registro obligatorio en `SddIA/Cargo.toml` (`members` y `default-members`). Specs/codex canónicos: `SddIA/library/codexes/codex-software-engineering/` (`subscriptions.json`).
- **D-P3 (`PersistRef`):** Escritura canónica **plural** `docs/{features,fixes,refactors}/<slug>`. Lectura retrocompatible del alias singular `docs/refactor/<slug>` **sin** mover ni mutar histórico. Resolución tipada; consumidores no inventan prefijos ad hoc.
- **D-P4 (`GitSha40`):** Value object con validación estricta de exactamente **40 hex**. Por construcción de tipo es imposible materializar `"HEAD"`, SHAs cortos, no-hex o referencias simbólicas en campos sellados.
- **D-P5 (`ValidacionManifest` / `ObjectivesManifest`):**
  - `ValidacionManifest.checks`: escritura canónica como secuencia `[{id, name, result}]`; deserialización retrocompatible del mapa legacy (`AC-1: APTO`).
  - `ObjectivesManifest`: lectura/escritura tipada de criterios y metadatos de ciclo (`objectives.md` / `validacion.md`).
- **D-P6 (puertos DI de salida):** `ArtifactFsPort` y `GitRevResolverPort` (`merge-base`, ancestralidad, digest de diff) inyectados por constructor. Lógica de dominio **sin** `std::fs` ni `std::process`. Suite 100 % en memoria con `FakeArtifactFs` / `FakeGitRevResolver` (< 1 ms/test).
- **D-P7 (cápsula ejecutable `sw-cycle-persist`):** Binario en `SddIA/tools/sw-cycle-persist/` (+ `SddIA/tools/sw-cycle-persist.md`, alta en `SddIA/tools/index.md` y `SddIA/Cargo.toml` `default-members`), conforme a `SddIA/tools/tools-contract.md` y `capsule-json-io` v2 (`sddia-io`). Operaciones **cerradas** que delegan en la librería (sin duplicar lógica): `resolve_persist_ref`, `read_validacion`, `check_open_acs`, `verify_diff_seal`, `reseal_validacion`.
- **D-P8 (Fase 1 / deuda sellada):**
  - Cero afectación ni migración de clientes existentes (`execute-process`, `sddia-qa`, hooks `pre-push`, scripts). Migración diferida a `PBI-SW-PERSIST-CLIENTS-MIGRATION`.
  - Desacople total de `execute-process` respecto a cápsulas ajenas a Core (alineado con `MAN-30`) queda **fuera de alcance** y registrado como deuda técnica trazada; no se reabre en este PBI.

## Asunciones de trabajo

- `MAN-59` aporta la envoltura I/O JSON v2; esta feature **consume** ese contrato, no lo reabre.
- El histórico bajo `docs/refactor/<slug>` permanece legible vía alias; no hay job de reescritura masiva de rutas en Fase 1.
- Los dobles `FakeArtifactFs` / `FakeGitRevResolver` son la superficie de prueba canónica; no se exigen tests de integración con FS/Git reales para cerrar los AC de librería.
- La cápsula no introduce operaciones fuera del conjunto cerrado de D-P7; cualquier extensión es PBI posterior.

## Preguntas abiertas

- Ninguna bloqueante para pasar a `spec.md`. Detalle de nombres exactos de schemas Draft 2020-12 del Core (`ArtifactRef` / veredicto / criterios) y firma fina de `CycleArtifactStorePort` se fija en `spec.md` sin reabrir D-P1..D-P8.

## Bloqueadores

- Ninguno documental. Dependencia técnica: superficie `capsule-json-io` v2 (`MAN-59` / `sddia-io`) disponible para la cápsula; refine sin preguntas abiertas.
