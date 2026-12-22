---
feature_name: aut-324
created: "2026-12-22"
process: bug-fix
phase: design
branch_name: fix/aut-324
persist_ref: docs/fixes/aut-324
pbi_ref: AUT-324
tracker_ref: AUT-324
execution_id: "e0df991b-c303-413b-ade2-402c973350dc"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - MAN-60
  - MAN-61
  - AUT-241
  - AUT-257
  - AUT-272
---

# Spec — AUT-324: contexto RBAC, identidad de cápsula y ELF `sw-cycle-persist`

Entrada: `objectives.md` (misión inyectada). PersistKind::Fix → `docs/fixes/aut-324`.
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint de tareas porque el arreglo cruza genoma, Cargo, descubrimiento QA y tres consumidores shell.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión, rama `fix/aut-324`, `execution_id` |
| Cuerpo Linear AUT-324 | No materializado en esta sesión (MCP sin adaptador Linear). ACs de diseño anclados a la misión + evidencia de árbol + MAN-60. |
| `SddIA/tools/sw-cycle-persist.md` | OK — `name: sw-cycle-persist`, `context: software-engineering`, `domain_origin: codex-software-engineering`, uuid `c4a8f2e1-9b3d-4e7a-8c1f-2d5e6a7b8c9d`, version `1.0.0`, hash `sha256:ca79123718ce6dcbbc3146bf6902f217859c7a598760302ec11ba4e29a1eccfd` |
| `SddIA/norms/execution-contexts.md` | OK — matriz S+ sin token `software-engineering`; `filesystem-ops` cubre lectura/escritura de artefactos |
| `SddIA/tools/index.md` | OK — fila `sw-cycle-persist.md` con `context` = `software-engineering` |
| `SddIA/tools/sw-cycle-persist/Cargo.toml` | OK — `[package] name = "sw-cycle-persist-capsule"`; `[[bin]] name = "sw-cycle-persist-capsule"` |
| Librería `crates/sw-cycle-persist/Cargo.toml` | OK — package `sw-cycle-persist` (colisión de nombre de package en el workspace) |
| `SddIA/Cargo.lock` | OK — coexisten packages `sw-cycle-persist` y `sw-cycle-persist-capsule` |
| MAN-60 `implementation.md` | OK — contrato histórico: package `sw-cycle-persist-capsule`, bin `sw-cycle-persist` |
| `capabilities_manifest.rs` | OK — `discover_crates` usa `[package] name` como `slug`; `genome_text` busca `{slug}.md`; `first_elf_rel` busca ELF `{slug}` |
| `verify_compiled_capsules.rs` | OK — mismo descubrimiento por package name; hoy PASS porque el ELF se llama como el package |
| Corrida `sddia-qa capabilities-manifest --json` (Diseño) | OK — ítem único de ciclo: `slug=sw-cycle-persist-capsule`, `uuid=e5da27d2-969b-57e1-b126-d1b57a60380f`, `version=0.1.0`, `elf_rel=SddIA/target/release/sw-cycle-persist-capsule`, `io_contracts=[]` |
| Corrida `sddia-qa verify-compiled-capsules --json` (Diseño) | OK — `success: true`; found `name=sw-cycle-persist-capsule`, `crate_path=SddIA/tools/sw-cycle-persist` |
| Corrida `sddia-qa verify-tools-index --json` (Diseño) | OK — `success: true` (el gate no cruza la columna `context`) |
| `sddia_shell_lib.sh` `_sddia_resolve_persist_ref` | OK — busca `SddIA/target/{release,debug}/sw-cycle-persist` con `[[ -x ]]` |
| `hook_common.sh` `resolve_persist_ref` | OK — misma ruta y mismo `[[ -x ]]` |
| `test-linear-todos-intake-gate.sh` | OK — misma ruta y mismo `[[ -x ]]` |
| Disco `SddIA/target/release/` | OK — coexisten ELF `sw-cycle-persist` y `sw-cycle-persist-capsule` |
| Disco `SddIA/target/debug/` | OK — `sw-cycle-persist-capsule.d` presente; **ausentes** los ELF `sw-cycle-persist` y `sw-cycle-persist-capsule` |
| `capsule_paths.rs` | OK — resolución nativa por nombre de invocación `sw-cycle-persist` bajo `compiled_capsules`; `locate_capsule_crate_dir` cae al directorio `SddIA/tools/{name}` |
| MCP `git_status` | `?? docs/fixes/aut-324/` |
| `cargo` / `rg` en Diseño | Cerbero MCP deniega `cargo` y `rg`. Oráculos de compilación quedan a Tekton en host autorizado. |

## Problema

La tool de ciclo documental tiene identidad canónica `sw-cycle-persist` (genoma, índice, `entityId`, consumidores shell, `capsule_paths`). Tres desalineaciones rompen RBAC, inventario y resolución ELF:

1. **Contexto fuera de matriz.** `sw-cycle-persist.md` declara `context: software-engineering`. Ese token no existe en `execution-contexts.md`. Cerbero trata contextos ajenos a la matriz como alucinación. El índice replica el mismo valor. `domain_origin: codex-software-engineering` sí es origen de dominio y se conserva.
2. **Nombre de binario derivado al package Cargo.** MAN-60 fijó package `sw-cycle-persist-capsule` (el package `sw-cycle-persist` ya pertenece a la librería) y bin `sw-cycle-persist`. El `Cargo.toml` vivo nombra el bin igual que el package. `cargo build -p sw-cycle-persist-capsule` produce `SddIA/target/{profile}/sw-cycle-persist-capsule`.
3. **Consumidores buscan el nombre canónico.** Shell/hooks/test y `execute-process` resuelven `.../sw-cycle-persist`. En release, un ELF residual `sw-cycle-persist` puede enmascarar el drift. En debug no hay ELF canónico: la cápsula no se resuelve y el fallback de disco entra en juego. `capabilities-manifest` publica slug/uuid/versión del package, no del genoma.

Impacto: inventario QA mentiroso, Cerbero sin contexto válido, hooks/lab que invocan un fósil o caen al fallback, y `verify-compiled-capsules` anclado al alias Cargo.

## Reproducción (locked)

1. `fs_read` `SddIA/tools/sw-cycle-persist.md` → `context: software-engineering`.
2. `fs_read` `SddIA/tools/sw-cycle-persist/Cargo.toml` → `[[bin]] name = "sw-cycle-persist-capsule"`.
3. `SddIA/target/release/sddia-qa capabilities-manifest --json` → ítem `slug=sw-cycle-persist-capsule` (uuid distinto del genoma).
4. `fs_list` `SddIA/target/debug` → sin ELF `sw-cycle-persist`.
5. Los tres consumidores shell buscan `.../sw-cycle-persist` con `[[ -x ]]` y no consultan `compiled_capsules.profiles`.

Ola 0 captura este rojo **antes** de mutar genoma, Cargo, QA o shell.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Identidad genoma | `name: sw-cycle-persist`; crate dir `SddIA/tools/sw-cycle-persist/` |
| Package cápsula | `sw-cycle-persist-capsule` — obligatorio mientras la librería use package `sw-cycle-persist` |
| Bin vivo | `sw-cycle-persist-capsule` — regresión respecto de MAN-60 |
| Package librería | `sw-cycle-persist` — no renombrar en este fix |
| Descubrimiento QA | slug = package name → genoma `sw-cycle-persist-capsule.md` ausente → uuid v5 `e5da27d2-…` y version Cargo `0.1.0` |
| Consumidores | literales `sw-cycle-persist` + `[[ -x ]]` |
| Runtime nativo | `resolve_capsule_native(..., "sw-cycle-persist")` busca ELF canónico |
| Contexto | `software-engineering` ∉ matriz Cerbero; operaciones de la tool son persistencia de artefactos de ciclo |

Cadena causal:

```text
package capsule ≠ librería
  → [[bin]] copió el package (drift vs MAN-60)
  → ELF = sw-cycle-persist-capsule
  → QA inventaría el alias; shell/runtime buscan sw-cycle-persist
  → debug miss / release fósil / manifiesto con uuid ajeno al genoma

context: software-engineering
  → fuera de execution-contexts.md
  → Cerbero no puede cruzar RBAC de tool:sw-cycle-persist
```

## Directrices (D1–D6)

| ID | Decisión |
|----|----------|
| **D1** | Identidad canónica única: `sw-cycle-persist` (genoma, índice, `entityId`, ELF, consumidores, ítems QA). |
| **D2** | Conservar `[package] name = "sw-cycle-persist-capsule"`. Renombrar el package de la cápsula a `sw-cycle-persist` colisiona con la librería. Restaurar `[[bin]] name = "sw-cycle-persist"`. |
| **D3** | `capabilities_manifest.rs` y `verify_compiled_capsules.rs` resuelven slug así: si existe `{parent}/{dirname}.md`, slug = dirname del crate; si no, `[[bin]] name` si está declarado; si no, package name. Para esta tool el dirname y el genoma coinciden. El resto del catálogo (dirname = package) no cambia. |
| **D4** | Contexto del genoma y de la fila de índice: `filesystem-ops`. Conservar `domain_origin`. Resellar `hash_signature` vía `entity-manager` (`lifecycle_operation: update`, `entity_class: tool`). Tekton no acepta hash `idempotent` como mutación aplicada. |
| **D5** | Búsqueda ELF en los tres shell: helper único en `sddia_shell_lib.sh` que lee `compiled_capsules.native_root` + `profiles` de Cúmulo (fallback `SddIA/target` + `release`/`debug`), exige `_sddia_is_native_elf`, nombre `sw-cycle-persist`. `hook_common.sh` y el test reutilizan el helper. Sin fallback al alias `sw-cycle-persist-capsule`. |
| **D6** | Tras rebuild, el ELF canónico es `.../sw-cycle-persist`. Un residual `sw-cycle-persist-capsule` en `target/` no es SSOT; no se versiona `target/`. KA-TOR-01: recompilar cápsula y `sddia-qa`. |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` genoma: `context: software-engineering`.
2. `fs_read` `Cargo.toml` de la cápsula: bin = `sw-cycle-persist-capsule`.
3. `sddia-qa capabilities-manifest --json`: ítem slug `sw-cycle-persist-capsule`.
4. `fs_list` debug: ELF canónico ausente.
5. `fs_read` de los tres shell: búsqueda `sw-cycle-persist` + `[[ -x ]]`.

No mutar producto hasta capturar ese rojo.

### L1 — Contexto RBAC (AC-1)

- `SddIA/tools/sw-cycle-persist.md`: `context: "filesystem-ops"`.
- Fila en `SddIA/tools/index.md`: columna `context` = `filesystem-ops`.
- `entity-manager` update de `tool` / `sw-cycle-persist`; `hash_signature` nuevo ≠ `sha256:ca79123718ce6dcbbc3146bf6902f217859c7a598760302ec11ba4e29a1eccfd`.

### L2 — Binario canónico (AC-2)

En `SddIA/tools/sw-cycle-persist/Cargo.toml`:

```toml
[package]
name = "sw-cycle-persist-capsule"

[[bin]]
name = "sw-cycle-persist"
path = "src/main.rs"
```

`cargo test -p sw-cycle-persist-capsule` sigue siendo el oráculo de crate. `cargo build -p sw-cycle-persist-capsule` debe emitir ELF `sw-cycle-persist`.

### L3 — Descubrimiento QA (AC-3)

Ajustar `discover_crates` / slug en:

- `SddIA/tools/sddia-qa/src/capabilities_manifest.rs`
- `SddIA/tools/sddia-qa/src/verify_compiled_capsules.rs`

Vacuna `--lib` (TempDir, nombres ≤ 128 B): crate dir `sw-cycle-persist`, package `sw-cycle-persist-capsule`, genoma `sw-cycle-persist.md` con uuid fijo, ELF `sw-cycle-persist` → manifiesto `slug=sw-cycle-persist`, uuid del genoma, `elf_rel` canónico.

Post-rebuild en el piloto: `capabilities-manifest --json` emite slug `sw-cycle-persist`, uuid `c4a8f2e1-9b3d-4e7a-8c1f-2d5e6a7b8c9d`, version `1.0.0`, `elf_rel` terminado en `/sw-cycle-persist`. `verify-compiled-capsules --json` found `name=sw-cycle-persist`.

### L4 — Consumidores shell (AC-4)

Helper `_sddia_resolve_sw_cycle_persist_bin` (o equivalente) en `sddia_shell_lib.sh`. Sustituir los bucles `[[ -x ]]` en:

- `SddIA/scripts/common/sddia_shell_lib.sh` (`_sddia_resolve_persist_ref`)
- `SddIA/scripts/qa/git-hooks/hook_common.sh` (`resolve_persist_ref`)
- `SddIA/scripts/qa/test-linear-todos-intake-gate.sh` (`resolve_cycle_artifact_path`)

El test sigue sourceando `hook_common.sh` (que ya sourcea `sddia_shell_lib.sh`).

### L5 — Rebuild y regresión (AC-5)

```text
cd SddIA && cargo test -p sw-cycle-persist-capsule
cargo test -p sddia-qa --lib aut324_
cargo build -p sw-cycle-persist-capsule -p sddia-qa
cargo build --release -p sw-cycle-persist-capsule -p sddia-qa
SddIA/target/release/sddia-qa capabilities-manifest --json
SddIA/target/release/sddia-qa verify-compiled-capsules --json
SddIA/target/release/sddia-qa verify-tools-index --json
bash SddIA/scripts/qa/test-linear-todos-intake-gate.sh
```

Envelope de humo (cuando el ELF canónico exista):

```json
{"meta":{"schemaVersion":"2.0","entityKind":"tool","entityId":"sw-cycle-persist"},"request":{"op":"resolve_persist_ref","kind":"bug-fix","slug":"aut-324"}}
```

Resultado esperado: `persist_ref` = `docs/fixes/aut-324`.

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Genoma e índice declaran `context: filesystem-ops`; `domain_origin` intacto; hash resellado. | MCP `fs_read` de ambos `.md`. Ola 0: contexto `software-engineering`. `entity-manager` handoff con hash nuevo. |
| **AC-2** | Package de cápsula sigue `sw-cycle-persist-capsule`; bin y ELF se llaman `sw-cycle-persist`. Librería intacta. | `fs_read` `Cargo.toml`; `fs_list` `SddIA/target/{release,debug}` post-build: presente `sw-cycle-persist`. |
| **AC-3** | Manifiesto y verify-compiled usan slug/ELF canónicos; uuid/versión del genoma. | `sddia-qa capabilities-manifest --json` + `verify-compiled-capsules --json`. Vacuna `aut324_*` en `cargo test -p sddia-qa --lib`. Ola 0: slug alias Cargo. |
| **AC-4** | Los tres shell resuelven ELF canónico vía helper + `_sddia_is_native_elf` + perfiles Cúmulo. | `fs_read` de los tres ficheros; `bash SddIA/scripts/qa/test-linear-todos-intake-gate.sh`. Humo `resolve_persist_ref` kind `bug-fix` slug `aut-324`. |
| **AC-5** | `verify-tools-index --json` sigue `success: true`; ops de librería/cápsula sin cambio de contrato; cero `docs/todos/`. | `sddia-qa verify-tools-index --json`; `cargo test -p sw-cycle-persist-capsule`; porcelain de entrega vía git-manager. |

## Fuera de alcance

- Renombrar el package de la librería o el de la cápsula.
- Añadir `software-engineering` a la matriz Cerbero.
- Cambiar ops, schemaVersion, PersistRef o cableado Fase 1 de MAN-60 más allá de este drift.
- Reescribir `execute-process` `capsule_paths.rs` (el fallback por directorio ya localiza el crate canónico).
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/tools/sw-cycle-persist.md` | `context` → `filesystem-ops`; hash vía entity-manager |
| `SddIA/tools/index.md` | columna `context` de la fila |
| `SddIA/tools/sw-cycle-persist/Cargo.toml` | `[[bin]] name = "sw-cycle-persist"` |
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | slug canónico + vacuna |
| `SddIA/tools/sddia-qa/src/verify_compiled_capsules.rs` | mismo slug/ELF canónico |
| `SddIA/scripts/common/sddia_shell_lib.sh` | helper ELF + uso en `_sddia_resolve_persist_ref` |
| `SddIA/scripts/qa/git-hooks/hook_common.sh` | usar helper |
| `SddIA/scripts/qa/test-linear-todos-intake-gate.sh` | usar helper |
| `docs/fixes/aut-324/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** package names, librería, `main.rs` de la cápsula, `entityId`, ops.

## Remisiones

| Ítem | Destino |
|------|---------|
| Arquitectura cápsula/bin | **MAN-60** |
| Consumidores persist_ref | **MAN-61** |
| NA / validación | **AUT-241** |
| Manifiesto de capacidades | **AUT-257** / **AUT-272** |
| Matriz RBAC | `execution-contexts.md` |
| Identidad tools | `tools-contract.md` §3 (`SddIA/tools/{name}/`) |
| Rutas compiladas | `cumulo.paths.json` `compiled_capsules` |
| Tormenta binaria | `KA-TOR-01` |

## Nota canal Linear

Cuerpo del issue **AUT-324** no materializado vía adaptador Linear/MCP. Diseño anclado en `objectives.md` + evidencia de árbol + corridas `sddia-qa` de esta sesión.
