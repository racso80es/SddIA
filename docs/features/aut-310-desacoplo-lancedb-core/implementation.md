---
feature_name: aut-310-desacoplo-lancedb-core
updated: "2026-12-21"
process: feature
branch_name: feat/aut-310-desacoplo-lancedb-core
persist_ref: docs/features/aut-310-desacoplo-lancedb-core
pbi_ref: AUT-310
execution_id: "d375642d-5635-4ff1-9dbe-842a7b35813a"
laudo: "1-A + 2-B"
---

# Implementation — aut-310-desacoplo-lancedb-core

## Laudo aplicado

- **1-A:** Wire cognitivo `1.1.0` en `sddia-core-memory::cognitive`; `sddia-core` reexporta vía `sddia_core_memory::cognitive`; `memory_mock` / `memory_factory` locales.
- **2-B:** `default-features = false` en cuatro `lancedb_*_repo`; **sin** cold baseline `8ef775ac`; **sin** cambios en `[profile.release]` de `SddIA/Cargo.toml`; AC-4 realineado a fan-out (no umbral >50% cold).

## Crates / paths tocados

| Área | Cambio |
|------|--------|
| `SddIA/core/memory/src/cognitive/*` | **Nuevo** — `contract`, `error`, `port`, `version_gate`, `contract_suite` |
| `SddIA/core/memory/Cargo.toml` | `semver`, `thiserror` |
| `SddIA/sddia-core` | Dep `sddia-core-memory`; reexport; wire eliminado de `ports/cognitive_memory/` |
| `sddia-infrastructure-lancedb-atoms` | Sin `sddia-core`; imports `sddia_core_memory::cognitive` |
| `lancedb-memory-adapter` | Sin `sddia-core`; imports wire desde memory |
| Cuatro `lancedb_*_repo/Cargo.toml` | `lancedb = { version = "=0.37.1", default-features = false }` |
| `SddIA/sddia-io` | **0 diff** |
| `SddIA/Cargo.toml` `[profile.release]` | **0 diff** |

Paquete atoms: **`sddia-infrastructure-lancedb-atoms`** (`lancedb_atoms_repo/`).

## Build release selectivo (post-stale)

- Paquetes sellados: **41** (lista en `oracle-green.log` / acuse `seal-capsules` `count_ok=41`).
- Wall-clock build conjunto 41 `-p` (un invocación): **277.22 s** (`WALL_SEC` en sesión IDE).
- `lancedb-memory-adapter` compilado en la misma invocación (últimos crates LanceDB + satélite); sin medición aislada en este turno.

## Lock / cloud

- `SddIA/Cargo.lock`: conteo empírico `aws_like=0`, `gcp_like=0`, `azure_like=0`.