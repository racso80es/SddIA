---
feature_name: man-62-sw-cycle-persist-ola-2b
created: "2026-12-02"
process: refactorization
purpose: Estabilización de decisiones D-B1..D-B7 para Ola 2B Bloque B — migración de escritores/orquestadores de ciclo a sw-cycle-persist (MAN-62)
branch_name: refactor/man-62-sw-cycle-persist-ola-2b
persist_ref: docs/refactors/man-62-sw-cycle-persist-ola-2b
tracker_ref: MAN-62
document_id: PBI-SW-PERSIST-CLIENTS-OLA-2B
execution_id: "35859ccb-8819-41f8-ad2c-82f62a046e5e"
status: clarificado
norm_ref: features-documentation-pattern
---

# Clarificación — man-62-sw-cycle-persist-ola-2b

## Origen y refinamiento

- Semilla: `PBI-SW-PERSIST-CLIENTS-OLA-2B` / tracker `MAN-62` / ola `ola-2b` (desdoble de `MAN-61` / `PBI-SW-PERSIST-CLIENTS-MIGRATION`).
- Refine previo: `.SddIA/workspaces/refine-item/81d636a9-fb69-4040-b89b-17374b537599/` (`verdict: refined`, `open_questions: []`, `refined_by: mayeuta`).
- Fricción a cerrar: escritores y orquestadores de ciclo que aún hardcodean `docs/features|fixes|refactors|refactor/` y parsers YAML ad-hoc de `validacion.md`/`objectives.md`, en lugar de consumir la superficie fusionada en `MAN-60`.
- Auditoría de alcance Bloque B: HEAD `4544c0ec`; base desplegada `MAN-60` @ `e193ee6b` (`Done`).
- Dependencias:
  - `MAN-61` — prerequisito duro (`depends_on`): Ola 2A / Bloque A (cierre, QA, validación, hooks `pre-push`).
  - `MAN-60` — arquitectura DI y cápsula fusionada (`Done` @ `e193ee6b`): crate `sw-cycle-persist`, cápsula `sw-cycle-persist-capsule` (`SddIA/tools/sw-cycle-persist`), puerto Core `CycleArtifactStorePort`.
  - `MAN-59` — contexto/evidencia previa de fricción; no bloquea esta ola.
  - `MAN-30` — deuda de desacople total de `execute-process` respecto a cápsulas ajenas a Core; **fuera** de alcance y no bloquea.

## Decisiones estabilizadas (`D-B1` .. `D-B7`)

- **D-B1 (corpus Bloque B cerrado):** El alcance operativo de esta ola es exactamente **33 ficheros** (24 en `SddIA/engine/execute-process/` + 9 tools/scripts auxiliares; **190 líneas / 214 referencias literales**). La lista locked figura en `objectives.md` y en la evidencia técnica del refine; no se amplía ni se reduce sin reabrir estabilización.
- **D-B2 (consumo de `MAN-60`, sin reabrir arquitectura):** Los clientes migran a artefactos ya desplegados: `PersistRef`, `GitSha40`, `ValidacionManifest`, `ObjectivesManifest`, `ArtifactFsPort`, `GitRevResolverPort` (crate `sw-cycle-persist`); cápsula `sw-cycle-persist-capsule`; puerto Core `DOMAIN_BLIND` `CycleArtifactStorePort`. **Prohibido** reabrir D-P1..D-P8 de `MAN-60`, D-A1..D-A8 de `MAN-61`, o alterar contratos Core/schemas en esta ola.
- **D-B3 (erradicación de prefijos hardcodeados):** En los 33 ficheros del Bloque B se eliminan literales `"docs/features/"`, `"docs/fixes/"`, `"docs/refactors/"`, `"docs/refactor/"` y cualquier resolución ad hoc equivalente. Toda resolución de ruta de ciclo pasa por `PersistRef` / `resolve_persist_ref` (cápsula o librería).
- **D-B4 (manifiestos tipados en escritores):** Se retiran parsers YAML ad-hoc de `validacion.md` y `objectives.md` en Bloque B; lectura/escritura tipada vía `ValidacionManifest` / `ObjectivesManifest` (incl. retrocompat mapa legacy de `checks`).
- **D-B5 (escritura canónica plural + lectura retrocompatible):** Toda escritura nueva materializa bajo `docs/{features,fixes,refactors}/<slug>` (plural). La lectura admite históricos `docs/refactor/` (singular) y formato mapa legacy de `checks` **sin mutar** el histórico.
- **D-B6 (regresión en tres prefijos de rama):** Suite de tests de `execute-process`, tools y scripts auxiliares en verde sobre ramas `feat/`, `fix/` y `refactor/` tras la migración.
- **D-B7 (aislamiento Bloque A / deuda `MAN-30`):** Cero modificaciones sobre los **21** ficheros del Bloque A acotados a `MAN-61`. El desacople total de `execute-process` respecto a cápsulas ajenas a Core permanece deuda `MAN-30` y no se reabre aquí.

## Asunciones de trabajo

- `MAN-60` @ `e193ee6b` está `Done` y su superficie (crate + cápsula + puerto) es consumible sin cambios de API en esta ola.
- `MAN-61` (Ola 2A) es prerrequisito de entrega; el corpus Bloque A no se reabre ni se reescribe desde esta ola.
- Las normas starter-kit del inventario (`features-documentation-pattern.md`, `openapi-contract-rest-frontend.md`) se tratan como clientes documentales del corpus: sus referencias a rutas de ciclo se alinean al consumo canónico sin inventar nuevos contratos de persistencia.
- Fixtures/helpers de tests (`execute-process/tests/common/mod.rs`, smokes `kalma2-*`) se actualizan solo en la medida necesaria para paridad con `PersistRef` / manifiestos tipados.

## Preguntas abiertas

- Ninguna bloqueante (`open_questions: []` en refine). Detalle de cableado fino (DI vs invocación cápsula por fichero) se fija en `spec.md` / plan sin reabrir D-B1..D-B7.

## Bloqueadores

- Ninguno documental. Prerequisitos técnicos duros: superficie `MAN-60` disponible y avance/cierre de `MAN-61` (Ola 2A) según `depends_on`.
