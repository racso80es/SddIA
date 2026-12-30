---
feature_name: sddia-audit-contracts
created: "2026-12-30"
updated: "2026-12-30"
process: feature
branch_name: feat/sddia-audit-contracts
persist_ref: docs/features/sddia-audit-contracts
pbi_ref: AUT-355
document_id: PBI-AUD-1
execution_id: "a99cddb6-f73d-431a-8f25-da3882a00846"
refinement_execution_id: "2ad29e52-9bda-4246-914d-92a3d501f78e"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: forja-cerrada
status: done
phases:
  - id: T0-ola0-red-oracles
    status: done
    intent: Baseline hermético y captura oracle-red.log antes de genoma productivo
  - id: T1-crate-wrappers-sha
    status: done
    intent: Alta crate satélite, wrappers RelRepoPath/Slug, GitSha40 local, ConstitutionRef
  - id: T2-payload-derived-wave
    status: done
    intent: Payload, derived, WaveZeroMatrix, validate, computer, assert DerivedMismatch
  - id: T3-lib-oracles
    status: done
    intent: Suite --lib AC-2 completa en verde
  - id: T4-schema-parity-qa
    status: done
    intent: Schema envelope, catálogo, emisor schemars, conexión verify-contracts-parity
  - id: T5-verify-ac-capsules
    status: done
    intent: AC-1…5, rebuild sddia-qa, seal, KA-TOR, DCC, docs forja
rbac_ok: true
scope: "Crate satélite + schema sddia.audit.report + paridad sddia-qa; 0 kernel / 0 B io / 0 execute-process / 0 sw-cycle-persist"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-355.jsonl"
---

# Plan / Blueprint — sddia-audit-contracts (`AUT-355`)

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-355** / **PBI-AUD-1**). Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

`target_executor_rbac.allowed_policies` de Tekton: `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations` (más `chaos-engineering`, `tracker-operations`).

## Viabilidad RBAC

| Cápsula | Context | ¿Permitida? |
|---------|---------|-------------|
| `skill:filesystem-manager` | `filesystem-ops` | sí |
| `skill:shell-executor` | `system-operations` | sí (`cargo test/clippy/build -p`, `sddia-qa`) |
| `skill:git-manager` | `source-control` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` | `ecosystem-evolution` | sí — `--seal-capsules` post-forja |
| `tool:sddia-qa` | binario vía `shell-executor` | sí |

**Prohibido:** mutar `SddIA/sddia-core/`; crecer `SddIA/sddia-io/`; tocar `SddIA/engine/execute-process/`; depender de `sw-cycle-persist`; añadir serde/JsonSchema a primitivas kernel; emitir schema desde `sddia-io`; cablear writers/handlers de auditoría; incrustar `narrative_md`; `cargo build --workspace --release`; TODOs bajo `docs/todos/`; editar `docs/audits/AUT-355.md`.

---

## Fases declarativas

```yaml
phases:
  - id: t0_ola0_red_oracles
    name: "T0 Ola 0 baseline y oráculos en rojo"
    intent: "Registrar baseline y capturar fallo AC-1..AC-5 en oracle-red.log antes de materializar el crate."
    delegates_to: ["skill:git-manager", "skill:shell-executor", "skill:filesystem-manager"]
  - id: t1_crate_wrappers_sha
    name: "T1 Crate, wrappers y GitSha40"
    intent: "Scaffold sddia-audit-contracts + miembro workspace + AuditRelPath/AuditSlug/ConstitutionRef/GitSha40."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - id: t2_payload_derived_wave
    name: "T2 Payload, derived y wave-zero"
    intent: "Tipos cerrados P1/P2, DerivableState, validate, AuditReportComputer, assert_derived_matches."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - id: t3_lib_oracles
    name: "T3 Oráculos --lib"
    intent: "Casos AC-2: deny_unknown, DA-2, SHA, líneas, axes, wave-zero, DerivedMismatch ×3."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - id: t4_schema_parity_qa
    name: "T4 Schema, catálogo y paridad QA"
    intent: "emit_audit_report_schema, schema disco, fila contracts-contract, dep y emit_for en sddia-qa."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - id: t5_verify_close
    name: "T5 Verificar AC y cápsulas"
    intent: "AC-1..AC-5, rebuild -p sddia-qa, seal, KA-TOR, DCC, implementation.md/execution.md."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Ola 0 (**KZ-PRM-01** / AC-1…AC-5)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | Baseline | `git-manager status`; anotar untracked (`docs/features/sddia-audit-contracts/`, `docs/audits/AUT-355.md`); no exigir porcelain vacío mientras el diseño no esté commiteado. Registrar estado real; ausencia de `.events` / `orchestration` / `telemetry` / `_lab` en raíz si aplica |
| T0.2 | Huecos en rojo | Confirmar ENOENT `SddIA/crates/`; schema `sddia.audit.report` ausente; `cargo test -p sddia-audit-contracts --lib` falla (package inexistente); `verify-contracts-parity` aún no lista el id (o checked_schemas baseline) |
| T0.3 | Captura | Persistir salida en `docs/features/sddia-audit-contracts/oracle-red.log` **antes** de T1 |

**Commit** (`git-manager`): `test(sddia-audit-contracts): capture audit-contracts red oracles`.

---

## T1 — Crate, wrappers y GitSha40 (**AC-1** / **L-SEDE** / **L-BLIND** / **L-SHA** / **D-WS** / **D-WRAP-*** / **D-SHA**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | Scaffold | `SddIA/crates/sddia-audit-contracts/{Cargo.toml,src/lib.rs}` lib-only; deps de `spec.md` §3.1 |
| T1.2 | Workspace | `members` += `"crates/sddia-audit-contracts"`; **no** añadir a `default-members` |
| T1.3 | Wrappers | `AuditRelPath`, `AuditSlug`, `ConstitutionRef` (`spec.md` §4) |
| T1.4 | `GitSha40` | local; tests parse/rechazo; **0** `sw-cycle-persist` en manifiesto |
| T1.5 | Compile | `cargo test --manifest-path SddIA/Cargo.toml -p sddia-audit-contracts --lib` (puede quedar parcial hasta T3) |

**Commit:** `feat(sddia-audit-contracts): scaffold satellite crate with path slug and GitSha40`.

---

## T2 — Payload, derived y wave-zero (**AC-1** / **L-P1** / **L-P2** / **L-DERIVE** / **L-WAVE** / **L-CLOSED** / **L-NARR**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | Enums + structs | `spec.md` §5–§6; `deny_unknown_fields`; **sin** `narrative_md` |
| T2.2 | `DerivableState` | regla L-DERIVE; ignora `wave_zero_matrix` |
| T2.3 | `validate_audit_report_payload` | schema_version, id, líneas, axes `1..=4` |
| T2.4 | Computer | `AuditReportComputer` + `assert_derived_matches` |
| T2.5 | Compile | crate typecheck |

**Commit:** `feat(sddia-audit-contracts): add closed AuditReportPayload derived and wave-zero matrix`.

---

## T3 — Oráculos `--lib` (**AC-2**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | Rechazos | unknown fields; DA-2; SHA simbólicos; líneas; axes 0 y 5 |
| T3.2 | Wave-zero | independencia de `compute_derived` |
| T3.3 | DerivedMismatch | fixtures de los 3 `AuditVerdict` con derived alterado |
| T3.4 | Verde | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-audit-contracts --lib` |

**Commit:** `test(sddia-audit-contracts): lib oracles for closed audit report contract`.

---

## T4 — Schema, catálogo y paridad (**AC-3** / **L-P4** / **L-CATALOG** / **L-IO0** / **D-PARITY** / **D-ENVELOPE-SCHEMA** / **D-ENV-VER**)

| # | Entregable | Detalle |
|---|------------|---------|
| T4.1 | Emisor | `envelope_schema.rs` + `schema_emit.rs`; `emit_audit_report_schema()` |
| T4.2 | Disco | `SddIA/contracts/sddia.audit.report.schema.json` (pretty + newline) |
| T4.3 | Catálogo | fila `sddia.audit.report` `1.0.0` en `contracts-contract.md` |
| T4.4 | QA | dep path en `sddia-qa/Cargo.toml`; `AUDIT_SCHEMA_CATALOG` + `emit_for` + `check_catalog` |
| T4.5 | Test emisión | asserts `$id`, Draft 2020-12, nested `additionalProperties`, enums verdict |
| T4.6 | Paridad debug | build `-p sddia-qa` debug si hace falta; `verify-contracts-parity --json` → `ok: true` |

**Commit:** `feat(sddia-qa): connect sddia.audit.report schema parity from satellite crate`.

---

## T5 — Verificación AC + cápsulas (**AC-4** / **AC-5** / **L-CAPSULE** / **L-QA**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T5.1 | Congelar + `--lib` | clippy `-D warnings` + `cargo test -p sddia-audit-contracts --lib` (+ `-p sddia-qa` si el lib de QA se ve afectado) **antes** de `release` |
| T5.2 | AC-5 | diff git-manager: 0 paths en `sddia-core/`, `sddia-io/`, `execute-process/`, `sw-cycle-persist/`; manifiesto satélite sin esa dep |
| T5.3 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p sddia-qa` (y pkgs stale que liste KA-TOR). **PROHIBIDO `--workspace`** |
| T5.4 | Seal | `execute-process --seal-capsules` JSON inline (`write_genome: false`, `write_witness: true`; nunca ruta de fichero) |
| T5.5 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| T5.6 | Paridad release | `sddia-qa verify-contracts-parity --json` → `ok: true` |
| T5.7 | DCC | `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → evidencia bajo `persist_ref` |
| T5.8 | Docs | `implementation.md`, `execution.md` (sin literales prohibidos), `validacion.md` mapa plano `AC-n: APTO` |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

```text
T0 → T1 → T2 → T3 → T4 → T5
```

T5 solo con T1–T4 verdes.

### Secuencia de build obligatoria (T5 — sin `--workspace`)

1. Debug: clippy `-D warnings` + `cargo test -p sddia-audit-contracts --lib`.
2. Detectar stale: `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`.
3. Release solo `-p sddia-qa` (y stale listados).
4. Resellar JSON inline.
5. KA-TOR-01 — igualdad; sin número mágico.
6. `verify-contracts-parity --json`.
7. DCC + docs. `validacion.md`: `AC-1: APTO` … `AC-5: APTO`.

No cablear writers. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-5 según `spec.md` / `objectives.md`, cada uno con oráculo de `spec.md` §10.
- Laudos L-* y decisiones D-* respetados.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-355** / documento **PBI-AUD-1**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Mutar `RelRepoPath` para serde | Wrapper `AuditRelPath` (**D-WRAP-PATH** / **L-BLIND**) |
| Confundir payload `1.0.0` con envelope dual `2.0.0` | **D-ENV-VER** explícito |
| `schema_parity` solo mira keys raíz | Test `--lib` nested additionalProperties + enums (**AC-3**) |
| Importar `GitSha40` del códice | Copia local + test de manifiesto (**L-SHA**) |
| Emisor en `sddia-io` | Emisor en satélite; QA solo conecta (**L-IO0**) |
| `wave_zero_matrix` altera veredicto | `compute_derived` ignora la matriz (**L-WAVE**) + test |
| Stale de `sddia-qa` por path-dep | Rebuild `-p sddia-qa` + seal (**L-QA** / **L-CAPSULE**) |
| Contar crate lib en KA-TOR | `SCAN_ROOTS` no incluye `crates/`; invariante igualdad |
| Acrecer writers / handlers | Abort scope (**L-P7** / **L-SCOPE**) |
