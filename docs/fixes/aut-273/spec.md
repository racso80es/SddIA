---
feature_name: aut-273
created: "2026-12-16"
process: bug-fix
phase: design
branch_name: fix/aut-273
persist_ref: docs/fixes/aut-273
document_id: PBI-FIX-KA-TOR-TRANSITIVE-FRESHNESS
tracker_ref: AUT-273
execution_id: "c59ee630-6b4d-4ce9-b143-0aedc7ec7493"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-273: frescura transitiva fuera de LIVE_ORGANS (KA-TOR-01)

## Misión

Cerrar la ceguera de KA-TOR-01: `verify-compiled-capsules` (`check_binary_freshness`) y la paridad runtime (`LIVE_ORGANS`) no marcan *stale* en binarios consumidores cuando cambia una librería local del workspace (path dep) que no es ella misma un órgano vivo. El cierre exige un recolector genérico de fuentes transitivas reutilizando `collect_bundle_source_files`, frescura por testigo `.sha256` o mtime para **todos** los crates descubiertos, y un test unitario `source_newer_than_binary` sobre dependencia path de un binario **no**-`LIVE_ORGANS`.

## Diagnóstico (estado actual)

| Superficie | Defecto |
|------------|---------|
| `sddia-qa` `check_binary_freshness` | Early-return si `name ∉ LIVE_ORGANS` → binarios descubiertos por `discover_crates` nunca entran en stale |
| `sddia-runtime-parity` | API pública acotada a órganos (`resolve_organ_crate_dir` / `collect_organ_source_files` / `compute_organ_source_digest`); `collect_bundle_source_files` ya camina path deps pero no es reutilizable desde QA para crates genéricos |
| Tests | Solo cubren órgano vivo (`sddia-qa`); no hay oráculo de path-dep en consumidor fuera de `LIVE_ORGANS` |

## Touchpoints (locked)

| Superficie | Cambio |
|------------|--------|
| `SddIA/sddia-runtime-parity/src/lib.rs` | Exponer recolector/digest genérico sobre `crate_dir` reutilizando `collect_bundle_source_files` (p.ej. `collect_crate_bundle_source_files` / `compute_crate_source_digest`); órganos delegan en esa API |
| `SddIA/tools/sddia-qa/src/verify_compiled_capsules.rs` | Quitar el gate `LIVE_ORGANS` en `check_binary_freshness`; resolver fuentes vía crate descubierto + recolector genérico; mantener semántica testigo `.sha256` (elf/source drift) o mtime (`source_newer_than_binary`) |
| Tests `verify_compiled_capsules` / parity | Fixture TempDir: binario **fuera** de `LIVE_ORGANS` con path dep local; mutar la lib → `source_newer_than_binary` (sin testigo) |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | API genérica de bundle transitivo (reuso de `collect_bundle_source_files`) usable sin pasar por `LIVE_ORGANS` / `resolve_organ_crate_dir` |
| AC-2 | `check_binary_freshness` aplica testigo `.sha256` o mtime a **todos** los crates con binario nativo descubierto (no solo `LIVE_ORGANS`) |
| AC-3 | Test unitario: dependencia path de binario no-`LIVE_ORGANS` más nueva que el ELF → razón `*:source_newer_than_binary` |
| AC-4 | Oráculos `--lib` relevantes verdes; `verify-compiled-capsules` coherente con KA-TOR-01 tras sellado de órganos vivos |

## Fuera de alcance

- Ampliar el conjunto `LIVE_ORGANS` ni el sellado systemd de daemons.
- Cambiar política de perfiles (`release`/`debug`) o roots de `compiled_capsules`.
- Semillas nuevas bajo `docs/todos/` (Cumulo / Kaizen_Alert_Required).
