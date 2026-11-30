---
feature_name: man-57-sddia-contracts-imprenta
created: "2026-11-30"
process: feature
purpose: Especificación técnica Ola 0 — capa SddIA/contracts tipada e Imprenta determinista (sddia-artifacts)
base: main
branch_name: feat/man-57-sddia-contracts-imprenta
persist_ref: docs/features/man-57-sddia-contracts-imprenta
tracker_ref: MAN-57
document_id: PBI-SDDIA-CONTRACTS-IMPRENTA
execution_id: "bc24ded9-9588-44bc-a57c-d1aa05c62d65"
status: diseno
---
# Especificación Técnica — man-57-sddia-contracts-imprenta

## 0. Decisiones bloqueadas (no reabrir)

Hereda `clarify.md` **D-C1..D-C9**. Nombre del DTO smoke Ola 0 fijado aquí:

| Discriminador | Valor |
|---------------|-------|
| Envelope `schema` | `sddia.envelope` |
| Artefacto smoke `schema` | `imprenta.artifact` |
| SemVer inicial | `1.0.0` |
| Ficheros schema | `SddIA/contracts/sddia.envelope.schema.json`, `SddIA/contracts/imprenta.artifact.schema.json` |

Forma canónica del envelope (D-C3):

```json
{ "schema": "<id>", "version": "<semver>", "data": { } }
```

## 1. SSOT de rutas y familia legal (`AC-1` / `K-PATH`)

### 1.1 `SddIA/core/cumulo.paths.json`

- Añadir **solo** `directories.contracts` → `SddIA/contracts/` (string; sin trailing slash inconsistente: alinear con el estilo actual de `directories.*`).
- **Prohibido** renombrar, fusionar o reescribir el objeto topológico `contracts` (mapa de `*-contract.md`).
- Bump SemVer de la clave raíz `version` del fichero de paths (MINOR: nueva clave de directorio).

### 1.2 Familia `SddIA/contracts/`

Materializar en Ola 0 (sin forja `entity-manager` de nueva clase EDA):

| Artefacto | Rol |
|-----------|-----|
| `SddIA/contracts/contracts-contract.md` | Contrato legal de la familia (Draft 2020-12, naming `<id>.schema.json`, envelope, plantillas autorizadas, prohibición de código fuente vía Imprenta). |
| `SddIA/contracts/*.schema.json` | Esquemas versionados (MVP: envelope + `imprenta.artifact`). |
| `SddIA/contracts/index.md` *(opcional Ola 0)* | Catálogo tabular si se adopta simetría con capability-contracts; si se omite, el gate de paridad enumera disco + structs Rust. |

**No** se añade `contracts.contracts` al mapa topológico `contracts` en Ola 0 (evita colisión de nombre con el objeto existente). La familia se ancla en `directories.contracts` + `contracts-contract.md`.

### 1.3 Oráculo mecánico Ola 0 (`AC-1`)

```text
SddIA/target/debug/sddia-qa verify-contracts-parity --json
```

Debe fallar en rojo si falta `directories.contracts`, si la ruta no existe, o si falta `contracts-contract.md`. Incluir aserción de no-regresión: el mapa topológico `contracts` (claves/valores de `*-contract.md`) no cambia salvo diffs autorizados fuera de este AC.

Captura en rojo previa a materialización productiva: `docs/features/man-57-sddia-contracts-imprenta/oracle-red.log`.

## 2. Extensión de `sddia-io` (`AC-2`..`AC-4` / `K-PARITY` / `K-REJECT` / `K-YAML`)

### 2.1 Crate `SddIA/sddia-io` (D-C2)

Extender el crate compartido existente (**no** crear `sddia-contracts` en Ola 0):

| Cambio | Detalle |
|--------|---------|
| Deps | `serde_yaml`, `schemars` (JSON Schema Draft 2020-12), mantener `serde`/`serde_json`. |
| Módulos | `envelope`, `contracts` (DTOs + `JsonSchema`), `validate` (validación en caliente), `imprenta` (serialización YAML frontmatter + ensamblado Markdown desde plantilla). |
| Envelope | Struct `TypedEnvelope { schema: String, version: String, data: Value }` + resolución de validador por `(schema, version)`. |
| DTO smoke | `ImprentaArtifactV1` (campos mínimos: `target_path` relativo bajo `persist_ref`/genoma autorizado, `frontmatter: Map<String, Value>`, `body_markdown: String`, `template_id: String`). Derive `Serialize`/`Deserialize`/`JsonSchema`. |
| API pública | `validate_envelope(&Value) -> Result<TypedEnvelope, ContractError>`; `validate_data_against_schema(...)`; `materialize_yaml_frontmatter(&T) -> Result<String, _>` vía `serde_yaml`; **ninguna** escritura a disco en `sddia-io` (solo transformación). |
| Errores | Tipo estructurado reutilizable por cápsulas (`code`, `message`, `schema`, `version`, `json_pointer`/`path` opcional) mapeable a `SddiaResponse` (`success: false`, `exitCode != 0`, `error` + `feedback`). |

### 2.2 Paridad 1:1 Rust ↔ `.schema.json` (`AC-2` / `K-PARITY`)

- Cada struct con `JsonSchema` en el catálogo Ola 0 emite schema vía `schemars`.
- Ficheros canónicos en `directories.contracts` son el SSOT versionado en git.
- Gate `verify-contracts-parity`: compara schema emitido (normalizado) vs fichero en disco; drift → exit ≠ 0.
- CI: cablear el subcomando en `.github/workflows/sddia-index-qa.yml` y en `SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` junto a los demás `sddia-qa verify-*`.

### 2.3 Oráculo mecánico Ola 0 (`AC-2`)

```text
cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa verify_contracts_parity::
SddIA/target/debug/sddia-qa verify-contracts-parity --json
```

Rojo esperado antes de materializar schemas/DTOs productivos.

## 3. Receptor Imprenta `sddia-artifacts` (`AC-3` / `K-REJECT`)

### 3.1 Tool/cápsula

| Pieza | Ruta / regla |
|-------|----------------|
| Crate | `SddIA/tools/sddia-artifacts/` (workspace `tools/*` + `default-members`) |
| Definición | `SddIA/tools/sddia-artifacts.md` vía forja/tool-creator o alta gobernada alineada a `tools-contract` |
| Índice | Fila en `SddIA/tools/index.md` (paridad `verify-tools-index`) |
| I/O | `capsule-json-io` / `sddia-io::read_capsule_json_from_args` |
| Context RBAC | `ecosystem-evolution` o `filesystem-ops` (el que declare la definición; debe cruzar con ejecutor feature) |
| Dep | `sddia-io` |

### 3.2 Pipeline determinista (D-C5)

1. Leer JSON (stdin / `--request-file` / `SDDIA_CAPSULE_REQUEST`).
2. Validar envelope + `data` contra schema resuelto desde `directories.contracts`.
3. **Si inválido:** emitir `SddiaResponse` de contrato y **exit ≠ 0** sin ninguna escritura/rename/create.
4. **Si válido:** materializar YAML frontmatter con `serde_yaml`; ensamblar Markdown **solo** con plantillas autorizadas bajo `directories.templates` (`SddIA/templates/`) listadas en `contracts-contract.md` (D-C8).
5. Escribir atómicamente el artefacto destino (temp + rename) bajo rutas permitidas (`persist_ref` de la feature o genoma según input acotado).

### 3.3 Fuera de alcance sellado (D-C9)

Rechazar explícitamente requests cuyo `target_path` / `template_id` pretendan emitir o editar código fuente de aplicación (`.rs`, `.ts`, `.cs`, `.py`, …).

### 3.4 Oráculo mecánico Ola 0 (`AC-3`)

```text
cargo test --manifest-path SddIA/Cargo.toml -p sddia-artifacts reject_before_write
```

Fixture: payload con campo obligatorio ausente → `success: false` + código de contrato; aserción de que la ruta destino no existe / mtime inalterado.

## 4. Escape YAML (`AC-4` / `K-YAML`)

- Toda serialización de frontmatter pasa por `serde_yaml` desde DTO ya validado.
- Fixture obligatoria con `: `, comillas, saltos de línea y Unicode; round-trip `DTO → YAML → parse` exitoso sin YAML ilegible.

### 4.1 Oráculo mecánico Ola 0 (`AC-4`)

```text
cargo test --manifest-path SddIA/Cargo.toml -p sddia-io yaml_special_chars_roundtrip
```

## 5. Punteros `input_schema` / `output_schema` (`AC-5` / `K-PTR`)

Añadir campos **declarativos** (rutas relativas al repo bajo `directories.contracts`) en el frontmatter/cuerpo normativo de:

- `SddIA/process/process-contract.md`
- `SddIA/agents/agents-contract.md`
- `SddIA/actions/actions-contract.md`
- `SddIA/skills/skills-contract.md`
- `SddIA/tools/tools-contract.md`

Reglas (D-C4):

- Mutación **solo** vía `./sddia-run.sh --process entity-manager` (`lifecycle_operation: update`), verificando `handoff_hash_signature_new != handoff_hash_signature_old`.
- Ola 0 exige la **declaración** de punteros (pueden apuntar al envelope y/o a `imprenta.artifact` como placeholder inicial); el cableado exhaustivo en forjas/`entity-manager` es aditivo y no bloquea Imprenta.
- Bump SemVer de cada `contract_version` / `version` según política del contrato de entidad.

### 5.1 Oráculo mecánico Ola 0 (`AC-5`)

Incluido en `sddia-qa verify-contracts-parity --json`: falla si falta `input_schema` u `output_schema` en alguno de los cinco contratos, o si la ruta no resuelve bajo `directories.contracts`.

## 6. Gate CI `verify-contracts-parity`

Nuevo módulo `SddIA/tools/sddia-qa/src/verify_contracts_parity.rs` + subcomando en `main.rs`:

1. Cargar `cumulo.paths.json` → exigir `directories.contracts`.
2. Exigir `contracts-contract.md` en ese directorio.
3. Paridad 1:1 structs Rust catalogados ↔ `*.schema.json` (excluido el propio `contracts-contract.md`).
4. Compilar cada schema con validador Draft 2020-12.
5. Verificar punteros `input_schema`/`output_schema` en los cinco contratos de entidad (AC-5).
6. Verificar que el objeto topológico `contracts` conserva las claves históricas esperadas (snapshot mínimo).

Salida `--json`: `{ "ok": bool, "checked_schemas": n, "errors": [...] }`.

## 7. Criterios de aceptación y oráculos

| AC | Clave | Oráculo mecánico ejecutable (Ola 0) |
|----|-------|-------------------------------------|
| **AC-1** | `K-PATH` | `sddia-qa verify-contracts-parity --json` (clave + familia + no-regresión mapa topológico) |
| **AC-2** | `K-PARITY` | `cargo test -p sddia-qa verify_contracts_parity::` + `sddia-qa verify-contracts-parity --json` |
| **AC-3** | `K-REJECT` | `cargo test -p sddia-artifacts reject_before_write` |
| **AC-4** | `K-YAML` | `cargo test -p sddia-io yaml_special_chars_roundtrip` |
| **AC-5** | `K-PTR` | Misma aduana `verify-contracts-parity` (sección punteros entidad) |

Protocolo Ola 0: capturar ejecución en rojo en `oracle-red.log` **antes** de cambios productivos (KZ-PRM-01).

## 8. Fuera de alcance (reafirmado)

- Generación/edición de código fuente de aplicación por LLM vía Imprenta.
- Migración histórica de issues Linear.
- Reescritura del mapa topológico `contracts`.
- Migración completa de `validacion.md` / `SddIA/evolution/` / sellados tipados de `refine-item` (consumidores posteriores del cimiento).
- Alta de clase EDA `contracts` en `eda-coverage.json` / forja `entity-manager` (aplazable; Ola 0 opera como directorio SSOT + gate).
