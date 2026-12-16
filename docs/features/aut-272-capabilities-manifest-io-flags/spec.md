---
feature_name: aut-272-capabilities-manifest-io-flags
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Blueprint mecanizable — cli_flags SSOT en qa_commands[] + processes[] RO en capabilities-manifest --json (AUT-272)
base: main
scope: extensión aditiva collect_manifest (cli_flags + processes[]) en capabilities_manifest.rs; SSOT sync main.rs; vacunas --lib TempDir; sin mutar dispatch productivo de subcomandos
branch_name: feat/aut-272-capabilities-manifest-io-flags
persist_ref: docs/features/aut-272-capabilities-manifest-io-flags
tracker_ref: AUT-272
document_id: AUT-272
depends_on:
  - AUT-257
related:
  - PEGAMENTO_COGNITIVO
  - AUT-257
execution_id: "d8744ca9-2a8d-4af7-be1a-cf7f71f49c89"
anchor_sha: "a6270838"
effort_est: M
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-272-capabilities-manifest-io-flags (`AUT-272`)

Laudos bloqueados: `L-EXT`…`L-NON-GOALS` (`clarify.md` / `objectives.md`). Esta spec fija contrato JSON aditivo, touchpoints, oráculos y límites; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Gap `qa_commands[]` | `collect_manifest` L389–L425: bucle sobre `qa_command_slugs()` → `identity(...)` con `elf_rel: null`, `io_contracts: []`; **sin** flags CLI |
| `identity` v1 | L310–L328: claves `uuid`/`slug`/`version`/`origin`/`mode`/`elf_rel`/`io_contracts` — **no** mutar firma para cápsulas |
| Usage / flags vivos | `main.rs` `usage()` L47–L88: p. ej. `runtime-proofs-status [--json] [--tracker-ref] [--commit] [--branch]`; `telemetry-rollup --tracker-ref\|--date\|--since/--until` |
| Parsers hermanos | `runtime_proofs_status.rs` / `telemetry_rollup.rs` — fuente de verdad de nombres de flags (además de `usage()`) |
| SSOT slugs | `qa_command_slugs()` L23–L65 (~39 entradas) — cobertura obligatoria de la tabla de flags |
| Hueco `processes[]` | Manifiesto v1 AUT-257 **no** declara sección de procesos |
| Roots de proceso | `execute_process::core::resolver::process_search_roots` — `directories.process_domain_roots[]` + `directories.process` (default `SddIA/process`) |
| Frontmatters soberanos | Codex SE: `refine-item`, `feature`, `bug-fix`, `delivery-close-cycle`, `accept-pr` bajo `SddIA/library/codexes/codex-software-engineering/process` (+ core `SddIA/process`) |
| DA-2 gate | `run()` L442–L445 reutiliza `json_has_absolute_host_paths`; tests `aut257_*` |
| Ancla | SHA `a6270838`; talla **M**; fricción `PEGAMENTO_COGNITIVO` |
| Antecedente | AUT-257: `schema_version: "1.0.0"`, secciones v1, `DOMAIN_BLIND` |

## 1. Superficie CLI (sin cambio de invocación)

### 1.1 Invocación canónica (inalterada)

```text
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> capabilities-manifest --json
```

- Misma semántica AUT-257: `--json` obligatorio; RO; fail-closed si cúmulo ilegible; rechazo DA-2 en `run()`.
- **Prohibido** cambiar dispatch/parsers de subcomandos en `main.rs` salvo alinear comentarios/usage si la forja detecta drift documental (L-NON-GOALS); la SSOT de flags **refleja** usage/parsers, no los reescribe.

### 1.2 Touchpoints de código

| Touch | Cambio |
|-------|--------|
| `capabilities_manifest.rs` | Extender `collect_manifest` (tramo L389–L425 y helpers adyacentes): (1) adjuntar `cli_flags` a cada entrada de `qa_commands[]`; (2) emitir `processes[]` RO |
| `identity(...)` | **No** romper consumidores de `compiled_capsules.items[]`. Preferir merge post-`identity` solo en el brazo `qa_commands` |
| `main.rs` | Sin brazo nuevo; opcional: 0 líneas si usage ya es SSOT documental — la tabla vive en `capabilities_manifest.rs` |
| Tests `--lib` | Vacunas `aut272_*` (paridad flags, procesos mínimos, DA-2, compat v1) |

## 2. Contrato JSON aditivo (retrocompatible v1)

### 2.1 Shape extendido (stdout, una línea JSON objeto)

```json
{
  "schema_version": "1.0.0",
  "compiled_capsules": { "native_root": "…", "wasm_root": "…", "profiles": [], "items": [] },
  "qa_commands": [],
  "processes": [],
  "contracts": [],
  "dynamic_asset": {
    "descriptor": "dynamic_asset/1.0",
    "nft_ready": true,
    "domain_blind": true,
    "client_agnostic": true,
    "provider_agnostic": true,
    "dlt_agnostic": true,
    "slots": [],
    "extensions": {}
  }
}
```

| Regla | Detalle |
|-------|---------|
| `schema_version` | Permanecer en **`"1.0.0"`** (L-COMPAT): ampliación **aditiva**; consumidores v1 ignoran claves desconocidas |
| Secciones v1 | `compiled_capsules` / `qa_commands` (identidad) / `contracts` / `dynamic_asset` intactas en semántica |
| Nueva sección | `processes[]` top-level (orden lex por `name`, tie-break `rel`) |
| DA-2 | **0** rutas absolutas de host en el JSON serializado (gate existente en `run`) |
| Determinismo | Dos corridas sobre el mismo árbol → JSON igual (orden estable) |

### 2.2 `qa_commands[]` + `cli_flags` (C1/C2 / L-FLAGS / L-SSOT / L-KEYS)

Cada entrada conserva identidad v1 y añade **`cli_flags`** (array; nunca omitir la clave — usar `[]` solo si el subcomando no declara flags, caso excepcional):

```json
{
  "uuid": "…",
  "slug": "runtime-proofs-status",
  "version": "…",
  "origin": "core",
  "mode": "sync",
  "elf_rel": null,
  "io_contracts": [],
  "cli_flags": [
    {"name": "--json", "takes_value": false, "required": false, "value_hint": null},
    {"name": "--tracker-ref", "takes_value": true, "required": false, "value_hint": "ITEM"},
    {"name": "--commit", "takes_value": true, "required": false, "value_hint": "SHA"},
    {"name": "--branch", "takes_value": true, "required": false, "value_hint": "BRANCH"}
  ]
}
```

| Campo flag | Tipo | Regla |
|------------|------|-------|
| `name` | string | Literal CLI (`--json`, `--tracker-ref`, …); **sin** rutas |
| `takes_value` | bool | `false` = switch; `true` = consume argumento siguiente |
| `required` | bool | `true` solo si el subcomando **exige** el flag para `rc=0` (p. ej. `capabilities-manifest` → `--json` required; `workspace-prune` → `--empty` required). Opcionales documentados en usage → `false` |
| `value_hint` | string\|null | Token corto (`ITEM`, `SHA`, `YYYY-MM-DD`, `PATH`, …) o `null` si switch; **nunca** abs host |

**SSOT:** función/tabla estática en `capabilities_manifest.rs` (p. ej. `qa_cli_flags_ssot(slug) -> &[CliFlag]`) que:

1. Cubre **exactamente** el conjunto de `qa_command_slugs()` (todo slug tiene fila; 0 slugs huérfanos en la tabla; 0 flags para slug desconocido).
2. Se deriva/sincroniza con `usage()` + parsers (`runtime_proofs_status`, `telemetry_rollup`, y resto de `run_*` / `gate_*`).
3. Es la **única** fuente emitida al manifiesto (agentes no leen el binario).

**Ejemplos mínimos obligatorios (L-EXAMPLES):**

| Slug | Flags mínimos |
|------|---------------|
| `runtime-proofs-status` | `--json`, `--tracker-ref`, `--commit`, `--branch` |
| `telemetry-rollup` | `--json`, `--date`, `--tracker-ref`, `--since`, `--until` |
| `capabilities-manifest` | `--json` con `required: true` |

Mutua exclusión (p. ej. rollup `--tracker-ref` XOR `--date` XOR `--since/--until`) **no** requiere grafo en v1.1 documental: basta documentar flags presentes; la semántica XOR permanece en el parser.

### 2.3 `processes[]` RO (C3/C4 / L-PROC / L-PROC-SHAPE / L-PROC-MIN / L-RO)

```json
{
  "name": "feature",
  "contract": "process-contract v1.4.0",
  "inputs": [
    {"name": "feature_name", "summary": "Nombre kebab-case o etiqueta humana de la feature"}
  ],
  "outputs": [
    {"name": "delivery_artifacts", "summary": "Artefactos de código y la cascada documental completa"}
  ],
  "rel": "SddIA/library/codexes/codex-software-engineering/process/feature.md"
}
```

| Campo | Regla |
|-------|-------|
| `name` | Frontmatter `name` si presente y token relativo; else stem del `.md` |
| `contract` | Frontmatter `contract` (string); si ausente → `""` |
| `inputs[]` / `outputs[]` | Lista estabilizada desde YAML: cada ítem mapa `clave: texto` → `{name, summary}`; string `"clave: texto"` → split en primer `:`; string simple → `name` y `summary: ""`. Orden = orden de aparición en FM |
| `rel` | Ruta relativa al repo (`strip_prefix` + `/`); rechazar/omitir si no pasa `is_relative_token` |
| Skip | Stems `index`, `process-contract`; no-md; FM ilegible → omitir entrada (no fallar el manifiesto entero si al menos el mínimo soberano existe en el repo real) |
| Roots | `process_search_roots(repo)` — **no** hardcodear abs; en TempDir de test sembrar `directories.process` + `process_domain_roots` |
| Dedupe | Por `name`: primera victoria según orden de roots (domain → core), alineado a resolución de procesos |
| Cobertura mínima (repo real / fixture de test) | `refine-item`, `feature`, `bug-fix`, `delivery-close-cycle`, `accept-pr` |
| Mutación | **0** escrituras a procesos, índices o Git al generar |

## 3. Algoritmo `collect_manifest` (ampliación aditiva)

Pseudocódigo (Ola 1):

```text
cfg ← load_paths_config(repo)
… compiled_capsules.items como hoy …

qa_commands ← []
for slug in sorted(dedup(qa_command_slugs())):
  entry ← identity(slug, qa_version, "core", "sync", None, None, [])
  entry.cli_flags ← serialize(qa_cli_flags_ssot(slug))   # clave siempre presente
  qa_commands.push(entry)

processes ← collect_processes_ro(repo)   # process_search_roots + FM + dedupe + sort

return {
  schema_version: "1.0.0",
  compiled_capsules, qa_commands, processes, contracts, dynamic_asset
}
```

Invariantes:

- Camino L389–L425 permanece el locus de `qa_commands`; helpers nuevos **arriba** o **abajo** del módulo, sin reescritura no aditiva del contrato v1.
- Fallo de roots de proceso → `processes: []` **o** fail-closed solo si cúmulo ya falló (preferencia: `[]` + tests de repo real/fixture que garanticen no-vacío cuando hay FM sembrados).

## 4. Criterios de aceptación ↔ oráculos mecánicos (KZ-PRM-01)

| ID | Criterio | Oráculo mecánico ejecutable |
|----|----------|-----------------------------|
| **AC-1** | Release `capabilities-manifest --json` → `rc=0`; cada `qa_commands[]` con `cli_flags` poblados alineados a `qa_command_slugs()` | `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> capabilities-manifest --json` + assert máquina (jq/script o test integración) `cli_flags` presente ∀ slug; ejemplos `runtime-proofs-status` / `telemetry-rollup` |
| **AC-2** | `processes[]` no vacío; incluye los cinco soberanos con `name`/`contract`/`inputs`/`outputs`/`rel` | Mismo JSON: filtrar `processes[].name`; campos tipados presentes |
| **AC-3** | 0 rutas absolutas DA-2 | Gate `run()` + `json_has_absolute_host_paths` / test `aut272_da2_*` |
| **AC-4** | Regresión cero claves v1 / identidad `qa_commands` / secciones AUT-257 | Tests `aut257_*` siguen verdes; assert claves `uuid`/`slug`/`version`/`origin`/`mode`/`io_contracts` + top-level v1 |
| **AC-5** | Paridad unitaria | `--lib` `aut272_*`: (1) DA-2; (2) procesos mínimos en fixture; (3) sync `cli_flags` ↔ `qa_command_slugs()` (cardinalidad + sin huérfanos) |

### 4.1 Ola 0 — captura en rojo (antes de genoma productivo)

| Prueba | Expectativa rojo (pre-forja) | Artefacto |
|--------|------------------------------|-----------|
| JSON actual sin `processes` | `processes` ausente o vacío | `oracle-red.log` |
| Entradas `qa_commands` sin `cli_flags` | clave ausente | `oracle-red.log` |
| Filtro `cargo test -p sddia-qa --lib aut272_` | 0 tests / fail | `oracle-red.log` |

## 5. Fuera de alcance

- Bump MAJOR de `schema_version` o ruptura de consumidores AUT-257.
- Mutar frontmatters de procesos o índices.
- Cambiar parsers/dispatch de `main.rs` más allá de sync documental SSOT.
- Acoplar proveedor IDE/NFT / Guardrail de Densidad de Prompt completo.
- Semillas Kaizen bajo `docs/todos/` (Cumulo / `Kaizen_Alert_Required`).
- Editar `_agent_handoff.md`.

## 6. Ley de ejecución

- Git de proceso/ecosistema: solo `skill:git-manager`.
- Persistencia piloto: MCP `sddia-workspace-server` / cápsulas autorizadas.
- Oráculo en rojo Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Verdad objetiva: sin corrida autorizada → no inventar APTO.
- Ancla evidencia: `a6270838`; paths relativos / tokens (DA-2).
