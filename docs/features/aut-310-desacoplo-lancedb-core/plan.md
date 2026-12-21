---
feature_name: aut-310-desacoplo-lancedb-core
created: "2026-12-21"
updated: "2026-12-21"
process: feature
branch_name: feat/aut-310-desacoplo-lancedb-core
persist_ref: docs/features/aut-310-desacoplo-lancedb-core
pbi_ref: AUT-310
document_id: KAIZEN-AUT-310-LANCEDB-DECOUPLE
execution_id: "d375642d-5635-4ff1-9dbe-842a7b35813a"
refinement_execution_id: "f97e8d21-f40c-4b05-95a5-99e2eeb067f9"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: blueprint-ready
phases:
  - id: T0-wire-relocate
    status: done
    intent: Relocalizar wire cognitivo 1.1.0 a sddia-core-memory::cognitive + reexport en sddia-core
  - id: T1-cut-atoms-edge
    status: done
    intent: Quitar sddia-core de lancedb_atoms_repo; imports desde wire
  - id: T2-cut-satellite-edge
    status: done
    intent: Quitar sddia-core de lancedb-memory-adapter; imports desde wire
  - id: T3-trim-lancedb-features
    status: done
    intent: default-features=false host-local en los cuatro lancedb_*_repo
  - id: T4-profile-release
    status: done
    intent: AC-4 laudo 2-B — sin cold 8ef775ac ni [profile.release]; evidencia tree/probe/lock
  - id: T5-verify-ac-capsules
    status: done
    intent: tree/inverse/suites/seal/KA-TOR/DCC/docs forja
rbac_ok: true
scope: "Desacople satélite+atoms de sddia-core; trim features lancedb; AC-4 fan-out sin rebuild satélite (laudo 1-A+2-B); sin reabrir MEM2"
baseline_sha: 8ef775ac
tracker_channel: ".SddIA/state/tracker-outbound/AUT-310.jsonl"
---

# Plan / Blueprint — aut-310-desacoplo-lancedb-core

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-310** / **KAIZEN-AUT-310-LANCEDB-DECOUPLE**).

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell timed builds).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo tree/test/clippy/build` timed; **no** `--workspace` release) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**); baseline `8ef775ac` |
| `action:execute-process` → seal-capsules / recycle probe | sí — AC-2 / AC-6 |
| entity-manager mutando evolution/genoma ajeno / taxonomía | **no** — 0 DA-2 indebido |

**Prohibido:** dejar dep `sddia-core` en satélite/atoms; mutar semántica 1.1.0; habilitar object stores cloud; TODOs bajo `docs/todos/`; MiniLM/ONNX; M4; MEM2-03…05; `cargo build --release --workspace`; inventar timings AC-4.

---

## Fases declarativas

```yaml
phases:
  - name: "T0 Wire relocate"
    intent: "cognitive 1.1.0 → sddia-core-memory::cognitive; sddia-core reexport + mock/factory."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T1 Cut atoms edge"
    intent: "atoms_repo sin sddia-core; imports wire; suite --lib."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 Cut satellite edge"
    intent: "lancedb-memory-adapter sin sddia-core; atoms.* vía wire."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 Trim lancedb features"
    intent: "default-features=false en cuatro lancedb_*_repo; 0 cloud."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T4 Profile release"
    intent: "Baseline+after timings; profile.release solo si AC-4 lo exige."
    delegates_to: ["skill:shell-executor", "skill:git-manager", "skill:filesystem-manager"]
  - name: "T5 Verify AC + capsules"
    intent: "AC-1…6: tree, inverse, métrica, tests, seal, KA-TOR, DCC, docs."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Relocalizar wire (**AC-5** / **L-WIRE** / **L-SEMANTICS**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | `core/memory/src/cognitive/` | Trasladar `contract`, `error`, `port`, `version_gate`, `contract_suite` desde `sddia-core/ports/cognitive_memory/` |
| T0.2 | `Cargo.toml` memory | Añadir `semver`, `thiserror` |
| T0.3 | `lib.rs` memory | `pub mod cognitive;` |
| T0.4 | Core reexport | `sddia-core` depende de `sddia-core-memory`; `cognitive_memory/mod.rs` reexporta wire; mock/factory actualizan `use` |
| T0.5 | Compilar | `cargo test --manifest-path SddIA/Cargo.toml -p sddia-core-memory -p sddia-core --lib` |

**Commit** (`git-manager`): `refactor(memory): relocate cognitive wire 1.1.0 into sddia-core-memory`.

---

## T1 — Corte atoms (**AC-1** / **L-EDGE**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | `lancedb_atoms_repo/Cargo.toml` | Eliminar dep `sddia-core`; conservar `sddia-core-memory` |
| T1.2 | `src/lib.rs` | `use sddia_core_memory::cognitive::…` (contract/error/port/version_gate; suite en tests) |
| T1.3 | Oráculo | `cargo tree -p sddia-infrastructure-lancedb-atoms -i sddia-core` vacío |
| T1.4 | Tests | `cargo test --manifest-path SddIA/Cargo.toml -p sddia-infrastructure-lancedb-atoms --lib` |

**Commit:** `refactor(atoms): drop sddia-core; consume cognitive wire from sddia-core-memory`.

---

## T2 — Corte satélite (**AC-1** / **AC-2** / **L-EDGE** / **L-INVERSE**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | `lancedb-memory-adapter/Cargo.toml` | Eliminar `sddia-core` |
| T2.2 | `src/main.rs` | Imports cognitivos desde `sddia_core_memory::cognitive`; conservar `sddia_io` |
| T2.3 | Oráculo tree | `cargo tree -p lancedb-memory-adapter -i sddia-core` vacío |
| T2.4 | Tests | `cargo test --manifest-path SddIA/Cargo.toml -p lancedb-memory-adapter --lib` |

**Commit:** `refactor(lancedb-adapter): drop sddia-core dependency for atoms wire`.

---

## T3 — Features LanceDB (**AC-3** / **L-FEATURES**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | Cuatro `Cargo.toml` | `lancedb = { version = "=0.37.1", default-features = false }` en atoms/evolution/thought/preferences |
| T3.2 | Guardrail | **0** features `aws`/`gcs`/`azure`/`oss`/`remote`/… |
| T3.3 | Regresión | `--lib` atoms + satélite (+ evolution/thought/preferences si tocados) |

**Commit:** `build(lancedb): set default-features=false for host-local repos`.

---

## T4 — AC-4 post-laudo (**1-A** + **2-B**)

| # | Entregable | Detalle |
|---|------------|---------|
| T4.1 | Realinear docs | `objectives` / `clarify` / `spec` / `plan`: AC-4 = sin rebuild satélite al tocar `sddia-core` |
| T4.2 | **No** baseline | **Prohibido** cold build en `8ef775ac` |
| T4.3 | **No** `[profile.release]` | `SddIA/Cargo.toml` sin cambios de perfil |
| T4.4 | Evidencia | `cargo tree`, probe inverso, `Cargo.lock` sin cloud; timings `-p` opcionales en `implementation.md` |

---

## T5 — Verificación AC + cápsulas (**AC-1…6** / **L-CAPSULE** / **L-INVERSE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T5.1 | AC-1 | `cargo tree` satélite + atoms `-i sddia-core` vacío; Cargo.toml limpios |
| T5.2 | AC-2 | Probe `capsule_seal` / `runtime_recycle`: tocar/invalidar `sddia-core` **no** marca `lancedb-memory-adapter` |
| T5.3 | AC-3 | Diff features en cuatro repos |
| T5.4 | AC-4 | Tree + probe inverso + lock; laudo 2-B (sin >50% cold) |
| T5.5 | AC-5 | `cargo clippy` + `cargo test --lib` en `-p sddia-core-memory -p sddia-core -p sddia-infrastructure-lancedb-atoms -p lancedb-memory-adapter` |
| T5.6 | Congelar + release selectivo | **PROHIBIDO `--workspace`**; `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkgs_stale>` |
| T5.7 | Seal | `execute-process --seal-capsules --inputs '<JSON inline>'` (`write_genome: false`, `write_witness: true`) |
| T5.8 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — igualdad; stale/missing 0; success true |
| T5.9 | DCC | `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → evidencia bajo `persist_ref` |
| T5.10 | Docs | `implementation.md`, `execution.md` (sin literales clarify bloqueantes), `validacion.md` mapa plano `AC-n: APTO` |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

1. **T0** wire relocate + reexport.
2. **T1 → T2** cortes de arista (atoms antes que satélite).
3. **T3** trim features.
4. **T4** realinear AC-4 + evidencia (sin baseline `8ef775ac` ni `[profile.release]`).
5. **T5** oráculos AC + seal + KA-TOR + DCC + docs.

### Secuencia de build obligatoria (T5 — sin `--workspace`)

> El desacople cambia el grafo de cápsulas. **Congelar código y pasar `--lib` antes de `release`.** **PROHIBIDO `--workspace`.**

1. **Debug:**
   - `cargo clippy --manifest-path SddIA/Cargo.toml -p sddia-core-memory -p sddia-core -p sddia-infrastructure-lancedb-atoms -p lancedb-memory-adapter --all-targets -- -D warnings`
   - `cargo test --manifest-path SddIA/Cargo.toml -p sddia-core-memory -p sddia-core -p sddia-infrastructure-lancedb-atoms -p lancedb-memory-adapter --lib`
2. **Detectar stale:** `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`
3. **Release selectivo:** `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p <pkg_…>`
4. **Resellar** con JSON inline (`write_genome: false`, `write_witness: true`).
5. **KA-TOR-01** — invariante igualdad; sin número mágico de binarios.
6. **`--lib` post-seal + DCC** — log bajo `docs/features/aut-310-desacoplo-lancedb-core/`.
7. **Docs:** `execution.md` sin literales bloqueantes; `validacion.md` `AC-1: APTO` … `AC-6: APTO`.

No adelantar M4 ni MEM2-03…05. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-6 según `spec.md` / `objectives.md`.
- Laudos L-EDGE, L-WIRE, L-SEMANTICS, L-FEATURES, L-PROFILE, L-INVERSE, L-METRIC, L-CAPSULE, L-SCOPE, L-TRACKER, L-GIT, L-DA2 respetados.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-310** / documento **KAIZEN-AUT-310-LANCEDB-DECOUPLE**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Reabrir semántica al mover tipos | Move-only + suite contract atoms (**L-SEMANTICS**) |
| Dejar reexport que reintroduzca arista satélite→core | `cargo tree -i sddia-core` en T1/T2/T5 (**L-EDGE**) |
| `default-features=false` es hardening (default ya `[]` en 0.37.1) | AC-4 = fan-out cortado; **L-METRIC** laudo 2-B |
| Contaminar `sddia-io` con DTOs | Hogar wire = `sddia-core-memory` only (**L-WIRE**) |
| Capsule stale al tocar core-memory/core | Release `-p` selectivo + seal + KA-TOR (**L-CAPSULE**) |
| Acrecer MEM2 / M4 / cloud features | Abort scope creep (**L-SCOPE** / **L-FEATURES**) |
| Reintroducir umbral >50% sin laudo | AC-4 acotado a fan-out + tree + probe (laudo 2-B) |
