---
feature_name: aut-257-capabilities-manifest
created: "2026-12-15"
process: feature
purpose: Blueprint mecanizable — capabilities-manifest --json + verify-tools-index --json en sddia-qa (AUT-257)
base: main
scope: módulo capabilities_manifest + extensión verify_tools_index --json (lib+bin) + registro main.rs + vacunas TempDir --lib
branch_name: feat/aut-257-capabilities-manifest
persist_ref: docs/features/aut-257-capabilities-manifest
tracker_ref: AUT-257
document_id: PBI-CORE-CAPABILITIES-MANIFEST
depends_on: []
related:
  - PEGAMENTO_COGNITIVO
  - AUT-254
  - AUT-255
  - AUT-256
execution_id: "d3ec62ee-fbf0-41cf-bcd3-ba2b5ccbdabc"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-257-capabilities-manifest (`AUT-257`)

Laudos bloqueados: `L-CMD`…`L-ANCHOR` (`clarify.md` / `objectives.md`). Esta spec fija contratos JSON, touchpoints, oráculos y límites; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Ausente `capabilities-manifest` | `SddIA/tools/sddia-qa/src/` — **no** existe `capabilities_manifest.rs`; `usage()` / `match cmd` en `main.rs` no listan el subcomando |
| `verify-tools-index` solo texto | `verify_tools_index.rs` — `pub fn run(repo) -> i32`; OK por `println!`, FAIL por `eprintln!`; **sin** flag `--json`; despacho `main.rs` brazo literal `"verify-tools-index"` |
| Lib `--lib` hermanos RO | `lib.rs` exporta `repo_baseline_status` (AUT-255), `runtime_concurrency_status` (AUT-254), `runtime_proofs_status` (AUT-256) — ambos módulos nuevos/extendidos **deben** vivir en lib |
| Anclas de registro (semilla locked) | `main.rs` `usage()` ~L43–L81; `match cmd` ~L213–L322 (offsets a revalidar en forja; ancla semántica = string + brazo `match`) |
| Topología `compiled_capsules` | `SddIA/core/cumulo.paths.json` evidencia SHA `48602be3`: bloque `compiled_capsules` (`native_root`, `wasm_root`, `profiles`) — ancla semántica (offsets de línea en clarify L97–L101 drift vs JSON vivo ≈L82–L86; **no** fijar offsets en asserts) |
| Contratos / directorios | Mismo fichero: `contracts` (mapa token→rel), `directories` (tools/process/…), `execution_capsules` |
| Loader SSOT | `execute_process::engine::capsule_paths::load_compiled_capsule_roots` / `load_paths_config` — reutilizar, no duplicar parser |
| DA-2 helper precedente | `repo_baseline_status::json_has_absolute_host_paths` / `host_marker` — reutilizar o clonar helper local mínimo |
| Fricción F5 | Familia `PEGAMENTO_COGNITIVO` / `[BYPASS_PROVISIONAL_IDE]` (~10 % Ciclo 2026-12-G) — este PBI entrega el contrato RO; no reescribe el Guardrail completo |

## 1. Superficie CLI — `capabilities-manifest` (`CA-1` / `L-CMD` / `L-RO`)

### 1.1 Invocación canónica

```text
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> capabilities-manifest --json
```

- Subcomando: `capabilities-manifest`.
- Flag obligatorio: `--json` (contrato JSON-puro). Sin `--json` → stderr usage breve + exit `1` (**no** modo texto paralelo).
- `cwd` efectivo = raíz vía `find_repo_root()`.
- **0** mutaciones: prohibido tocar Git, índices, genomas, contratos, `.SddIA/`, o disco fuera de stdout/stderr del proceso.

### 1.2 Registro en `main.rs` / `lib.rs`

| Touch | Cambio |
|-------|--------|
| `lib.rs` | `pub mod capabilities_manifest;` y `pub mod verify_tools_index;` (`L-LIB`) |
| use bin | `sddia_qa::capabilities_manifest` / `sddia_qa::verify_tools_index` (evitar `mod` solo en bin) |
| `usage()` | Añadir: `capabilities-manifest --json` y actualizar `verify-tools-index [--json]` (ancla L43–L81) |
| `match cmd` | `"capabilities-manifest" => capabilities_manifest::run(&repo, rest)`; `"verify-tools-index" => verify_tools_index::run(&repo, has_flag(rest, "--json"))` (o `run(&repo, rest)` equivalente) — ancla L213–L322 / L214 |

## 2. Contrato JSON v1 — Manifiesto Declarativo (`CA-1`/`CA-5` / `L-JSON` / `L-ID` / `L-DA` / `L-PATHS` / `L-DA2` / `L-BLIND`)

### 2.1 Shape fijo (stdout, una línea JSON objeto)

```json
{
  "schema_version": "1.0.0",
  "compiled_capsules": {
    "native_root": "SddIA/target",
    "wasm_root": "SddIA/target/wasm32-wasip1",
    "profiles": ["release", "debug"],
    "items": []
  },
  "qa_commands": [],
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

`success` **no** es campo obligatorio del manifiesto v1 (el contrato es inventario declarativo). Fallo fatal de lectura de `cumulo.paths.json` → stderr mensaje breve + exit `1` **sin** contaminar stdout con JSON parcial (o, si forja elige JSON best-effort, documentarlo en `implementation.md`; preferencia blueprint: **fail-closed** sin stdout JSON).

### 2.2 Bloque `compiled_capsules`

| Campo | Regla |
|-------|-------|
| `native_root` / `wasm_root` / `profiles` | Copiar **verbatim** los relativos de `cumulo.paths.json` (tras trim / strip `./`); **nunca** absolutizar ni hardcodear conteos de binarios |
| `items[]` | Catálogo descubierto dinámicamente (RO) — ver §2.3 |

### 2.3 Identidad por ítem (`L-ID`) — `compiled_capsules.items[]` y entradas análogas

Cada capacidad/cápsula emitida:

| Campo | Tipo | Regla |
|-------|------|-------|
| `uuid` | string | Preferir frontmatter/genome `uuid`; si ausente → UUID v5 determinista de namespace fija documental `sddia.capability.core` + `slug` (misma entrada ⇒ mismo uuid entre corridas) |
| `slug` | string | Nombre de cápsula/comando (basename crate / stem genome) |
| `version` | string | Frontmatter `version` o `Cargo.toml` package version; fallback estable `"0.0.0"` si ilegible |
| `origin` | enum | `core` para inventario Core; `dynamic_asset` solo en ranura `dynamic_asset.slots[]` |
| `mode` | enum | `sync` \| `async` — frontmatter `mode` si existe; default `sync` para tools/skills ELF; daemons sin laudo → `async` si genoma declara daemon/async, else `sync` |
| `elf_rel` | string\|null | Ruta **relativa al repo** del primer ELF hallado bajo `{native_root}/{profile}/{slug}` según orden `profiles`; formada **sin duplicar** prefijo `SddIA/` ya presente en `native_root`; si ausente → `null` (inventario no exige binario presente) |
| `io_contracts` | string[] | Tokens/relativos de contratos I/O referenciados (genome/`contracts`); **0** abs host |

Descubrimiento de `items` (determinista, orden lex por `slug`):

1. Cargar `cumulo.paths.json` vía `load_paths_config`.
2. Resolver roots con `load_compiled_capsule_roots` (solo para existencia ELF; emitir roots como relativos del JSON, no `PathBuf` display).
3. Escanear clases Core bajo `execution_capsules` / convención `SddIA/{tools,skills,daemons}` (+ `execute-process` en engine si aplica el mismo criterio que `verify_compiled_capsules` / `locate_capsule_crate_dir`) con `Cargo.toml` + `src/main.rs` **o** genome `.md` — **una** regla fijada en forja y reflejada en tests; preferir unión estable: crates con `main.rs` en roots de scan conocidos + genomes indexables, dedupe por `slug`.
4. **Prohibido** hardcodear el recuento de binarios en producción.

### 2.4 Bloque `qa_commands[]`

Lista determinista de subcomandos de `sddia-qa` (orden lex por `slug`):

| Campo | Regla |
|-------|-------|
| `uuid` / `slug` / `version` / `origin` / `mode` | Igual §2.3; `origin=core`; `mode=sync`; `version` = version del crate `sddia-qa` o `schema_version` del manifiesto — fijar en forja a version crate |
| `slug` | Literal del subcomando CLI (p. ej. `verify-tools-index`, `capabilities-manifest`) |

Fuente única: función `qa_command_slugs() -> &'static [&'static str]` (o const) en `capabilities_manifest.rs` que enumera los slugs alineados al `match cmd` vigente. Vacuna opcional de paridad: el set emitido contiene al menos `capabilities-manifest` y `verify-tools-index`. **No** parsear `usage()` en runtime como única fuente (frágil); la tabla const es el SSOT del manifiesto.

### 2.5 Bloque `contracts[]`

Derivado del mapa `contracts` de `cumulo.paths.json` (orden lex por `token`):

```json
{ "token": "tools", "rel": "SddIA/tools/tools-contract.md", "exists": true }
```

- `rel` = valor relativo del mapa (trim); **0** abs.
- `exists` = sonda RO `repo.join(rel).is_file()`.
- No embeber contenido de contratos.

### 2.6 Bloque `dynamic_asset` (`L-DA` / NFT-ready)

Ranura extensible forward-compatible bajo `schema_version: "1.0.0"`:

| Campo | Regla |
|-------|-------|
| `descriptor` | Literal estable `dynamic_asset/1.0` |
| `nft_ready` | `true` |
| `domain_blind` / `client_agnostic` / `provider_agnostic` / `dlt_agnostic` | `true` — sin acoplar cliente IDE, proveedor NFT ni red DLT |
| `slots` | Array (v1 puede ir vacío) de objetos con identidad §2.3 y `origin: "dynamic_asset"`; campos extra permitidos **solo** dentro de cada slot o en `extensions` |
| `extensions` | Objeto abierto `{}` para campos futuros sin bump MAJOR de `schema_version` |

Consumidores desconocidos **ignoran** claves extra (`DOMAIN_BLIND`).

### 2.7 Invariantes DA-2 / DOMAIN_BLIND

- **0** rutas absolutas de host en **ningún** valor JSON (prefijos host `/home/`, `/Users/`, `/tmp/` ensamblados vía helper, no literales crudos en fuente si el gate lo exige — mismo patrón AUT-255).
- `elf_rel` / `rel` solo tokens relativos al repo.
- Agnóstico de cliente/proveedor/DLT (`L-BLIND`).

### 2.8 Pseudocódigo

```text
repo = find_repo_root()
if !args.contains("--json") { eprintln usage; exit 1 }
cfg = load_paths_config(repo)?          // fail-closed
cc_rel = cfg.compiled_capsules          // native_root/wasm_root/profiles as strings
items = discover_capsule_items_ro(repo, cfg)  // sorted by slug; elf_rel relative; DA-2
qa_commands = qa_command_slugs().map(to_identity_core).sorted()
contracts = cfg.contracts.map(|(token,rel)| {token, rel, exists}).sorted_by_token()
dynamic_asset = default_nft_ready_slot()  // slots=[], extensions={}
value = { schema_version:"1.0.0", compiled_capsules:{…cc_rel, items}, qa_commands, contracts, dynamic_asset }
assert !json_has_absolute_host_paths(serialize(value))
println serialize(value); exit 0
```

## 3. Superficie CLI — `verify-tools-index --json` (`CA-2` / `L-VTI` / `L-VTI-J`)

### 3.1 Comportamiento

| Modo | Salida | Exit |
|------|--------|------|
| Sin `--json` | Texto plano retrocompatible: `verify-tools-index: OK` en stdout **o** `FAILED` + líneas en stderr (paridad actual) | `0` / `1` |
| Con `--json` | **JSON puro por stdout**; **0** contaminación de stderr (hallazgos **solo** en el JSON) | `0` si `success`, `1` si hallazgos/error |

Invocación:

```text
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> verify-tools-index --json
```

### 3.2 Shape JSON

```json
{
  "success": true,
  "definitions_count": 0,
  "index_count": 0,
  "findings_count": 0,
  "findings": []
}
```

| Campo | Regla |
|-------|-------|
| `success` | `findings_count == 0` |
| `definitions_count` | Nº de definiciones `.md` escaneadas (core + local si aplica) |
| `index_count` | Nº de filas indexadas parseadas (core + local si aplica) |
| `findings_count` | `findings.len()` |
| `findings` | Array de strings **o** objetos `{ "scope", "kind", "path_or_name" }` — paths **relativos**/tokens/basenames; **nunca** `Path::display()` absoluto (`L-DA2`). Preferir objetos estructurados; si string, sanitizar DA-2 |

Lógica de auditoría: reutilizar `audit_scope` / `audit_legacy_tools_dirs` / `gate_capsule_kind::scan_repo`; refactor mínimo a helpers que acumulen findings sin imprimir; `run(repo, json_out: bool)` ramifica emisión.

### 3.3 API sugerida

```rust
// verify_tools_index.rs
pub fn run(repo: &Path, json_out: bool) -> i32;
pub fn collect_report(repo: &Path) -> serde_json::Value; // success + counts + findings

// capabilities_manifest.rs
pub fn run(repo: &Path, args: &[String]) -> i32;
pub fn collect_manifest(repo: &Path) -> Result<serde_json::Value, String>;
```

## 4. Módulo y touch list (`L-MOD` / `L-LIB` / `L-TEST`)

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | **Nuevo** — `run`, `collect_manifest`, descubrimiento RO, `dynamic_asset`, `#[cfg(test)]` TempDir |
| `SddIA/tools/sddia-qa/src/verify_tools_index.rs` | Extender firma `run` + `collect_report`; JSON/DA-2; tests `--lib` |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod capabilities_manifest;` + `pub mod verify_tools_index;` |
| `SddIA/tools/sddia-qa/src/main.rs` | usage + match + uses |

**No tocar:** contenido de `cumulo.paths.json`, Guardrail Densidad de Prompt, consumidores F5 externos, mutators de índices/contratos, semillas `docs/todos/`.

Compatibilidad `gate-eda-unit-no-real-backend`: **0** literales de store (p. ej. `events.redb`, paths de bóveda real) en bloques `#[cfg(test)]`; fixtures solo bajo `TempDir` con mini-`cumulo.paths.json`. Nombres de fichero fixture `<= 128` B (`ecryptfs`).

## 5. Oráculos mecánicos (`CA-1`…`CA-5` / KZ-PRM-01)

Vacunas `--lib` (`cargo test -p sddia-qa --lib` / `sddia-qa run-cargo-test`).

| ID | Caso | Expectativa |
|----|------|-------------|
| AC-1a | CLI release `capabilities-manifest --json` | JSON válido; claves `schema_version`, `compiled_capsules`, `qa_commands`, `contracts`, `dynamic_asset`; 0 abs host |
| AC-1b | `collect_manifest` TempDir + mini cumulo | `schema_version=="1.0.0"`; roots copiados del fixture; items/commands/contracts deterministas (segunda corrida == primera) |
| AC-1c | `dynamic_asset` | `nft_ready` + flags agnósticos; `slots` array; `extensions` objeto; acepta clave extra en `extensions` sin romper parse |
| AC-2a | `verify-tools-index --json` válido | `success:true`, conteos, `findings:[]`; stdout-only en modo JSON |
| AC-2b | Desajuste index↔disk | `success:false`, `findings_count>=1`, paths relativos/tokens |
| AC-2c | Sin `--json` | Texto `OK` / `FAILED` (paridad retro) |
| AC-3 | Suite `--lib` prefijo `aut257_` | Verde; nombres ≤128 B; sin literales store |
| AC-4 | Estática / asserts | `DOMAIN_BLIND`; origin/mode en identidades; elf_rel sin doble `SddIA/` |
| AC-5 | DA-2 | `json_has_absolute_host_paths == false` en manifiesto y report VTI |

Nombres de test sugeridos:

- `aut257_manifest_v1_deterministic`
- `aut257_dynamic_asset_extensible`
- `aut257_elf_rel_no_duplicate_sddia_prefix`
- `aut257_verify_tools_index_json_ok`
- `aut257_verify_tools_index_json_mismatch`
- `aut257_json_has_no_absolute_host_paths`

**Ola 0 (rojo)** → `docs/features/aut-257-capabilities-manifest/oracle-red.log` (Tekton):

1. `capabilities-manifest` → `comando desconocido`.
2. Fichero `capabilities_manifest.rs` inexistente.
3. `verify-tools-index --json` aún no estructurado / brazo sin flag (comportamiento pre-PBI).
4. Filtro `--lib aut257_` ausente/rojo.

## 6. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` + `tasks.md` completan **Diseño de Blueprint** (`stop_after: design`). Sin `*.json` paralelos de fase bajo `persist_ref`. El runtime gestiona `_agent_handoff.md` — no editarlo.

Relevo Tekton: `resume: true`, mismo `execution_id: d3ec62ee-fbf0-41cf-bcd3-ba2b5ccbdabc`, `feature_name: aut-257-capabilities-manifest`.

## 7. Fuera de alcance (reafirmado)

- Mutaciones Git/disco; escritura de cápsulas, índices o contratos.
- Sustitución completa del Guardrail de Densidad de Prompt fuera de F5/`BYPASS_PROVISIONAL_IDE`.
- Acoplamiento a proveedor NFT, red DLT o cliente IDE/Kalma2.
- Hardcodes de conteos de binarios o rutas absolutas de host en prod/tests.
- Semillas Kaizen bajo `docs/todos/` (Cumulo / `Kaizen_Alert_Required`).
- Reabrir laudos Mayeuta `L-CMD`…`L-ANCHOR`.
