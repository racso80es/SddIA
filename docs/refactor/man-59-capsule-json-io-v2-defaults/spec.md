---
feature_name: man-59-capsule-json-io-v2-defaults
created: "2026-12-01"
process: refactorization
branch_name: refactor/man-59-capsule-json-io-v2-defaults
persist_ref: docs/refactor/man-59-capsule-json-io-v2-defaults
tracker_ref: MAN-59
base: main
scope: "sddia-io, execute-process (resolver defaults + CLI I/O + capsule_seal), linear-tracker-adapter list_issues"
execution_id: "90309f92-8b45-42f4-bcbf-f5bc046d0275"
agent: dedalo
phase: diseno-refactor
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — man-59-capsule-json-io-v2-defaults (`MAN-59`)

Decisiones bloqueadas: `D-IO1`, `D-DEF`, `D-PAGE`, `D-LIN`, `D-SEAL`, `D-OUT` (`clarify.md`). Esta spec fija el blueprint mecanizable; no reabre el laudo.

## 1. Envelope unificado (`K-IO` / `D-IO1`)

### 1.1 SSOT

- Norma: `SddIA/norms/capsule-json-io.md` schemaVersion `2.0`.
- Crate: `SddIA/sddia-io` — `resolve_capsule_json_with` / `read_capsule_json_from_args` / `read_stdin_json` / `emit_success` / `emit_error`.
- Precedencia obligatoria: `--request-file` → `SDDIA_CAPSULE_REQUEST` → `SDDIA_SKIP_STDIN` → fail-fast TTY (`success: false`, `< 50 ms`) → stdin pipe.

### 1.2 Superficies del alcance (únicas)

| Superficie | Estado pre-refactor | Cambio |
|---|---|---|
| `linear-tracker-adapter` | Ya usa `read_stdin_json` | Mantener; sin parser ad hoc nuevo. Tests TTY/pipe si faltan en el crate. |
| `execute-process` CLI (`main.rs::parse_inputs_arg`) | `stdin().read_to_string` sin TTY/`--request-file` | Homologar la lectura JSON de CLI (incl. rama `--seal-capsules`) a `sddia_io::read_capsule_json_from_args`, preservando `--inputs` / `--inputs-file` como atajos locales del orquestador. |
| Resto de cápsulas del monorepo | Fuera de alcance (`D-OUT`) | Prohibido migración masiva. |

### 1.3 Restricciones

- Prohibido crear un segundo crate de I/O.
- Prohibido reintroducir parsers TTY/stdin ad hoc en las superficies de la tabla.
- `--inputs` / `--inputs-file` de `execute-process` siguen siendo CLI de orquestación; la homologación aplica al camino stdin/`--request-file`/env cuando no hay `--inputs*`.

## 2. Defaults deterministas pre-validación (`K-DEF` / `D-DEF`)

### 2.1 Gap actual

- `SddIA/engine/execute-process/src/core/resolver.rs`: `DEFAULTABLE` **exime** keys de `INPUT_VALIDATION` pero **no rellena** valores.
- `workspace_init` calcula defaults locales (`base_branch=main`, `branch_name` con prefijo de proceso, `persist_ref` bajo docs) **después** de `validate_process_inputs` y sin escribirlos de vuelta al objeto de inputs del proceso.
- Call sites de validación: `executor::run_generic`, `delivery_close`, `residual_runner`, `entity_manager`, `capsule_invoke_smoke`.

### 2.2 Función canónica

Introducir `apply_deterministic_process_defaults(repo, process_name, process_def, process_inputs: &mut Value) -> Result<(), String>` en `resolver.rs` (o módulo hermano `defaults.rs` reexportado) y **invocarla inmediatamente antes** de `validate_process_inputs` en todos los call sites productivos.

Reglas (solo rellenan si la clave está ausente, `null` o `""`):

| Clave | Derivación determinista |
|---|---|
| `base_branch` | `"main"` (salvo `base_branch` ya materializado). |
| `branch_name` | Prefijo por proceso (`refactor/` · `feat/` · `fix/` · …) + slug de `feature_name` / stem de `tracker_ref` / `task_name` / última componente de `persist_ref` si ya existe; paridad con `workspace_init::canonicalize_branch_name` / `default_branch_prefix`. |
| `persist_ref` | `{docs_root}/{task_slug}` donde `docs_root` = `docs/refactor` si `process_name == "refactorization"`, `docs/fixes` si bug-fix, else path features de Cúmulo — misma lógica que `workspace_init`. |
| `target_branch` | Eco de `base_branch` si vacío. |
| `pbi_ref` / `pr_*` / `description` / `document_context` / `process_jurisdiction` / `process_domain_root` | No inventar contenido; permanecen defaultable-exentos sin valor sintético salvo que el contexto de ejecución ya exponga un valor inequívoco (p. ej. `execution_id` en state). |

`RUNTIME_INJECTED` (`cumulo_topology`, `active_norm_pack`, …) sigue fuera de esta función (inyección del runtime).

### 2.3 Semántica de `INPUT_VALIDATION`

- El código `INPUT_VALIDATION` **permanece** para claves verdaderamente irrecuperables (p. ej. `refactor_goal`, `refined_constraints` en `refactorization`).
- Tras defaults, omitir `persist_ref` / `branch_name` / `base_branch` **no** debe producir `INPUT_VALIDATION`.
- Los valores rellenados deben quedar en el objeto `process_inputs` mutado para consumo de fases posteriores.

## 3. Paginación Linear `first ≤ 20` (`K-PAGE` / `D-PAGE` + `D-LIN`)

### 3.1 Cambio puntual

Archivo: `SddIA/tools/linear-tracker-adapter/src/main.rs` · `run_list_issues` (~L708):

```text
ANTES: unwrap_or(20).min(100)
DESPUÉS: unwrap_or(20).min(20)
```

- Default sin `first`: **20**.
- Request `first > 20`: **clamp fail-soft a 20** (no error de negocio).
- Variable GraphQL enviada a `graphql_post` / `build_list_issues_query`: siempre `first ∈ [1,20]` (si `first: 0` o negativo → tratar como default 20).

### 3.2 `LINEAR_TRANSPORT`

- Conservar código para fallos genuinos HTTP/JSON/post (`graphql_post`).
- No tocar ramas `LINEAR_AUTH_REJECTED` / `LINEAR_RATE_LIMITED`.
- No reescribir taxonomía Linear.

## 4. `--seal-capsules` acotado al diff (`K-SEAL` / `D-SEAL`)

### 4.1 Gap actual

`capsule_seal::run_batch`: si `names` ausente → itera **todo** `inventory_indexed_capsules` (tools/skills/daemons + `LIVE_ORGANS` con crate).

### 4.2 Algoritmo

Cuando `inputs.names` es ausente / no-array / array vacío **sin** flag explícito de barrido total (no se introduce barrido total):

1. Resolver `base_branch` = `inputs.base_branch` o `"main"`.
2. Diff activo vía `skill:git-manager` únicamente:
   - `diff_name_only` con `ref_spec = "origin/{base_branch}...HEAD"` (token seguro para `assert_safe_token`).
   - Unión con paths de `status` porcelain (worktree local / untracked).
3. Mapear cada path → nombre de cápsula con helper nuevo `paths_to_capsule_names(repo, paths) -> BTreeSet<String>`:
   - `SddIA/{tools\|skills\|daemons}/<name>/**` → `<name>`
   - `SddIA/{tools\|skills\|daemons}/<name>.md` → `<name>`
   - `SddIA/engine/execute-process/**` → `execute-process`
   - Resto → ignorar
4. Intersectar con inventario indexado que tenga `crate_dir`.
5. Sellar **solo** ese conjunto.
6. Conjunto vacío → `sealed: []`, `count_ok: 0`, `count_err: 0`, exit 0 (éxito vacío; **cero** parches de genome ajenos).

Escape hatch: `names: ["…"]` explícito conserva el filtro actual (sin derivar del diff).

Prohibido: default = inventario completo; git raw.

### 4.3 I/O del CLI seal

La rama `main.rs --seal-capsules` usa el mismo resolver JSON homologado (§1.2).

## 5. Documentación de fase (`K-DOC` / AC-5)

Ya materializados bajo `persist_ref`: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan Diseño. Sin `*.json` paralelos de fase.

## 6. Oráculos mecánicos (Ola 0 — rojo antes de producto)

| ID | Criterio | Oráculo mecánico |
| :--- | :--- | :--- |
| AC-1 `K-IO` | Superficies del alcance vía `sddia-io` v2; TTY fail-fast | `cargo test -p sddia-io`; invocación de `execute-process` (camino stdin/TTY sin `--inputs`) y/o tool del alcance en TTY sin alternativa → `success: false` &lt; 50 ms; pipe/`--request-file` OK |
| AC-2 `K-DEF` | Defaults deterministas anti-`INPUT_VALIDATION` | Test unitario en `execute-process`: proceso con inputs mínimos omitiendo `persist_ref`/`branch_name`/`base_branch` → `apply_deterministic_process_defaults` + `validate_process_inputs` OK; omitir semilla irrecuperable → `code=INPUT_VALIDATION` |
| AC-3 `K-PAGE` | `list_issues.first ≤ 20` | Test en `linear-tracker-adapter`: request `first: 100` → variable GraphQL `first == 20`; sin `first` → 20 |
| AC-4 `K-SEAL` | Seal solo diff activo | Test/fixture `capsule_seal`: diff que toca 1 crate → `sealed` solo ese nombre; diff sin cápsulas → `count_ok=0` y cero genome patches ajenos; `names` explícito sigue filtrando |
| AC-5 `K-DOC` | Artefactos `.md` con frontmatter; sin JSON de fase | Presencia de `clarify.md`/`objectives.md`/`spec.md`/`plan.md` bajo `persist_ref`; ausencia de `clarify.json`/`objectives.json`/`spec.json`/`plan.json` |

Captura en rojo: `{persist_ref}/oracle-red.log` antes de autorizar Ola 1.

## 7. Fuera de alcance (recordatorio)

- Reabrir MAN-57 / MAN-58.
- Migración masiva de cápsulas ajenas.
- Taxonomía Linear amplia / auth / rate-limit.
- Semillas bajo `docs/todos/` (solo `agent:cumulo` / `Kaizen_Alert_Required`).
