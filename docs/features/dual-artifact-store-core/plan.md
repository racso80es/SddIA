---
feature_name: dual-artifact-store-core
created: "2026-12-22"
updated: "2026-12-22"
process: feature
branch_name: feat/dual-artifact-store-core
persist_ref: docs/features/dual-artifact-store-core
pbi_ref: AUT-326
tracker_ref: AUT-326
execution_id: "2baa3ed9-ac20-4c13-afe0-939b44bc38b4"
refinement_execution_id: "d4bc4f7c-d281-4fb9-84fc-bb71eb51d85d"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: blueprint-ready
phases:
  - id: T0-ola0-red-oracles
    status: done
    intent: Baseline hermético y captura oracle-red.log antes de genoma productivo
  - id: T1-primitives-jcs-atomic-path
    status: done
    intent: RelRepoPath, Sha256Digest, JCS, sha2, write_json_atomic RAII en sddia-core
  - id: T2-envelope-dual-trait-errors
    status: done
    intent: ArtifactEnvelope, DualArtifactStore, errores nuevos; CycleArtifactStorePort intacto
  - id: T3-mock-suite-factory
    status: done
    intent: Mock dual, contract_suite y CycleArtifactStoreDiFactory
  - id: T4-norm-genomic-amendment
    status: done
    intent: entity-manager update de features-documentation-pattern a 1.3.0
  - id: T5-verify-ac-capsules
    status: done
    intent: AC-1…6, seal, verify-compiled-capsules, DCC, docs forja
rbac_ok: true
scope: "Ola 1 Core DOMAIN_BLIND DualArtifactStore + enmienda normativa; sin disco productivo ni migración de consumidores"
---

# Plan / Blueprint — dual-artifact-store-core (`AUT-326`)

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

`target_executor_rbac.allowed_policies` de Tekton: `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations` (más `chaos-engineering`, `tracker-operations`).

## Viabilidad RBAC

| Cápsula | Context | ¿Permitida? |
|---------|---------|-------------|
| `skill:filesystem-manager` | `filesystem-ops` | sí |
| `skill:shell-executor` | `system-operations` | sí (`cargo test/clippy/build`, `sddia-qa`, búsquedas de ceguera) |
| `skill:git-manager` | `source-control` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` | `ecosystem-evolution` | sí — `entity-manager` (enmienda norma) y `--seal-capsules` |
| `action:crypto-broker` | `quality-assurance` (broker; no se declara en `delegates_to` de este plan) | no invocar directo; la forja `norm-creator` lo usa internamente |
| `tool:sddia-qa` | binario vía `shell-executor` | sí |

**Prohibido:** mutar firmas de `CycleArtifactStorePort`; importar dominio/Git/`docs/`/`tokio`/`lancedb`/`arrow` en módulos nuevos de `sddia-core`; implementar `ArtifactFsPort`; migrar `write_json_atomic` de consumidores; escribir pares `.json` en este expediente; editar la norma a mano; TODOs bajo `docs/todos/`; `--workspace` en `release`.

Patrones: el catálogo `directories.patterns` no aporta UUID aplicable; el plan no etiqueta `[PATTERN-…]`.

---

## Fases declarativas

```yaml
phases:
  - id: t0_ola0_red_oracles
    name: "T0 Ola 0 baseline y oráculos en rojo"
    intent: "Registrar baseline y capturar fallo AC-1..AC-6 en oracle-red.log antes de materializar primitivas productivas."
    delegates_to: ["skill:git-manager", "skill:shell-executor", "skill:filesystem-manager"]
  - id: t1_primitives
    name: "T1 Primitivas Piso 1"
    intent: "RelRepoPath, digest, JCS, sha2, write_bytes_atomic/write_json_atomic RAII."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - id: t2_dual_trait
    name: "T2 Envelope y DualArtifactStore"
    intent: "Envelope, integridad, derived, 5 ops, errores; puerto de ciclo intacto."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - id: t3_mock_suite_factory
    name: "T3 Mock dual, suite y factory"
    intent: "InMemoryCycleArtifactStore ambos traits; contract_suite; CycleArtifactStoreDiFactory."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - id: t4_norm_amendment
    name: "T4 Enmienda genómica de la norma"
    intent: "entity-manager update features-documentation-pattern 1.3.0 + índice + hash + evolution."
    delegates_to: ["action:execute-process", "skill:shell-executor", "skill:filesystem-manager"]
  - id: t5_verify_close
    name: "T5 Verificar AC y cápsulas"
    intent: "AC-1..AC-6, seal, KA-TOR, DCC, implementation.md/execution.md."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Ola 0 (**KZ-PRM-01** / AC-1…AC-6)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | Baseline | `git-manager status`; anotar untracked actuales (`docs/features/dual-artifact-store-core/`, `docs/audits/AUT-326.md`); no exigir porcelain vacío mientras el diseño no esté commiteado. Registrar en `execution.md` el estado real, ausencia de `.events`/`orchestration`/`telemetry`/`_lab` en raíz si aplica, y baseline `cargo test -p sddia-core --lib` **antes** de stubs |
| T0.2 | Stubs rojos | Tests/oráculos que fallen: suite dual ausente, `RelRepoPath` ausente, helper atómico ausente, factory ausente, norma aún `1.0.0` sin pares v2 |
| T0.3 | Captura | Persistir salida en `docs/features/dual-artifact-store-core/oracle-red.log` **antes** de T1 |

**Commit** (`git-manager`): `test(sddia-core): capture dual-artifact-store red oracles`.

---

## T1 — Primitivas (**AC-1** / **AC-4** / **L-PATH** / **L-ATOMIC** / **L-JCS** / **D-JCS**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | `Cargo.toml` | `sha2 = "0.11.0"`, `hex = "0.4.3"`; **no** añadir crate JCS |
| T1.2 | `primitives/*` | `RelRepoPath`, `Sha256Digest`, `HttpsUrl`, `Slug`, `Rfc3339Timestamp`, `ArtifactKind` según `spec.md` §4 |
| T1.3 | `jcs.rs` | RFC 8785 mínimo + tests de vectores |
| T1.4 | `atomic_write.rs` | RAII Drop, `sync_all`, rename, temporal `w{8hex}.tmp`; tests `TempDir`: éxito, fallo post-write sin residual, `file_name.len() <= 128` |
| T1.5 | Verde parcial | `cargo test -p sddia-core --lib` filtros de primitivas/jcs/atomic |

**Commit:** `feat(sddia-core): add RelRepoPath JCS sha2 and atomic write helpers`.

---

## T2 — Envelope y trait dual (**AC-1** / **AC-2** / **L-SIBLING** / **L-ENVELOPE** / **L-HASH** / **D-SEALED** / **D-SEAL-OP**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | `envelope.rs` + `derivable.rs` | Tipos de `spec.md` §5; `deny_unknown_fields`; hidratación |
| T2.2 | `dual_port.rs` | 5 ops object-safe; requests/results |
| T2.3 | `error.rs` | 5 variantes nuevas + `#[non_exhaustive]`; conservar las 3 |
| T2.4 | `port.rs` | **Cero** cambios de firma de `CycleArtifactStorePort` |
| T2.5 | `contract.rs` | Comentario `Sha256Digest` vs Git SHA; `CONTRACT_VERSION = "1.1.0"` |
| T2.6 | Ceguera | Tests usan kinds `slot-*` y paths `exp/a1`; prohibido `objectives.md` / `docs/` en Core |

**Commit:** `feat(sddia-core): add DualArtifactStore sibling trait and envelope`.

---

## T3 — Mock, suite y factory (**AC-2** / **AC-3** / **AC-4** / **L-INMEM**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | `memory_mock.rs` | Implementar `DualArtifactStore` sin romper ops de ciclo |
| T3.2 | `contract_suite.rs` | Casos de `spec.md` §8.2; cada caso in-memory `< 1 ms` |
| T3.3 | `cycle_store_factory.rs` + `version_gate.rs` | Patrón `EventManagerDiFactory`; `with_test_role_defaults` |
| T3.4 | `mod.rs` | Reexportar dual, suite, factory |
| T3.5 | Verde | `cargo test -p sddia-core --lib` y `cargo clippy -p sddia-core --all-targets -- -D warnings` |

**Commit:** `feat(sddia-core): dual mock contract suite and DI factory`.

---

## T4 — Norma genómica (**AC-6** / **L-NORM** / **D-NORM-VER**)

| # | Entregable | Detalle |
|---|------------|---------|
| T4.1 | `entity-manager` | `action:execute-process` `process_name: entity-manager`, `entity_class: norm`, `entity_name: features-documentation-pattern`, `lifecycle_operation: update`, semilla versión `1.3.0` y cuerpo de `spec.md` §9 |
| T4.2 | Hash | Exigir `handoff_hash_signature_new != handoff_hash_signature_old`; rechazar idempotent como éxito de mutación |
| T4.3 | Índice | Fila `features-documentation-pattern` con `version` `1.3.0` |
| T4.4 | Anemia | `sddia-qa gate-entity-no-anemia --json` verde sobre la norma |
| T4.5 | Evolución | Registro correlacionado del diff material bajo `directories.evolution` |
| T4.6 | Expediente | Esta feature **sigue** en `.md` v1; no crear `objectives.json` etc. |

**Commit:** `docs(norms): amend features-documentation-pattern for v2 dual pairs`.

---

## T5 — Verificación AC + cápsulas (**AC-5** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T5.1 | Congelar + `--lib` | clippy + `cargo test -p sddia-core --lib` **antes** de `release` |
| T5.2 | Ceguera AC-1 | Búsqueda determinista en módulos nuevos; `DOMAIN_BLIND` |
| T5.3 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkgs_stale>`; **PROHIBIDO `--workspace`**. `sddia-core` es lib: recompilar consumidores stale que listen `verify-compiled-capsules` |
| T5.4 | Seal | `execute-process --seal-capsules` JSON inline (`write_genome: false`, `write_witness: true`; nunca ruta de fichero) |
| T5.5 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (**sin** número mágico) |
| T5.6 | DCC | `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → evidencia bajo `persist_ref` |
| T5.7 | Docs | `implementation.md`, `execution.md` (sin literales prohibidos de clarify), `validacion.md` mapa plano `AC-n: APTO` |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

```text
T0 → T1 → T2 → T3 → T4 → T5
```

- T4 (norma) no depende del mock; puede adelantarse tras T0 si no bloquea T1–T3. Preferencia: **después** de T3 para un solo relato de integridad kernel+norma.
- T5 solo con T1–T4 verdes.

### Secuencia de build obligatoria (T5)

1. Debug: clippy `-D warnings` + `cargo test -p sddia-core --lib`.
2. Detectar stale: `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`.
3. Release solo `-p` afectados — **PROHIBIDO `--workspace`**.
4. Resellar JSON inline.
5. KA-TOR-01 — igualdad binarios/crates; stale/missing 0; success true.
6. DCC + docs. `validacion.md`: `AC-1: APTO` … `AC-6: APTO`.

No migrar consumidores. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-6 según `spec.md` / `objectives.md`, cada uno con oráculo de `spec.md` §10.
- Laudos L-* y decisiones D-* respetados.
- `CycleArtifactStorePort` con las mismas 4 firmas.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-326**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Trait genérico no object-safe | Payload `Value` + `DerivableComputer` (**D-TRAIT**) |
| Contaminar Core con nombres de fase | `ArtifactKind` opaco (**D-KIND**) |
| JCS incorrecto vía `serde_json` pretty | Módulo RFC 8785 + vectores (**D-JCS**) |
| Temporal `> 128 B` por sufijo `.json.tmp` | Nombre `w{8hex}.tmp` (**D-ATOMIC-NAME**) |
| Forja manual de la norma | Solo `entity-manager` (**L-NORM** / KZ-PRM-04) |
| Cápsulas stale al tocar `sddia-core` | Rebuild `-p` de stale + invariante igualdad (**L-CAPSULE**) |
| Autorizar `.json` en este expediente | Patrón v1 hasta merge (**L-DOCS-NOW**) |
| Acrecer Ola 2 / migrar writers | Abort scope (**L-SCOPE** / **L-PROMOTE**) |
