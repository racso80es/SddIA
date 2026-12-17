---
feature_name: aut-281
created: "2026-12-17"
process: bug-fix
phase: design
branch_name: fix/aut-281
persist_ref: docs/fixes/aut-281
tracker_ref: AUT-281
execution_id: "6b4ddc7e-17f8-4d34-a0ae-3d70563344ca"
priority: high
effort_est: M
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-186
  - AUT-273
  - AUT-187
  - AUT-261
  - AUT-264
---

# Spec — AUT-281: recycle post-merge sella cápsulas compiladas fuera de LIVE_ORGANS (KA-TOR-01)

Entrada: `objectives.md` (misión truncada en «sellado man») + semilla orquestador (criterio completo) + código vivo.
Fix quirúrgico en recycle + descubrimiento por `[package] name` + inventario de sellado. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — `persist_ref` / `execution_id` / `branch_name` / proceso alineados; misión cortada; completar con semilla |
| Semilla orquestador | OK — stale post-accept-pr en bins fuera de `LIVE_ORGANS` (ciclo 2026-12-K: AUT-261/AUT-264); anclas `runtime_recycle` / `capsule_seal` / `verify_compiled_capsules` / `merge_touches_live_organs` |
| Código vivo | OK — `maybe_recycle_after_merge`; `inventory_indexed_capsules`; `run_batch` filtra por inventario; `expand_seal_targets_with_inverse_path_deps`; `check_binary_freshness` post-AUT-273 |
| Precedentes | OK — AUT-186 (diff-tree + sellado inverso **dentro** del inventario; recycle pasaba `names: LIVE_ORGANS` y **omite** expansión); AUT-273 (detección stale fuera de LIVE; no cura post-merge) |
| `plan.md` | **No emitido** — 2–3 touchpoints de producto; sin L-olas de proceso |
| Auditoría Tiempo 1 | OK — dos correcciones vinculantes integradas abajo (a, b) |

Nota MCP 1×N: `fs_*` del `sddia-workspace-server` materializa bajo el `project_root` del piloto (cwd Core / cache workspace). `objectives.md` vive en instance-root `docs/fixes/aut-281/`; este `spec.md` se proyecta al mismo `persist_ref` relativo. Runtime/PPR proyecta PersistKind::Fix — no editar `_agent_handoff.md`.

## Correcciones de auditoría (Tiempo 1)

| ID | Corrección vinculante |
|----|------------------------|
| **(a)** | Sustituir el gate exclusivo `merge_touches_live_organs` en `runtime_recycle.rs` por el helper puro `compute_recycle_targets(repo, &paths, &inventory)`. Cubre `sddia-telemetry-rollup` y crates hoja no-LIVE: impacto directo si `&paths` intersecta `crate_dir` (frontera `/`, sin colisión `foo` / `foo-bar`), cierre inverso `expand_seal_targets_with_inverse_path_deps` sobre el inventario ampliado (cualquier lib `path`, incluidos `SddIA/sddia-io/` y `SddIA/engine/sddia-telemetry-rollup/`, sin lista blanca estática) y fan-out si `&paths` toca `SddIA/Cargo.toml` o `SddIA/Cargo.lock`. Targets vacíos → `skipped: true`, `reason: merge_sin_capsulas_afectadas`. |
| **(b)** | Actualizar `capsule_paths.rs`: `locate_capsule_crate_dir` y `compute_capsule_source_digest` descubren crates binarios por `[package] name` sobre `SCAN_ROOTS` (`SddIA/{engine,skills,tools,daemons,interfaces}` con `src/main.rs` + `Cargo.toml`). Cubre cápsulas sin `.md` y `package_name != dir_name` (`sw-cycle-persist-capsule` en `SddIA/tools/sw-cycle-persist/`). |

## Problema

Tras `accept-pr` que fusiona cambios en crates compartidos (`SddIA/sddia-io/`, `SddIA/engine/sddia-telemetry-rollup/`, `SddIA/Cargo.lock`, …):

1. El recycle histórico exige `merge_touches_live_organs` y, cuando corre, recompila y sella **solo** `LIVE_ORGANS` (`names: LIVE_ORGANS` en `run_batch`).
2. Un crate hoja no-LIVE, o un consumidor de `sddia-telemetry-rollup` / `sddia-io`, queda fuera de ese gate y de ese conjunto.
3. Binarios compilados **fuera** de `LIVE_ORGANS` (p. ej. `file-tracker-adapter`, `manage-event-receipt`, `read-event-subscriptions`, `sw-cycle-persist-capsule`, `transit-event-payload`) siguen con ELF/testigo viejos o sin testigo.
4. `verify_compiled_capsules` / KA-TOR-01 (post-AUT-273) marca `source_newer_than_binary` o `elf_drift` → rompe Paso 0 / peaje; hace falta build+seal **manual**.
5. `locate_capsule_crate_dir` solo mira `SddIA/{tools,skills,daemons}/{name}`: no resuelve `sw-cycle-persist-capsule`.

Evidencia de ciclo: 2/6 PBIs 2026-12-K (AUT-261, AUT-264).

## Reproducción (locked)

```text
# Tras accept-pr que toca SddIA/sddia-io/ (o telemetry-rollup / Cargo.lock)
# sin rebuild/seal de tools no-LIVE:
sddia-qa verify-compiled-capsules --json
# Esperado (rojo): stale_count > 0; reasons *:source_newer_than_binary y/o *:elf_drift
# en nombres fuera de LIVE_ORGANS (p. ej. file-tracker-adapter)
```

Contraste: solo `LIVE_ORGANS` frescos tras el recycle histórico; KA-TOR-01 exige paridad de **todo** el conjunto descubierto (`binary_count == crate_count`, `stale_count: 0`).

Ola 0: capturar evidencia reproducible pre-fix → `{persist_ref}/oracle-red.log` (KZ-PRM-01) antes de editar `.rs`.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Gate recycle | `merge_touches_live_organs` no ve el crate hoja ni el fan-out real de consumidores; el recycle histórico **sí** corre solo cuando ese predicado es true y entonces sella únicamente `LIVE_ORGANS`. |
| Build/seal F4 | `runtime_recycle.rs`: `cargo build -p` × `LIVE_ORGANS` + `run_batch` con `names: LIVE_ORGANS`. |
| Escape hatch AUT-186 D4 | Con `names` no vacío, `resolve_seal_targets` **no** expande dependientes path inversos. La expansión se calcula en recycle **antes** de pasar `names`. |
| Inventario ciego | `inventory_indexed_capsules` solo stems `*.md` en tools/skills/daemons + `LIVE_ORGANS`. Cápsulas compiladas **sin** `.md` quedan fuera del loop de `run_batch` (itera `inventory`, no `names` sueltos). |
| Descubrimiento | `locate_capsule_crate_dir` no lee `[package] name` sobre `SCAN_ROOTS`. `dir != package` (`sw-cycle-persist` / `sw-cycle-persist-capsule`) no resuelve digest ni sellado. |
| Detección vs cura | AUT-273 hizo visible el stale en QA; F4 no cura el fan-out. |
| Lockfile | Cambio solo en `SddIA/Cargo.lock` no intersecta dirs de path-dep → hace falta fan-out a cápsulas con ELF `release` (inventario completo si falta algún testigo). |

```text
accept-pr merge toca sddia-io / telemetry-rollup / lock / crate hoja
  → maybe_recycle_after_merge (gate LIVE exclusivo)
  → build+seal LIVE_ORGANS only
  → tools sin .md y hojas no-LIVE quedan ELF stale
  → verify_compiled_capsules → KA-TOR-01 falla
```

## Directrices (D1–D6)

| ID | Decisión |
|----|----------|
| **D1** | Inventario sellable = índice `.md` ∪ `LIVE_ORGANS` ∪ crates binarios descubiertos (`SCAN_ROOTS` + `src/main.rs` + nombre `[package]`). Deduplicar por `[package] name`. `crate_dir` real del scan gana. SSOT de nombres = **package name**. |
| **D2** | `maybe_recycle_after_merge` deja el gate exclusivo `merge_touches_live_organs`. Calcula `targets` con `compute_recycle_targets(repo, &paths, &inventory)` sobre inventario ampliado; `cargo build --release -p` **solo** esos targets (`CARGO_TARGET_DIR=SddIA/target`, sin `--workspace`) y `run_batch` con `names: targets`, `write_genome: false`, `write_witness: true`. |
| **D3** | Si `&paths` toca `SddIA/Cargo.lock` o `SddIA/Cargo.toml`: `targets` ⊇ cápsulas del inventario ampliado con ELF presente en `release`. Si falta algún testigo de esas cápsulas, seleccionar el inventario descubierto completo. |
| **D4** | `restart_live_daemons` **solo** si `targets` intersecta `SYSTEMD_DAEMON_ORGANS`. No ampliar `LIVE_ORGANS` ni el conjunto systemd. |
| **D5** | `seal_one` con `write_genome: false` ya permite cápsulas sin genoma; no inventar `.md` ni mutar genoma. Testigos `.sha256` sí. Semántica de `names` explícitos en `resolve_seal_targets` (AUT-186 D4) intacta. |
| **D6** | Alcance = `capsule_paths.rs` + `capsule_seal.rs` + `runtime_recycle.rs`. No reabrir frescura AUT-273 ni editar `verify_compiled_capsules.rs`, `sddia-io`, `sddia-telemetry-rollup`, `sddia-runtime-parity` ni `Cargo.lock`. |

## Solución

### L1 — Descubrimiento e inventario (AC-1, corrección b)

En `capsule_paths.rs`:

1. `SCAN_ROOTS` = `SddIA/engine`, `SddIA/skills`, `SddIA/tools`, `SddIA/daemons`, `SddIA/interfaces`.
2. Descubrimiento determinista: directorio hijo con `src/main.rs` + `Cargo.toml`; clave = `[package] name`; valor = `crate_dir` real.
3. `locate_capsule_crate_dir` / `compute_capsule_source_digest` consultan ese mapa antes del fallback `clase/nombre`.

En `capsule_seal.rs`:

1. Mantener el índice `.md` y la unión `LIVE_ORGANS`.
2. Unir crates descubiertos. Deduplicar por `name`. Conservar `crate_dir` del scan.
3. `run_batch` itera ese inventario ampliado. `resolve_seal_targets` con `names` no vacío sigue devolviendo esa lista sin expansión inversa.

Vacuna: inventario y digest resuelven `sw-cycle-persist-capsule` y un binario sin `.md`.

### L2 — Recycle post-merge (AC-2, AC-3, corrección a)

En `runtime_recycle.rs`:

1. Conservar el atajo de laboratorio `SDDIA_LAB_SKIP_RUNTIME_RECYCLE`.
2. Sustituir el gate `merge_touches_live_organs` por `compute_recycle_targets`.
3. Impacto directo: `&paths` intersecta `crate_dir` con frontera `/`.
4. Cierre inverso: `expand_seal_targets_with_inverse_path_deps` sobre el inventario ampliado.
5. Fan-out D3 ante `SddIA/Cargo.toml` o `SddIA/Cargo.lock`.
6. Si `targets` queda vacío: `skipped: true`, `reason: merge_sin_capsulas_afectadas`.
7. `cargo build --release -p <pkg>` solo para `targets`. Prohibido `--workspace`.
8. `capsule_seal::run_batch` (`names: targets`, `write_genome: false`, `write_witness: true`).
9. `restart_live_daemons` únicamente si hay intersección con `SYSTEMD_DAEMON_ORGANS`.
10. JSON: `target_count` y `targets_sample` además de los campos ya emitidos.

### L3 — Vacunas `--lib` (AC-4)

| ID | Caso | Expectativa |
|----|------|-------------|
| T1 | TempDir: binario sin `.md` y paquete `dir != [package] name` (`sw-cycle-persist-capsule`) | El inventario lo descubre y `compute_capsule_source_digest` lo resuelve |
| T2 | Paths `SddIA/sddia-io/src/lib.rs` y `SddIA/engine/sddia-telemetry-rollup/src/lib.rs` | `expand_seal_targets_with_inverse_path_deps` añade consumidores no-LIVE |
| T3 | `compute_recycle_targets` | Captura dependientes transitivos no-LIVE y crates hoja tocados directamente aunque no se toquen `LIVE_ORGANS`; no colisiona prefijos `foo` / `foo-bar`; `restart_live_daemons` solo con intersección `SYSTEMD_DAEMON_ORGANS` |
| T4 | Paths `SddIA/Cargo.lock` / `SddIA/Cargo.toml` | Fan-out sobre cápsulas descubiertas con ELF en `release`; inventario completo si falta algún testigo |

Ejecución: `cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib`.

Guardrails `#[cfg(test)]`: cero literales de store/backend real; si un test escribe runtime/telemetría, `file_name.len() <= 128`.

### L4 — Verificación de cierre (AC-5)

Tras implementación en rama `fix/aut-281`:

1. Ola 0: `oracle-red.log` pre-fix (rutas de host ausentes).
2. `cargo check` y `cargo clippy -D warnings` de `-p execute-process` antes del `--release`.
3. `cargo build --release -p execute-process` con `CARGO_TARGET_DIR=SddIA/target` (sin `--workspace`), luego `--seal-capsules` con cadena JSON literal de `execute-process` (`write_genome: false`, `write_witness: true`).
4. `sddia-qa verify-compiled-capsules --json` → `stale_count: 0`, `missing_count: 0`, `success: true`, `binary_count == crate_count`.
5. `cargo test --lib` y `oracle-green.log` con la salida sanitizada.

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Inventario y digest incluyen cápsulas compiladas sin `.md` y con `dir != package`. | T1 |
| **AC-2** | Tras merge que toca crate compartido o crate hoja, recycle construye y sella los targets calculados (consumers no-LIVE y hoja). | T2–T3 |
| **AC-3** | `restart_live_daemons` solo con intersección `SYSTEMD_DAEMON_ORGANS`; `write_genome: false` en recycle; `names` explícitos sin expansión. | Inspección; T3 |
| **AC-4** | Suites `--lib` T1–T4 verdes. | `oracle-green.log` |
| **AC-5** | KA-TOR-01 verde post-fix (`stale_count: 0`, `missing_count: 0`, `success: true`, `binary_count == crate_count`). | `verify-compiled-capsules --json` |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/capsule_paths.rs` | Descubrimiento `SCAN_ROOTS` + `[package] name`; `locate_capsule_crate_dir` y digest |
| `SddIA/engine/execute-process/src/engine/capsule_seal.rs` | Inventario unión deduplicada; `crate_dir` del scan; vacunas T1–T2; contrato `names` explícitos intacto |
| `SddIA/engine/execute-process/src/engine/runtime_recycle.rs` | `compute_recycle_targets` + build/seal selectivo; `target_count` / `targets_sample`; vacunas T3–T4 |
| `docs/fixes/aut-281/` | `spec.md`, `oracle-red.log`, `oracle-green.log`; `execution.md` / `validacion.md` los emite el proceso en `--resume` |

## Fuera de alcance

- Ampliar `LIVE_ORGANS` o unidades systemd.
- Crear genomas `.md` faltantes para tools huérfanas.
- Cambiar semántica AUT-186 D4 para **todos** los callers de `--seal-capsules` con `names` (solo recycle calcula expansión **antes** de pasar names).
- Mutación Forja / procesos / agents / seeds `docs/todos/` desde Tekton/Argos.
- Editar `{persist}/_agent_handoff.md` (runtime).
- Tocar `SddIA/sddia-io/`, `SddIA/engine/sddia-telemetry-rollup/`, `SddIA/sddia-runtime-parity/src/lib.rs`, `SddIA/tools/sddia-qa/src/verify_compiled_capsules.rs`, `SddIA/Cargo.lock`.

## Riesgos / no-regresión

- Fan-out de lockfile puede ser grande (~decenas de `-p`): acotar por ELF `release` presente; si falta testigo, inventario completo. No silenciar stale.
- `run_batch` sigue iterando inventario: sin L1, names no-indexados se ignoran en silencio — L1 es prerequisito de L2.
- Package rename (dir ≠ name): tests y sellado usan el `[package] name` del `Cargo.toml` y el `crate_dir` del scan.
- AUT-186 tests de expansión inversa siguen verdes; el recycle ya no depende de «solo LIVE» para KA-TOR.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-273 | Detección stale fuera de LIVE — este fix es la **cura** post-merge |
| AUT-186 | diff-tree + expansión inversa; D4 names explícitos se respeta calculando targets en recycle |
| AUT-187 | Seal en ignición de LIVE; no sustituye este fan-out |
| MAN-52 / KA-TOR-01 | Contrato de paridad compilada |

## Entrega

| Artefacto | Acción |
|-----------|--------|
| `docs/fixes/aut-281/spec.md` | **Proyectado** (caché MCP + correcciones a/b) |
| `docs/fixes/aut-281/plan.md` | **No emitido** (sin blueprint) |
| Veredicto diseño | **ok** — listo para implementación Tekton |
