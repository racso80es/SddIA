---
feature_name: aut-283
created: "2026-12-17"
process: bug-fix
phase: Ejecución
branch_name: fix/aut-283
persist_ref: docs/fixes/aut-283
tracker_ref: AUT-283
execution_id: "b4f6e0dd-3eac-4fee-a587-0502c2d6955a"
agent: tekton
verdict: ok
status: forge-complete
phases_closed:
  - id: l1-hydrate-anchor-body
    status: done
  - id: l2-item-ref-alias
    status: done
  - id: l3-vaccines-aut283
    status: done
  - id: l4-kator-seal
    status: done
---

# Execution — AUT-283

`plan.md` no emitido (spec sin blueprint). `phases_closed` cubre L1–L3 del spec más el sellado KA-TOR-01.

## Oráculos

| Oráculo | Comando | Resultado |
|---------|---------|-----------|
| Ola 0 | `sddia-qa run-cargo-test --json -- -p execute-process --lib aut283` | rojo — exit 101; 6 failed (`oracle-red.log`) |
| AC-4 | mismo filtro tras el parche | verde — 6 passed; 0 failed (`oracle-green.log`) |
| clippy paquete | `cargo clippy --manifest-path SddIA/Cargo.toml -p execute-process --lib --no-deps -- -D warnings` | exit 101; diagnósticos fuera del diff AUT-283 |
| clippy dep | `sw-cycle-persist` `fake_artifact_fs.rs` `unnecessary_lazy_evaluations` | exit 101; fuera del diff |
| release | `cargo build --release --manifest-path SddIA/Cargo.toml -p execute-process` luego `-p sddia-qa` | exit 0; `sddia-qa` stale por path-dep y recompilado |
| seal | `execute-process --seal-capsules` names `execute-process`,`sddia-qa` `write_genome: false` `write_witness: true` | count_ok 2; count_err 0 |
| KA-TOR-01 | `sddia-qa verify-compiled-capsules --json` | binary_count 41; crate_count 41; stale_count 0; missing_count 0; success true |

## Criterios

| ID | result |
|----|--------|
| AC-1 | done — T1/T2 escriben `pbi_ref:` desde `item_ref` o `tracker_ref` |
| AC-2 | done — la misión destila el markdown y no cae en `feature <slug>` |
| AC-3 | done — `resolve_tracker_ref` y lifecycle aceptan `item_ref` |
| AC-4 | done — T3 cuerpo explícito gana; T4 sin markdown sigue en ok; T5 ruta conserva `pbi_ref` |

## Ola 0

`oracle-red.log` antes del parche de hidratación: las seis vacunas `aut283_*` fallan la aserción de ancla o de alias.
