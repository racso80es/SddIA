---
feature_name: configuracion-saneada
created: "2026-12-19"
updated: "2026-12-19"
process: feature
purpose: Blueprint mecanizable — sanitized-config --json (matriz write_only / forbidden / readable_mutable) en sddia-qa / Core (AUT-293)
base: main
scope: módulo sanitized_config + registro main.rs + proyección F5 capabilities_manifest + vacunas TempDir --lib + gates env sin ampliar LEGACY_SKIP_PENDING_DI
branch_name: feat/configuracion-saneada
persist_ref: docs/features/configuracion-saneada
pbi_ref: AUT-293
tracker_ref: AUT-293
tracker_channel: ".SddIA/state/tracker-outbound/AUT-293.jsonl"
refinement_execution_id: "2dc88a8c-ec8b-4218-8b47-939f5b8d2008"
execution_id: "4351a3a4-6f8c-469d-b141-7554bdad96fc"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
depends_on: []
related:
  - AUT-287
  - AUT-255
  - AUT-257
  - AUT-272
---

# Especificación técnica — configuracion-saneada (`AUT-293`)

Laudos bloqueados: D0–D6 / L-DEFAULT / L-LOADER / L-PATHS / L-NOSHELL / L-GATES / L-DA2 / L-F5 (`clarify.md` / `objectives.md`). Esta spec fija contrato JSON, matriz SSOT, touchpoints, oráculos y límites; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Ausente primitiva | `SddIA/tools/sddia-qa/src/` — **no** existe `sanitized_config.rs`; `qa_command_slugs()` / `QA_CLI_FLAG_TABLE` **no** listan `sanitized-config` |
| Loader RO existente | `execute_process::core::env::load_hierarchical_env_merged` en `SddIA/engine/execute-process/src/core/env.rs` — merge global→local **sin** mutar `std::env`; paths hardcodeados alineados a `env_hierarchy` del cúmulo |
| Cúmulo topología | `SddIA/core/cumulo.paths.json`: `env_hierarchy.global`=`.dev/.env`, `env_hierarchy.instance`=`.SddIA/.dev/.env`; `instance.llm_registry`=`.SddIA/llm-registry.json`; `instance.llm_runtime_local`=`.SddIA/llm-runtime.local.json` |
| DA-2 helper | `repo_baseline_status::json_has_absolute_host_paths` — reutilizar en assert de payload |
| F5 SSOT | `capabilities_manifest.rs`: `qa_command_slugs()`, `qa_cli_flags_ssot` / `QA_CLI_FLAG_TABLE`, proyección `cli_flags` + `io_contracts` en `qa_commands[]` |
| Gates env | `gate_no_env_bypass.rs` (`LEGACY_SKIP_PENDING_DI` decreciente); `gate_env_dotenv_shell_hazard.rs` — **prohibido** ampliar legacy ni invocar shell/`source` |
| Lib `--lib` | `lib.rs` exporta módulos con vacunas TempDir; el módulo nuevo **debe** vivir en lib |
| Semilla | refine `2dc88a8c-ec8b-4218-8b47-939f5b8d2008` (`verdict: refined`, `open_questions: []`); tracker AUT-293 |
| Colateral | AUT-287 (espacios/tabs dotenv) — **no bloqueante**; no reabrir |

## 1. Superficie CLI — `sanitized-config` (`AC-1`…`AC-5` / L-F5)

### 1.1 Invocación canónica

```text
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> sanitized-config --json
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> sanitized-config --json --get <KEY>
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> sanitized-config --json --set <KEY> --value <VAL>
```

| Regla | Detalle |
|-------|---------|
| Subcomando | `sanitized-config` (slug F5 congelado) |
| `--json` | **Obligatorio**. Sin `--json` → stderr usage breve + exit `1` (sin modo texto paralelo) |
| `--get KEY` | Lectura de una clave según matriz (§2) |
| `--set KEY --value VAL` | Escritura validada según matriz; bóvedas solo bajo rutas del repo resuelto (tests = `TempDir`; **prohibido** mutar bóvedas del host en vacunas) |
| Sin `--get`/`--set` | Snapshot completo: todas las `readable_mutable` + todas las `write_only` como `{configured,source}` |
| `cwd` | Raíz vía `find_repo_root()` |
| Shell | **0** `sh`/`bash`/`source` / `emit_shell_env` en el camino de esta primitiva |

### 1.2 Registro (`main.rs` / `lib.rs` / F5)

| Touch | Cambio |
|-------|--------|
| `lib.rs` | `pub mod sanitized_config;` |
| `main.rs` | `usage()` + brazo `match cmd` → `sanitized_config::run(&repo, rest)` |
| `capabilities_manifest.rs` | Insertar `"sanitized-config"` en `qa_command_slugs()` (orden lex del array fuente + sort en emit); fila en `QA_CLI_FLAG_TABLE` con flags §1.3; `qa_io_contracts_ssot` → token `sddia.qa.sanitized-config.output/1.0.0` |

### 1.3 `cli_flags` SSOT (F5)

| name | takes_value | required | value_hint |
|------|-------------|----------|------------|
| `--json` | false | true | null |
| `--get` | true | false | `KEY` |
| `--set` | true | false | `KEY` |
| `--value` | true | false | `VAL` |

Invariante de parsing: `--get` y `--set` son mutuamente excluyentes; `--set` exige `--value`; combinación inválida → `success:false`, código tipado `invalid_args`, exit ≠ 0.

## 2. Matriz SSOT (fail-closed)

Tabla canónica en código (`KeyClass` + allowlists estáticas). **L-DEFAULT:** clave no listada ≡ `forbidden`.

### 2.1 `write_only`

Claves: `GEMINI_API_KEY`, `CURSOR_API_KEY`, `CURSOR_AUTH_TOKEN`, `GROK_BUILD_API_KEY`, `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`.

| Op | Comportamiento |
|----|----------------|
| Lectura (snapshot / `--get`) | Solo `{"configured": true\|false, "source": "env\|vault\|none"}` — **nunca** el valor ni subcadena |
| Escritura (`--set`) | Permitida hacia bóveda instancia (merge local); no echo del secreto en stdout/stderr |

`source`:

| Valor | Regla |
|-------|-------|
| `env` | Presente en `std::env` del proceso (sin imprimir valor) |
| `vault` | Presente en merge jerárquico y ausente/ vacío en env proceso |
| `none` | Ausente en ambos |

Si está en ambos, preferir `env` (el proceso prevalece sobre fichero para *existencia* observada; el merge de vault sigue siendo la fuente de escritura).

### 2.2 `forbidden`

| Forma | Claves / patrón |
|-------|-----------------|
| Exactas | `SDDIA_AGY_ALLOW_SKIP_PERMISSIONS`, `SDDIA_AGENT_RUNTIME_COMMAND`, `SDDIA_AGENT_RUNTIME_CLI`, `SDDIA_LLM_CLI_COMMAND`, `SDDIA_LLM_INFER_COMMAND`, `SDDIA_LLM_CHAT_COMMAND`, `SDDIA_CURSOR_VSCDB`, `SDDIA_CURSOR_SQLITE_WRITE` |
| Prefijo | `SDDIA_LAB_*` (cualquier clave que empiece por `SDDIA_LAB_`) |
| Default | Cualquier otra clave no clasificada |

Lectura **o** escritura → fail-closed: JSON con `success: false`, `error.code` tipado (`forbidden_key` \| `unknown_key`), exit ≠ 0. **0** filtrado del valor.

### 2.3 `readable_mutable`

| Familia | Claves / anclas |
|---------|-----------------|
| Env no secreto | `SDDIA_LLM_ACTIVE_PROVIDER`, `SDDIA_GEMINI_THINKING_LEVEL`, `SDDIA_GEMINI_HTTP_TIMEOUT_SECS`, `SDDIA_AGENT_RUNTIME_TIMEOUT_SECS` |
| Perfiles runtime (cúmulo) | Contenido saneado de `instance.llm_runtime_local` y `instance.llm_registry` (rutas relativas del cúmulo; claves lógicas `llm_runtime_local` / `llm_registry` en el snapshot) |

Valores emitidos: strings/números/objetos **sanitizados** — si un valor o subárbol contendría ruta absoluta de host, sustituir por token relativo o `null` + flag interno de omisión; el JSON final **debe** pasar DA-2.

Escritura `--set`:

- Claves env `readable_mutable` → persistir en bóveda instancia (tempfile en tests).
- Claves lógicas de perfil JSON → fuera de `--set` v1 (solo lectura en snapshot); intento de `--set` sobre ellas → `invalid_args` / `forbidden_key` según forja (preferencia: `invalid_args`).

## 3. Contrato JSON v1

### 3.1 Snapshot (`--json` sin get/set)

```json
{
  "schema_version": "1.0.0",
  "success": true,
  "error": null,
  "write_only": {
    "GEMINI_API_KEY": { "configured": false, "source": "none" }
  },
  "readable_mutable": {
    "SDDIA_LLM_ACTIVE_PROVIDER": null,
    "SDDIA_GEMINI_THINKING_LEVEL": null,
    "SDDIA_GEMINI_HTTP_TIMEOUT_SECS": null,
    "SDDIA_AGENT_RUNTIME_TIMEOUT_SECS": null,
    "llm_runtime_local": {},
    "llm_registry": {}
  }
}
```

- Incluir **todas** las claves `write_only` y `readable_mutable` del SSOT (ausentes → `configured:false`/`source:none` o `null` / `{}`).
- Orden de claves en objetos: lexicográfico estable.
- **Prohibido** embeber `.env` crudo, mapas completos de vault no clasificados, o secretos.

### 3.2 Get / Set

```json
{
  "schema_version": "1.0.0",
  "success": true,
  "error": null,
  "op": "get",
  "key": "SDDIA_LLM_ACTIVE_PROVIDER",
  "class": "readable_mutable",
  "value": "gemini"
}
```

`write_only` get → `value` omitido; campos `configured` + `source` en su lugar.

Fallo:

```json
{
  "schema_version": "1.0.0",
  "success": false,
  "error": { "code": "forbidden_key", "message": "key rejected by matrix" },
  "op": "get",
  "key": "SDDIA_LAB_SIMULATE_IOTA",
  "class": "forbidden"
}
```

Códigos tipados mínimos: `forbidden_key`, `unknown_key`, `invalid_args`, `vault_io`, `da2_reject`.
`message` **sin** rutas absolutas ni secretos.

### 3.3 Exit codes

| Condición | exit |
|-----------|------|
| Snapshot/get/set OK + DA-2 OK | `0` |
| Matriz rechaza / args inválidos / DA-2 / I/O vault | `!= 0` (preferir `1`) |

## 4. Carga de entorno y paths (L-LOADER / L-PATHS / L-NOSHELL)

```text
repo = find_repo_root()
cfg  = load_paths_config(repo)?          // cumulo.paths.json
merged = load_hierarchical_env_merged(repo)?  // RO; no apply_env / no std::env mutate
// Opcional: contrastar cfg.env_hierarchy.* con paths usados por el loader (assert de paridad en test)
runtime_rel = cfg.instance.llm_runtime_local
registry_rel = cfg.instance.llm_registry
// Lectura RO de JSON relativos; sanitizar DA-2 antes de emitir
```

Invariantes:

- **L-LOADER:** reutilizar `load_hierarchical_env_merged` (o parse puro equivalente); **no** llamar `load_hierarchical_env` / `apply_env` / `emit_shell_env` desde esta primitiva.
- **L-NOSHELL:** cero shell/`source`.
- **L-GATES:** no añadir entradas a `LEGACY_SKIP_PENDING_DI`; gates `gate-no-env-bypass` y `gate-env-dotenv-shell-hazard` permanecen verdes.
- **L-DA2:** tras serializar, si `json_has_absolute_host_paths(raw)` → no imprimir payload parcial; stderr breve tipado + exit ≠ 0 (`da2_reject`), o regenerar omitiendo campos ofensores (preferencia blueprint: **fail-closed** sin stdout JSON contaminado).

## 5. Módulo y touch list

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/sanitized_config.rs` | **Nuevo** — matriz, `collect_*`, `run`, `#[cfg(test)]` prefijo `aut293_` |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod sanitized_config;` |
| `SddIA/tools/sddia-qa/src/main.rs` | usage + match + use |
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | slug + flags + io_contracts |

**No tocar:** contenido de `cumulo.paths.json`; `LEGACY_SKIP_PENDING_DI`; producto AUT-287; semillas `docs/todos/`; HTTP/UI Ola 3; KMS externo.

API sugerida:

```rust
pub fn run(repo: &Path, args: &[String]) -> i32;
pub fn collect_snapshot(repo: &Path) -> Result<serde_json::Value, TypedError>;
pub fn collect_get(repo: &Path, key: &str) -> Result<serde_json::Value, TypedError>;
pub fn collect_set(repo: &Path, key: &str, value: &str) -> Result<serde_json::Value, TypedError>;
pub fn classify_key(key: &str) -> KeyClass; // WriteOnly | Forbidden | ReadableMutable
```

## 6. Oráculos mecánicos (`AC-1`…`AC-6` / KZ-PRM-01)

Vacunas `--lib` bajo Cerbero (`tempfile` + bóvedas sintéticas). Secretos falsos **ausentes** de stdout/stderr.

| ID | Caso | Expectativa |
|----|------|-------------|
| AC-1a | Snapshot con vault sintético (secretos + provider) | `readable_mutable` presentes; cada `write_only` solo `configured`/`source`; secreto ausente en raw JSON y capturas |
| AC-1b | `--get` write_only configurado | `configured:true`; sin campo valor/secreto |
| AC-2a | `--get` / `--set` sobre `SDDIA_LAB_*` o exact forbidden | `success:false`, `error.code` tipado, exit ≠ 0 |
| AC-2b | Clave desconocida | idem `unknown_key` / `forbidden_key` (L-DEFAULT) |
| AC-3 | Estática: módulo sin `Command::new("sh"\|"bash")` ni `source`; gates env | `gate-no-env-bypass` / `gate-env-dotenv-shell-hazard` verdes; lista LEGACY sin nuevas rutas |
| AC-4 | DA-2 | `json_has_absolute_host_paths(raw) == false` |
| AC-5 | F5 | `capabilities-manifest --json` incluye `sanitized-config` con `cli_flags` e `io_contracts` |
| AC-6a | `cargo test -p sddia-qa --lib aut293_` | verde |
| AC-6b | `verify-compiled-capsules --json` | `binary_count == crate_count`, `stale_count:0`, `missing_count:0`, `success:true` (KA-TOR-01) |

Nombres sugeridos:

- `aut293_snapshot_hides_write_only_secrets`
- `aut293_forbidden_prefix_lab_fail_closed`
- `aut293_unknown_key_fail_closed`
- `aut293_readable_mutable_roundtrip_tempfile`
- `aut293_json_has_no_absolute_host_paths`
- `aut293_no_shell_in_loader_path`

**Ola 0 (rojo)** → `docs/features/configuracion-saneada/oracle-red.log` (Tekton):

1. `sanitized-config --json` → comando desconocido.
2. `sanitized_config.rs` inexistente.
3. Filtro `--lib aut293_` ausente/rojo.
4. Manifest sin slug `sanitized-config`.

## 7. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan **Diseño de Blueprint**. Sin `*.json` paralelos de fase bajo `persist_ref`. El runtime gestiona `_agent_handoff.md` — no editarlo.

Relevo Tekton: `resume: true`, mismo `execution_id: 4351a3a4-6f8c-469d-b141-7554bdad96fc`, `feature_name: configuracion-saneada`.

## 8. Fuera de alcance (reafirmado)

- Escritura remota HTTP/UI (**Ola 3**).
- KMS / vault externo.
- Mutar `.dev/.env` del host en tests (usar `tempfile`).
- Fix espacios/tabs `gate-env-dotenv-shell-hazard` (**AUT-287**).
- Semillas Kaizen bajo `docs/todos/` (solo `agent:cumulo` / `Kaizen_Alert_Required`).
- Reabrir laudos Mayeuta D0–D6.
