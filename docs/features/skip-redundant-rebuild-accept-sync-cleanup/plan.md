---
feature_name: skip-redundant-rebuild-accept-sync-cleanup
created: "2026-12-21"
updated: "2026-12-21"
process: feature
branch_name: feat/skip-redundant-rebuild-accept-sync-cleanup
persist_ref: docs/features/skip-redundant-rebuild-accept-sync-cleanup
pbi_ref: AUT-311
document_id: AUT-311
execution_id: "1daebd12-d4b0-4a53-9683-bc321919bc4e"
refinement_execution_id: "89b2912f-2d1c-4bbf-8f1f-22127883daf2"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: ejecucion
status: executed
phases:
  - id: T0-freshness-classifier
    status: done
    intent: TargetFreshness + classify/partition sobre ELF release + witness + digest KA-TOR-01
  - id: T1-wire-maybe-recycle
    status: done
    intent: Filtro post-plan en maybe_recycle_after_merge; skip all-fresh; build/seal solo rebuild; restart sobre plan.targets
  - id: T2-telemetry-schema
    status: done
    intent: JSON machine-readable freshness_gate / build_skipped / conteos / samples
  - id: T3-lib-oracles
    status: done
    intent: Suites --lib AC-1…5 + captura oráculo rojo Ola 0
  - id: T4-verify-ac-capsules
    status: done
    intent: clippy/tests/release selectivo, seal, KA-TOR, DCC, docs forja
rbac_ok: true
scope: "Skip/parcial cargo build release en accept-sync-cleanup recycle vía frescura KA-TOR-01; sin reabrir capsule_seal inventario"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-311.jsonl"
---

# Plan / Blueprint — skip-redundant-rebuild-accept-sync-cleanup

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-311**).

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test/clippy/build` selectivo) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → seal-capsules | sí — post-forja (**L-CAPSULE**) |
| entity-manager mutando evolution/genoma ajeno / taxonomía | **no** — 0 DA-2 indebido |

**Prohibido:** reabrir inventario/genoma de `capsule_seal`; saltar daemon restart por frescura; soft-skip sin telemetría; relajar fail-closed; perfiles `debug` / otros handlers accept-pr; TODOs bajo `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`); `cargo build --workspace` en release; número mágico de binarios.

---

## Fases declarativas

```yaml
phases:
  - name: "T0 Freshness classifier"
    intent: "classify_target_freshness + partition_recycle_targets (Fresh/Stale/Missing) fail-closed."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T1 Wire maybe_recycle_after_merge"
    intent: "Filtro post-plan; all-fresh skip cargo+seal; parcial -p/run_batch; restart sobre plan.targets."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 Telemetry schema"
    intent: "JSON reason=ka_tor_01_targets_fresh / freshness_gate / build_skipped / conteos."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 Lib oracles"
    intent: "--lib AC-1…5; BuildRunner mock; oráculo rojo Ola 0 capturado."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T4 Verify AC + capsules"
    intent: "AC-1…6: tests, seal, verify-compiled-capsules, DCC, docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Clasificador de frescura (**AC-1** / **AC-5** / **L-FRESH** / **L-FAILCLOSED**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | Tipos | `TargetFreshness { Fresh, Stale, Missing }` + `FreshnessPartition` en `runtime_recycle.rs` |
| T0.2 | `classify_target_freshness` | ELF `release_elf_path` → witness `read_capsule_witness` → digest `compute_capsule_source_digest`; mismatch → Stale; gaps → Missing |
| T0.3 | `partition_recycle_targets` | Parte `plan.targets` en `fresh` vs `rebuild` (stale∪missing); conteos |
| T0.4 | Compilar | `cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib` (casos T0 pueden aterrizar en T3) |

**Commit** (`git-manager`): `feat(runtime-recycle): classify KA-TOR-01 target freshness before rebuild`.

---

## T1 — Cableado `maybe_recycle_after_merge` (**AC-2** / **AC-3** / **AC-4** / **L-GATE** / **L-DAEMON**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | Enganche | Tras `compute_recycle_targets` y `!plan.skipped`, llamar `partition_recycle_targets` **antes** de cargo |
| T1.2 | All-fresh | Si `rebuild` vacío → return skip JSON §5.1; **0** spawn cargo; **0** `run_batch` |
| T1.3 | Parcial | `cargo build --release -p` solo `rebuild`; `run_batch.names` = rebuild; check ELF post-build solo rebuild |
| T1.4 | Daemon | `targets_require_daemon_restart(&plan.targets)` en **ambos** caminos (all-fresh y recycled) |
| T1.5 | Lab / plan.skipped | Early returns existentes intactos (**L-LAB**) |
| T1.6 | Build hook | Factorizar spawn cargo a `run_release_build` / `BuildRunner` inyectable en tests (spec §8) |

**Commit:** `feat(runtime-recycle): skip or narrow release rebuild when capsules already fresh`.

---

## T2 — Telemetría machine-readable (**L-TELEM**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | All-fresh JSON | `skipped: true`, `reason: "ka_tor_01_targets_fresh"`, `freshness_gate: "all_fresh"`, `build_skipped: true`, conteos + samples, `seal.skipped`, `restart` real |
| T2.2 | Partial/all-rebuild JSON | `recycled: true`, `freshness_gate: partial\|all_rebuild`, `build_skipped: false`, `rebuild_*` / `fresh_*`, `seal` de batch |
| T2.3 | Samples | ≤12 en samples de paths/targets (paridad con camino actual) |
| T2.4 | accept_pr | Confirmar que `state["runtime_recycle"]` recibe el Value enriquecido **sin** cambio de handler |

**Commit:** `feat(runtime-recycle): emit freshness_gate telemetry on recycle skip and partial rebuild`.

---

## T3 — Oráculos `--lib` + Ola 0 (**AC-1…5**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.0 | Oráculo rojo Ola 0 | Antes o al inicio de forja: capturar fallo que demuestre ausencia de filtro / spawn incondicional (log bajo `persist_ref`; no inventar verde) |
| T3.1 | Fresh | Fixture ELF+witness alineados a digest → `Fresh` |
| T3.2 | Stale | Witness `source_sha256` distinto → `Stale` → entra en rebuild |
| T3.3 | Missing | Sin ELF / sin witness / digest err → `Missing` → rebuild; **nunca** Fresh (**AC-5**) |
| T3.4 | All-fresh skip | `BuildRunner` mock: 0 invocaciones; JSON `reason=ka_tor_01_targets_fresh` (**AC-2**) |
| T3.5 | Parcial | Solo subset `-p` / names seal (**AC-3**) |
| T3.6 | Daemon | Plan con órgano systemd fresco + rebuild vacío → restart aún evaluado sobre plan (**AC-4**) |
| T3.7 | Verde | `cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib` |
| T3.8 | Nombres | Fixtures `file_name.len() <= 128` B |

**Commit:** `test(runtime-recycle): lib oracles for KA-TOR-01 freshness skip and partial rebuild`.

---

## T4 — Verificación AC + cápsulas (**AC-6** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T4.1 | Congelar + `--lib` | `cargo clippy` y `cargo test --lib` en `-p execute-process` **antes** de `release` |
| T4.2 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p execute-process` (+ deps stale si `verify-compiled-capsules` las marca); **PROHIBIDO `--workspace`** |
| T4.3 | Seal pre-suite | `execute-process --seal-capsules --inputs '<JSON inline>'` (`write_genome: false`, `write_witness: true`; **nunca** ruta de fichero) |
| T4.4 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| T4.5 | `--lib` final + DCC | Pasada `--lib` post-sellado + `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → evidencia bajo `persist_ref` |
| T4.6 | Docs | `implementation.md`, `execution.md`, `validacion.md` mapa plano `AC-n: APTO` |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

1. **T3.0** captura oráculo rojo (hueco vivo).
2. **T0** clasificador puro.
3. **T1** cableado + BuildRunner.
4. **T2** schema JSON (puede ir junto a T1 en el mismo commit si el diff es cohesivo).
5. **T3.1–T3.7** oráculos verdes `--lib`.
6. **T4** congelación → build `-p` release → seal → KA-TOR → DCC → docs.

### Secuencia de build obligatoria (T4 — sin `--workspace`)

> Tocar `execute-process` invalida binario stale. **Congelar código y pasar `--lib` antes de `release`.** **PROHIBIDO `--workspace`.**

1. **Debug:**
   - `cargo clippy --manifest-path SddIA/Cargo.toml -p execute-process --all-targets -- -D warnings`
   - `cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib`
2. **Detectar stale:** `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`
3. **Release selectivo:** `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkg_stale…>`
4. **Resellar** con JSON inline (`write_genome: false`, `write_witness: true`).
5. **KA-TOR-01** — invariante igualdad; sin número mágico de binarios.
6. **`--lib` post-seal + DCC** — log bajo `docs/features/skip-redundant-rebuild-accept-sync-cleanup/`.
7. **Docs:** `validacion.md` `AC-1: APTO` … `AC-6: APTO`.

No materializar KM en `docs/todos/`. No saltar daemon por frescura.

## Criterios de salida del blueprint

- AC-1…AC-6 según `spec.md` / `objectives.md`.
- Laudos L-MISSION, L-GATE, L-FRESH, L-FAILCLOSED, L-ALL-FRESH, L-PARTIAL, L-DAEMON, L-LAB, L-TELEM, L-CAPSULE, L-SCOPE, L-ACCEPT, L-TRACKER, L-GIT respetados.
- Decisiones Dedalo cerradas: helper nuevo en `runtime_recycle`; reason `ka_tor_01_targets_fresh`; BuildRunner para oráculo AC-2.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-311**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Saltar daemon al skip build | Restart siempre sobre `plan.targets` (**L-DAEMON** / AC-4) |
| Soft-fresh ante witness gap | Fail-closed → Missing (**L-FAILCLOSED** / AC-5) |
| Reabrir capsule_seal | Solo consumo digest/witness; filtro local (**L-SCOPE**) |
| Tests flaky con cargo real | `BuildRunner` mock + fixtures tempfile (**T1.6** / T3) |
| Telemetría opaca | Schema fijo `ka_tor_01_targets_fresh` + conteos (**L-TELEM**) |
| Capsule count al rebuild release | Invariante igualdad; sin número mágico (**L-CAPSULE**) |
| Acrecer a debug/otros handlers | Abort scope creep (**L-ACCEPT**) |
| Inventar oráculo verde Ola 0 | Capturar rojo real antes de forja (T3.0) |
