---
feature_name: aut-332
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-332
persist_ref: docs/fixes/aut-332
tracker_ref: AUT-332
execution_id: "809f4770-cf34-45c5-b624-fb3f226a2ee3"
agent: tekton
phase: Ejecución
verdict: executed
phases_closed:
  - workspace_init
  - design
  - T0
  - T1
  - T2
  - T3
  - T4
---

# Execution — AUT-332

## T0 — Ola 0

Rojo capturado en `oracle-red.log` **antes** de mutar el resolutor.
La rama `--seal-capsules` solo localizaba `--inputs`; `parse_args` sí leía `--inputs-file` y el early-exit no la alcanzaba.

## T1–T2 — Producto

`engine/cli_inputs.rs` + `pub mod cli_inputs` + `main.rs` delega `--seal-capsules` en `resolve_seal_capsule_inputs`.
`capsule_seal::run_cli` permanece.

## T3 — Vacunas

Prefijo `aut332_` en `--lib`. Regresión `aut186_` verde.

## T4 — Rebuild, sellado y oráculo verde

`cargo build --release -p execute-process` y `-p sddia-qa` (selectivo, `CARGO_TARGET_DIR=SddIA/target`).
Resellado `execute-process --seal-capsules --inputs` inline (`names`: execute-process, sddia-qa).
KA-TOR-01 final: `binary_count` 41, `crate_count` 41, `stale_count` 0, `missing_count` 0, `success` true.
Humo CLI verde en `oracle-green.log` (`--inputs-file` propaga `dry_run`; rechazo mutuo con ambos flags).

## Oráculos

### sddia-qa run-cargo-test — aut332_
```text
8 passed; 0 failed (--lib aut332_)
```

### sddia-qa run-cargo-test — aut186_ (regresión)
```text
5 passed; 0 failed (--lib aut186_)
```

### RUSTFLAGS=-Dwarnings cargo check -p execute-process --bins
```text
Finished dev profile (sin warnings)
```

### verify-compiled-capsules --json (post-sellado)
```text
success: true
binary_count: 41
crate_count: 41
stale_count: 0
missing_count: 0
```

### Humo CLI
Ver `oracle-green.log`.

## AC

| ID | Estado |
|----|--------|
| AC-1 | APTO — paridad `--inputs-file` / `--inputs` (vacunas + humo CLI) |
| AC-2 | APTO — `--inputs` inline |
| AC-3 | APTO — fail-closed fichero |
| AC-4 | APTO — rechazo mutuo y flags sin valor |
| AC-5 | APTO — cableado main + KA-TOR-01 + witnesses sellados |

## Veredicto

**executed** — producto, vacunas, rebuild selectivo, sellado inline y oráculo verde completados en host IDE; reanudación `bug-fix` para Verificación y DCC.