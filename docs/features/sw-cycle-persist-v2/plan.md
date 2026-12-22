---
feature_name: sw-cycle-persist-v2
created: "2026-12-22"
updated: "2026-12-22"
process: feature
branch_name: feat/sw-cycle-persist-v2
persist_ref: docs/features/sw-cycle-persist-v2
pbi_ref: AUT-327
tracker_ref: AUT-327
execution_id: "6a565ad5-39e4-494f-9ff6-c406ec07406b"
refinement_execution_id: "4612f480-bed3-432c-ac07-2f94108c8384"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: blueprint-ready
phases:
  - id: T0-ola0-red-oracles
    status: done
    intent: Baseline hermético y captura oracle-red.log antes de genoma productivo
  - id: T1-dto-v2-persist-ref
    status: done
    intent: DTOs v2, PersistRef endurecido, CheckOutcome y DerivableState
  - id: T2-fs-dual-store-epoch-v1ro
    status: done
    intent: FsDualArtifactStore, censo de época, integridad y lector v1 RO
  - id: T3-schemars-parity
    status: done
    intent: Schemas sddia.se.* y verify-contracts-parity conservando catálogo v1
  - id: T4-capsule-meta-enum-atomic
    status: done
    intent: Cápsula meta 2.0, CapsuleOp tipado y escritura atómica
  - id: T5-tool-genomic-update
    status: done
    intent: "entity-manager: cuerpo/hash/eda-coverage actualizados; Laudo 1 version 1.0.0"
  - id: T6-verify-ac-capsules
    status: done
    intent: AC-1…7, seal 41 testigos, KA-TOR/DCC, docs forja
rbac_ok: true
scope: "Ola 2 Dominio sw-cycle-persist v2; consumo Core AUT-326; sin migrar consumidores ni reabrir sddia-core"
---

# Plan / Blueprint — sw-cycle-persist-v2 (`AUT-327`)

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

`target_executor_rbac.allowed_policies` de Tekton: `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations` (más `chaos-engineering`, `tracker-operations`).

## Viabilidad RBAC

| Cápsula | Context | ¿Permitida? |
|---------|---------|-------------|
| `skill:filesystem-manager` | `filesystem-ops` | sí |
| `skill:shell-executor` | `system-operations` | sí (`cargo test/clippy/build`, `sddia-qa`, búsquedas) |
| `skill:git-manager` | `source-control` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` | `ecosystem-evolution` | sí — `entity-manager` (tool) y `--seal-capsules` |
| `action:crypto-broker` | `quality-assurance` (broker; no se declara en `delegates_to` de este plan) | no invocar directo; la forja `entity-manager` lo usa internamente |
| `tool:sw-cycle-persist` | `filesystem-ops` | sí — smoke de cápsula si hace falta |
| `tool:sddia-qa` | binario vía `shell-executor` | sí |

**Prohibido:** mutar `sddia-core` / `DualArtifactStore` / `CycleArtifactStorePort`; meter `PersistRef`/`GitSha40`/`docs/` en Core o en `sddia-io`; migrar `execute-process` / `pre-push`; escribir pares `.json` en este expediente; editar la tool a mano; TODOs bajo `docs/todos/`; `--workspace` en `release`; aceptar `idempotent` como mutación de `entity-manager`.

Patrones: el catálogo `directories.patterns` no aporta UUID aplicable; el plan no etiqueta `[PATTERN-…]`.

---

## Fases declarativas

```yaml
phases:
  - id: t0_ola0_red_oracles
    name: "T0 Ola 0 baseline y oráculos en rojo"
    intent: "Registrar baseline y capturar fallo AC-1..AC-7 en oracle-red.log antes de materializar DTOs productivos."
    delegates_to: ["skill:git-manager", "skill:shell-executor", "skill:filesystem-manager"]
  - id: t1_dto_v2
    name: "T1 DTOs v2 y PersistRef"
    intent: "Payloads plan/execution/objectives/validacion, CheckOutcome, PersistRef+RelRepoPath, DerivableState."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - id: t2_fs_dual_store
    name: "T2 Store disco, época y v1 RO"
    intent: "FsDualArtifactStore, MixedSchemaVersion, integridad fail-closed, fixtures v1."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - id: t3_schemars_parity
    name: "T3 Schemas y paridad CI"
    intent: "schemars sddia.se.* 2.0.0 + verify-contracts-parity; catálogo v1 intacto."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - id: t4_capsule
    name: "T4 Cápsula v2"
    intent: "meta obligatorio, CapsuleOp, ops v2, write_bytes_atomic en StdArtifactFs."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - id: t5_tool_genome
    name: "T5 Genoma de la tool"
    intent: "entity-manager update sw-cycle-persist (Laudo T5: version 1.0.0) + hash + evolution."
    delegates_to: ["action:execute-process", "skill:shell-executor", "skill:filesystem-manager"]
  - id: t6_verify_close
    name: "T6 Verificar AC y cápsulas"
    intent: "AC-1..AC-7, seal, KA-TOR, DCC, implementation.md/execution.md."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Ola 0 (**KZ-PRM-01** / AC-1…AC-7)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | Baseline | `git-manager status`; anotar untracked (`docs/features/sw-cycle-persist-v2/`, `docs/audits/AUT-327.md`); no exigir porcelain vacío mientras el diseño no esté commiteado. Registrar en `execution.md` el estado real, ausencia de `.events`/`orchestration`/`telemetry`/`_lab` en raíz si aplica, y baseline `cargo test -p sw-cycle-persist -p sw-cycle-persist-capsule -p sddia-io -p sddia-qa` **antes** de stubs |
| T0.2 | Stubs rojos | Tests/oráculos que fallen: DTOs v2 ausentes, schemas `sddia.se.*` ausentes, `meta` opcional, `std::fs::write` en cápsula, `PersistRef` sin `RelRepoPath` |
| T0.3 | Captura | Persistir salida en `docs/features/sw-cycle-persist-v2/oracle-red.log` **antes** de T1 |

**Commit** (`git-manager`): `test(sw-cycle-persist): capture persist-v2 red oracles`.

---

## T1 — DTOs v2 y PersistRef (**AC-1** / **L-DTO** / **L-PERSIST** / **L-CHECK** / **D-PAYLOAD-*** / **D-CHECK** / **D-PERSIST**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | `Cargo.toml` | `sddia-core` path + `schemars = "0.8"` |
| T1.2 | `persist_ref.rs` | `canonical` → `Slug` + `RelRepoPath`; `parse_existing` → `RelRepoPath`; alias singular intacto; test slug histórico >64 en parse |
| T1.3 | `dto_v2/*` | Firmas de `spec.md` §5; `deny_unknown_fields`; `criteria` min 1 |
| T1.4 | `DerivableState` | Recálculo de §5; test de derived determinista |
| T1.5 | v1 types | `ObjectivesManifest` / `ValidacionManifest` **sin** romper tests actuales |
| T1.6 | Verde parcial | `cargo test -p sw-cycle-persist dto_v2:: persist_ref::` |

**Commit:** `feat(sw-cycle-persist): add v2 DTOs CheckOutcome and RelRepoPath PersistRef`.

---

## T2 — Store disco, época y v1 RO (**AC-2** / **AC-5** / **L-HASH** / **L-V1RO** / **D-DISK** / **D-EPOCH** / **D-WRITE**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | `epoch.rs` | Censo de 4 `.json`; mixed / v1 / v2 |
| T2.2 | `fs_dual_store.rs` | `DualArtifactStore` sobre `ArtifactFsPort`; hashes JCS/UTF-8; errores Core |
| T2.3 | `domain_computer.rs` | Dispatch por `kind.id` |
| T2.4 | Write v1 dir | Dual write → `InvalidRequest`; cero migración |
| T2.5 | Fixtures | Fake FS: solo `.md`; mixto; alias `docs/refactor/`; tamper derived/state/narrative |
| T2.6 | Ops v1 | Lecturas históricas siguen verdes |

**Commit:** `feat(sw-cycle-persist): add filesystem DualArtifactStore and v1 readonly epoch`.

---

## T3 — Schemas y paridad (**AC-3** / **L-SCHEMA** / **D-SCHEMA-HOME** / **D-SCHEMA-ID**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | `schema_emit.rs` | 4 emit del envelope v2 |
| T3.2 | Contratos | `SddIA/contracts/sddia.se.{objectives,plan,execution,validacion}.schema.json` |
| T3.3 | `contracts-contract.md` | Filas `sddia.se.*` @ `2.0.0`; no tocar ids `sddia.cycle.*` |
| T3.4 | `verify_contracts_parity.rs` | Catálogo v2 + `emit_for`; conservar `CYCLE_SCHEMA_CATALOG` |
| T3.5 | Ceguera | `sddia-io` sin tipos SE; Core `DOMAIN_BLIND` |
| T3.6 | Gate | `sddia-qa verify-contracts-parity --json` → `ok: true` |

**Commit:** `feat(sddia-qa): register sw-cycle-persist v2 schemars parity`.

---

## T4 — Cápsula (**AC-4** / **L-META** / **L-ATOMIC** / **L-OPS** / **D-ENUM** / **D-META** / **D-FS** / **D-V1OPS**)

| # | Entregable | Detalle |
|---|------------|---------|
| T4.1 | `validate_meta` | `meta` ausente → error; tests actuales deben enviar `meta` |
| T4.2 | `CapsuleOp` | Enum de `spec.md` §8; unknown field / op → error sin side-effects |
| T4.3 | Ops v2 | `read` (3 modes), `write`, `patch_state`, `seal`, `validate` |
| T4.4 | `StdArtifactFs` | `write_text` → `write_bytes_atomic`; RelRepoPath |
| T4.5 | Coexistencia | v1 ops en época v1; `reseal_validacion` prohibido en v2 |
| T4.6 | Verde | `cargo test -p sw-cycle-persist-capsule` |

**Commit:** `feat(sw-cycle-persist): require capsule meta typed ops and atomic writes`.

---

## T5 — Genoma tool (**D-TOOL-VER** / KZ-PRM-04)

| # | Entregable | Detalle |
|---|------------|---------|
| T5.1 | `entity-manager` | `entity_class: tool`, `entity_name: sw-cycle-persist`, `lifecycle_operation: update`, **Laudo:** `version: "1.0.0"`, 10 ops, `meta` obligatorio |
| T5.2 | Hash | `handoff_hash_signature_new != old`; `sha256:3712e44d…` en genoma |
| T5.3 | Índice | Fila `sw-cycle-persist` **1.0.0** (bump `1.1.0` diferido Kaizen) |
| T5.4 | Anemia / EDA | `gate-entity-no-anemia` + cobertura uuid `c4a8f2e1-…` |
| T5.5 | Evolución | Registro correlacionado del diff material |
| T5.6 | Expediente | Esta feature **sigue** en `.md` v1 |

**Commit:** genoma tool sellado (Laudo T5 `1.0.0`) incluido en commit de cierre AUT-327.

---

## T6 — Verificación AC + cápsulas (**AC-6** / **AC-7** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T6.1 | Congelar + tests | clippy + `cargo test -p sw-cycle-persist -p sw-cycle-persist-capsule -p sddia-io -p sddia-qa` **antes** de `release` |
| T6.2 | Paridad | `verify-contracts-parity --json` |
| T6.3 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkgs_stale>`; **PROHIBIDO `--workspace`**. Recompilar `sw-cycle-persist` (bin) y `sddia-qa` si stale |
| T6.4 | Seal | `execute-process --seal-capsules` JSON inline (`write_genome: false`, `write_witness: true`; nunca ruta de fichero) |
| T6.5 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (**sin** número mágico) |
| T6.6 | DCC | `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → evidencia bajo `persist_ref` |
| T6.7 | Docs | `implementation.md`, `execution.md` (sin literales prohibidos de clarify), `validacion.md` mapa plano `AC-n: APTO` |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

```text
T0 → T1 → T2 → T3 → T4 → T5 → T6
```

- T3 depende de T1 (DTOs). T4 depende de T2. T5 puede ir tras T4 para alinear genoma con ops ya implementadas.
- T6 solo con T1–T5 verdes.

### Secuencia de build obligatoria (T6)

1. Debug: clippy `-D warnings` + `cargo test` de los 4 packages.
2. Detectar stale: `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`.
3. Release solo `-p` afectados — **PROHIBIDO `--workspace`**.
4. Resellar JSON inline.
5. KA-TOR-01 — igualdad binarios/crates; stale/missing 0; success true.
6. DCC + docs. `validacion.md`: `AC-1: APTO` … `AC-7: APTO`.

No migrar consumidores. No materializar KM en `docs/todos/`. No emitir pares `.json` en este `persist_ref`.

## Criterios de salida del blueprint

- AC-1…AC-7 según `spec.md` / `objectives.md`, cada uno con oráculo de `spec.md` §10.
- Laudos L-* y decisiones D-* respetados.
- `sddia-core` `DOMAIN_BLIND`; `CycleArtifactStorePort` intacto.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-327**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Filtrar SE a Core vía `sddia-io` reexport | Schemas solo en `sw-cycle-persist` (**D-SCHEMA-HOME** / **L-BLIND**) |
| Slug 1..64 rompe históricos | Slug estricto solo en `canonical` (**D-PERSIST**) |
| Write dual sobre expediente v1 | `InvalidRequest`; sin migración (**D-WRITE** / **L-V1RO**) |
| `meta` opcional residual | Tests de rechazo (**D-META**) |
| `std::fs::write` residual | `write_bytes_atomic` + búsqueda (**L-ATOMIC**) |
| Forja manual de la tool | Solo `entity-manager` (**D-TOOL-VER**) |
| Cápsulas stale | Rebuild `-p` + invariante igualdad (**L-CAPSULE**) |
| Autorizar `.json` en este expediente | Patrón v1 hasta merge (**L-DOCS-NOW**) |
| Reabrir Core o migrar clientes | Abort scope (**L-CONSUME** / **L-CLIENTS**) |
