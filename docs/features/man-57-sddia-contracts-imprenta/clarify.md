---
feature_name: man-57-sddia-contracts-imprenta
created: "2026-11-30"
process: feature
purpose: Estabilización de decisiones D-C1..D-C9 para capa SddIA/contracts e Imprenta determinista (Ola 0)
branch_name: feat/man-57-sddia-contracts-imprenta
persist_ref: docs/features/man-57-sddia-contracts-imprenta
tracker_ref: MAN-57
document_id: PBI-SDDIA-CONTRACTS-IMPRENTA
execution_id: "bc24ded9-9588-44bc-a57c-d1aa05c62d65"
status: clarificado
---

# Clarificación — man-57-sddia-contracts-imprenta

## Origen y refinamiento

- Semilla: `PBI-SDDIA-CONTRACTS-IMPRENTA` / tracker `MAN-57`.
- Refine previo: `.SddIA/workspaces/refine-item/816219e5-6ead-4901-aed3-9a8b257715d3/` (`verdict: refined`, `open_questions: []`).
- Fricción a cerrar: agentes LLM escriben YAML/Markdown estructurado a disco → errores sintácticos y drift frente a genoma/persistencia; falta cimiento tipado versionado para migrar `validacion.md`, `SddIA/evolution/` y sellados de `refine-item`.

## Decisiones estabilizadas (`D-C1` .. `D-C9`)

- **D-C1 (SSOT de rutas):** Se añade **solo** `directories.contracts` → `SddIA/contracts/` en `cumulo.paths.json`. El objeto topológico `contracts` (mapa de `*-contract.md` de entidades) **no** se renombra, fusiona ni reescribe. Familia legal: `SddIA/contracts/contracts-contract.md`.
- **D-C2 (crate):** En Ola 0 se **extiende** `SddIA/sddia-io` (módulos envelope/DTO/validación + deps `serde_yaml`, `schemars`). **No** se crea crate `sddia-contracts` salvo que la superficie lo fuerce en una ola posterior. El binario/cápsula Imprenta es **`sddia-artifacts`** (tool/cápsula que depende de `sddia-io`), no un segundo lenguaje de serialización en el LLM.
- **D-C3 (envelope):** Envelope polimórfico discriminado por `schema` (id estable kebab/dot) + `version` (SemVer). Forma canónica:

  ```json
  { "schema": "<id>", "version": "<semver>", "data": { } }
  ```

  Ficheros versionados: `SddIA/contracts/<id>.schema.json` (Draft 2020-12). El discriminador `schema`+`version` selecciona el validador antes de deserializar `data`.
- **D-C4 (punteros en contratos de entidad):** `input_schema` y `output_schema` son campos **declarativos** (rutas relativas al repo bajo `directories.contracts`) añadidos a `process-contract.md`, `agents-contract.md`, `actions-contract.md`, `skills-contract.md`, `tools-contract.md`. Ola 0 exige la declaración; el cableado exhaustivo en `entity-manager`/forjas puede completarse de forma aditiva sin bloquear Imprenta.
- **D-C5 (reject-before-write):** Imprenta valida el JSON contra el schema resuelto **antes** de cualquier `write`/`create`/`rename` en `persist_ref` o genoma. Fallo → respuesta estructurada `sddia-io` (`success: false`, `exitCode != 0`, `error`/`feedback` con detalle de contrato); **cero** escrituras parciales.
- **D-C6 (paridad CI):** `verify-contracts-parity` es gate determinista (subcomando `sddia-qa` y/o test del crate) que compara el schema emitido por `schemars` desde cada `struct` Rust con el `.schema.json` versionado (paridad 1:1). CI rojo si hay drift.
- **D-C7 (MVP de esquemas Ola 0):** Semilla mínima versionada: (1) schema del envelope, (2) al menos un DTO de artefacto documental usable por smoke Imprenta (p. ej. frontmatter+cuerpo de fase feature o fixture de escape YAML). **No** migrar en esta feature el corpus completo de `validacion.md` / evolution / refine-item.
- **D-C8 (plantillas autorizadas):** La materialización Markdown usa **solo** plantillas autorizadas bajo `SddIA/templates/` (o subset listado en `contracts-contract.md`). El LLM emite JSON; nunca YAML ni Markdown estructurado a disco.
- **D-C9 (fuera de alcance sellado):** Prohibido usar Imprenta para emitir/editar código fuente de aplicación; prohibido migrar issues Linear históricos; prohibido tocar el mapa topológico `contracts`.

## Asunciones de trabajo

- `sddia-io` hoy solo cubre I/O JSON de cápsulas (`serde_json`); añadir YAML/schemars es compatible con su rol de librería compartida de intercambio.
- El bump de versión de los cinco `*-contract.md` de entidad se hace vía `entity-manager` (mutación gobernada), no edición manual de genoma.
- Si Ola 0 indexa `contracts` como nueva clase de entidad EDA, el alta en `eda-coverage.json` / índice es obligación de implementación; si permanece como directorio SSOT de esquemas sin forja `entity-manager`, basta `contracts-contract.md` + gate de paridad.

## Preguntas abiertas

- Ninguna bloqueante para pasar a `spec.md` / Ola 0. Detalle de nombres exactos del primer DTO de smoke (`imprenta.artifact.v1` vs. DTO de fase concreta) se fija en `spec.md` sin reabrir D-C1..D-C9.

## Bloqueadores

- Ninguno. Dependencias bloqueantes: ninguna (cimiento Ola 0).
