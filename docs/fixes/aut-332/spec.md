---
feature_name: aut-332
created: "2026-12-22"
process: bug-fix
phase: design
branch_name: fix/aut-332
persist_ref: docs/fixes/aut-332
pbi_ref: AUT-332
tracker_ref: AUT-332
execution_id: "809f4770-cf34-45c5-b624-fb3f226a2ee3"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-186
  - AUT-183
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-332: `--seal-capsules` honra `--inputs-file` con fail-closed

Entrada: `objectives.md` (misión inyectada) + semilla de runtime **AUT-332**. PersistKind::Fix → `docs/fixes/aut-332` (`sw_cycle_persist` `resolve_persist_ref` kind `bug-fix` slug `aut-332` → `canonical: docs/fixes/aut-332`).
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo extrae un resolutor testeable en la lib, cablea la rama temprana del binario, exige vacunas `--lib` y rebuild KA-TOR-01 de `execute-process`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — rama `fix/aut-332`, `persist_ref`, `execution_id`, misión completa. |
| Semilla runtime AUT-332 | OK — `execute-process --seal-capsules` (L334-356 de `main.rs`) ignora `--inputs-file`; exigir paridad con `--inputs`, fail-closed de fichero y rechazo mutuo si ambos flags contradicen el contrato. |
| Cuerpo Linear AUT-332 | Canal `.SddIA/state/tracker-outbound/AUT-332.jsonl` sólo registra refine/lifecycle; el texto del issue no está materializado vía MCP. ACs anclados a misión + árbol. |
| `SddIA/engine/execute-process/src/main.rs` rama `--seal-capsules` | OK — localiza sólo `--inputs`; `inputs_raw = args.get(i+1)`; llama `parse_inputs_arg`. Cero lectura de `--inputs-file`. |
| `parse_args()` en el mismo `main.rs` | OK — `--process`/`--tool`/`--action`/`--forge` sí leen `--inputs-file`: `fs::read_to_string`, strip BOM `U+FEFF`, `serde_json::from_str`. Si el flag de fichero está presente, `parse_args` ignora `--inputs` (precedencia silenciosa). Esa rama **no** cubre `--seal-capsules` porque `main` sale antes. |
| `parse_inputs_arg` | OK — con valor: `serde_json::from_str`; sin `--inputs`: `read_capsule_json_from_args(&args, true)` (contrato cápsula v2: `--request-file` / env / stdin). |
| `capsule_seal::run_cli` / `run_batch` | OK — consume el `Value` ya resuelto (`dry_run`, `names`, `profile`, …). El defecto está en la aduana CLI, no en el sellado. |
| `SddIA/norms/capsule-json-io.md` | OK — atajos CLI `--inputs` / `--inputs-file` del orquestador; `--seal-capsules` sin `names` sella el diff activo. |
| `hook_common.sh` | OK — hooks invocan `--process … --inputs-file` (pasa por `parse_args`). El hueco es el atajo `--seal-capsules`. |
| `execute-process` crate | OK — lib + bin; tests `--lib` no alcanzan `main.rs`. Hace falta extraer el resolutor a la lib. |
| MCP `git_status` | `?? docs/fixes/aut-332/` |
| MCP `sw_cycle_persist` | `persist_ref: docs/fixes/aut-332`, `legacy_alias: false`. |
| `sddia-qa` / `cargo` / `rg` en Diseño | `rg` y `python3` denegados por Cerbero MCP. `cargo` no se invoca. Oráculos de compilación y CLI quedan a Tekton en host autorizado. |

Carga Dedalo: `SddIA/core/cumulo.paths.json` leído (SSOT topológico); `features-documentation-pattern` v1.3.0 + proceso `bug-fix` como pack activo; RBAC Tekton (`ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`) cubre `skill:filesystem-manager`, `skill:git-manager` y `skill:shell-executor`. Requisitos mecanizables: no escala a Mayeuta.

## Problema

La rama temprana de `main` atiende `--seal-capsules` **antes** de `parse_args`:

```text
--seal-capsules [--inputs JSON | --inputs-file PATH]
  → main localiza sólo --inputs
  → parse_inputs_arg(raw | None)
  → --inputs-file PATH queda invisible
  → si no hay --inputs, cae a stdin / {} (empty_stdin_as_empty_obj)
  → run_cli sella con inputs por defecto, no con el fichero pedido
```

El camino `--process … --inputs-file` sí lee el fichero. Operadores, hooks y smokes que ya usan `--inputs-file` para no meter JSON en argv no pueden usar el mismo atajo con `--seal-capsules`.

Impacto: sellado silencioso con payload vacío o stdin; `dry_run` / `names` / `profile` del fichero ignorados; falsa sensación de paridad CLI.

## Reproducción (locked)

1. `fs_read` `SddIA/engine/execute-process/src/main.rs` → rama `--seal-capsules`: único lookup `position(|a| a == "--inputs")`; cero `--inputs-file`.
2. `fs_read` el mismo fichero → `parse_args` sí ramifica `inputs_file` con `read_to_string` + BOM + `from_str`.
3. `fs_read` `capsule_seal.rs` `run_cli` → usa el `Value` recibido; no relee argv.
4. En host autorizado, fichero TempDir `{"dry_run":true,"names":["execute-process"]}` e invocar `execute-process --seal-capsules --inputs-file <path>` → hoy **no** aplica `dry_run`/`names` del fichero (cae a defaults / stdin).

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Early-exit | `main` despacha `--seal-capsules` sin pasar por `parse_args` |
| Lookup | sólo `--inputs`; `--inputs-file` no se consulta |
| Fallback | `parse_inputs_arg(None)` → cápsula stdin / `{}` |
| SSOT fichero existente | algoritmo de `parse_args` (`read_to_string`, BOM, `from_str`, fail si I/O o JSON) |
| Testabilidad | resolución vive en el binario; `--lib` no la cubre |
| Dual flag en `parse_args` | fichero gana y `--inputs` se descarta; la misión exige rechazo mutuo en `--seal-capsules` |

## Directrices (D1–D8)

| ID | Decisión |
|----|----------|
| **D1** | `--seal-capsules --inputs-file <ruta>` carga el JSON del fichero con el **mismo** algoritmo que `parse_args --inputs-file`: `read_to_string`, strip BOM `U+FEFF`, `serde_json::from_str`. El `Value` resultante es el input de `run_cli`. |
| **D2** | Paridad con `--inputs`: el mismo JSON en argv (`--inputs '<json>'`) y en fichero (`--inputs-file`) produce el mismo `Value`. `--inputs` conserva `serde_json::from_str` sobre el token (sin strip BOM de argv). |
| **D3** | Fail-closed de fichero: ruta ausente, directorio, permiso denegado u otro I/O → error `--inputs-file {path}: {e}` y `exit 1`. JSON inválido o fichero vacío → `JSON inválido: …` y `exit 1`. Prohibido caer a stdin/`{}` cuando `--inputs-file` está presente. |
| **D4** | `--inputs` o `--inputs-file` presentes **sin** token siguiente → fail-closed (`--inputs requiere valor` / `--inputs-file requiere valor`). El defecto actual de `--inputs` sin valor (tratarlo como ausencia y caer a stdin) se cierra en esta rama. |
| **D5** | Rechazo mutuo: si `--inputs` y `--inputs-file` aparecen juntos en argv de `--seal-capsules`, abortar **antes** de sellar. Contrato de exclusión: dos fuentes equivalentes no se combinan ni se priorizan en silencio. Mensaje estable que nombre ambos flags. Aplica aunque el JSON del fichero y el de argv coincidan. |
| **D6** | Si no hay `--inputs` ni `--inputs-file`, conservar el fallback actual `parse_inputs_arg(None)` → `read_capsule_json_from_args`. `--seal-capsules` sigue aceptando cualquier `Value` JSON (objeto, array, escalar), igual que hoy; la puerta `debe ser objeto` de `--process` no se copia aquí. |
| **D7** | Extraer el resolutor a la lib (`execute_process::engine::…`) para vacunas `--lib`. `main.rs` sólo invoca el helper y, si `Ok`, `capsule_seal::run_cli`. `parse_args` puede reutilizar el lector de fichero; **no** cambia la precedencia silenciosa de `--process`/`--tool` en este fix. |
| **D8** | Vacunas `--lib` prefijo `aut332_`. Rebuild KA-TOR-01 de `execute-process` (debug + release). Cero cambios en `capsule_seal` de inventario/targets. Cero `docs/todos/`. |

Mapa locked post-fix para `--seal-capsules`:

| argv | Resultado |
|------|-----------|
| `--inputs '<json>'` | `Value` parseado; `run_cli` lo consume |
| `--inputs-file <path>` válido | mismo `Value` que `--inputs` con ese JSON |
| `--inputs-file` ausente / ilegible / JSON inválido | `Err`, `exit 1`, sin sellado |
| `--inputs` y `--inputs-file` juntos | `Err` mutuo, `exit 1`, sin sellado |
| ninguno de los dos | fallback cápsula actual |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` de la rama `--seal-capsules` mostrando lookup exclusivo de `--inputs`.
2. `fs_read` de `parse_args` mostrando la rama `--inputs-file` que el early-exit no alcanza.
3. Si el host autorizado lo permite: invocar el ELF actual con `--seal-capsules --inputs-file` apuntando a un JSON con `dry_run: true` y afirmar que el stdout **no** refleja ese `dry_run` (o que la rama ni siquiera abre el fichero). Vacuna `aut332_` en rojo, añadida antes del parche, es evidencia Ola 0 válida.

Queda prohibido mutar el resolutor de sellado hasta capturar ese rojo.

### L1 — Resolutor en lib (AC-1, AC-2, AC-3, AC-4)

Nuevo módulo de engine (nombre canónico: `cli_inputs`), exportado desde `engine/mod.rs`:

```text
pub fn resolve_seal_capsule_inputs(args: &[String]) -> Result<Value, String>
```

Algoritmo locked:

1. Detectar presencia de `--inputs` y `--inputs-file` (tokens exactos).
2. Ambos presentes → `Err` D5 (sin I/O de sellado).
3. Sólo `--inputs-file` → exigir valor; leer fichero D1/D3.
4. Sólo `--inputs` → exigir valor; `serde_json::from_str` D2; JSON inválido → `Err`.
5. Ninguno → fallback D6, reutilizando la misma lectura cápsula que `parse_inputs_arg(None)` (inyectar `args` al helper; dejar de re-leer `env::args()` dentro del fallback de esta rama).

El helper recibe `args` para tests herméticos (sin spawnear el proceso en las vacunas de parseo).

### L2 — Cableado `main.rs` (AC-1, AC-5)

Sustituir el bloque L334-356 por:

```text
resolve_seal_capsule_inputs(&args)
  Err → stderr + exit 1
  Ok(inputs) → find_repo_root + load_hierarchical_env + capsule_seal::run_cli
```

`run_cli` / `run_batch` / `seal_one` permanecen.

### L3 — Vacunas (AC-1…AC-4)

Vacunas `--lib` TempDir, prefijo `aut332_`, nombres ≤ 128 B:

| Vacuna | Oráculo |
|--------|---------|
| `aut332_seal_inputs_from_inputs_flag` | args con `--seal-capsules --inputs {"dry_run":true,"names":["x"]}` → `Ok` con ese objeto. |
| `aut332_seal_inputs_from_inputs_file` | mismo JSON en TempDir + `--inputs-file <path>` → `Ok` **igual** al de `--inputs`. |
| `aut332_seal_inputs_file_missing_fail_closed` | ruta inexistente → `Err` que contiene `--inputs-file` y la ruta. |
| `aut332_seal_inputs_file_invalid_json_fail_closed` | fichero `not-json` o vacío → `Err` `JSON inválido`. |
| `aut332_seal_inputs_file_unreadable_fail_closed` | ruta = directorio TempDir → `Err` fail-closed (I/O). |
| `aut332_seal_inputs_both_flags_rejected` | `--inputs '{}'` **y** `--inputs-file <path>` → `Err` mutuo; no depende de que el fichero exista. |
| `aut332_seal_inputs_flag_requires_value` | `--inputs` o `--inputs-file` al final de argv → `Err` «requiere valor». |

Regresión: `aut186_*` de `capsule_seal` sigue verde.

Comandos (host autorizado; Cerbero MCP deniega `cargo`):

```text
sddia-qa run-cargo-test --json -- -p execute-process --lib aut332_
sddia-qa run-cargo-test --json -- -p execute-process --lib aut186_
```

Humo CLI post-rebuild (host autorizado; no sustituye las vacunas):

```text
execute-process --seal-capsules --inputs-file <tmp.json con dry_run true y names acotados>
# stdout JSON dry_run true; no sella de verdad
execute-process --seal-capsules --inputs '{...mismo json...}'
# mismo dry_run / names
execute-process --seal-capsules --inputs-file /no/existe.json
# exit 1; stderr fail-closed
execute-process --seal-capsules --inputs '{}' --inputs-file <tmp.json>
# exit 1; rechazo mutuo
```

Rebuild KA-TOR-01:

```text
cargo build --manifest-path SddIA/Cargo.toml -p execute-process
cargo build --release --manifest-path SddIA/Cargo.toml -p execute-process
sddia-qa verify-compiled-capsules --json
```

KZ-PRM-05: el diff toca el crate del orquestador residente → `cargo build --workspace` y `cargo build --workspace --release`; reinicio systemd `sddia-*` y `eda_event_token_hygiene` según norma, en host autorizado.

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `--seal-capsules --inputs-file <json>` aplica el payload del fichero con paridad respecto a `--inputs` del mismo JSON. | Vacuna `aut332_seal_inputs_from_inputs_file` + igualdad con `aut332_seal_inputs_from_inputs_flag`. Ola 0: la rama ignora `--inputs-file`. |
| **AC-2** | `--inputs` sigue parseando el JSON de argv y alimentando `run_cli`. | Vacuna `aut332_seal_inputs_from_inputs_flag`. |
| **AC-3** | Fichero ausente, ilegible, vacío o JSON inválido → fail-closed (`exit` de error / `Err`); cero fallback stdin/`{}`. | Vacunas `aut332_seal_inputs_file_missing_fail_closed`, `aut332_seal_inputs_file_invalid_json_fail_closed`, `aut332_seal_inputs_file_unreadable_fail_closed`. |
| **AC-4** | `--inputs` y `--inputs-file` juntos → rechazo mutuo fail-closed, sin sellar. Flag sin valor → fail-closed. | Vacunas `aut332_seal_inputs_both_flags_rejected` y `aut332_seal_inputs_flag_requires_value`. |
| **AC-5** | Resolutor vive en la lib; `main.rs` lo invoca; `run_cli` intacto; vacunas `--lib aut332_`; rebuild `execute-process`; KA-TOR-01; cero `docs/todos/`. | `fs_read` post-forja; `run-cargo-test aut332_`; porcelain git-manager; `verify-compiled-capsules --json`. |

## Fuera de alcance

- Unificar `--inputs-file` en las otras ramas tempranas (`--publish-ecst`, `--query-events`, `--subscribe-events`, dead-letter, `--reset-subscriber-delivery`).
- Cambiar la precedencia silenciosa de `parse_args` cuando `--process` recibe ambos flags.
- Exigir que el JSON de sellado sea objeto.
- Mutar inventario, `names`, expansión inversa o `run_batch`.
- Reescribir `capsule-json-io.md` (atajos ya declarados; el SSOT de este defecto es el CLI).
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_DIFF_SEAL*`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/cli_inputs.rs` | **Nuevo.** `resolve_seal_capsule_inputs` + vacunas `aut332_` |
| `SddIA/engine/execute-process/src/engine/mod.rs` | `pub mod cli_inputs` |
| `SddIA/engine/execute-process/src/main.rs` | Rama `--seal-capsules` delega en el helper |
| `docs/fixes/aut-332/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** `parse_args` de `--process`/`--tool`/`--action`; fallback cápsula si no hay `--inputs*`; `capsule_seal::run_cli`; tests `aut186_*`.

Opcional no bloqueante: `parse_args` reutiliza el lector de fichero del nuevo módulo **sin** alterar su precedencia.

## Impacto en Documentación

- `impacts_doc: false`. El contrato vivo es el CLI + esta spec. `capsule-json-io.md` ya declara los atajos `--inputs` / `--inputs-file`.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-332** |
| Sellado por diff / `names` | **AUT-186** |
| Wrapper / `--inputs-file` en `--process` | **AUT-183** |
| I/O JSON cápsula | `SddIA/norms/capsule-json-io.md` |
| Tormenta binaria | `KA-TOR-01` |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` |

## Nota canal Linear

Cuerpo del issue **AUT-332** no materializado vía adaptador Linear/MCP. Diseño anclado en semilla inyectada + `objectives.md` + evidencia de árbol.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla S); handoff a Tekton vía `plan.md`.
