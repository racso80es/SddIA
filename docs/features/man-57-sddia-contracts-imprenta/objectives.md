---
feature_name: man-57-sddia-contracts-imprenta
created: "2026-11-30"
process: feature
branch_name: feat/man-57-sddia-contracts-imprenta
persist_ref: docs/features/man-57-sddia-contracts-imprenta
tracker_ref: MAN-57
document_id: PBI-SDDIA-CONTRACTS-IMPRENTA
execution_id: "bc24ded9-9588-44bc-a57c-d1aa05c62d65"
---

# Objetivos — man-57-sddia-contracts-imprenta

## Misión

Separar el juicio semántico de los agentes (LLM) de la serialización física de artefactos estructurados: el intercambio interno es **solo JSON tipado por JSON Schema** bajo `SddIA/contracts/`; la materialización a YAML/Markdown («Imprenta») es **determinista en Rust** y rechaza payloads inválidos **antes** de tocar disco. Cimiento de Ola 0 que desbloquea migraciones posteriores (`validacion.md`, `SddIA/evolution/`, sellado tipado en `refine-item`).

## Alcance

- Alta de `directories.contracts` → `SddIA/contracts/` en `SddIA/core/cumulo.paths.json` (clave **distinta** del mapa topológico `contracts` de `*-contract.md`; no se sustituye ese mapa) + familia `SddIA/contracts/contracts-contract.md`.
- Extensión del crate compartido `SddIA/sddia-io` con `serde_yaml` + `schemars` (Draft 2020-12): DTOs base, envelope polimórfico `schema` + SemVer, validación en caliente; binario/cápsula Imprenta `sddia-artifacts` consumidor de ese crate.
- Punteros declarativos `input_schema` / `output_schema` en `process-contract.md`, `agents-contract.md`, `actions-contract.md`, `skills-contract.md`, `tools-contract.md` hacia esquemas bajo `directories.contracts`.
- Gate CI `verify-contracts-parity`: paridad estricta 1:1 `struct` Rust ↔ `SddIA/contracts/*.schema.json`.

### Fuera de alcance

- Generación/edición de código fuente de aplicación (`.rs`, `.ts`, `.cs`, `.py`) por LLM vía Imprenta.
- Migración histórica de issues Linear.
- Reescritura del mapa topológico `contracts` en `cumulo.paths.json`.
- Migración completa de `validacion.md` / `evolution/` / `refine-item` (consumidores posteriores del cimiento).

## Criterios de aceptación

- **AC-1 (`K-PATH`):** `SddIA/core/cumulo.paths.json` declara `directories.contracts` → `SddIA/contracts/`; existe `SddIA/contracts/contracts-contract.md`; el objeto topológico `contracts` permanece intacto.
  - **Oráculo:** `sddia-qa verify-contracts-parity` (o subcomando equivalente) falla si falta la clave / ruta / contrato de familia; test de no-regresión que el mapa `contracts.*.*-contract.md` no cambia de forma no autorizada.
- **AC-2 (`K-PARITY`):** Paridad 1:1 entre DTOs Rust (`JsonSchema`/`schemars`) y ficheros `SddIA/contracts/*.schema.json` versionados; el gate `verify-contracts-parity` pasa en verde en CI.
  - **Oráculo:** `sddia-qa verify-contracts-parity --json` exit 0; captura en rojo Ola 0 en `oracle-red.log` antes de materializar esquemas productivos.
- **AC-3 (`K-REJECT`):** El receptor Imprenta (`sddia-artifacts`) rechaza con error estructurado de contrato cualquier JSON inválido o con campos ausentes **antes** de escribir en `persist_ref` o genoma (cero escrituras parciales).
  - **Oráculo:** test unitario/integración: payload inválido → `success: false` + código de contrato; aserción de que la ruta destino no existe / no mutó.
- **AC-4 (`K-YAML`):** Serialización de frontmatter YAML desde DTOs validados escapa `: `, comillas y saltos de línea vía `serde_yaml` sin YAML ilegible.
  - **Oráculo:** test con fixtures de caracteres especiales; round-trip `DTO → YAML → parse` exitoso.
- **AC-5 (`K-PTR`):** Los cinco contratos de entidad citados declaran punteros `input_schema` / `output_schema` hacia rutas bajo `SddIA/contracts/`.
  - **Oráculo:** `sddia-qa` (o assert documental en parity) verifica presencia de ambos campos como rutas resolubles bajo `directories.contracts`.

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Documentación de fase: un `.md` por acción con frontmatter (`features-documentation-pattern`).
- Materialización de artefactos del piloto solo vía MCP `sddia-workspace-server`.
- Jerarquía: Acción → Agente → Skill → Tools.
