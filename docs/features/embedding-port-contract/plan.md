---
feature_name: embedding-port-contract
created: "2026-12-26"
updated: "2026-12-26"
process: feature
branch_name: feat/embedding-port-contract
persist_ref: docs/features/embedding-port-contract
pbi_ref: AUT-347
document_id: PBI-CORE-MEM3-P1-EMBEDDING-PORT-DI
execution_id: "31b7d05b-8abd-4711-8e7d-82bac786ec2b"
refinement_execution_id: "629283fe-e0cb-4a9b-aaec-a1e93c716070"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: execution
status: forja-complete
phases:
  - id: T0-ola0-oracle-red
    status: done
    intent: Capturar oracle-red.log de AC-1…AC-5 antes de cambios productivos
  - id: T1-embedding-contract
    status: done
    intent: EmbeddingPort + Descriptor + EmbeddingError + reexports memoria
  - id: T2-hashing-port-suite
    status: done
    intent: LocalHashingEmbedder as EmbeddingPort + embedding_contract_suite < 1 ms
  - id: T3-core-reexport-factory
    status: done
    intent: Reexport sddia-core + EmbeddingDiFactory MAN-36 fail-closed
  - id: T4-verify-ac-capsules
    status: done
    intent: AC-1…AC-6, seal, KA-TOR, DCC, docs forja
rbac_ok: true
scope: "EmbeddingPort DI kernel-safe; hashing explícito; sin cutover productivo ni P7"
tracker_channel: "linear:AUT-347"
baseline_sha: 857d7cf2
---

# Plan / Blueprint — embedding-port-contract

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-347** / **PBI-CORE-MEM3-P1-EMBEDDING-PORT-DI**).

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test/clippy/build` selectivo) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → seal-capsules | sí — post-forja (**L-CAPSULE**) |
| entity-manager mutando genoma ajeno | **no** |

**Prohibido:** fallback a hashing; `pub use embedding::*`; lectura de bóveda en kernel; cutover satélite/átomos; diff `sddia-io`; handlers / `match process_name` / deps en `execute-process`; TODOs bajo `docs/todos/`; `--workspace` en `release`; número mágico de binarios.

## Patrones aplicados

| UUID | Título | Uso |
|------|--------|-----|
| `b6a9ed14-3a0d-4f5b-8444-d1b867335daf` | ssot-paths-resolution | `persist_ref`, Cúmulo y evidencia bajo rutas SSOT; **[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]** en T0/T4 docs |

---

## Fases declarativas

```yaml
phases:
  - name: "T0 Ola 0 oracle red"
    intent: "Capturar oracle-red.log de AC-1…AC-5 antes de código productivo."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager"]
  - name: "T1 Embedding contract"
    intent: "Módulo embedding/: puerto object-safe, descriptor, errores, reexport lib.rs."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 Hashing port + suite"
    intent: "LocalHashingEmbedder implementa EmbeddingPort; suite < 1 ms sin I/O."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 Reexport + EmbeddingDiFactory"
    intent: "sddia-core reexporta contrato y expone fábrica MAN-36 fail-closed."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T4 Verify AC + capsules"
    intent: "AC-1…6: tests, P7/IO, seal, verify-compiled-capsules, DCC, docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Ola 0 oráculo en rojo (**KZ-PRM-01**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | Baseline hermético | Registrar en `execution.md`: `git status --porcelain` (vía git-manager); ausencia de `.events` / `orchestration` / `telemetry` / `_lab` en raíz; `systemctl --user list-units 'sddia-*'`; tests baseline con `env -u SDDIA_EVENT_STORE -u SDDIA_EXECUTE_PROCESS_BIN` |
| T0.2 | Oráculos AC-1…AC-5 | Ejecutar el comando AC-5 y, si compilara, los tests nombrados en `spec.md` §7. En baseline **deben** fallar (símbolos ausentes) |
| T0.3 | `oracle-red.log` | Persistir stdout/stderr + exit codes bajo `docs/features/embedding-port-contract/oracle-red.log` **[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]** |
| T0.4 | Gate | **No** iniciar T1 sin `oracle-red.log` materializado |

**Commit** (`git-manager`): `test(memory): capture embedding port oracle red baseline` (solo log + nota execution si ya existe el fichero de forja; si `execution.md` aún no es de esta fase, el log basta).

---

## T1 — Contrato embedding (**AC-1** / **L-PORT** / **L-DESC** / **L-ERR**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | `embedding/{mod,descriptor,error,port}.rs` | Tipos y trait según `spec.md` §4 |
| T1.2 | `lib.rs` | `pub mod embedding`; reexport `EmbeddingPort`, `EmbeddingDescriptor`, `EmbeddingError`, `embedding_contract_suite`; **conservar** `EmbeddingGenerator` y `MemoryStoreError` |
| T1.3 | Tests AC-1 | Object-safety `&dyn` / `Arc<dyn>`; serde descriptor; cinco variantes de error |
| T1.4 | Cargo memoria | `0` deps nuevas |

**Commit:** `feat(memory): add object-safe EmbeddingPort contract types`.

---

## T2 — Hashing como puerto + suite (**AC-2** / **L-HASH** / **L-SUITE** / **L-BATCH** / **L-COMPAT**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | `impl EmbeddingPort for LocalHashingEmbedder` | Descriptor `local-hashing` / `sddia-local-hashing-v1` / `384` / `l2`; mapeo EmptyInput / DimensionMismatch / InvalidResponse |
| T2.2 | Compat | `generate_embedding` y test `empty_input_is_rejected` siguen en `MemoryStoreError` |
| T2.3 | `embedding_contract_suite` | Casos `spec.md` §5; `embed_batch(&[])` → Ok len 0 |
| T2.4 | Test AC-2 | `suite_passes_on_local_hashing` con `Instant` `< 1 ms` |
| T2.5 | Verde parcial | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-core-memory --lib` |

**Commit:** `feat(memory): implement EmbeddingPort on LocalHashingEmbedder with contract suite`.

---

## T3 — Reexport + fábrica (**AC-3** / **L-REEXPORT** / **L-FACTORY** / **L-SELECTOR** / **L-FAILCLOSED**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | `ports/embedding/mod.rs` | Reexport desde `sddia_core_memory::embedding::*` + hashing + suite (espejo cognitivo, **sin** glob en `ports/mod.rs`) |
| T3.2 | `embedding_factory.rs` | `EmbeddingDiFactory`, `EmbeddingProviderLayers`, `select` / `resolve` / `resolve_selected`; `new()` vacío |
| T3.3 | `ports/mod.rs` | `pub mod embedding;` — **prohibido** `pub use embedding::*` |
| T3.4 | Tests AC-3 | Tabla `spec.md` §6.4: precedencia SO≻instancia≻global≻binding; fail-closed; hashing no implícito; constructor fallido |
| T3.5 | Guarda I/O kernel | Test o assert de que `embedding_factory.rs` no contiene `std::fs`, `env::var`, `.dev/.env` |

**Commit:** `feat(core): reexport EmbeddingPort and add fail-closed EmbeddingDiFactory`.

---

## T4 — Verificación AC + cápsulas (**AC-4** / **AC-5** / **AC-6** / **L-DEPS** / **L-IO** / **L-P7** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T4.1 | AC-5 | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-core-memory -p sddia-core --lib` |
| T4.2 | AC-4 Cargo | Tests que parsean ambos `Cargo.toml` y rechazan `tokio`/`reqwest`/`hyper`/`ort`/`onnx`/`tch` |
| T4.3 | AC-4 IO | `skill:git-manager` diff `SddIA/sddia-io/` vs `origin/main` → vacío |
| T4.4 | AC-4 P7 | 0 handlers nuevos; 0 ramas `match process_name`; 0 deps nuevas en `execute-process/Cargo.toml` |
| T4.5 | Clippy | `-D warnings` en `-p sddia-core-memory -p sddia-core --all-targets` |
| T4.6 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkg>` para el blast radius de `spec.md` §9; **PROHIBIDO `--workspace`**. Repetir perfil debug si el host sella `profile: debug` desde `SddIA/target/debug` |
| T4.7 | Seal | `execute-process --seal-capsules` con JSON `names` del blast radius, `write_genome: false`, `write_witness: true`, perfiles `release` y `debug`. Forma de inputs: la que acepte el host (`--inputs-file` o stdin); **no** inventar bypass |
| T4.8 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| T4.9 | DCC | `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → `oracle-green.log` bajo `persist_ref` |
| T4.10 | Docs | `implementation.md`, `execution.md` (**sin** literales prohibidos de `clarify.md`), `validacion.md` mapa plano `AC-n: APTO` **[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]** |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

1. **T0** obligatorio (rojo) antes de código productivo.
2. **T1** → **T2** (contrato usable + suite en memoria).
3. **T3** (reexport + fábrica).
4. **T4** congelación `--lib` → build `-p` → seal → KA-TOR-01 → DCC → docs.

### Secuencia de build obligatoria (T4 — sin `--workspace`)

1. **Congelar y validar debug:** clippy + `--lib` AC-5.
2. **Detectar stale:** `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json`.
3. **Release/debug solo `-p` afectados** del blast radius — PROHIBIDO `--workspace`.
4. **Resellar** `release` + `debug` (`write_genome: false`, `write_witness: true`).
5. **KA-TOR-01** — igualdad binarios/crates; stale/missing 0; success true.
6. **`--lib` post-seal + DCC** — evidencia bajo `docs/features/embedding-port-contract/`.
7. **Coherencia:** `execution.md` sin literales prohibidos; `validacion.md` `AC-1: APTO` … `AC-6: APTO`.

No recablear satélite ni átomos. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-6 según `spec.md` / `objectives.md`, cada uno con oráculo de `spec.md` §7.
- `oracle-red.log` antes de Ola 1; `oracle-green.log` al cierre.
- Laudos L-MISSION, L-PORT, L-DESC, L-ERR, L-HASH, L-SUITE, L-BATCH, L-REEXPORT, L-SELECTOR, L-FAILCLOSED, L-FACTORY, L-COMPAT, L-DEPS, L-IO, L-P7, L-CAPSULE, L-SCOPE, L-TRACKER, L-GIT respetados.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-347** / documento **PBI-CORE-MEM3-P1-EMBEDDING-PORT-DI**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Reusar `EmbeddingGenerator` como puerto DI | Trait nuevo object-safe; legado intacto (**L-PORT** / **L-COMPAT**) |
| Fallback silencioso a hashing | `new()` vacío; id desconocido → `ProviderUnavailable` (**L-FAILCLOSED**) |
| Meter dotenv/FS en Shared Kernel | Capas inyectadas; test de ausencia de I/O (**L-FACTORY**) |
| Fila binding default `local-hashing` | No mutar `capability-bindings.md` en este corte |
| Glob `pub use embedding::*` vs `event_manager` | Solo `pub mod embedding` (**L-REEXPORT**) |
| Romper tests hashing legado | Mapeo de errores solo en impl del puerto (**L-COMPAT**) |
| Suite con I/O o `> 1 ms` | Suite pura + `Instant`; hashing local |
| Acrecer cutover Ola 3 | Touchpoints cerrados; abort scope creep (**L-SCOPE**) |
| Engordar `execute-process` | P7; blast radius = solo recompilar `-p` (**L-P7**) |
| Diff accidental `sddia-io` | Diff gate T4 (**L-IO**) |
| Conteo mágico de cápsulas | Invariante AC-6 (**L-CAPSULE**) |
| Saltar Ola 0 | Gate T0: sin `oracle-red.log` no hay T1 |
