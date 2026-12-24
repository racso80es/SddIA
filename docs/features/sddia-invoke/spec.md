---
feature_name: sddia-invoke
created: "2026-12-24"
updated: "2026-12-24"
process: feature
base: main
scope: "Binario SddIA/engine/sddia-invoke (--skill|--tool|--action|--nft) sobre sddia_aduana::invoke_capability; path-deps solo sddia-aduana + sddia-io; sddia-io intacto; execute-process conserva CLI"
branch_name: feat/sddia-invoke
persist_ref: docs/features/sddia-invoke
pbi_ref: AUT-340
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN
execution_id: "99f6961d-999f-48a5-aa68-36d042d3ec28"
refinement_execution_id: "841f4a71-b48a-41c3-aad6-ffb0deccbc4f"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: sddia-invoke-bin-sobre-aduana-sin-execute-process
depends_on:
  - AUT-339
tracker_channel: ".SddIA/state/tracker-outbound/AUT-340.jsonl"
---

# Especificación técnica — sddia-invoke

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN** / canal **AUT-340** (refine `841f4a71-…`, verdict `refined`). Dependencia en árbol: **AUT-339** / **PBI-CORE-MOTOR-OLA1-ADUANA-CERBERO-DI-PEAJE** (`docs/refactors/aut-339-sddia-aduana-di-migration/validacion.md` global **APTO**). Cadena **AUT-338** APTO.

Esta spec fija el *cómo*. El alcance permanece el de Mayeuta (**L-OLA** = Motor Ola 1 **3/4**).

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `SddIA/engine/` | crates `execute-process`, `sddia-aduana`, `sddia-process-guard`, `sddia-telemetry-rollup`. Directorio `sddia-invoke` **ausente** (`fs_list` ENOENT) | Alta del crate binario (**L-CRATE**) |
| `SddIA/Cargo.toml` | `members` cubre `engine/*`. `default-members` lista `engine/execute-process`, `engine/sddia-aduana`, `engine/sddia-process-guard`, `engine/sddia-telemetry-rollup`; **sin** `engine/sddia-invoke` | Registrar en `default-members` (**L-WS**) |
| KA-TOR / F4 | `sddia-process-guard` y `sddia-telemetry-rollup` y `sddia-aduana` **sin** `src/main.rs` → no incrementan `crate_count`. `execute-process` sí tiene `main.rs`. `SCAN_ROOTS` incluye `SddIA/engine` | El crate nuevo **sí** incrementa inventario; invariante `binary_count == crate_count` (**L-CAPSULE**) |
| Slug KA-TOR / F4 | Sin genoma `{parent}/{dirname}.md`, slug = `[[bin]] name` o `[package] name` | `name = "sddia-invoke"` basta; **no** crear `SddIA/engine/sddia-invoke.md` en este PBI |
| Fachada | `sddia_aduana::{invoke_capability, invoke_capability_with_runtime, CapabilityKind, InvokeCapabilityRequest, InvokeCapabilityResult}` públicos. Pipeline: `.env` → kind → KA-TOR → Cerbero → guard → spawn → peaje | Delegación íntegra (**L-FACADE**) |
| `InvokeCapabilityRequest` | `prefer_wasm: bool`; `process_name`, `workspace_path`, `execution_id` opcionales; `requester_policies: &[String]` | CLI mapea flags; **no** reimplementa gobernanza |
| Preferencia runtime | `resolve_capsule_for_kind`: si `prefer_wasm` y hay wasm+wasmtime → wasm; si no, nativo; fallback wasm. Orquestador `--tool` pasa `prefer_wasm = !prefer_native` | `--prefer-native` → `prefer_wasm: false`; ausencia → `prefer_wasm: true` (§4) |
| Puertos Aduana | `ports()` cae a `NoopPorts` si no hay `install_ports`. `OrchestratorAduanaPorts` vive en `execute-process` | Binario ligero **no** instala puertos de orquestador; peaje fail-soft vía NoopPorts (§6) |
| CLI orquestador | `--process`, `--tool`, `--action`, `--forge`, `--prefer-native`, `--inputs`, `--inputs-file`. **Sin** `--skill` / `--nft` | Contraste; CLI orquestador intacto (**L-ORCH-KEEP**) |
| Precedencia inputs orquestador | `--inputs-file` gana sobre `--inputs`; si ambos ausentes, `sddia_io::read_capsule_json_from_args` | Misma precedencia en `sddia-invoke` (§3) |
| Salida `--tool` orquestador | imprime `result.body` (JSON de cápsula), `exit(result.exit_code)` | Salida simétrica capsule-json-io, **sin** `OrchestratorEnvelope` (§5) |
| `sddia-io` | `read_capsule_json_from_args`, `emit_error` / `SddiaResponse`; crate presente | Consumir; `git diff -- SddIA/sddia-io/` vacío (**L-IO**) |
| Frontmatter Aduana | `sddia_aduana::core::frontmatter::parse_frontmatter` es `pub` (`pub mod core` + `pub mod frontmatter`) | Validación NFT-ready reutiliza el parser; 0 parser YAML propio salvo `serde_yaml` ya transitivo |
| `SddIA/nfts` | `fs_list` → `No such file or directory` | NFT-ready mínimo con catálogo ausente (§7) |
| AUT-339 | `validacion.md` `global: APTO` | **L-DEP** cerrado |
| Git (git-manager / MCP) | rama `feat/sddia-invoke`; porcelain `?? docs/audits/AUT-340.md` + `?? docs/features/sddia-invoke/` | Evidencia de ciclo; Dedalo no muta Git |
| Baseline DoR | `12a1af3a` | Ancla refine-item |

## 1. Principio rector

```text
sddia-invoke     →  CLI ligero: parse flags + payload + NFT-ready + invoke_capability + stdout capsule-json-io
sddia-aduana     →  única aduana: .env, KA-TOR-01, Cerbero R2, guard, spawn, peaje
sddia-io         →  lectura JSON (stdin / --request-file / env) y emisión de error tipada; árbol intacto
execute-process  →  orquestador; CLI y deps intactos en este tajo
```

Grafo de crates permitido:

```text
sddia-invoke → sddia-aduana → sddia-io
sddia-invoke → sddia-io
sddia-invoke → execute-process          ← PROHIBIDO
sddia-aduana → execute-process          ← PROHIBIDO (ya cerrado AUT-338/339)
sddia-qa     → sddia-invoke             ← PROHIBIDO (QA no se fuerza a depender)
```

## 2. Crate `SddIA/engine/sddia-invoke` (**L-CRATE** / **L-WS** / **L-DEPS** / AC-1)

### 2.1 Manifiesto

- Ruta: `SddIA/engine/sddia-invoke/`.
- `[package] name = "sddia-invoke"`, `edition = "2021"`, `version = "0.1.0"`.
- `[[bin]] name = "sddia-invoke"`, `path = "src/main.rs"`.
- `[lib] name = "sddia_invoke"`, `path = "src/lib.rs"` — autorizado para tests de parser/mapeo; KA-TOR descubre por `src/main.rs`.
- Miembro vía `"engine/*"`. Añadir `"engine/sddia-invoke"` a `default-members` de `SddIA/Cargo.toml` (orden: tras `engine/sddia-aduana`).
- `SddIA/Cargo.lock` se actualiza al resolver el crate nuevo.

### 2.2 Dependencias permitidas

| Crate | Uso |
|-------|-----|
| `sddia-aduana = { path = "../sddia-aduana" }` | `find_repo_root`, `invoke_capability`, `CapabilityKind`, `InvokeCapabilityRequest`, `core::frontmatter::parse_frontmatter` |
| `sddia-io = { path = "../../sddia-io" }` | `read_capsule_json_from_args`, emisión de error JSON; **sin** diff en el crate |
| `serde` / `serde_json` | payload y stdout |

`[dev-dependencies]`: `tempfile` (contratos CLI / NFT TempDir).

Parser CLI: **manual** sobre `std::env::args` (mismo estilo que `execute-process/src/main.rs`). `clap` **no** entra: no es mínimo.

### 2.3 Dependencias prohibidas (AC-1)

`execute-process`, `sddia-core`, `sddia-eda-catalog`, `sddia-event-manager-host`, `sddia-process-guard` (la guarda vive dentro de Aduana), `sw-cycle-persist`, `file-tracker-adapter`, `user-preference-core`, `sddia-core-memory`, satélites DLT/Linear/Telegram/Correo/Memoria, cualquier SDK IOTA.

`sddia-qa/Cargo.toml` **no** cambia.

### 2.4 Superficie de fuentes

```text
SddIA/engine/sddia-invoke/
  Cargo.toml
  src/main.rs          # delgado: parse → run → stdout/exit
  src/lib.rs           # reexport run_cli / parse / map
  src/cli.rs           # parser + exclusión mutua
  src/inputs.rs        # precedencia --inputs / --inputs-file / sddia-io
  src/nft_ready.rs     # identidad + esquema mínimo
  src/dispatch.rs      # mapeo a InvokeCapabilityRequest + salida
```

Tekton puede fusionar módulos si los tests cubren el mismo contrato. `src/main.rs` es obligatorio.

## 3. Contrato CLI (**L-CLI** / AC-2)

### 3.1 Flags autorizados

| Flag | Aridad | Semántica |
|------|--------|-----------|
| `--skill <slug>` | valor | `CapabilityKind::Skill` |
| `--tool <slug>` | valor | `CapabilityKind::Tool` |
| `--action <slug>` | valor | `CapabilityKind::Action` |
| `--nft <slug>` | valor | `CapabilityKind::Nft` |
| `--inputs <json>` | valor | payload inline |
| `--inputs-file <path>` | valor | payload desde fichero (strip BOM UTF-8, igual que orquestador) |
| `--prefer-native` | booleano | fuerza `prefer_wasm: false` |
| `--request-file` / `--request-file=` | valor | **solo** si no hay `--inputs` ni `--inputs-file`; lo consume `sddia-io` |

Cualquier otro flag (incluido `--process`, `--forge`, `--async`, `--seal-capsules`) → error fail-closed `argumento desconocido`.

### 3.2 Exclusión mutua

Exactamente **un** kind: `--skill` XOR `--tool` XOR `--action` XOR `--nft`.

- Cero kinds → error `Indique --skill|--tool|--action|--nft`.
- Dos o más kinds → error de exclusión mutua.
- `--inputs` y `--inputs-file` juntos → error (el orquestador prefiere fichero en silencio; este CLI es fail-closed).
- Slug vacío o flag de kind sin valor → error.

### 3.3 Precedencia de payload (**D-IO-IN**)

1. `--inputs-file <path>` (si presente).
2. `--inputs <json>` (si presente).
3. `sddia_io::read_capsule_json_from_args(&args, true)` — misma precedencia `capsule-json-io` v2: `--request-file` → `SDDIA_CAPSULE_REQUEST` → `SDDIA_SKIP_STDIN` → fail-fast TTY → stdin pipe.

El valor resuelto **debe** ser objeto JSON. Array/escalar → error `--inputs debe ser objeto JSON`.

`empty_stdin_as_empty_obj = true`: stdin vacío / `SDDIA_SKIP_STDIN=1` → `{}`.

### 3.4 Forma del parser (**D-CLI**)

```rust
pub struct CliRequest {
    pub kind: CapabilityKind,
    pub name: String,          // trim
    pub prefer_native: bool,
    pub inputs_raw: Option<String>,
    pub inputs_file: Option<String>,
}

pub fn parse_cli(args: &[String]) -> Result<CliRequest, String>;
```

`main` recoge `env::args()`, llama `parse_cli`, resuelve payload, despacha.

## 4. Mapeo a `invoke_capability` (**L-FACADE** / **D-PREFER**)

```rust
InvokeCapabilityRequest {
    repo: &repo,                         // sddia_aduana::find_repo_root()
    kind,
    name: &cli.name,
    payload: &payload,
    process_name: Some("sddia-invoke"),
    process_inputs: &payload,
    requester_policies: &[],             // CLI directo: sin ProcessDef
    workspace_path: None,
    execution_id: None,
    prefer_wasm: !cli.prefer_native,     // paridad execute-process --tool
}
```

Reglas:

- El binario **no** llama `load_hierarchical_env`, **no** resuelve cápsulas, **no** invoca Cerbero, **no** arranca `execution_guard`, **no** llama `thermodynamic::run`. Todo eso ocurre dentro de `invoke_capability`.
- `find_repo_root` sí se usa: es localización de workspace, no gobernanza.
- Productivo: `invoke_capability(&req)`.
- Tests de contrato: trait interno `CapabilityDispatch` con implementación productiva = `invoke_capability` e implementación de test = stub que registra `kind` / `name` / `prefer_wasm` / `payload`. **No** usar `invoke_capability_with_runtime` desde el binario productivo (esa API es de dobles Aduana).
- Cerbero persist (`sw-cycle-persist`) sigue aplicando **dentro** de la fachada; el CLI no lo duplica.

## 5. Envelope de salida (**D-OUT** / norma `capsule-json-io`)

| Camino | stdout | exit |
|--------|--------|------|
| `invoke_capability` → `Ok(result)` | una línea JSON = `result.body` (cuerpo de cápsula) | `result.exit_code` |
| `invoke_capability` → `Err(msg)` | `sddia_io` error JSON (`success: false`, `exitCode: 1`, `error`/`feedback` = `msg`) | 1 |
| Error de CLI / inputs / NFT-ready | mismo error JSON `sddia-io` | 1 |

**Prohibido** emitir `OrchestratorEnvelope` (campos `status_code` / `execution_report`): ese contrato es del orquestador.

Si `result.body` ya trae `success`/`exitCode`, se imprime tal cual (paridad `--tool` del orquestador).

Mensajes de error: tokens relativos (`SddIA/nfts/{slug}.md`). Si el operador pasa un path absoluto en `--inputs-file`, el mensaje puede repetir el argumento del operador; el binario **no** antepone la raíz absoluta del host resuelta por `find_repo_root` (**L-DA2**).

## 6. Puertos y peaje (**D-PORTS**)

`sddia-invoke` **no** llama `install_ports`. En proceso standalone, `ports()` usa `NoopPorts`:

- DLQ Cerbero: no-op Ok.
- Peaje `thermodynamic::run`: se ejecuta; telemetría/ledger vía puerto queda fail-soft / Null.

Instalar `OrchestratorAduanaPorts` exigiría path-dep a `execute-process` → viola **L-DEPS**. El tajo 4/4 podrá unificar peaje de CLI; este PBI no lo hace.

## 7. Validación NFT-ready mínima (**L-NFT** / **D-NFT**)

Catálogo `SddIA/nfts` **ausente** en HEAD. La fachada ya tipa `CapabilityKind::Nft` y busca `SddIA/nfts/{name}.md`; genoma ausente **no** aborta si el ELF resuelve (AUT-339).

Dedalo cierra el mínimo **en el binario**, antes de `invoke_capability`, solo cuando `kind == Nft`:

### 7.1 Identidad de slug (siempre)

- `slug` no vacío tras trim.
- Regex: `^[a-z0-9]+(?:-[a-z0-9]+)*$` (kebab-case).
- Rechazar `/`, `\\`, `..`, espacios.

Fallo → error determinista `nft slug inválido` sin spawn.

### 7.2 Esquema si el genoma existe

Path relativo: `SddIA/nfts/{slug}.md`.

Si el fichero **no** existe (directorio ausente o genoma ausente): **passthrough** a la fachada. El error de cápsula no encontrada lo produce Aduana (`cápsula nft '{slug}' no encontrada…`), y el CLI lo emite como JSON §5.

Si el fichero **existe**:

1. `parse_frontmatter` de Aduana.
2. Si `name` presente → debe igualar `slug`.
3. Si `type` presente → debe ser `nft`.
4. Si `uuid` presente → forma UUID (`8-4-4-4-12` hex).
5. Si `nft_ready` presente → debe ser verdadero (`true` / `"true"`).

Campos extra se ignoran. Cero lectura de red, cero SDK DLT, cero minteo.

### 7.3 Payload NFT

Mismo requisito de objeto JSON que el resto de kinds. Si `payload.identity` es string, debe igualar `slug`.

### 7.4 Respuesta

Éxito o fallo de cápsula: §5 (`capsule-json-io`). Tests AC-2 cubren `--nft` vía parser + `nft_ready` con TempDir (genoma válido / slug ilegal / type distinto) **y** passthrough sin directorio `nfts`.

## 8. Tests (**L-TESTS** / AC-2 / **D-TEST**)

| Capa | Qué cubre | Cómo |
|------|-----------|------|
| Unit `parse_cli` | `--skill`, `--tool`, `--action`, `--nft`, exclusión, flags desconocidos, slug vacío | vectores `Vec<String>` |
| Unit inputs | `--inputs`, `--inputs-file` (TempDir), exclusión de ambos, objeto obligatorio | sin TTY |
| Unit mapeo | `--prefer-native` → `prefer_wasm == false`; ausencia → `true`; `process_name == "sddia-invoke"`; policies vacías | stub `CapabilityDispatch` |
| Unit NFT | slug kebab; genoma `type: tool` rechaza; genoma `type: nft` acepta; sin dir `nfts` passthrough | TempDir |
| Contrato CLI | binario `CARGO_BIN_EXE_sddia-invoke`: exclusión, flag desconocido, `--nft` slug ilegal → stdout JSON `success: false`, exit ≠ 0 | `std::process::Command`; **sin** spawn ELF de skill/tool real |

Prohibido en tests de este crate: `find_repo_root` del host como único oráculo de éxito de invocación real; hardcodear recuento de binarios.

Nombres de fichero de test `len <= 128` B (`ecryptfs`).

## 9. Build, sello y descubrimiento (**L-SEAL** / **L-CAPSULE** / **L-MANIFEST** / AC-3 / AC-4)

1. Compilar `sddia-invoke` en **debug** y **release** (`-p sddia-invoke`; **prohibido** `--workspace` en release).
2. Sellar cápsulas (`execute-process --seal-capsules` con JSON inline: `write_genome: false`, `write_witness: true`).
3. KA-TOR-01 descubre el crate porque `SCAN_ROOTS` incluye `SddIA/engine` y existen `Cargo.toml` + `src/main.rs`.
4. F4 proyecta el slug `sddia-invoke` en `compiled_capsules.items`.
5. Tras el alta, `crate_count` aumenta respecto al baseline; el oráculo exige igualdad `binary_count == crate_count`, **sin** número mágico.

Perfiles Cúmulo: `release` y `debug` (defaults si el JSON no declara otros).

## 10. Criterios de aceptación (trazabilidad + oráculo mecánico)

Norma `features-documentation-pattern`: cada AC declara oráculo ejecutable. Captura en rojo (`oracle-red.log`) **antes** de cambios productivos (Ola 0). Canal de tests: binario `SddIA/target/{debug,release}/sddia-qa run-cargo-test` vía `skill:shell-executor`. Git: solo `skill:git-manager`.

| ID | Criterio | Oráculo mecánico | Rojo / baseline Ola 0 |
|----|----------|-------------------|------------------------|
| **AC-1** | `Cargo.toml` del crate solo `sddia-aduana`, `sddia-io` y auxiliares mínimos de parseo/serialización; `git diff -- SddIA/sddia-io/` vacío | lectura `SddIA/engine/sddia-invoke/Cargo.toml` + `skill:git-manager` diff acotado a `SddIA/sddia-io/` | crate / manifiesto **ausente** |
| **AC-2** | Tests unitarios y de contrato CLI cubren los cuatro kinds, exclusión, `--inputs`/`--inputs-file`, `--prefer-native` | `sddia-qa run-cargo-test --json -- -p sddia-invoke` | package inexistente |
| **AC-3** | `verify-compiled-capsules --json` → `success: true`, `binary_count == crate_count`, `missing_count: 0`, `stale_count: 0`, incluyendo `sddia-invoke` | `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json` | `sddia-invoke` ausente del inventario; tras alta sin build → `missing` |
| **AC-4** | `capabilities-manifest --json` refleja `sddia-invoke` y 0 DA-2 | `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa capabilities-manifest --json`; assert slug en `compiled_capsules.items` + `json_has_absolute_host_paths` falso / exit 0 | slug ausente |

Oráculo auxiliar Ola 0: `fs_list SddIA/engine` no contiene `sddia-invoke`; `default-members` sin `engine/sddia-invoke`.

### 10.1 Invariantes de cierre documental

- **KA-TOR-01:** igualdad binarios/crates; stale/missing 0; success true; sin recuento hardcodeado.
- **`execution.md`:** no citar literales prohibidos de coherencia (`PARCIAL`, `NO EJECUTADO`, …).
- **`validacion.md`:** mapa plano `AC-n: APTO`.
- **Aislamiento:** 0 secretos; 0 ficheros nuevos `docs/todos/`; 0 rutas absolutas de host en JSON de gates.
- **`execute-process`:** CLI intacto (**L-ORCH-KEEP**).

## 11. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/engine/sddia-invoke/**` | **Nuevo** crate binario + tests |
| `SddIA/Cargo.toml` | `default-members` += `engine/sddia-invoke` |
| `SddIA/Cargo.lock` | resolución del crate nuevo |
| `docs/features/sddia-invoke/{spec,plan,implementation,execution,validacion}.md` | Blueprint + forja + validación |
| `docs/features/sddia-invoke/oracle-red.log` | Ola 0 Tekton |

**Fuera de touchpoints:** `SddIA/sddia-io/**`; `SddIA/engine/sddia-aduana/**` (salvo que un import público falte; la fachada ya exporta lo necesario); `SddIA/engine/execute-process/**`; `SddIA/tools/sddia-qa/**`; `SddIA/nfts/**` (no crear catálogo); `docs/todos/**`; genoma `SddIA/engine/sddia-invoke.md`.

## 12. Viabilidad RBAC (ejecutor Tekton)

`target_executor_rbac.allowed_policies` alineado a `agent:tekton`: `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`, `chaos-engineering`, `tracker-operations`.

| Cápsula en blueprint | Context / policies | Cruce |
|----------------------|--------------------|-------|
| `agent:tekton` | policies propias | OK |
| `skill:git-manager` | `source-control` | OK |
| `skill:filesystem-manager` | `filesystem-ops` | OK |
| `skill:shell-executor` | `system-operations` | OK vía Tekton para `sddia-qa` / cargo canónico |
| `action:execute-process` → seal-capsules | forja post-build | OK |

El blueprint **no** declara `tool:sddia-qa`. Oráculos = binario `SddIA/target/{debug,release}/sddia-qa` vía `skill:shell-executor`.

## 13. Fuera de alcance

- Reabrir AUT-338 / AUT-339.
- Convertir `sddia-invoke` en orquestador (`--process`, `--forge`, async).
- Acoplar SDK DLT/IOTA o minteo.
- Mutar `SddIA/sddia-io`.
- Retirar `--tool`/`--action` de `execute-process` (tajo 4/4).
- Forzar a `sddia-qa` a depender de `sddia-invoke` o de `sddia-aduana`.
- Crear `SddIA/nfts` o genomas NFT.
- Instalar puertos de orquestador en el binario ligero.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## 14. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-INVOKE, O1–O4, AC-1…AC-4) |
| Semilla | **PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN** / refine `841f4a71-b48a-41c3-aad6-ffb0deccbc4f` |
| Tracker | **AUT-340** → `.SddIA/state/tracker-outbound/AUT-340.jsonl` |
| Prerrequisitos | `docs/refactors/aut-338-sddia-aduana-core/`; `docs/refactors/aut-339-sddia-aduana-di-migration/` |
| Proceso | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |
| I/O | `SddIA/norms/capsule-json-io.md` |
| Sucesor | Motor Ola 1 **4/4** — retirar CLI `--tool`/`--action` del orquestador |

## 15. Criterios de Done de diseño

- [x] `objectives.md` + `clarify.md` consumidos sin reabrir laudos.
- [x] D-CLI / D-IO-IN / D-PREFER / D-OUT / D-PORTS / D-NFT / D-TEST cerrados.
- [x] Oráculos AC-1…AC-4 con comando ejecutable.
- [x] `plan.md` con Ola 0 + tareas atomizables.
