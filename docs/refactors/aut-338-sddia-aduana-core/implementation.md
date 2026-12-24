---

feature_name: aut-338-sddia-aduana-core
created: "2026-12-23"
process: refactorization
agent: tekton
phase: execution-ide
persist_ref: docs/refactors/aut-338-sddia-aduana-core
tracker_ref: AUT-338
execution_id: "7c70629d-dc78-4ae0-93f0-db7d4c15f57f"
---
# Implementation — aut-338-sddia-aduana-core

## Árbol final

```text
SddIA/engine/sddia-aduana/
  Cargo.toml
  src/lib.rs
  src/core/{env,env_parse,paths,repo}.rs
  src/engine/{capsule_digest,capsule_paths,capsules}.rs
  src/envelope.rs
```

`execute-process` conserva shims `pub use sddia_aduana::…` en `core/{env,env_parse,paths,repo}`, `engine/{capsule_digest,capsule_paths}`, `envelope.rs`; `capsules.rs` retiene F5/Cerbero/tracker y reexporta primitivas del crate nuevo.

## Cierres L-RESIDUAL

| ID | Implementación |
|----|----------------|
| D-PATHS | `capsule_paths` usa `crate::core::paths::load_paths_config` |
| D-FM | helper `parse_frontmatter` local en `capsule_paths.rs` (contrato `Result<HashMap<String, Value>, String>`) |
| D-LAB | tests de anclaje serializados con `CapsuleAnchorEnvGuard` / `capsule_anchor_process_lock` (sin `eda_port`) |
| D-SPLIT | `sddia-aduana::engine::capsules`: wasmtime, `invoke_capsule_subprocess`, `parse_capsule_stdout`, reexports KA-TOR |

## Dependencias `sddia-aduana`

Permitidas: `serde`, `serde_json`, `serde_yaml`, `regex`, `sha2`, `hex`; `tempfile` (dev). Sin `execute-process` ni crates de dominio prohibidos.

## Comandos ejecutados (T-close)

- `CARGO_TARGET_DIR=SddIA/target RUSTFLAGS=-Dwarnings cargo check --manifest-path SddIA/Cargo.toml -p sddia-aduana -p execute-process -p sddia-qa --lib` → OK
- `cargo test -p sddia-aduana --lib` → 13 passed
- `cargo test -p sddia-qa --lib` → 162 passed
- `cargo test -p execute-process --lib` → 2 fallos locales conocidos (ver `execution.md`)
- `cargo build --release -p execute-process -p sddia-qa` + sellado `--seal-capsules` perfiles `release` y `debug`
- Recuperación KA-TOR tras `ENOSPC`: `cargo clean` + rebuild workspace + `lancedb-memory-adapter` + re-sellado

Evidencia: `oracle-red.log`, `oracle-green.log`.