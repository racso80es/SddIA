---
feature_name: aut-254-runtime-concurrency-status
created: "2026-12-15"
process: feature
purpose: Blueprint mecanizable — subcomando sddia-qa runtime-concurrency-status --json (AUT-254)
base: main
scope: módulo runtime_concurrency_status en sddia-qa (lib+bin) + registro main.rs + reuso índice active-executions + vacunas TempDir --lib
branch_name: feat/aut-254-runtime-concurrency-status
persist_ref: docs/features/aut-254-runtime-concurrency-status
tracker_ref: AUT-254
document_id: PBI-CORE-RUNTIME-CONCURRENCY-STATUS
depends_on: []
related:
  - CONTRABANDO_SUSTRATO
  - AUT-255
execution_id: "96980ffd-bdd1-479f-bf94-c8e9051bb59d"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-254-runtime-concurrency-status (`AUT-254`)

Laudos bloqueados: `L-CMD`…`L-ANCHOR` (`clarify.md` / `objectives.md`). Esta spec fija contrato JSON, touchpoints, oráculos y límites; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| `sddia-qa` sin subcomando concurrency | `SddIA/tools/sddia-qa/src/` — **ausente** `runtime_concurrency_status.rs`; `usage()` / `match cmd` en `main.rs` no listan `runtime-concurrency-status` |
| Anclas de registro (semilla locked) | `main.rs` `usage()` ~L43–L81; `match cmd` ~L213–L322 (offsets a revalidar en forja; ancla semántica = string + brazo `match`) |
| Lib `--lib` mínima + precedente RO | `lib.rs` exporta `iota_ci_smoke_asserts` y `repo_baseline_status` (AUT-255) — el módulo nuevo **debe** vivir en lib para vacunas `--lib` |
| Índice active-executions | `execution_registry.rs`: `ACTIVE_EXECUTIONS_REL` L7 (hoy `const` **privada**), `load_active_index` privado, `lookup_active_execution` L194 **público**; ausente → `{version:1, executions:{}}` |
| Entry shape | `active_execution_entry`: `process_name`, `workspace_path`, `persist_ref`, `status`, `stop_after`, `updated_at` |
| Árbol debug | Relativo `SddIA/target/debug/` (`compiled_capsules.native_root` + profile `debug` en `cumulo.paths.json`) |
| Ancla topología | `SddIA/core/cumulo.paths.json` evidencia locked SHA `48602be3` — SSOT paths; **no** hardcodear rutas abs de host |
| Fricción F1 | Familia `CONTRABANDO_SUSTRATO` / `[BYPASS_PROVISIONAL_IDE]` — este PBI entrega el contrato RO; no reescribe el Guardrail completo |

## 1. Superficie CLI (`CA-1`/`CA-2` / `L-CMD` / `L-RO`)

### 1.1 Invocación canónica

```text
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> runtime-concurrency-status --json
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> runtime-concurrency-status --json --execution-id <ID>
```

- Subcomando: `runtime-concurrency-status`.
- Flag obligatorio de salida máquina: `--json` (sin `--json` → stderr usage breve + exit `1`).
- Flag opcional: `--execution-id <ID>` (valor no vacío tras trim).
- `cwd` efectivo = raíz de repo vía `find_repo_root()`.
- **0** mutaciones: prohibido tocar `.SddIA/state/`, Git (add/commit/lock), procesos (kill/signal), o disco fuera de stdout/stderr del proceso.

### 1.2 Registro en `main.rs`

| Touch | Cambio |
|-------|--------|
| use | `sddia_qa::runtime_concurrency_status` (módulo **público** en lib; evitar `mod` solo en bin) |
| `usage()` | Añadir: `runtime-concurrency-status [--json] [--execution-id <ID>]` (ancla L43–L81) |
| `match cmd` | `"runtime-concurrency-status" => runtime_concurrency_status::run(&repo, rest)` (ancla L213–L322) |

## 2. Contrato JSON `DOMAIN_BLIND` (`CA-1`/`CA-4` / `L-JSON` / `L-DA2` / `L-BLIND` / `L-SAFE`)

### 2.1 Shape fijo (stdout, una línea JSON objeto)

Sin `--execution-id`:

```json
{
  "success": true,
  "mutating_active": [],
  "debug_target_active": [],
  "benign_daemons": [],
  "git_index_lock": false,
  "active_executions": {
    "count": 0,
    "ids": []
  },
  "safe_to_mutate": true
}
```

Con `--execution-id <ID>` el campo `active_executions` pasa a detalle filtrado:

```json
{
  "success": true,
  "mutating_active": [],
  "debug_target_active": [],
  "benign_daemons": [],
  "git_index_lock": false,
  "active_executions": {
    "execution_id": "<ID>",
    "entry": null
  },
  "safe_to_mutate": true
}
```

Cuando existe la entrada, `entry` es el objeto del índice **sanitizado DA-2** (mismas claves de esquema; paths de host → basename o relativo al repo; nunca abs host).

| Campo | Tipo | Regla |
|-------|------|-------|
| `success` | bool | `true` si sondas RO completaron sin error fatal de spawn/parse; `false` → JSON best-effort + exit `1` |
| `mutating_active` | array\<object\> | Procesos clasificados mutantes (ver §3); cada ítem: `{ "token": "…", "pid": <u32> }` — **sin** paths abs |
| `debug_target_active` | array\<object\> | Ejecutable resuelve bajo árbol relativo `SddIA/target/debug/`; ítem: `{ "token": "…", "pid": <u32>, "rel": "SddIA/target/debug/<basename>" }` |
| `benign_daemons` | array\<object\> | Clasificados benignos; shape `{ "token", "pid" }` |
| `git_index_lock` | bool | `true` iff existe fichero `.git/index.lock` bajo raíz del repo (`L-LOCK`) |
| `active_executions` | object | Sin EID: `{ count, ids }` (ids = claves de `executions`, orden estable lexicográfico). Con EID: `{ execution_id, entry }` donde `entry` = lookup o `null` (`L-EID`) |
| `safe_to_mutate` | bool | `mutating_active` vacío **y** `git_index_lock == false` (`L-SAFE`). `debug_target_active` / `benign_daemons` **no** bloquean |

### 2.2 Invariantes DA-2 / DOMAIN_BLIND

- **0** rutas absolutas de host en **ningún** valor JSON (incl. campos heredados del índice: `workspace_path`, `persist_ref` si aportan abs → sanitizar a relativo/basename).
- **Prohibido** hardcodear en prod/tests: conteos de binarios en ejecución, rutas abs de host, nombres de cliente/IDE.
- Agnóstico de Kalma2/IDE (`L-BLIND`).

### 2.3 Pseudocódigo de recolección (solo lectura)

```text
repo = find_repo_root()
self_pid = std::process::id()
self_ppid = parent_pid()  // /proc/self/stat o equivalente OS

procs = list_processes()  // RO: /proc o ps; fallos → success=false, arrays vacíos
for each proc where pid ∉ {self_pid, self_ppid}:
  token0 = basename(argv[0])           // exacto
  token_p = value_of_flag(argv, "--process")  // exacto si presente
  class = classify_exact(token0) ∪ classify_exact(token_p)
  if class == Mutating: push mutating_active
  if class == Benign:   push benign_daemons
  if exe_under_rel(repo, "SddIA/target/debug/", proc.exe): push debug_target_active  // token+rel, never abs

git_index_lock = repo.join(".git/index.lock").is_file()

index = load_active_index_ro(repo)  // ausente/vacío → version=1, executions={}
if --execution-id ID:
  entry = lookup_active_execution(repo, ID).ok().flatten()  // público L194
  active_executions = { execution_id: ID, entry: sanitize_da2(entry) | null }
else:
  ids = sorted_keys(index.executions)
  active_executions = { count: ids.len(), ids }

safe_to_mutate = mutating_active.is_empty() && !git_index_lock
success = probes_ok
print JSON; exit 0 if success else 1
```

## 3. Clasificación de tokens (`L-TOK` / `L-PID` / `L-DBG`)

### 3.1 Reglas

- Match **exacto** de basename `argv[0]` **o** valor exacto de `--process` contra tablas cerradas.
- Sin substrings, globs ni case-fold creativo (comparación byte-a-byte / Unicode scalar equality sobre el token ya basename).
- Excluir siempre PID propio y PPID (`L-PID`).
- Un proceso puede aparecer en `debug_target_active` **además** de mutante/benigno si su exe cae bajo `SddIA/target/debug/`.
- Si un token cae en **ambas** tablas mutante y benigno (error de diseño): priorizar **mutante** (fail-closed para `safe_to_mutate`), salvo la precedencia del wrapper `execute-process` en §3.2.

### 3.2 Tablas cerradas v1 (constantes `&'static [&str]` — no conteos runtime)

| Clase | Tokens exactos (basename o `--process`) |
|-------|-----------------------------------------|
| **Mutating** | Binarios: `execute-process`, `git-manager`, `filesystem-manager`, `entity-manager`, `shell-executor`, `event-manager`, `sw-cycle-persist`, `cargo`. Slugs `--process`: `refine-item`, `feature`, `bug-fix`, `refactorization`, `delivery-close-cycle`, `pull-request-review`, `accept-pr` |
| **Benign** | `event-watcher`, `telegram-watcher`, `email-watcher`, `github-bridge-watcher`, `linear-bridge-watcher`, `iota-publish-relay`, `sddia-qa`, `route-domain-event`, `route-domain`, `route-orchestration`, `route-telemetry`, `system-vitality-probe`, `verify-tools-index`, `daemon-heartbeat-audit`, `query-ecosystem-health`, `tracker-backlog-query` |

Precedencia exacta cuando `argv0 == execute-process` y hay `--process <proc_name>`:

1. `proc_name` en **Benign** → `(proc_name, Benign)`. El slug prevalece sobre el wrapper.
2. `proc_name` en **Mutating** → `(proc_name, Mutating)`.
3. `--process` ausente o `proc_name` fuera de ambas tablas → `("execute-process", Mutating)` (fail-closed).

Notas:

- `sddia-qa` es benigno para no auto-bloquearse cuando el propio binario aparece en `debug_target_active` bajo debug builds; la exclusión PID/PPID ya cubre el invocador.
- Ampliar tablas = cambio de contrato documentado (SemVer documental del subcomando); **no** inferir tokens desde el host en runtime.

### 3.3 `debug_target_active`

- Resolver exe del proceso a path; si es abs, `strip_prefix(repo)` → relativo; si el relativo **empieza por** `SddIA/target/debug/` (normalizado `/`), incluir.
- Emitir solo `token` (basename) + `rel` relativo; nunca el abs original.

## 4. Reuso del registro (`L-REG` / `L-EID`)

| Pieza | Decisión de blueprint |
|-------|------------------------|
| Path relativo | Misma cadena que `ACTIVE_EXECUTIONS_REL` = `.SddIA/state/active-executions.json` |
| Lookup EID | Llamar `execute_process::engine::execution_registry::lookup_active_execution` (público L194) |
| Resumen / load | Hoy `ACTIVE_EXECUTIONS_REL` y `load_active_index` son **privados**. Forja elige **una**: (A) exportar `pub const ACTIVE_EXECUTIONS_REL` + `pub fn load_active_index` (o alias RO) en `execution_registry.rs`, o (B) duplicar **solo** la constante de path relativo + misma semántica ausente→vacío en el módulo QA, sin mutators. Preferir **(A)** para un solo SSOT |
| Índice ausente | Tratar como vacío; **no** error fatal (`L-REG`) |
| Escritura | Prohibida (`upsert_active_execution` / `atomic_write_json` fuera de alcance) |

## 5. Módulo y lib (`L-MOD` / `L-TEST`)

### 5.1 Touch list

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/runtime_concurrency_status.rs` | **Nuevo** — `run`, `collect_status`, classify/sanitize, `#[cfg(test)]` TempDir |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod runtime_concurrency_status;` |
| `SddIA/tools/sddia-qa/src/main.rs` | usage + match + use |
| `SddIA/engine/execute-process/src/engine/execution_registry.rs` | Solo si se elige export público (A) — cambio mínimo, sin alterar semántica |

**No tocar:** Guardrail Densidad de Prompt, consumidores F1, contenido de `cumulo.paths.json`, mutators del registry.

### 5.2 API sugerida

```rust
pub fn run(repo: &Path, args: &[String]) -> i32;

/// Núcleo puro testable (sin println).
pub fn collect_status(
    repo: &Path,
    execution_id: Option<&str>,
    // inyección opcional en tests:
    // process_snapshot / lock_exists override
) -> Result<serde_json::Value, String>;
```

Para vacunas sin depender de `/proc` real: helpers puros `classify_token`, `safe_to_mutate_from`, `sanitize_da2_value`, `git_index_lock_at(repo)`, y overload/test seam que acepte una lista sintética de procesos `{pid, argv0_basename, process_flag, exe_rel}`.

## 6. Oráculos mecánicos (`CA-1`…`CA-4` / KZ-PRM-01)

Vacunas `--lib` (`cargo test -p sddia-qa --lib` vía `sddia-qa run-cargo-test` / Cerbero) sobre `tempfile::TempDir`.

| ID | Caso | Expectativa |
|----|------|-------------|
| AC-1a | CLI release + `--json` | JSON con todos los campos; 0 paths abs host (DA-2) |
| AC-2a | `--execution-id` existente | `entry` = objeto sanitizado; 0 mutaciones disco (mtime/index intacto) |
| AC-2b | `--execution-id` ausente | `entry: null` |
| AC-3a | Índice ausente | resumen `count=0`, `ids=[]`; `success=true` |
| AC-3b | Índice vacío / con entradas | `count`/`ids` coherentes; lookup por id |
| AC-3c | Crear `.git/index.lock` en TempDir | `git_index_lock==true` ⇒ `safe_to_mutate==false` |
| AC-3d | Tokens exactos mutante vs benigno (+ no-match) | clasificación correcta; substring no clasifica |
| AC-3e | JSON serializado | `!json_has_absolute_host_paths` (reusar patrón AUT-255 / host_marker) |
| AC-4 | Estática | Sin refs a cliente/IDE/Kalma2 en módulo |

Nombres de test sugeridos:

- `aut254_index_absent_is_empty`
- `aut254_index_lookup_by_execution_id`
- `aut254_git_index_lock_sets_unsafe`
- `aut254_exact_token_mutating_vs_benign`
- `aut254_json_has_no_absolute_host_paths`
- `aut254_safe_to_mutate_ignores_benign_and_debug`

**Ola 0 (rojo)** → `docs/features/aut-254-runtime-concurrency-status/oracle-red.log` (Tekton):

1. `runtime-concurrency-status` ausente → `comando desconocido`.
2. Fichero `runtime_concurrency_status.rs` inexistente.
3. Filtro `--lib aut254_` ausente/rojo.

## 7. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan **Diseño de Blueprint**. Sin `*.json` paralelos de fase bajo `persist_ref`. El runtime gestiona `_agent_handoff.md` — no editarlo.

## 8. Fuera de alcance (reafirmado)

- Matar, señalizar o reordenar procesos; mutar `.SddIA/state/` o Git.
- Sustitución completa del Guardrail de Densidad de Prompt fuera de entregar el contrato F1.
- Hardcodes de conteos de binarios o rutas absolutas de host en prod/tests.
- Semillas Kaizen bajo `docs/todos/` (Cumulo / `Kaizen_Alert_Required`).
- Reabrir laudos Mayeuta `L-CMD`…`L-ANCHOR`.
