---
feature_name: aut-372-diff-seal-v2
created: "2027-01-01"
updated: "2027-01-01"
process: feature
phase: Diseño de Blueprint
agent: dedalo
branch_name: feat/aut-372-diff-seal-v2
persist_ref: docs/features/aut-372-diff-seal-v2
pbi_ref: AUT-372
tracker_ref: AUT-372
spec_ref: docs/features/aut-372-diff-seal-v2/spec.md
status: phases_done
execution_id: "ba6cedb9-8c24-452f-8b42-421d74e25de1"
phases:
  - T0
  - T1
  - T2
  - T3
  - T4
  - T5
  - T6
---
# Plan — AUT-372 (PBI-4d): sellado criptográfico `diff_seal` v2

Blueprint de ejecución para **Tekton**. Diseño normativo completo en `spec.md`.
Abreviaturas:
- `EP = SddIA/engine/execute-process/src/engine`
- `SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src`

---

## 1. Fases y tareas (T0–T6)

| Fase | Tarea | Ficheros objetivo | Salida verificable | Estado |
|---|---|---|---|---|
| **T0** | Ola 0 / oráculo primero (`KZ-PRM-01`): línea base (`git_status` vía `skill:git-manager`, `HEAD @ 2ada36a3`), medir P7 en frío, capturar **rojo** de AC-1..AC-4 en `oracle-red.log` **antes** de cualquier cambio productivo. Consultar en solo lectura `memory-store-status --json` y `telemetry-rollup --date YYYY-MM-DD --json`. No purgar `memory_atoms.lance`. | `oracle-red.log`, `execution.md` | Rojo documentado; línea base P7 registrada | done |
| **T1** | Helper de dominio en `sw-cycle-persist` (0 deps): `clear_sealed_block` en `SWCP/fs_dual_store.rs`; crear `SWCP/ops/seal_validacion_v2.rs` (`seal_or_reseal_validacion_v2`); exportar en `SWCP/ops/mod.rs`; unit tests `--lib` §9.1 de `spec.md`. | `SWCP/fs_dual_store.rs`, `SWCP/ops/seal_validacion_v2.rs`, `SWCP/ops/mod.rs` | `-p sw-cycle-persist --lib` verde (`RUSTFLAGS="-Dwarnings"`) | done |
| **T2** | Digest, listado, CI, ready, reseal y accept en `EP/diff_seal.rs` según `spec.md` §3 y §6.1. Pathspec v2 enumerado; v1 histórico intacto. | `EP/diff_seal.rs` | Compilación limpia; filtros `--lib diff_seal` verdes | done |
| **T3** | Cableado DCC, worktree, anclas y fusión: `EP/delivery_close.rs` (commit `validacion.json` vía `skill:git-manager`); `EP/qa_attestation.rs` (`L-WORKTREE`); `EP/pr_cycle_proofs.rs` + `EP/tracker_pbi_meta.rs` (`L-ANCHOR`); `EP/accept_pr.rs` si el gate no queda encapsulado; reexports en `EP/cycle_persist/mod.rs`. `sddia-qa` y `.github/workflows/sddia-index-qa.yml`: **0** cambios de CLI/YAML. | ficheros §6.2–§6.6 | Compilación limpia; P7 verde | done |
| **T4** | Suite `SddIA/engine/execute-process/tests/aut372_diff_seal_v2.rs` cubriendo AC-1..AC-4 y la matriz §9.2. Vacunas filtradas `--lib` + `--test aut372_diff_seal_v2` + `-p sddia-qa --lib`. Volcado a `/tmp/*.log` + `rc=$?`. | `tests/aut372_diff_seal_v2.rs` | Integración y filtros en verde; `oracle-green.log` | done |
| **T5** | Compilación selectiva y sellado `KA-TOR-01`: `release`+`debug`, `CARGO_TARGET_DIR=SddIA/target`, sin `--workspace`, 4 binarios (`sw-cycle-persist-capsule`, `execute-process`, `sddia-qa`, `sddia-artifacts`), sellado con slugs F5. | `SddIA/target/{release,debug}/` | 4 binarios compilados y sellados en ambos perfiles | done |
| **T6** | Oráculos de cierre, Barrera P7 y trazabilidad: `run-cargo-test` filtrado, `verify-contracts-parity --json`, `verify-compiled-capsules --json`, auditoría P7 (`0` `sddia-core/`, `0 B` `sddia-io/`, `0` handlers/deps, `0` cambios de workflow YAML), relectura observacional P.X. | `implementation.md`, `execution.md` | Oráculos verdes; P7 y KA-TOR-01 verificados | done |

**Orden:** `T0 → T1 → T2 → T3 → T4 → T5 → T6`.

`delegates_to` de ejecución (Tekton, no Dedalo): `skill:git-manager`, `skill:shell-executor` vía `sddia-qa run-cargo-test` / build / seal. Dedalo no instancia el proceso; deja el blueprint listo.

---

## 2. Ola 0 — captura en rojo (antes de T1)

Tekton escribe `docs/features/aut-372-diff-seal-v2/oracle-red.log` con evidencia de que hoy:

1. Digest v2 incluye `validacion.json` y excluye `validacion.md` (inverso de AC-1).
2. CI omite persist v2 sin YAML (`verify_diff_seal_ci` → `skipped`).
3. DCC/reseal mutarían `validacion.md` y no sellan JSON.
4. `orphan_merge` v2 sin YAML y sin proof → verdadero falso orphan.

Comandos de observación (sin modificar producto):

```bash
set -euo pipefail
SddIA/target/release/sddia-qa repo-baseline-status --json > /tmp/aut372-baseline.log; rc=$?
test "$rc" -eq 0

RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
  -p execute-process --lib aut354_ac3_p7_line_budget \
  > /tmp/aut372-p7-t0.log; rc=$?
test "$rc" -eq 0
```

Los tests nuevos de AC aún no existen en T0: el rojo se documenta por lectura de fuentes + reproducción mínima en `/tmp` si Tekton la ejecuta, y se vuelca a `oracle-red.log`. Tras T4, `oracle-green.log` demuestra el paso a verde.

---

## 3. Presupuesto LOC P7 (`<= 109_000`)

Línea base verificada @ `2ada36a3`: `106262 / 109000` LOC en `execute-process/src/` (colchón 2738). Post-implementación: ver `implementation.md`.

| Fichero `walkdir_rs` | Delta obj | Delta máx |
|---|---:|---:|
| `execute-process/Cargo.toml` | `0` | `0` |
| `EP/diff_seal.rs` | `+180` | `+280` |
| `EP/delivery_close.rs` | `+40` | `+70` |
| `EP/qa_attestation.rs` | `+20` | `+35` |
| `EP/pr_cycle_proofs.rs` | `+30` | `+50` |
| `EP/tracker_pbi_meta.rs` | `+20` | `+40` |
| `EP/accept_pr.rs` | `+8` | `+20` |
| `EP/cycle_persist/mod.rs` | `+8` | `+16` |
| **Subtotal** | **`+306` (`~106_546`)** | **`+511` (`<= 106_773`)** |

Fuera de P7: `SWCP` helper `+180..+280`; `tests/aut372_diff_seal_v2.rs` `+550..+800`; workflow YAML `0`.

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

### 4.2 Build y sello

```bash
set -euo pipefail

CARGO_TARGET_DIR=SddIA/target cargo build --manifest-path SddIA/Cargo.toml --release \
  -p sw-cycle-persist-capsule -p execute-process -p sddia-qa -p sddia-artifacts

CARGO_TARGET_DIR=SddIA/target cargo build --manifest-path SddIA/Cargo.toml \
  -p sw-cycle-persist-capsule -p execute-process -p sddia-qa -p sddia-artifacts

cat >/tmp/aut372-seal-release.json <<'EOF'
{"capsules":["sw-cycle-persist","execute-process","sddia-qa","sddia-artifacts"]}
EOF
SddIA/target/release/execute-process --seal-capsules --inputs-file /tmp/aut372-seal-release.json

cat >/tmp/aut372-seal-debug.json <<'EOF'
{"profile":"debug","capsules":["sw-cycle-persist","execute-process","sddia-qa","sddia-artifacts"]}
EOF
SddIA/target/release/execute-process --seal-capsules --inputs-file /tmp/aut372-seal-debug.json

SddIA/target/release/sddia-qa verify-compiled-capsules --json > /tmp/aut372-capsules.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut372-capsules.log")); assert d.get("success") is True and d.get("stale_count")==0 and d.get("missing_count")==0 and d.get("binary_count")==d.get("crate_count"), d; print("KA-TOR-01 OK")'
test "$rc" -eq 0

SddIA/target/release/sddia-qa verify-contracts-parity --json > /tmp/aut372-parity.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut372-parity.log")); assert d.get("ok") is True or d.get("success") is True, d; print("PARITY OK")'
test "$rc" -eq 0
```

### 4.3 Tests filtrados (`L-TEST`)

- **PROHIBIDO** `cargo test -p execute-process --lib` sin filtro.
- **PROHIBIDO** encadenar tests a pipes sin `set -o pipefail`.

```bash
set -euo pipefail

RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
  -p sw-cycle-persist --lib \
  > /tmp/aut372-test-swcp.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut372-test-swcp.log")); assert d.get("success") is True, d'
test "$rc" -eq 0

RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
  -p execute-process --test aut372_diff_seal_v2 \
  > /tmp/aut372-test-integ.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut372-test-integ.log")); assert d.get("success") is True, d'
test "$rc" -eq 0

for filter in diff_seal delivery_close accept_pr tracker_pbi_meta pr_cycle_proofs qa_attestation cycle_persist aut354_ac3_p7_line_budget; do
  RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
    -p execute-process --lib "$filter" \
    > "/tmp/aut372-test-lib-${filter}.log"; rc=$?
  python3 -c "import json; d=json.load(open('/tmp/aut372-test-lib-${filter}.log')); assert d.get('success') is True, d"
  test "$rc" -eq 0
done

RUSTFLAGS="-Dwarnings" SddIA/target/release/sddia-qa run-cargo-test --json -- \
  -p sddia-qa --lib \
  > /tmp/aut372-test-qa.log; rc=$?
python3 -c 'import json; d=json.load(open("/tmp/aut372-test-qa.log")); assert d.get("success") is True, d'
test "$rc" -eq 0
```

---

## 5. Restricciones innegociables para Tekton

- **Ola 0 primero:** no tocar producto antes de `oracle-red.log`.
- **Pathspec v2:** no usar `:(exclude)docs/**/validacion.md` en `V2Strict`; enumerar `validacion.md` ajenos; incluir `{persist}/validacion.md`; excluir `validacion.json`.
- **Reseal:** no relajar `seal()`; usar `clear_sealed_block` + `seal`. No invocar `reseal_validacion` ops en v2. No mutar `validacion.md`.
- **Anclas:** proof primario; `producer.execution_id` no es Presented `event_id`; `presented_event_id_from_validacion` v2 → `None`.
- **CI YAML:** no editar `.github/workflows/sddia-index-qa.yml`.
- **P7:** `0` `sddia-core/`, `0 B` `sddia-io/`, `0` handlers/deps, techo `109_000`.
- **Git:** solo `skill:git-manager` en DCC; reseal pre-push conserva su contrato de commit vigente sobre el path `.json`.
- **KM:** no escribir `docs/todos/`.
- **Handoff:** no editar `_agent_handoff.md` ni crear `validacion.md` a mano.
- **CA CI:** en Ejecución/Verificación **pre-PR**, AC-4 se cierra con tests `ac4_ci_verify_*` + `sddia-qa verify-diff-digest --json --head <HEAD> --target-branch main` en verde; el check remoto `sddia-diff-digest` (`run_id` verde en GitHub Actions) se exige solo en compuerta **post-PR** (`pull-request-review` / `accept-pr`), no como bloqueo del cierre de fase Tekton ni de `delivery_close`.
- **Criterios:** AC-1…AC-4 y oráculos de `clarify.md` D4; matriz `spec.md` §9.
