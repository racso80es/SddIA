---
feature_name: man-61-sw-cycle-persist-ola-2a
created: "2026-12-02"
process: refactorization
purpose: Estabilización de decisiones D-A1..D-A8 para Ola 2A Bloque A — migración de clientes de cierre/QA/hooks a sw-cycle-persist (MAN-61)
branch_name: refactor/man-61-sw-cycle-persist-ola-2a
persist_ref: docs/refactors/man-61-sw-cycle-persist-ola-2a
tracker_ref: MAN-61
document_id: PBI-SW-PERSIST-CLIENTS-MIGRATION
execution_id: "6173c339-6fce-49a0-844d-12399f06037e"
status: clarificado
norm_ref: features-documentation-pattern
---

# Clarificación — man-61-sw-cycle-persist-ola-2a

## Origen y refinamiento

- Semilla: `PBI-SW-PERSIST-CLIENTS-MIGRATION` / tracker `MAN-61` / ola `ola-2a`.
- Refine previo: `.SddIA/workspaces/refine-item/6b3ebbfb-ec65-42bd-903b-7b6ee19d3ba9/` (`verdict: refined`, `open_questions: []`, `refined_by: mayeuta`).
- Fricción a cerrar: fallos de cierre/QA sobre ramas `refactor/` evidenciados en `MAN-59` (consumidores que asumen `docs/features/`, parsers YAML ad-hoc de `validacion.md`/`objectives.md`, `validated_head_sha: HEAD`, `Local_QA_Requested` / `verify-diff-digest` sin resolver `persist_ref` canónico).
- Auditoría de alcance Bloque A: HEAD `4544c0ec`; base desplegada `MAN-60` @ `e193ee6b` (`Done`).
- Dependencias:
  - `MAN-60` — prerequisito duro (`depends_on`): crate `sw-cycle-persist`, cápsula `SddIA/tools/sw-cycle-persist`, puerto Core `CycleArtifactStorePort`.
  - `MAN-59` — evidencia de fallos; esta ola cierra el síntoma en clientes de cierre/QA/hooks.
  - `MAN-62` (`PBI-SW-PERSIST-CLIENTS-OLA-2B`) — Bloque B (escritores/orquestadores) diferido; **fuera** de este PBI.
  - `MAN-30` — deuda de desacople total de `execute-process` respecto a cápsulas ajenas a Core; **fuera** de alcance y no bloquea.

## Decisiones estabilizadas (`D-A1` .. `D-A8`)

- **D-A1 (corpus Bloque A cerrado):** El alcance operativo de esta ola es exactamente **21 ficheros** (19 literales con 226 líneas / 267 refs + 2 hooks dinámicos `hook_common.sh` / `pre_push_gate.sh`). La lista locked figura en `objectives.md` y en la evidencia técnica del refine; no se amplía ni se reduce sin reabrir estabilización.
- **D-A2 (consumo de `MAN-60`, sin reabrir arquitectura):** Los clientes migran a artefactos ya desplegados: `PersistRef`, `GitSha40`, `ValidacionManifest`, `ObjectivesManifest`, `ArtifactFsPort`, `GitRevResolverPort` (crate `sw-cycle-persist`); cápsula `sw-cycle-persist` (`capsule-json-io` v2); puerto Core `DOMAIN_BLIND` `CycleArtifactStorePort`. **Prohibido** reabrir D-P1..D-P8 de `MAN-60` o alterar contratos Core/schemas en esta ola.
- **D-A3 (erradicación de prefijos hardcodeados):** En los 21 ficheros del Bloque A se eliminan literales `"docs/features/"`, `"docs/fixes/"`, `"docs/refactors/"`, `"docs/refactor/"` y cualquier resolución ad hoc equivalente. Toda resolución de ruta de ciclo pasa por `PersistRef` / `resolve_persist_ref` (cápsula o librería).
- **D-A4 (manifiestos tipados):** Se retiran parsers YAML ad-hoc de `validacion.md` y `objectives.md` en Bloque A; lectura/escritura tipada vía `ValidacionManifest` / `ObjectivesManifest` (incl. retrocompat mapa legacy de `checks`).
- **D-A5 (`GitSha40` en reseal):** `sddia-qa reseal-diff-validacion` (`reseal_diff_validacion.rs`) persiste `validated_head_sha` solo como `GitSha40` (40 hex). Imposible materializar el literal `HEAD` por construcción de tipo.
- **D-A6 (`Local_QA_Requested` / verify-diff-digest):** `verify_diff_digest.rs`, `route_domain_core.rs`, `hook_common.sh` y `pre_push_gate.sh` resuelven rutas y manifiestos **exclusivamente** vía `sw-cycle-persist` / cápsula / `CycleArtifactStorePort` — sin inventar prefijos ni leer YAML crudo.
- **D-A7 (bypass lab retirado en `refactor/`):** Tras la migración, el cierre parental sobre ramas `refactor/` **no** requiere `SDDIA_LAB_SKIP_PARENTAL_CLOSE_GATE=1`. Regresión verde exigida para prefijos de rama `feat/`, `fix/` y `refactor/` (lectura retrocompatible de históricos `docs/refactor/`).
- **D-A8 (aislamiento Bloque B / deuda `MAN-30`):** Cero modificaciones sobre los **33** ficheros del Bloque B diferidos a `MAN-62`. El desacople total de `execute-process` respecto a cápsulas ajenas a Core permanece deuda `MAN-30` y no se reabre aquí.

## Asunciones de trabajo

- `MAN-60` @ `e193ee6b` está `Done` y su superficie (crate + cápsula + puerto) es consumible sin cambios de API en esta ola.
- Nota factual del refine: **0** referencias literales actuales a `docs/refactor/` singular en código/scripts; el fallo histórico en ramas `refactor/` documentado en `MAN-59` se cierra al dejar de asumir `docs/features/`.
- Los 2 hooks dinámicos se tratan como parte del corpus Bloque A aunque no aporten conteo de refs literales en la auditoría.
- Fixtures de regresión (p. ej. `d8310429-accept-pr-seal-hygiene.json`) se actualizan solo en la medida necesaria para paridad con `PersistRef` / manifiestos tipados, sin arrastrar escritores del Bloque B.

## Preguntas abiertas

- Ninguna bloqueante (`open_questions: []` en refine). Detalle de cableado fino (DI vs invocación cápsula por fichero) se fija en `spec.md` / plan sin reabrir D-A1..D-A8.

## Bloqueadores

- Ninguno documental. Prerequisito técnico duro: superficie `MAN-60` disponible en el árbol de trabajo.
