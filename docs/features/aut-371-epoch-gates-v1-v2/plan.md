---

feature_name: aut-371-epoch-gates-v1-v2
created: "2027-01-01"
updated: "2027-01-01"
process: feature
phase: Diseño de Blueprint
agent: dedalo
branch_name: feat/aut-371-epoch-gates-v1-v2
persist_ref: docs/features/aut-371-epoch-gates-v1-v2
pbi_ref: AUT-371
tracker_ref: AUT-371
spec_ref: docs/features/aut-371-epoch-gates-v1-v2/spec.md
status: ready_for_execution
execution_id: "657be651-7892-4adb-8ad4-a0c6f1f08cf8"
---
# Plan — AUT-371 (PBI-4c): gates deterministas binarios `V1ReadOnly` / `V2Strict` en `execute-process`

Blueprint de ejecución para **Tekton**. Diseño normativo completo en `spec.md`.
Abreviaturas:
- `EP = SddIA/engine/execute-process/src/engine`
- `SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src`

---

## 1. Fases y tareas (T0–T5)

| Fase | Tarea | Ficheros objetivo | Salida verificable | Estado |
|---|---|---|---|---|
| **T0** | Línea base y observación en frío: consultar `git_status` vía `skill:git-manager`, medir `aut354_ac3_p7_line_budget` en `HEAD` (`106_025 / 109_000`, `2_975` LOC libres) y registrar en modo solo lectura las métricas observacionales P.X (`memory-store-status --json`, `telemetry-rollup --date YYYY-MM-DD --json`, sin purgar `memory_atoms.lance`). | — | Línea base registrada en `implementation.md` | done |
| **T1** | Helper compartido tipado y evaluadores de dominio v2 en `sw-cycle-persist` (0 deps nuevas): exponer `pub(crate) fn finding_covers_check_id` en `SWCP/ops/check_open_acs.rs`; crear `SWCP/ops/epoch_gates.rs` (`V2SlotError`, `V2SlotData`, `V2ExpedienteSnapshot`, `GateEpochSnapshot`, `inspect_gate_epoch`, `evaluate_apto_coherence_v2`, `evaluate_doc_closure_v2`, `open_acs_v2`, `evaluate_ppr_verdict_v2`, `is_trunk_gate_key_v2`, `V2SealFault`, `verify_diff_seal_v2_strict`); exportar en `SWCP/ops/mod.rs`; añadir unit tests `--lib` con `FakeArtifactFs`/`FakeGitRevResolver`. | `SWCP/ops/check_open_acs.rs`, `SWCP/ops/epoch_gates.rs`, `SWCP/ops/mod.rs` | `-p sw-cycle-persist --lib` verde (`RUSTFLAGS="-Dwarnings"`) | done |
| **T2** | Puentes `cycle_persist` y cableado de los 5 gates en `execute-process`: (a) `EP/cycle_persist/{mod.rs, git_rev_resolver.rs, resolve.rs}` (`resolve_merge_base`, `verify_diff_seal_epoch_aware`, reexports); (b) `EP/apto_coherence.rs` (`validate_apto_coherence`, `validate_doc_closure_coherence` — `F-01..F-03`); (c) `EP/parental_close_gate.rs` (`resolve_persist_ref`, `assert_parental_close_allowed`, `prior_scope_refine_unpaired` — `F-07`); (d) `EP/done_gate.rs` (`resolve_done_gate`, `pre_push_check` sin `.unwrap_or(DoneGate::Git)` — `F-04`); (e) `EP/pull_request_review.rs` (`promote_ppr_verdict_after_veredicto`, `documental_triage_deterministic`, `handoff_accept_pr`, `pub verify_diff_digest_ppr_from_inputs` — `F-05`, `F-06`, `F-08`); (f) `EP/qa_attestation.rs` (`pub ppr_verdict_aprobado`, `try_write_from_ppr` — `F-05`, `F-08`). | `EP/cycle_persist/{mod,git_rev_resolver,resolve}.rs`, `EP/apto_coherence.rs`, `EP/parental_close_gate.rs`, `EP/done_gate.rs`, `EP/pull_request_review.rs`, `EP/qa_attestation.rs` | Compilación limpia (`RUSTFLAGS="-Dwarnings"`) y `aut354_ac3_p7_line_budget` verde | done |
| **T3** | Suite de integración y regresión filtrada: crear `SddIA/engine/execute-process/tests/aut371_epoch_gates.rs` cubriendo `AC-1..AC-3`, los 5 gates, `V1ReadOnly`, `V2Strict` válido, los 4 errores fail-closed (`MixedSchemaVersion`, `PairIncomplete`, `DerivedMismatch`, `StateIntegrityMismatch`) más `NarrativeIntegrityMismatch`, y `F-01`, `F-02`, `F-04`, `F-05`, `F-06`, `F-07`, `F-08`. Ejecutar vacunas filtradas `--lib` + `--test aut371_epoch_gates` (sin `--lib` sin filtro; volcado a `/tmp/*.log` + `rc=$?`). | `SddIA/engine/execute-process/tests/aut371_epoch_gates.rs` | Todas las pruebas filtradas `--lib` e integración en verde | done |
| **T4** | Compilación selectiva y sellado (`KA-TOR-01`): compilar en `release` y `debug` (`CARGO_TARGET_DIR=SddIA/target`, sin `--workspace`) los 4 binarios del blast radius (`sw-cycle-persist-capsule`, `execute-process`, `sddia-qa`, `sddia-artifacts`) y sellarlos con `execute-process --seal-capsules --inputs-file` en `release` y `profile: "debug"` usando slugs F5. | Binarios bajo `SddIA/target/{release,debug}/` | 4 binarios compilados y sellados en ambos perfiles | done |
| **T5** | Oráculos de cierre, Barrera P7 y trazabilidad: ejecutar `sddia-qa run-cargo-test` (filtrado), `sddia-qa verify-contracts-parity --json`, `sddia-qa verify-compiled-capsules --json` (invariante `KA-TOR-01`), auditar Barrera P7 vía `skill:git-manager` (`0` cambios en `sddia-core/`, `0 B` en `sddia-io/`, `0` cambios en `Cargo.toml`/`diff_seal.rs`/`handlers/`), y re-leer métricas observacionales P.X en solo lectura. | `implementation.md`, `execution.md` | Todos los oráculos en verde; Barrera P7 y `KA-TOR-01` verificados | done |

**Orden y dependencias:** `T0 → T1 → T2 → T3 → T4 → T5`.

---

## 2. Presupuesto LOC P7 (`aut354_ac3_p7_line_budget`, techo `109_000`)

Línea base verificada en `HEAD @ 1d1a39f8`: **`106_025 / 109_000` LOC** (`2_975` LOC libres en `walkdir_rs`; excluye `SddIA/engine/execute-process/tests/`).

| Fichero en ámbito `walkdir_rs` (`execute-process`) | Delta objetivo | Delta máx | Notas |
|---|---:|---:|---|
| `SddIA/engine/execute-process/Cargo.toml` | `0` | `0` | 0 deps nuevas |
| `EP/cycle_persist/mod.rs` | `+8` | `+12` | Reexports |
| `EP/cycle_persist/git_rev_resolver.rs` | `+14` | `+20` | `resolve_merge_base` |
| `EP/cycle_persist/resolve.rs` | `+32` | `+45` | `verify_diff_seal_epoch_aware` |
| `EP/apto_coherence.rs` | `+38` | `+55` | `V2Strict` vía `epoch_gates` |
| `EP/parental_close_gate.rs` | `+48` | `+70` | `resolve_persist_ref` + `V2Strict` |
| `EP/done_gate.rs` | `+28` | `+42` | `resolve_done_gate` + `pre_push_check` |
| `EP/pull_request_review.rs` | `+46` | `+70` | 4 puntos de aduana (`F-05`, `F-06`, `F-08`) |
| `EP/qa_attestation.rs` | `+30` | `+50` | `ppr_verdict_aprobado` + `try_write_from_ppr` |
| **Subtotal `execute-process` (`walkdir_rs`)** | **`+244` (`~106_269`)** | **`+364` (`<= 106_389`)** | **Margen libre `>= 2_611` LOC** |

Fuera de `walkdir_rs`:
- `SWCP/ops/{epoch_gates.rs, mod.rs, check_open_acs.rs}`: `+450..+600` LOC (lógica pura + unit tests `--lib`).
- `SddIA/engine/execute-process/tests/aut371_epoch_gates.rs`: `+600..+850` LOC (`0` LOC en P7).

---

## 3. Plan de compilación, sellado y tests filtrados para Tekton (D6.5)

### 3.1 Distinción nominal Cargo (`-p`) vs slug F5 (`--seal-capsules`) y blast radius `KA-TOR-01`

| Rol | Paquete Cargo (`-p`) | Slug F5 (`--seal-capsules`) | Binario ELF (`release` / `debug`) |
|---|---|---|---|
| Librería dominio SE | `sw-cycle-persist` | *(lib, sin binario)* | — |
| Cápsula persistencia | `sw-cycle-persist-capsule` | `sw-cycle-persist` | `SddIA/target/{release,debug}/sw-cycle-persist` |
| Motor procesos | `execute-process` | `execute-process` | `SddIA/target/{release,debug}/execute-process` |
| QA / Aduanas | `sddia-qa` | `sddia-qa` | `SddIA/target/{release,debug}/sddia-qa` |
| Artefactos | `sddia-artifacts` | `sddia-artifacts` | `SddIA/target/{release,debug}/sddia-artifacts` |

### 3.2 Comandos de compilación selectiva y sellado (`release` + `debug`, sin `--workspace`)

```bash
set -euo pipefail

# 1) Compilación selectiva release + debug (4 binarios blast radius)
CARGO_TARGET_DIR=SddIA/target cargo build --manifest-path SddIA/Cargo.toml --release \
  -p sw-cycle-persist-capsule -p execute-process -p sddia-qa -p sddia-artifacts

CARGO_TARGET_DIR=SddIA/target cargo build --manifest-path SddIA/Cargo.toml \
  -p sw-cycle-persist-capsule -p execute-process -p sddia-qa -p sddia-artifacts

# 2) Sellado en perfil release y debug (slugs F5, usando --inputs-file)
cat >/tmp/aut371-seal-release.json <<'EOF'
{"capsules":["sw-cycle-persist","execute-process","sddia-qa","sddia-artifacts"]}
EOF
SddIA/target/release/execute-process --seal-capsules --inputs-file /tmp/aut371-seal-release.json

cat >/tmp/aut371-seal-debug.json <<'EOF'
{"profile":"debug","capsules":["sw-cycle-persist","execute-process","sddia-qa","sddia-artifacts"]}
EOF
SddIA/target/release/execute-process --seal-capsules --inputs-file /tmp/aut371-seal-debug.json

# 3) Oráculo KA-TOR-01 y paridad de contratos
SddIA/target/release/sddia-qa verify-compiled-capsules --json > /tmp/aut371-capsules.log; rc=$?
python3 -c 'import json,sys; d=json.load(open("/tmp/aut371-capsules.log")); assert d.get("success") is True and d.get("stale_count")==0 and d.get("missing_count")==0 and d.get("binary_count")==d.get("crate_count"), d; print("KA-TOR-01 OK:", d.get("binary_count"), "binaries")'
test "$rc" -eq 0

SddIA/target/release/sddia-qa verify-contracts-parity --json > /tmp/aut371-parity.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut371-parity.log")); assert d.get("ok") is True or d.get("success") is True, d; print("PARITY OK")'
test "$rc" -eq 0
```

### 3.3 Reglas estrictas de tests filtrados (`L-TEST`)

- **PROHIBIDO** ejecutar `cargo test -p execute-process --lib` sin filtro (bug P1/P2 abierto en `kalma2.rs:504-526` `plumb-cid` / `tracker_stamp.rs:1443` `LAB-*`).
- **PROHIBIDO** encadenar `cargo test` o `sddia-qa run-cargo-test` a pipes sin `set -o pipefail`: volcar siempre a `/tmp/*.log`, capturar `rc=$?` y validar salida con `python3`.

```bash
set -euo pipefail

# 1) Librería sw-cycle-persist (--lib completo)
RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
  --manifest-path SddIA/Cargo.toml -p sw-cycle-persist --lib \
  > /tmp/aut371-test-swcp.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut371-test-swcp.log")); assert d.get("success") is True, d; print("sw-cycle-persist --lib OK")'
test "$rc" -eq 0

# 2) Suite de integración AUT-371 (5 gates, V1/V2, 4+ modos fail-closed, F-01..F-08)
RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
  --manifest-path SddIA/Cargo.toml -p execute-process --test aut371_epoch_gates \
  > /tmp/aut371-test-integ.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut371-test-integ.log")); assert d.get("success") is True, d; print("aut371_epoch_gates OK")'
test "$rc" -eq 0

# 3) Regresión filtrada --lib de los 5 gates + cycle_persist + oráculo P7
for filter in apto_coherence parental_close_gate done_gate pull_request_review qa_attestation cycle_persist aut354_ac3_p7_line_budget; do
  RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
    --manifest-path SddIA/Cargo.toml -p execute-process --lib "$filter" \
    > "/tmp/aut371-test-lib-${filter}.log"; rc=$?
  python3 -c "import json; d=json.load(open('/tmp/aut371-test-lib-${filter}.log')); assert d.get('success') is True, d; print('filter ${filter} OK')"
  test "$rc" -eq 0
done
```

---

## 4. Observaciones en frío (`P.X`) y restricciones innegociables para Tekton

- **Trazabilidad observacional (`P.X`):** al inicio (T0) y al cierre (T5), consultar en modo solo lectura `sddia-qa memory-store-status --json` y `sddia-qa telemetry-rollup --date YYYY-MM-DD --json` para registrar `useful_hit_rate` y estado del almacén de memoria. **PROHIBIDO** purgar átomos de `memory_atoms.lance`.
- **Barrera P7:** `0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/` (incluido `imprenta.rs`), `0` handlers nuevos en `execute-process/src/engine/handlers/`, `0` dependencias nuevas en `execute-process/Cargo.toml` ni en `sw-cycle-persist/Cargo.toml`, `0` cambios en `EP/diff_seal.rs`, `aut354_ac3_p7_line_budget` en verde (`<= 109_000` LOC).
- **Transferencia a PBI-4d:** no modificar `EP/diff_seal.rs`; mantener documentada la asimetría de exclusión de `validacion.json` en `recompute_digest_excluding_validacion`.
- **Gobernanza:** Git exclusivamente vía `skill:git-manager`; prohibido escribir semillas en `docs/todos/`; no editar `_agent_handoff.md` ni crear `validacion.md` manualmente (`KZ-PRM-06`).
- **Criterios de aceptación:** AC-1…AC-3 y oráculos de cierre de `clarify.md` (D4), matriz de pruebas en `spec.md` §7.
