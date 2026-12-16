---
feature_name: aut-260
created: "2026-12-16"
process: bug-fix
phase: Ejecución
branch_name: fix/aut-260
persist_ref: docs/fixes/aut-260
tracker_ref: AUT-260
execution_id: "0fdf6a54-ddcb-4d34-8224-3050c9e5c8ca"
agent: tekton
verdict: ok
status: complete
---

# Execution — AUT-260

`plan.md` no requerido (spec quirúrgico, sin fases declaradas). C3 de coherencia no aplica.

## Oráculos

### Ola 0

`cargo test --manifest-path SddIA/Cargo.toml -p sddia-telemetry-rollup --lib aut260_cluster_reclassifies_unclassified_like_pareto`

Resultado previo al normalize: fallo de aserción. `friction_code` observado `UNCLASSIFIED`; esperado `EVOL_MATERIAL_UNREGISTERED`. Detalle en `oracle-red.log`.

### Ola 1 y regresión

`CARGO_TARGET_DIR=SddIA/target cargo test --manifest-path SddIA/Cargo.toml -p sddia-telemetry-rollup --lib`

Resultado: `test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`. Incluye `aut260_*`, `aut209_*`, `aut225_*` y `ac_cluster_*`. Detalle en `oracle-green.log`.

### Release selectivo

`RUSTFLAGS=-D warnings CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa`

KA-TOR-01 marcó deriva de fuente en esos dos binarios tras el cambio del crate biblioteca. `sddia-telemetry-rollup` no tiene binario propio.

### Sellado

`execute-process --seal-capsules --inputs` con `names` `execute-process` y `sddia-qa`, `write_genome: false`, `write_witness: true`. `count_err: 0`, `count_ok: 2`.

## Criterios

| ID | Estado |
|----|--------|
| AC-1 | Cubierto: accumulate reclasifica igual que Pareto |
| AC-2 | Cubierto: `aut260_classified_entry_is_not_remapped` |
| AC-3 | Cubierto: un hit canónico, no `UNCLASSIFIED` |
| AC-4 | Cubierto: señal `Kaizen_Friction_Cluster_Detected` y `raw_code` vacío post-normalize |
| AC-5 | Cubierto: sin cambio de umbral, ventana ni dedupe FS |
| AC-6 | Cubierto: suite `--lib` del crate en verde |
