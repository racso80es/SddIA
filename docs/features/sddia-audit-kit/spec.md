---
feature_name: sddia-audit-kit
created: "2026-12-30"
updated: "2026-12-30"
process: feature
base: main
scope: "Cápsula satélite Rust tool:sddia-audit-kit (snapshot Canal 1 + git log --stat preinyectado saneado; persist dual AuditReportPayload en .SddIA/audits/<YYYY-MM>/<execution_id>/) sin engordar execute-process/sddia-core/sddia-io"
branch_name: feat/sddia-audit-kit
persist_ref: docs/features/sddia-audit-kit
pbi_ref: AUT-356
document_id: PBI-AUD-2
execution_id: "b31627c0-ef28-4fff-bba8-040a58175b17"
refinement_execution_id: "df7bdfce-043e-468c-a807-19916e42fd3f"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: sddia-audit-kit-satellite-snapshot-persist-p7-zero-fat
depends_on:
  - AUT-355
tracker_channel: "canal tracker AUT-356"
---

# Especificación técnica — sddia-audit-kit

Entrada: `objectives.md` + `clarify.md` (laudos **L-***, veredicto `ok`, 0 decisiones abiertas) + semilla **PBI-AUD-2** / canal **AUT-356**. Dependencia **AUT-355** (`sddia-audit-contracts`) en `Done`.
Este documento fija lo que Mayeuta delegó en Dédalo (§D5 de `clarify.md`): forma exacta de los DTO de request/response, catálogo del saneador, resolución del binario `sddia-qa`, adaptador FS local y oráculos.

## 0. Evidencia de anclaje (revalidada por Dédalo, lectura vía MCP)

| Artefacto | Estado vivo | Implicación de forja |
|-----------|-------------|----------------------|
| `SddIA/tools/sddia-audit-kit` | No existe | Crate nuevo |
| `sddia-audit-contracts` (`lib.rs`, `computer.rs`, `envelope_schema.rs`, `payload.rs`) | Exporta `AuditReportPayload` (`deny_unknown_fields`), `AuditReportDerived`, `GitSha40`, `AuditReportComputer: DerivableComputer`, `assert_derived_matches` → `DerivedMismatch`, `validate_audit_report_payload`, `AUDIT_REPORT_KIND_ID = "audit-report"`, `AUDIT_REPORT_KIND_PAIRED = true` | Consumo directo; **0** cambios en el crate (**L-DEPS**) |
| `GitSha40` | Normaliza a minúsculas al deserializar | El payload persistido es el **re-serializado tipado**, no el `Value` crudo (§5.3) |
| `cycle_artifact_store::DualArtifactStore` | Trait con 5 métodos: `read`, `write`, `patch_state`, `seal`, `validate` | El adaptador local implementa los 5; `patch_state`/`seal` rechazan (§5.5) |
| `cycle_artifact_store::dual_store` | `state_sha256 = of_jcs({schema_version, identity, producer, derived, payload})`; `narrative_sha256 = of_bytes(md)`; `SCHEMA_V2 = "2.0.0"` (privado) | Algoritmo replicado bit a bit; constante local `ENVELOPE_SCHEMA_VERSION = "2.0.0"` + oráculo de paridad contra `InMemoryCycleArtifactStore` (público) |
| `run_dual_artifact_store_contract_suite` (Core, público) | Ejercita `patch_state` y `seal` con éxito y directorios fuera de `.SddIA/audits` | **No** se reutiliza: contradice **L-AUDITS-ROOT** y el alcance de ops cerradas |
| `primitives` (Core) | `RelRepoPath::parse` (rechaza `/`, `~`, `\`, `C:`, `..`, `.`, segmentos vacíos), `ArtifactKind::parse`, `Sha256Digest::{of_jcs, of_bytes, parse}`, `Rfc3339Timestamp::parse` (validación laxa) | `as_of` se parsea con reloj civil local estricto (§6); `Rfc3339Timestamp` no basta |
| `sddia_core::atomic_write::write_bytes_atomic` | Crea `parent` con `create_dir_all`; temporal hermano `w%08x.tmp` (≤ 128 B); `rename` | Escritura de cada fichero del par |
| `tools/sw-cycle-persist/src/main.rs` | Patrón v2: `validate_meta`, `extract_request`, `CapsuleOp` serde-tag, `read_capsule_json_from_args`/`emit_success`/`emit_error` (`sddia-io`), Git preinyectado | Patrón calcado; sin dependencia del códice (**L-STORE**) |
| `tools/sddia-qa/src/main.rs` | Subcomandos `runtime-concurrency-status`, `repo-baseline-status`, `capabilities-manifest`, `verify-compiled-capsules`, `verify-contracts-parity`, `telemetry-rollup`, `list-anomalies`; repo vía `find_repo_root()` | Invocación de binario sellado; `cwd` = raíz de repo |
| `telemetry_rollup::run` | Exige `--json` y **exactamente un** modo: `--tracker-ref` \| `--date` \| `--since <ISO8601> --until <ISO8601>` | Snapshot usa `--since`/`--until` derivados de `as_of`/`window_days` |
| `repo_baseline_status::host_marker` | Prefijos host ensamblados en runtime (`/{h}ome/`, `/{U}sers/`, `/{t}mp/`) para no dejar rutas absolutas en el árbol fuente | Convención adoptada en el saneador (código productivo) |
| `verify_compiled_capsules` | Descubre crates con `src/main.rs` bajo `SddIA/tools`; slug = dirname si existe `SddIA/tools/{dirname}.md`; binario esperado `SddIA/target/{release\|debug}/{slug}`; frescura por testigo `.sha256` | `[[bin]] name = "sddia-audit-kit"` + manifiesto `sddia-audit-kit.md` obligatorios |
| `verify_tools_index` | Cada `SddIA/tools/*.md` (no contrato/índice) debe tener fila en `## Catálogo` de `index.md` | Fila nueva en `SddIA/tools/index.md` |
| `gate_capsule_kind` | Cruza `invoke_capsule_json`/`invoke_tool_capsule_json` contra catálogos skills/tools | Fila en índice de tools ⇒ `tool:` coherente |
| `sddia-invoke/dispatch.rs` | Despacho genérico `sddia_aduana::invoke_capability` (kind + name + payload, `prefer_wasm` configurable) | **L-DISPATCH** satisfecho sin tocar `execute-process` |
| `tools-contract.md` §8 | Subprocesos bloqueados en WASI | Delivery **nativo** (spawnea `sddia-qa`); invocación con preferencia nativa |
| `SddIA/Cargo.toml` | `tools/*` ya en `members`; `default-members` lista explícita con todas las tools | Añadir `tools/sddia-audit-kit` a `default-members` (paridad de inventario) |
| `cumulo.paths.json` | `compiled_capsules.native_root = SddIA/target`, `profiles = [release, debug]`; **no** existe clave para `.SddIA/audits` (`paths.auditsPath` = `docs/audits`, otra semántica) | Binario `sddia-qa` resuelto desde Cúmulo; raíz de auditoría como constante de la cápsula (§11, Kaizen candidato) |
| `git_status` (git-manager) | `?? docs/audits/AUT-356.md`, `?? docs/features/sddia-audit-kit/` | Árbol limpio salvo artefactos de ciclo |

## 1. Contexto y decisiones de diseño

AUT-355 cerró el contrato del informe; falta el órgano que **agrega** evidencia (snapshot) y **persiste** el informe con sobre íntegro (persist). La cápsula no audita: no genera hallazgos ni candidatos PBI.

| ID | Decisión Dédalo | Laudo origen |
|----|-----------------|--------------|
| **D-CRATE** | Crate `SddIA/tools/sddia-audit-kit`, package `sddia-audit-kit`, `[lib] sddia_audit_kit` + `[[bin]] sddia-audit-kit`. La lib es obligatoria: AC-5 ejecuta `cargo test … --lib` | L-MISSION, AC-5 |
| **D-DEPS** | `[dependencies]` exactamente: `sddia-audit-contracts`, `sddia-core`, `sddia-io`, `serde` (derive), `serde_json`. **Sin** `[dev-dependencies]` (tests usan `std::env::temp_dir()`) | L-DEPS |
| **D-OPS** | `CapsuleOp` cerrado: `snapshot`, `persist` | L-META |
| **D-CANAL1** | Trait `Canal1Source`; impl productiva `SealedQaBinary` (spawn del binario sellado resuelto por Cúmulo); impl de test en `#[cfg(test)]`. La request **no** permite inyectar Canal 1 | L-QA |
| **D-GIT** | `git_log_stat` estructurado y cerrado en la request (opcional); ausencia ⇒ gap | L-GIT |
| **D-SAN** | Saneador propio sin `regex` (dep cerrada): escáner léxico determinista sobre todas las cadenas y claves de la salida | L-ENV |
| **D-CLOCK** | Parser RFC3339 estricto + aritmética civil (días desde época) local; sin `chrono`, sin `SystemTime` en lógica de salida | L-CLOCK |
| **D-STORE** | `LocalAuditDualStore { base: PathBuf }` implementa `DualArtifactStore`; confinamiento a `.SddIA/audits/<YYYY-MM>/<execution_id>` antes de I/O | L-STORE, L-AUDITS-ROOT, L-KIND |
| **D-PAIR** | `.md` → `.json` con `write_bytes_atomic`; rollback del `.md` si falla el `.json`; verificación `ReadMode::Full` post-write | L-PAIR |
| **D-IDEM** | Par existente con mismos hashes ⇒ éxito idempotente (0 escrituras); hashes distintos ⇒ `PAIR_CONFLICT` (0 escrituras) | L-PAIR, L-SIDEFX |
| **D-DISPATCH** | Despacho por manifiesto + índice; preferencia nativa; 0 cambios en `execute-process` | L-DISPATCH, L-P7 |

## 2. Layout del crate

```text
SddIA/tools/sddia-audit-kit/
├── Cargo.toml
└── src/
    ├── main.rs        # I/O de cápsula: read_capsule_json_from_args → lib::run → emit_*
    ├── lib.rs         # run(root, &Deps) ; validate_meta ; extract_request ; re-exports
    ├── ops.rs         # CapsuleOp (serde tag "op") + DTOs de request
    ├── error.rs       # AuditKitError { code, message } con códigos cerrados (§3.3)
    ├── clock.rs       # UtcInstant: parse RFC3339 estricto, epoch secs, YYYY-MM, minus_days, to_rfc3339_z
    ├── sanitize.rs    # Sanitizer: DA-2 + secretos; contadores
    ├── canal1.rs      # Canal1Source, SealedQaBinary, CANAL1_SUBCOMMANDS
    ├── git_window.rs  # filtro ventana/scope + agregado files_touched
    ├── snapshot.rs    # orquestación snapshot → Value saneado
    ├── store.rs       # LocalAuditDualStore: impl DualArtifactStore + confinamiento
    └── persist.rs     # pipeline persist (validar → derived → locator → store.write → verify)
```

`Cargo.toml`:

```toml
[package]
name = "sddia-audit-kit"
version = "0.1.0"
edition = "2021"
description = "Cápsula satélite sddia-audit-kit — snapshot Canal 1 + persist dual de informes de auditoría (capsule-json-io v2)"

[lib]
name = "sddia_audit_kit"
path = "src/lib.rs"

[[bin]]
name = "sddia-audit-kit"
path = "src/main.rs"

[dependencies]
sddia-audit-contracts = { path = "../../crates/sddia-audit-contracts" }
sddia-core = { path = "../../sddia-core" }
sddia-io = { path = "../../sddia-io" }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

## 3. Contrato de cápsula (capsule-json-io v2)

### 3.1 Envelope de entrada

```json
{
  "meta": { "schemaVersion": "2.0", "entityKind": "tool", "entityId": "sddia-audit-kit" },
  "request": { "op": "snapshot" | "persist", "...": "..." }
}
```

- `validate_meta` idéntico en forma al de `sw-cycle-persist` con `ENTITY_ID = "sddia-audit-kit"`; `meta` ausente ⇒ `META_INVALID: meta obligatorio`.
- `request` ausente ⇒ se usa la raíz (paridad `extract_request`), pero la raíz contiene `meta` ⇒ `deny_unknown_fields` la rechaza: efecto neto, `request` es obligatorio.
- `CapsuleOp`: `#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]`. Op desconocida o campo extra ⇒ `REQUEST_INVALID` **antes** de cualquier spawn o I/O.

### 3.2 Salida

`emit_success(Some(result))` / `emit_error(msg, 1)` de `sddia-io` (envelope `name`/`success`/`exitCode`/`result`). Ningún secreto ni ruta absoluta en `message`/`result` (§4.5 se aplica también al texto de error de `snapshot`).

### 3.3 Códigos de error (prefijo del mensaje)

| Código | Causa | Side-effects |
|--------|-------|--------------|
| `META_INVALID` | meta ausente o valores distintos | 0 |
| `REQUEST_INVALID` | serde de `CapsuleOp`, `as_of` inválido, `window_days` fuera de rango, `scope_paths` no relativos, `execution_id` inválido, `producer` incoherente | 0 |
| `PAYLOAD_INVALID` | `AuditReportPayload` no deserializa o `validate_audit_report_payload` falla | 0 |
| `DERIVED_MISMATCH` | `derived` declarado ≠ recomputado (`CycleArtifactStoreError::DerivedMismatch`) | 0 |
| `PATH_REJECTED` | locator fuera de `.SddIA/audits/<YYYY-MM>/<execution_id>`, componente > 128 B, symlink en la cadena | 0 |
| `PAIR_CONFLICT` | par existente con integridad distinta | 0 |
| `STORAGE_ERROR` | fallo de escritura/lectura; incluye `rollback: ok\|failed` | ≤ 1 fichero `.md` huérfano si rollback falla (declarado) |
| `POST_WRITE_VERIFY_FAILED` | `ReadMode::Full` tras escribir no valida | par escrito, reportado como fallo (no éxito inventado) |

## 4. Operación `snapshot`

### 4.1 Request

```rust
#[serde(deny_unknown_fields)]
struct SnapshotRequest {
    as_of: String,                              // RFC3339 estricto (§6)
    window_days: u32,                           // 1..=3650
    #[serde(default)] scope_paths: Vec<String>, // RelRepoPath; vacío = repo entero
    #[serde(default)] git_log_stat: Option<Vec<GitCommitStatDto>>,
}

#[serde(deny_unknown_fields)]
struct GitCommitStatDto {
    sha: GitSha40,           // de sddia-audit-contracts
    committed_at: String,    // RFC3339 estricto
    subject: String,
    files: Vec<GitFileStatDto>,
}

#[serde(deny_unknown_fields)]
struct GitFileStatDto { path: String, insertions: u32, deletions: u32 }
```

`git_log_stat` lo construye el llamante desde evidencia obtenida vía `skill:git-manager` / handler nativo (hoy sin op `log`: el llamante puede omitirlo y el hueco queda declarado). La cápsula **nunca** lanza `git`.

### 4.2 Algoritmo (determinista)

1. Parsear `as_of` → `UtcInstant`; `until = as_of`; `since = as_of.minus_days(window_days)`.
2. Normalizar `scope_paths`: `RelRepoPath::parse` cada uno (error ⇒ `REQUEST_INVALID`), dedupe, orden lexicográfico.
3. **Canal 1**: para cada subcomando de `CANAL1_SUBCOMMANDS` (orden fijo), `Canal1Source::run(sub, args)` (§4.3). Resultado por subcomando en `BTreeMap`.
4. **Git**: si `git_log_stat` es `None` ⇒ gap `git:log_stat_absent` y `git: null`. Si no, `git_window::filter` (§4.4).
5. Construir el `Value` de salida (§4.6) y aplicar `Sanitizer::sanitize_value` **una sola vez** sobre el árbol completo (claves y cadenas).
6. Oráculo interno de salida: `debug_assert!` no; verificación real en tests (§9) sobre la serialización completa.
7. 0 escrituras a disco (**L-SIDEFX**).

### 4.3 Canal 1 — `SealedQaBinary`

```rust
pub const CANAL1_SUBCOMMANDS: [&str; 7] = [
    "runtime-concurrency-status", "repo-baseline-status", "capabilities-manifest",
    "verify-compiled-capsules", "verify-contracts-parity", "telemetry-rollup", "list-anomalies",
];

pub trait Canal1Source {
    fn run(&self, subcommand: &str, args: &[String]) -> Canal1Outcome;
}

pub enum Canal1Outcome {
    Ok { exit_code: i32, body: serde_json::Value },   // stdout JSON parseable
    Gap(String),                                       // motivo (§4.5 gaps)
}
```

- **Resolución del binario**: leer `SddIA/core/cumulo.paths.json` (ruta relativa, solo lectura) → `compiled_capsules.native_root` + `profiles` en orden declarado; primer `<native_root>/<profile>/sddia-qa` existente **con** testigo hermano `sddia-qa.sha256`. Sin binario ⇒ los 7 subcomandos `Gap("binary_absent")`; binario sin testigo ⇒ `Gap("witness_absent")` y **no** se ejecuta (solo binario sellado).
- **Argumentos**: `<sub> --json`; `telemetry-rollup` añade `--since <since> --until <until>` (formato `YYYY-MM-DDTHH:MM:SSZ`).
- **Proceso**: `Command::new(<ruta relativa resuelta>)`, `current_dir` heredado (raíz de repo), `stdin(null)`, `stdout(piped)`, `stderr(null)` (stderr no se captura: puede contener rutas/secretos y no forma parte del contrato Canal 1). Entorno heredado sin lectura ni manipulación por la cápsula.
- **Timeout**: lector de stdout en hilo dedicado (evita bloqueo de pipe > 64 KiB); bucle `try_wait` con `CANAL1_TIMEOUT = 300 s` medido con `Instant` (operativo; no aparece en la salida). Excedido ⇒ `kill` + `Gap("timeout")`.
- **Clasificación**: spawn falla ⇒ `Gap("spawn_failed")`; stdout no-JSON ⇒ `Gap("non_json_stdout")`; JSON con `exit_code ≠ 0` ⇒ `Ok` (es evidencia de fallo del verificador, no hueco) con `status: "nonzero_exit"`.
- Único `Command::new` del crate; vive en `canal1.rs`; programa = ruta resuelta de `sddia-qa`. Oráculo estático lo garantiza (§9, O-P7-2).

### 4.4 Git — `git_window::filter`

- Cada `committed_at` se parsea estricto (inválido ⇒ `REQUEST_INVALID` con índice).
- Ventana semiabierta `since < committed_at ≤ until` (en epoch secs UTC).
- `scope_paths` no vacío: se conservan ficheros con `path == p` o `path.starts_with(p + "/")` (match por segmento); commits sin ficheros tras el filtro se descartan.
- Rutas de fichero no relativas (absolutas host) **no** rompen: se sanean en el paso 5 y no casan con ningún scope relativo.
- Orden de salida: `committed_at` desc, `sha` asc. `files` de cada commit por `path` asc.
- Agregado `files_touched`: `BTreeMap<path, {commits, insertions, deletions}>` serializado como array ordenado por `path`.
- Contadores: `commits_input`, `commits_in_window`, `commits_dropped_out_of_window`, `commits_dropped_out_of_scope`.

### 4.5 Saneador (`sanitize.rs`)

Recorre recursivamente el `Value`; sanea **claves** y **cadenas**. Determinista, idempotente (`sanitize(sanitize(x)) == sanitize(x)`), sin `regex`.

**Tokenización**: una cadena se divide en tokens maximales de caracteres no-delimitadores; delimitadores = espacio en blanco y `"'()[]{}<>,;=` y `` ` ``. Los delimitadores se preservan tal cual.

**DA-2 (rutas absolutas host)** — token positivo si:

| Regla | Ejemplo (ensamblado en runtime en código productivo) |
|-------|------------------------------------------------------|
| prefijo host `/{h}ome/`, `/{U}sers/`, `/{t}mp/`, `/{r}oot/`, `/{v}ar/`, `/{p}rivate/` | `/home/x/repo/SddIA/a.rs` |
| prefijo `~/` o token `~` | `~/x` |
| unidad Windows `[A-Za-z]:\` o `[A-Za-z]:/` | `C:\x` |
| UNC `\\` | `\\srv\x` |
| genérico: empieza por `/`, no por `//`, y contiene ≥ 2 `/` | `/opt/a/b` |
| `file://` seguido de cualquiera de los anteriores | `file:///home/x` |

Reemplazo: si el token contiene un ancla de repo (`/SddIA/`, `/.SddIA/`, `/docs/`, `/apps/`, `/packages/`), se recorta hasta el ancla (sin `/` inicial) ⇒ ruta relativa; si no, `<abs-path:{basename}>` (basename ≤ 64 B, truncado). URLs `http(s)://` **no** son DA-2.

**Secretos** — en este orden:

1. **Pares clave-valor** `KEY=valor` / `KEY: valor` / clave JSON con valor cadena, donde `KEY` (case-insensitive, separadores `_`/`-`) contiene un término sensible: `TOKEN`, `SECRET`, `PASSWORD`, `PASSWD`, `PWD`, `API_KEY`, `APIKEY`, `PRIVATE_KEY`, `ACCESS_KEY`, `CLIENT_SECRET`, `CREDENTIAL`, `AUTH`, `COOKIE`, `SESSION`, `DSN`, `WEBHOOK`. Valor ⇒ `<redacted>`. Claves JSON sensibles con valor no-cadena (número/objeto) ⇒ valor `"<redacted>"`.
2. **Bearer/Basic**: `Bearer <tok>` / `Basic <tok>` ⇒ `Bearer <redacted>`.
3. **Prefijos de token** (token restante ≥ 16 chars `[A-Za-z0-9_-]` tras el prefijo): `ghp_`, `gho_`, `ghs_`, `ghu_`, `ghr_`, `github_pat_`, `glpat-`, `sk-`, `sk_live_`, `rk_live_`, `xoxb-`, `xoxp-`, `xapp-`, `lin_api_`, `AKIA`, `ASIA`, `AIza`, `ya29.`, `npm_` ⇒ `<redacted:{prefijo}>`.
4. **Bot token Telegram**: `\d{8,10}:[A-Za-z0-9_-]{35}` (escáner manual) ⇒ `<redacted:telegram>`.
5. **URL con credenciales**: `scheme://user:pass@host` ⇒ `scheme://<redacted>@host`.
6. **Bloques PEM**: cadena que contiene `-----BEGIN ` … `PRIVATE KEY-----` ⇒ cadena completa `<redacted:pem>`.

Contadores `redactions.secrets` y `redactions.abs_paths` (suma determinista por recorrido en orden de `BTreeMap`/arrays). **0** lecturas de `.env`; el catálogo es estático en código (**L-ENV**).

### 4.6 Response `snapshot`

```json
{
  "schema": "sddia.audit.snapshot",
  "schema_version": "1.0.0",
  "as_of": "2026-12-30T17:00:00Z",
  "window": { "days": 30, "since": "2026-11-30T17:00:00Z", "until": "2026-12-30T17:00:00Z" },
  "scope_paths": ["SddIA/tools"],
  "canal1": {
    "capabilities-manifest": { "status": "ok", "exit_code": 0, "body": {} },
    "verify-compiled-capsules": { "status": "nonzero_exit", "exit_code": 1, "body": {} },
    "telemetry-rollup": { "status": "gap", "reason": "timeout" }
  },
  "git": {
    "commits_input": 3, "commits_in_window": 2,
    "commits_dropped_out_of_window": 1, "commits_dropped_out_of_scope": 0,
    "commits": [ { "sha": "…40hex…", "committed_at": "…Z", "subject": "…", "files": [ { "path": "…", "insertions": 1, "deletions": 0 } ] } ],
    "files_touched": [ { "path": "…", "commits": 1, "insertions": 1, "deletions": 0 } ]
  },
  "unverified_gaps": ["canal1:telemetry-rollup:timeout"],
  "redactions": { "secrets": 0, "abs_paths": 0 }
}
```

- `as_of`/`since`/`until` se emiten normalizados a UTC `Z` sin fracción.
- `unverified_gaps`: formato `canal1:<sub>:<reason>` \| `git:log_stat_absent`, ordenado y deduplicado; directamente copiable a `AuditReportPayload.unverified_gaps`.
- `schema` es un identificador informativo de la salida de la cápsula: **no** se crea contrato JSON Schema nuevo en `SddIA/contracts/` (fuera de alcance; `verify-contracts-parity` no cambia).
- **Determinismo**: la salida es función pura de (request, salidas Canal 1). Sin reloj, sin aleatoriedad, sin `HashMap` en la serialización (`serde_json` sin `preserve_order` ⇒ claves ordenadas).

## 5. Operación `persist`

### 5.1 Request

```rust
#[serde(deny_unknown_fields)]
struct PersistRequest {
    execution_id: String,            // [A-Za-z0-9-], 1..=64 B
    as_of: String,                   // RFC3339 estricto → <YYYY-MM> en UTC
    producer: ProducerDto,           // { agent: 1..=64 B, execution_id }
    payload: serde_json::Value,      // AuditReportPayload
    narrative_md: String,            // no vacío
    #[serde(default)] derived: Option<AuditReportDerived>,
}
```

- `producer.execution_id` debe ser igual a `execution_id` (coherencia carpeta ↔ productor) ⇒ si no, `REQUEST_INVALID`.
- `narrative_md` vive **solo** aquí y en el `.md`; un `payload` con `narrative_md` falla en serde del contrato (`deny_unknown_fields`) ⇒ `PAYLOAD_INVALID`.

### 5.2 Locator (L-KIND / L-AUDITS-ROOT)

```text
AUDITS_ROOT = ".SddIA/audits"
directory   = ".SddIA/audits/{YYYY-MM}/{execution_id}"   (RelRepoPath::parse)
kind        = ArtifactKind::parse(AUDIT_REPORT_KIND_ID, AUDIT_REPORT_KIND_PAIRED)
base_name   = "audit-report"
artifact_id = "{directory}/audit-report"
ficheros    = {directory}/audit-report.md , {directory}/audit-report.json
```

`<YYYY-MM>` se deriva de `as_of` convertido a UTC (`2027-01-01T00:30:00+01:00` ⇒ `2026-12`). Cada componente generado ≤ 128 B (**L-ECRYPTFS**); el peor caso es `execution_id` de 64 B y `audit-report.json` (17 B).

### 5.3 Pipeline

1. `validate_meta` + serde `PersistRequest` (0 I/O).
2. `parsed: AuditReportPayload = from_value(payload)` ⇒ `PAYLOAD_INVALID`; `validate_audit_report_payload(&parsed)` ⇒ `PAYLOAD_INVALID`.
3. `normalized = to_value(&parsed)` (sha en minúsculas, orden de campos estable). Es el payload que se persiste.
4. Si `derived` declarado: `assert_derived_matches(&parsed, &d)` ⇒ `DERIVED_MISMATCH` (0 bytes).
5. Construir locator (§5.2) ⇒ `PATH_REJECTED` si falla.
6. `LocalAuditDualStore::write(DualWriteRequest { locator, payload: normalized, narrative_md, identity, producer }, &AuditReportComputer)`.
7. `store.read(ReadMode::Full)` ⇒ verifica `state_sha256`, `narrative_sha256`, derived recomputado; fallo ⇒ `POST_WRITE_VERIFY_FAILED`.
8. Response:

```json
{
  "json_path": ".SddIA/audits/2026-12/<exec>/audit-report.json",
  "md_path": ".SddIA/audits/2026-12/<exec>/audit-report.md",
  "idempotent": false,
  "identity": { "artifact_id": ".SddIA/audits/2026-12/<exec>/audit-report", "kind": { "id": "audit-report", "paired": true } },
  "producer": { "agent": "…", "execution_id": "<exec>" },
  "derived": { "counts_by_severity": {}, "total_findings": 0, "verdict": "AUDIT_OK" },
  "integrity": { "state_sha256": "sha256:…", "narrative_sha256": "sha256:…" }
}
```

### 5.4 `LocalAuditDualStore::write`

1. **Confinamiento** (`guard_locator`): `directory` con exactamente 4 segmentos `[".SddIA", "audits", YYYY-MM, exec]`; `YYYY-MM` válido; `exec` válido; `base_name == "audit-report"`; `kind.id == AUDIT_REPORT_KIND_ID && kind.paired`. Para cada prefijo existente de `base/.SddIA/audits/...`: `symlink_metadata` ⇒ symlink ⇒ `PATH_REJECTED`.
2. `derived = computer.compute_derived(&payload)`.
3. Envelope `ArtifactEnvelope<Value, Value> { schema_version: "2.0.0", identity, producer, payload, derived, integrity, sealed: None }`; `state_sha256 = Sha256Digest::of_jcs(json!({schema_version, identity, producer, derived, payload}))`; `narrative_sha256 = Sha256Digest::of_bytes(md)`.
4. **Idempotencia**: si existe `audit-report.json`: deserializar; integridad igual a la recién calculada **y** `.md` presente con hash igual ⇒ `Ok` sin escribir (`idempotent: true`); si no ⇒ `PAIR_CONFLICT`. Un `.md` huérfano sin `.json` (escritura previa interrumpida) **sí** se sobrescribe.
5. **Escritura**: `write_bytes_atomic(md_path, md)`; luego `write_bytes_atomic(json_path, to_string_pretty(envelope) + "\n")`. Si el `.json` falla ⇒ `remove_file(md_path)` best-effort ⇒ `STORAGE_ERROR` con `rollback: ok|failed`.
6. Invariante: nunca existe `.json` sin `.md` hermano (orden D-WRITE).

### 5.5 Resto del trait

| Método | Comportamiento |
|--------|----------------|
| `read` | `StateOnly` / `NarrativeOnly` / `Full` con la misma semántica que `DualInMemoryBackend` (hash de estado, hash narrativo, `PairIncomplete` si falta `.md`, `DerivedMismatch` si derived diverge) sobre disco; mismo `guard_locator` |
| `validate` | `read(Full)` del locator y de `expediente_paired_locators` ⇒ `DualValidateResult { ok: true }` |
| `patch_state` | `InvalidRequest("sddia-audit-kit: patch_state fuera de alcance")`, 0 I/O |
| `seal` | `InvalidRequest("sddia-audit-kit: seal fuera de alcance")`, 0 I/O |

`read`/`validate` no se exponen como ops (**L-META**: solo `snapshot`/`persist`); sirven al paso 7 y a los oráculos.

## 6. Reloj (`clock.rs`)

- Formato aceptado: `YYYY-MM-DDTHH:MM:SS[.fraction](Z|±HH:MM)`; mayúsculas `T`/`Z` obligatorias; rangos validados (mes 1–12, día según mes/bisiesto, hora 0–23, min 0–59, seg 0–60→60 rechazado). Fracción ignorada.
- `UtcInstant { epoch_secs: i64 }`; conversión civil ↔ días con el algoritmo `days_from_civil`/`civil_from_days` (Howard Hinnant), en `i64`.
- API: `parse`, `minus_days(u32)`, `year_month() -> String` (`YYYY-MM`), `to_rfc3339_z()`.
- **0** usos de `SystemTime`/`Utc::now` en el crate (oráculo estático O-CLOCK).

## 7. Registro de la tool (sin tocar `execute-process`)

### 7.1 `SddIA/tools/sddia-audit-kit.md`

```yaml
---
uuid: "4d096238-fd42-430e-bd98-9d787ca67ed6"
name: "sddia-audit-kit"
version: "1.0.0"
contract: "tools-contract v1.6.0"
contract_ref: "SddIA/tools/tools-contract.md"
domain_origin: "SddIA"
context: "quality-assurance"
capabilities:
  - "sddia-audit-kit"
  - "capsule-json-io"
io_mode: "capsule-json-io"
asset_kind: "dynamic_asset/1.0"
nft_ready: true
implementation_path_ref: "SddIA/tools/sddia-audit-kit"
---
```

Cuerpo: Propósito, ops cerradas (`snapshot`, `persist`) con tabla, interfaz (`read_capsule_json_from_args`), desviación §8 (binario nativo: spawnea `sddia-qa`), invariantes (0 `git`, 0 `.env`, 0 reloj, escritura solo bajo `.SddIA/audits/`), agnosticismo LLM (0 llamadas a proveedor/modelo).

### 7.2 `SddIA/tools/index.md`

Fila nueva en `## Catálogo de definiciones`:

```text
| `sddia-audit-kit.md` | `4d096238-fd42-430e-bd98-9d787ca67ed6` | sddia-audit-kit | 1.0.0 | tools-contract v1.6.0 | quality-assurance | `sddia-audit-kit`, `capsule-json-io` |
```

### 7.3 `SddIA/Cargo.toml`

Añadir `"tools/sddia-audit-kit",` a `default-members` (tras `tools/sddia-artifacts`). `members` no cambia (glob `tools/*`).

### 7.4 Despacho

`tool:sddia-audit-kit#snapshot` / `#persist` ⇒ `sddia-invoke` → `sddia_aduana::invoke_capability(kind=tool, name="sddia-audit-kit", payload={meta, request:{op,…}})` con preferencia nativa. Si la aduana exigiera artefacto `.wasm` sin fallback nativo ⇒ **blocked** (no se relaja P7 ni se toca `execute-process`).

## 8. Forja y resellado (L-BUILD)

```bash
cd SddIA
CARGO_TARGET_DIR=$PWD/target cargo build --release -p sddia-audit-kit
CARGO_TARGET_DIR=$PWD/target cargo build           -p sddia-audit-kit
# + -p <dependiente> por cada stale que reporte verify-compiled-capsules (nunca --workspace)
```

Resellado en ambos perfiles: `execute-process --seal-capsules --inputs-file /tmp/<f>.json` con `{"names": ["sddia-audit-kit", …stale], "write_genome": false, "write_witness": true}` (una vez por perfil, binario `execute-process` del perfil correspondiente).

## 9. Oráculos (`cargo test -p sddia-audit-kit --lib`)

| ID | Test | AC |
|----|------|----|
| O-META-1 | `meta_absent_fails` | AC-1 |
| O-META-2 | `meta_wrong_entity_id_fails` | AC-1 |
| O-META-3 | `unknown_op_rejected_without_side_effects` (Canal1 fake cuenta 0 llamadas; 0 ficheros en temp) | AC-1 |
| O-META-4 | `extra_field_rejected` (snapshot y persist) | AC-1 |
| O-DEPS | `manifest_deps_closed`: `include_str!("../Cargo.toml")` — sección `[dependencies]` contiene exactamente las 5 claves; no contiene `sw-cycle-persist`, `execute-process`, `sddia-qa`, `sddia-telemetry-rollup`, `sddia-aduana`, `lancedb`, `arrow`, `tokio`, `ureq`, `regex`, `chrono`; sin `[dev-dependencies]` | AC-1 |
| O-SNAP-1 | `snapshot_aggregates_seven_subcommands` (fake) — 7 claves en `canal1`, `telemetry-rollup` recibe `--since/--until` derivados | AC-2 |
| O-SNAP-2 | `snapshot_da2_and_secrets_zero` — fixtures Canal 1 + git con `/home/x/...`, `/Users/y/...`, `~/z`, `C:\\w`, `TOKEN=secret`, `Bearer abc…`, `ghp_…`, `postgres://u:p@h` ⇒ serialización completa: 0 ocurrencias de marcadores host, `secret`, `abc…`, `ghp_…`, `u:p@` | AC-2 |
| O-SNAP-3 | `snapshot_gaps_declared` — fake `Gap` en 2 subcomandos + `git_log_stat: null` ⇒ `unverified_gaps` ordenado con 3 entradas | AC-2 |
| O-SNAP-4 | `snapshot_deterministic` — misma request + mismo fake ⇒ bytes idénticos; permutar orden de `git_log_stat` ⇒ misma salida | AC-2 |
| O-SNAP-5 | `git_window_and_scope_filter` — límites `since` exclusivo / `until` inclusivo; scope por segmento (`SddIA/tools` no casa `SddIA/toolsx`) | AC-2 |
| O-SNAP-6 | `sealed_qa_binary_absent_yields_gaps` — base temporal sin binario ⇒ 7 gaps `binary_absent`, 0 spawns | AC-2 |
| O-SAN-1 | `sanitizer_idempotent` y `sanitizer_keeps_https_urls_and_relative_paths` | AC-2 |
| O-PER-1 | `persist_happy_path_pair_in_audits` — temp base ⇒ existen `.SddIA/audits/2026-12/<exec>/audit-report.{md,json}`; `read(Full)` OK; JSON sin clave `narrative_md` | AC-3 |
| O-PER-2 | `persist_derived_mismatch_writes_nothing` — `derived.verdict` manipulado ⇒ `DERIVED_MISMATCH`; árbol `.SddIA` inexistente | AC-3, AC-5 |
| O-PER-3 | `persist_invalid_payload_writes_nothing` (incluye `narrative_md` dentro del payload y ruta absoluta en `location.path`) | AC-3 |
| O-PER-4 | `store_rejects_locator_outside_audits` — `docs/x`, `.SddIA/audits/2026-12` (3 segmentos), `..`, base_name distinto, kind no paired ⇒ `PATH_REJECTED` sin I/O | AC-3 |
| O-PER-5 | `pair_atomicity_no_json_without_md` — fallo inyectado en escritura `.json` (directorio `.json` preexistente como directorio) ⇒ `.md` retirado, `STORAGE_ERROR rollback: ok` | AC-3, AC-5 |
| O-PER-6 | `persist_idempotent_same_input` y `persist_conflict_on_different_narrative` | AC-3 |
| O-PER-7 | `state_sha256_parity_with_core_in_memory` — misma `DualWriteRequest` en `InMemoryCycleArtifactStore` y en `LocalAuditDualStore` ⇒ `integrity` idéntica | AC-3 |
| O-PER-8 | `year_month_from_as_of_in_utc` (cruce de año con offset) | AC-3 |
| O-PER-9 | `patch_state_and_seal_rejected` | AC-3 |
| O-ECR | `path_components_within_ecryptfs_budget` — `execution_id` de 64 B ⇒ cada componente ≤ 128 B | AC-5 |
| O-CLOCK | `no_system_clock_in_sources` — `include_str!` de todos los `src/*.rs` ⇒ 0 `SystemTime`, `UNIX_EPOCH`, `::now(` | AC-2, AC-3 |
| O-P7-1 | `no_git_process_in_sources` — 0 `"git"` como programa; 0 `Command::new` fuera de `canal1.rs` | L-GIT |
| O-P7-2 | `no_env_file_reads_in_sources` — 0 `.env"`, 0 `load_hierarchical_env_merged`, 0 `env::var` | L-ENV |
| O-DA2-SRC | `no_absolute_host_literals_in_production_sources` — fuera de `#[cfg(test)]` 0 literales con marcador host | L-ENV |

Los tests de `persist` usan `LocalAuditDualStore { base: temp_dir()/sddia-audit-kit-{pid}-{test} }` con limpieza explícita; nunca escriben en el repo real.

## 10. Barrera P7 y verificación externa

| Chequeo | Herramienta | Criterio |
|---------|-------------|----------|
| Paths tocados | `skill:git-manager` `diff_name_only` (base `main`) | Solo: `SddIA/tools/sddia-audit-kit/**`, `SddIA/tools/sddia-audit-kit.md`, `SddIA/tools/index.md`, `SddIA/Cargo.toml`, `SddIA/Cargo.lock`, `docs/features/sddia-audit-kit/**`, `docs/audits/AUT-356.md`. **0** en `SddIA/engine/execute-process/`, `SddIA/sddia-core/`, `SddIA/sddia-io/`, `SddIA/crates/sddia-audit-contracts/` |
| Deps prohibidas sddia-qa | lectura `SddIA/tools/sddia-qa/Cargo.toml` | 0 `lancedb`, `arrow`, `tokio`, `ureq` (archivo sin cambios) |
| Tests | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-audit-kit -p sddia-audit-contracts --lib` | verde |
| Paridad contratos | `sddia-qa verify-contracts-parity --json` | `success: true` |
| Inventario cápsulas | `sddia-qa verify-compiled-capsules --json` | `binary_count == crate_count`, `stale_count == 0`, `missing_count == 0`, `success == true` (comparación entre campos; sin literal numérico) |
| Índice tools | `sddia-qa verify-tools-index --json` | `success: true` |

## 11. Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| `Cargo.lock` cambia por crate nuevo | Esperado; no es P7. Sin deps externas nuevas (todas ya en el lock) |
| Un subcomando Canal 1 no acepta `--json` o requiere flags adicionales | Se registra como gap `non_json_stdout` / `nonzero_exit`; **no** se modifica `sddia-qa`. Verificación manual en ejecución (plan T5) |
| `verify-compiled-capsules` del propio snapshot marca `sddia-audit-kit` stale durante la forja | Orden: forja + resellado antes de ejecutar snapshot real |
| La aduana prefiere WASM y no hay `.wasm` | Invocación con preferencia nativa; si no hay fallback ⇒ **blocked** documentado |
| Falta clave Cúmulo para `.SddIA/audits` | Constante `AUDITS_ROOT` en la cápsula. Candidato Kaizen (clave `paths.auditReportsRoot`) — **no** se materializa en `docs/todos/`; solo vía `agent:cumulo` / `Kaizen_Alert_Required` |
| Falta op `log` en `git-manager` | Gap declarado `git:log_stat_absent`. Candidato Kaizen ya anotado por Mayeuta (L-04) |
| Falsos positivos del saneador (p. ej. `/api/v1/x` en cuerpos Canal 1) | Aceptado: se prefiere sobre-redacción a fuga; contador `abs_paths` lo hace visible |

## 12. Fuera de alcance (reafirmado)

Cambios en `execute-process`, `sddia-core`, `sddia-io`, `sddia-audit-contracts`, `sddia-qa`, `git-manager`; ops `read`/`seal`/`patch_state` expuestas; contrato JSON Schema del snapshot; sellado/publicación del informe; generación analítica de hallazgos; ficheros en `docs/todos/`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `tools-contract` v1.6.0 (identidad atómica, `capsule-json-io`, secretos, §8 desviación nativa)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Barrera P7 «Cero Engorde»; KA-TOR-01 sin número mágico
- Tracker Linear AUT-356; sin `docs/todos/`
