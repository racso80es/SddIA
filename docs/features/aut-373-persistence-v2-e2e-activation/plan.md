---
feature_name: aut-373-persistence-v2-e2e-activation
created: "2027-01-01"
updated: "2027-01-01"
process: feature
phase: Diseño de Blueprint
agent: dedalo
branch_name: feat/aut-373-persistence-v2-e2e-activation
persist_ref: docs/features/aut-373-persistence-v2-e2e-activation
pbi_ref: AUT-373
tracker_ref: AUT-373
spec_ref: docs/features/aut-373-persistence-v2-e2e-activation/spec.md
status: ready_for_execution
execution_id: "bb169870-1af0-4d82-ad3a-5bfc23e6ac2d"
phases:
  - T0
  - T1
  - T2
  - T3
  - T4
  - T5
  - T6
---
# Plan — AUT-373 (PBI-4e): suite E2E v1/v2, default v2 y grant Cerbero R2 seal

Blueprint de ejecución para **Tekton**. Diseño normativo completo en `spec.md`.
Abreviaturas:
- `EP = SddIA/engine/execute-process/src/engine`
- `SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src`
- `WSS = SddIA/tools/sddia-workspace-server`

Este `persist_ref` es **V1**: Tekton escribe `implementation.md` y `execution.md` solo `.md`. No emitir `plan.json` ni `execution.json` en este expediente.

---

## 1. Fases y tareas (T0–T6)

| Fase | Tarea | Ficheros objetivo | Salida verificable | Estado |
|---|---|---|---|---|
| **T0** | Ola 0 / oráculo primero (`KZ-PRM-01`): línea base (`git_status` vía `skill:git-manager`, `HEAD @ a54f8722`), medir P7 en frío, capturar **rojo** de AC-1..AC-4 en `oracle-red.log` **antes** de cualquier cambio productivo. Consultar en solo lectura `memory-store-status --json` y `telemetry-rollup --date YYYY-MM-DD --json`. No purgar `memory_atoms.lance`. Confirmar que CI no define `cycle_schema` ni depende ya del default V2. | `oracle-red.log`, `execution.md` | Rojo documentado; línea base P7 registrada | done |
| **T1** | Dominio en `sw-cycle-persist` (0 deps): nueva firma `resolve_genesis_schema_from` + `CyclePersistEnv` / `classify_cycle_persist_env`; módulo `SWCP/ops/agent_writers.rs` (extractores `plan`/`execution`, `materialize_agent_slot_epoch_aware`, `close_objectives_criteria_from_validacion`); exportar en `ops/mod.rs`; unit tests `--lib` §8.1 de `spec.md`. Actualizar `optin_precedence_input_over_env`. **No** cablear aún `workspace_init` al default V2. | `SWCP/ops/epoch_io.rs`, `SWCP/ops/agent_writers.rs`, `SWCP/ops/mod.rs` | `-p sw-cycle-persist --lib` verde (`RUSTFLAGS="-Dwarnings"`) | done |
| **T2** | Cableado productivo: `EP/workspace_init.rs` clasifica env de tres estados; `EP/agent_runtime.rs` proyección `plan.md` epoch-aware; `EP/ppr_review_verdict.rs` cierra criteria tras PPR APTO; reexports en `EP/cycle_persist/mod.rs`. Intercept `WSS` `fs_write`/`fs_patch` + dep `sw-cycle-persist` + adaptador FS. Tests WSS §8.2. | ficheros §4 y §7 de `spec.md` | Compilación limpia; P7 verde; intercept V1/V2 | done |
| **T3** | Contratos Cerbero: **0** cambios de frontmatter de proceso. Añadir `ac3_cycle_process_contracts_omit_seal_grant` si no queda cubierto en la suite. Reejecutar `sddia-aduana --lib cerbero_di_rbac` y tests MCP `ac_aut328_*`. | tests AC-3 | 26 tests Cerbero verdes; parity `ok: true` | done |
| **T4** | Suite `SddIA/engine/execute-process/tests/aut373_persistence_v2_e2e.rs` cubriendo AC-1..AC-3 y la matriz §5 de `spec.md`. Vacunas filtradas `--lib` + filtros `ac1_`/`ac2_`/`ac3_` + `-p sddia-qa --lib` + `-p sw-cycle-persist-capsule --lib`. Volcado a `/tmp/*.log` + `rc=$?`. | `tests/aut373_persistence_v2_e2e.rs` | Integración y filtros en verde; `oracle-green.log` | done |
| **T5** | Compilación selectiva y sellado `KA-TOR-01`: `release`+`debug`, `CARGO_TARGET_DIR=SddIA/target`, sin `--workspace`, 5 binarios (`sw-cycle-persist-capsule`, `execute-process`, `sddia-qa`, `sddia-artifacts`, `sddia-workspace-server`), sellado con slugs F5. | `SddIA/target/{release,debug}/` | 5 binarios compilados y sellados en ambos perfiles | done |
| **T6** | Oráculos de cierre, Barrera P7 y trazabilidad: `run-cargo-test` filtrado, `verify-contracts-parity --json`, `verify-compiled-capsules --json`, auditoría P7 (`0` `sddia-core/`, `0 B` `sddia-io/`, `0` handlers/deps), relectura observacional P.X. | `implementation.md`, `execution.md` | Oráculos verdes; P7 y KA-TOR-01 verificados | done |

**Orden:** `T0 → T1 → T2 → T3 → T4 → T5 → T6`.

`delegates_to` de ejecución (Tekton, no Dedalo): `skill:git-manager`, `skill:shell-executor` vía `sddia-qa run-cargo-test` / build / seal. Dedalo no instancia el proceso; deja el blueprint listo.

**Precondición L-WRITERS:** no cablear `workspace_init` al default V2 (T2) antes de que existan extractores y `materialize_agent_slot_epoch_aware` (T1). El intercept MCP y la proyección entran en el mismo T2 que el default productivo.

---

## 2. Ola 0 — captura en rojo (antes de T1)

Tekton escribe `docs/features/aut-373-persistence-v2-e2e-activation/oracle-red.log` con evidencia de que hoy:

1. `resolve_genesis_schema_from(None, false)` → V1 (inverso de AC-2).
2. `DESIGN_PROJECTION_FILES` copia solo `plan.md`; no existe escritor dual de `plan`/`execution`.
3. MCP `fs_write` de `plan.md` no consulta censo ni emite `.json`.
4. No existe `tests/aut373_persistence_v2_e2e.rs`.
5. PPR v2 no cierra `criteria` (`open` permanece).

Comandos de observación (sin modificar producto):

```bash
set -euo pipefail
SddIA/target/release/sddia-qa repo-baseline-status --json > /tmp/aut373-baseline.log; rc=$?
test "$rc" -eq 0

RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
  -p execute-process --lib aut354_ac3_p7_line_budget \
  > /tmp/aut373-p7-t0.log; rc=$?
test "$rc" -eq 0

SddIA/target/release/sddia-qa verify-contracts-parity --json > /tmp/aut373-parity-t0.log; rc=$?
test "$rc" -eq 0

SddIA/target/release/sddia-qa verify-compiled-capsules --json > /tmp/aut373-capsules-t0.log; rc=$?
test "$rc" -eq 0
```

Los tests nuevos de AC aún no existen en T0: el rojo se documenta por lectura de fuentes + reproducción mínima en `/tmp` si Tekton la ejecuta, y se vuelca a `oracle-red.log`. Tras T4, `oracle-green.log` demuestra el paso a verde.

---

## 3. Presupuesto LOC P7 (`<= 109_000`)

Línea base verificada @ AUT-372 cierre: `106634 / 109000` LOC. Diseño: oráculo P7 verde en `HEAD @ a54f8722` (el oráculo no imprime el total). Tekton mide el total exacto en T0.

| Fichero `walkdir_rs` | Delta obj | Delta máx |
|---|---:|---:|
| `execute-process/Cargo.toml` | `0` | `0` |
| `EP/workspace_init.rs` | `+6` | `+12` |
| `EP/agent_runtime.rs` | `+35` | `+70` |
| `EP/ppr_review_verdict.rs` | `+8` | `+16` |
| `EP/cycle_persist/mod.rs` | `+6` | `+12` |
| **Subtotal** | **`+55` (`~106_689`)** | **`+110` (`<= 106_744`)** |

Fuera de P7: `SWCP` `+280..+420`; `WSS` `+80..+140`; `tests/aut373_persistence_v2_e2e.rs` `+450..+700`; contratos/YAML `0`.

---

## 4. Compilación, sellado y tests filtrados

### 4.1 Blast radius KA-TOR-01

| Rol | Paquete Cargo (`-p`) | Slug F5 | Binario |
|---|---|---|---|
| Librería dominio SE | `sw-cycle-persist` | *(lib)* | — |
| Cápsula persistencia | `sw-cycle-persist-capsule` | `sw-cycle-persist` | `SddIA/target/{release,debug}/sw-cycle-persist` |
| Motor procesos | `execute-process` | `execute-process` | `SddIA/target/{release,debug}/execute-process` |
| QA / Aduanas | `sddia-qa` | `sddia-qa` | `SddIA/target/{release,debug}/sddia-qa` |
| Artefactos | `sddia-artifacts` | `sddia-artifacts` | `SddIA/target/{release,debug}/sddia-artifacts` |
| MCP workspace | `sddia-workspace-server` | `sddia-workspace-server` | `SddIA/target/{release,debug}/sddia-workspace-server` |

### 4.2 Build y sello

```bash
set -euo pipefail

CARGO_TARGET_DIR=SddIA/target cargo build --manifest-path SddIA/Cargo.toml --release \
  -p sw-cycle-persist-capsule -p execute-process -p sddia-qa -p sddia-artifacts -p sddia-workspace-server

CARGO_TARGET_DIR=SddIA/target cargo build --manifest-path SddIA/Cargo.toml \
  -p sw-cycle-persist-capsule -p execute-process -p sddia-qa -p sddia-artifacts -p sddia-workspace-server

cat >/tmp/aut373-seal-release.json <<'EOF'
{"capsules":["sw-cycle-persist","execute-process","sddia-qa","sddia-artifacts","sddia-workspace-server"]}
EOF
SddIA/target/release/execute-process --seal-capsules --inputs-file /tmp/aut373-seal-release.json

cat >/tmp/aut373-seal-debug.json <<'EOF'
{"profile":"debug","capsules":["sw-cycle-persist","execute-process","sddia-qa","sddia-artifacts","sddia-workspace-server"]}
EOF
SddIA/target/release/execute-process --seal-capsules --inputs-file /tmp/aut373-seal-debug.json

SddIA/target/release/sddia-qa verify-compiled-capsules --json > /tmp/aut373-capsules.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut373-capsules.log")); assert d.get("success") is True and d.get("stale_count")==0 and d.get("missing_count")==0 and d.get("binary_count")==d.get("crate_count"), d; print("KA-TOR-01 OK")'
test "$rc" -eq 0

SddIA/target/release/sddia-qa verify-contracts-parity --json > /tmp/aut373-parity.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut373-parity.log")); assert d.get("ok") is True or d.get("success") is True, d; print("PARITY OK")'
test "$rc" -eq 0
```

### 4.3 Tests filtrados (`L-TEST`)

- **PROHIBIDO** `cargo test -p execute-process --lib` sin filtro.
- **PROHIBIDO** encadenar tests a pipes sin `set -o pipefail`.
- **PROHIBIDO** depender de `--test` en `sddia-qa run-cargo-test` (denegado). Usar filtros de nombre sobre el binario de integración, igual que AUT-372.

```bash
set -euo pipefail

RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
  -p sw-cycle-persist --lib \
  > /tmp/aut373-test-swcp.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut373-test-swcp.log")); assert d.get("success") is True, d'
test "$rc" -eq 0

RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
  -p sw-cycle-persist-capsule --lib \
  > /tmp/aut373-test-capsule.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut373-test-capsule.log")); assert d.get("success") is True, d'
test "$rc" -eq 0

for filter in ac1_ ac2_ ac3_; do
  RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
    -p execute-process --test aut373_persistence_v2_e2e "$filter" \
    > "/tmp/aut373-test-integ-${filter}.log"; rc=$?
  python3 -c "import json; d=json.load(open('/tmp/aut373-test-integ-${filter}.log')); assert d.get('success') is True, d"
  test "$rc" -eq 0
done

for filter in workspace_init agent_runtime ppr_review_verdict cycle_persist aut354_ac3_p7_line_budget; do
  RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
    -p execute-process --lib "$filter" \
    > "/tmp/aut373-test-lib-${filter}.log"; rc=$?
  python3 -c "import json; d=json.load(open('/tmp/aut373-test-lib-${filter}.log')); assert d.get('success') is True, d"
  test "$rc" -eq 0
done

RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
  -p sddia-aduana --lib cerbero_di_rbac \
  > /tmp/aut373-test-cerbero.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut373-test-cerbero.log")); assert d.get("success") is True, d'
test "$rc" -eq 0

RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
  -p sddia-qa --lib \
  > /tmp/aut373-test-qa.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut373-test-qa.log")); assert d.get("success") is True, d'
test "$rc" -eq 0

RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
  -p sddia-workspace-server \
  > /tmp/aut373-test-wss.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut373-test-wss.log")); assert d.get("success") is True, d'
test "$rc" -eq 0
```

Si `run-cargo-test` rechaza `--test aut373_persistence_v2_e2e`, repetir los filtros `ac1_` / `ac2_` / `ac3_` **sin** `--test`, comprobando que el binario de integración entra en el recuento. Documentar el argv real en `oracle-green.log`.

---

## 5. Restricciones innegociables para Tekton

- **Ola 0 primero:** no tocar producto antes de `oracle-red.log`.
- **Default V2:** no cablear `workspace_init` al default nuevo antes de T1 (writers de lib). Escape V1: `cycle_schema: v1` o env falsy explícito.
- **Escritores:** en V2 nunca dejar `plan.md` / `execution.md` / `objectives.md` / `validacion.md` sin par. Intercept MCP + proyección rematerializan el par. `spec.md` / `clarify.md` / `implementation.md` siguen solo `.md`.
- **Criteria:** PPR APTO cierra criteria coincidentes vía `patch_state`; no mutar `objectives.md`.
- **Este persist V1:** no crear `objectives.json` / `plan.json` / `execution.json` / `validacion.json` bajo `docs/features/aut-373-persistence-v2-e2e-activation/`.
- **Grant:** no declarar `tool:sw-cycle-persist#seal` en `feature`/`bug-fix`/`refactorization`/DCC. No ampliar `execution-contexts.md`. MCP `allow_seal` permanece default `false`.
- **E2E:** fixtures TempDir + lectura de fixtures V1/alias; no mutar `fixture-lab-done-gate-lab` ni `docs/refactor/man-59-…`. No exigir smoke de proceso como gate.
- **P7:** `0` `sddia-core/`, `0 B` `sddia-io/`, `0` handlers/deps en `execute-process/Cargo.toml`, techo `109_000`.
- **Git:** solo `skill:git-manager`.
- **KM:** no escribir `docs/todos/`.
- **Handoff:** no editar `_agent_handoff.md` ni crear `validacion.md` a mano.
- **Criterios:** AC-1…AC-4 y oráculos de `clarify.md` D4; matriz `spec.md` §8.
- **Esfuerzo:** PBI `S`, delta real `M`; no recortar AC.
