---
feature_name: man-61-sw-cycle-persist-ola-2a
created: "2026-12-02"
process: refactorization
purpose: "Blueprint mecanizable — Ola 2A Bloque A: migrar clientes de cierre/QA/hooks a sw-cycle-persist (MAN-61)"
base: main
branch_name: refactor/man-61-sw-cycle-persist-ola-2a
persist_ref: docs/refactors/man-61-sw-cycle-persist-ola-2a
tracker_ref: MAN-61
document_id: PBI-SW-PERSIST-CLIENTS-MIGRATION
execution_id: "6173c339-6fce-49a0-844d-12399f06037e"
agent: dedalo
phase: diseno-refactor
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — man-61-sw-cycle-persist-ola-2a (`MAN-61` / Ola 2A)

Decisiones bloqueadas: `D-A1`..`D-A8` (`clarify.md`). Esta spec fija cableado, adaptadores, mapa fichero→API y oráculos; **no** reabre el laudo ni `D-P1`..`D-P8` de `MAN-60`.

Base consumida: `MAN-60` `Done` @ `e193ee6b`. Auditoría de corpus Bloque A: HEAD `4544c0ec`.

## 0. Inventario de evidencia (pre-migración)

| Hecho | Evidencia |
|-------|-----------|
| Superficie `MAN-60` desplegada | Crate `sw-cycle-persist`, cápsula `SddIA/tools/sw-cycle-persist`, puerto `CycleArtifactStorePort` + mock Core |
| Clientes Bloque A aún en String/YAML ad-hoc | `diff_seal.rs`, `parental_close_gate.rs`, hooks bash, CLIs `sddia-qa` |
| Hooks omiten `refactors`/`refactor` | `hook_common.sh::resolve_persist_ref` solo itera `features`/`fixes` |
| `CycleArtifactStorePort` sin adaptador productivo | Trait + `InMemoryCycleArtifactStore`; cero cableado a `execute-process`/`sddia-qa` |
| Cápsula ops cerradas | `resolve_persist_ref` \| `read_validacion` \| `check_open_acs` \| `verify_diff_seal` \| `reseal_validacion` |
| Bloque B diferido | 33 ficheros escritores/orquestadores → `MAN-62`; **no tocar** |
| Histórico singular | Lectura vía `PersistRef::parse_existing` / alias; **sin** mover `docs/refactor/` |

## 1. Arquitectura de cableado (sin reabrir dominio)

### 1.1 Tres vías de consumo (cerradas)

| Vía | Cuándo | Qué consume |
|-----|--------|-------------|
| **L1 — librería in-process** | Código Rust de `execute-process` y `sddia-qa` con acceso a repo FS/Git | `sw_cycle_persist::ops::*` + `ArtifactFsPort` / `GitRevResolverPort` |
| **L2 — cápsula JSON v2** | Shell/hooks y cualquier frontera sin link Rust al crate | Binario `sw-cycle-persist` (`capsule-json-io` 2.0), ops idénticas a L1 |
| **L3 — puerto Core `DOMAIN_BLIND`** | Handlers que solo necesitan criterio/veredicto opaco (sin paths/YAML) | `CycleArtifactStorePort` vía adaptador productivo **fuera** de `sddia-core` |

Invariante: en los 21 ficheros del Bloque A **no** quedan literales `docs/features/`, `docs/fixes/`, `docs/refactors/`, `docs/refactor/` ni parsers YAML ad-hoc de `validacion.md`/`objectives.md`. Toda semántica de path/manifiesto sale de L1/L2; L3 solo ve DTOs opacos.

### 1.2 Adaptadores nuevos (infra de cableado — permitidos)

Nuevos módulos **sí** están en alcance (no son Bloque B). Ubicación canónica:

```text
SddIA/engine/execute-process/src/engine/cycle_persist/
  mod.rs
  repo_artifact_fs.rs      # ArtifactFsPort sobre raíz de repo (std::fs solo aquí)
  git_rev_resolver.rs      # GitRevResolverPort productivo (git vía skill:git-manager / proceso ya usado)
  store_adapter.rs         # impl CycleArtifactStorePort → delega en ops L1
  resolve.rs               # helpers: branch/process/slug → PersistRef (sin literales de prefijo docs)
```

Reglas:

- `sddia-core` **no** gana dependencias de dominio (`D-P1` / ceguera).
- `store_adapter.rs` traduce `PersistRef` ↔ `ArtifactRef` opaco y `check_open_acs` / `read_validacion` ↔ `CriteriaState` / `ValidationVerdict`.
- Tests: `FakeArtifactFs` / `FakeGitRevResolver` / `InMemoryCycleArtifactStore` — sin Git real en unitarios.
- Alta Cargo: `execute-process` y `sddia-qa` dependen de `sw-cycle-persist` (path workspace). Cambio de `Cargo.toml` de esos crates es **scaffolding**, no corpus Bloque B.

### 1.3 Resolución canónica de `PersistRef`

Fuente única (reemplaza `persist_ref_from_docs_path`, `infer_persist_ref_from_branch`, `resolve_persist_ref` bash ad-hoc):

```text
entrada: process | branch_prefix | path existente | slug
     ↓
sw_cycle_persist::ops::resolve_persist_ref(kind_or_path, slug)
  ó PersistKind::from_process + PersistRef::canonical
  ó PersistRef::parse_existing (plural + alias singular)
salida: PersistRef { canonical plural | legacy_alias }
```

Mapa proceso/prefijo de rama (alineado a `PersistKind::from_process` / Cúmulo):

| Rama / proceso | `PersistKind` | Raíz canónica |
|----------------|---------------|---------------|
| `feat/` / `feature` | `Feature` | `docs/features/` |
| `fix/` / `bug-fix` / … | `Fix` | `docs/fixes/` |
| `refactor/` / `refactorization` | `Refactor` | `docs/refactors/` |

Lectura de histórico: `docs/refactor/<slug>` → `is_legacy_alias() == true`; **no** renombrar en disco.

## 2. Mapa de migración — corpus Bloque A (21 ficheros)

### 2.1 Núcleo de sello / validación (`execute-process`)

| Fichero | Deuda actual | Target |
|---------|--------------|--------|
| `engine/diff_seal.rs` | `persist_ref: &str`; prefijos hardcode; YAML ad-hoc; SHA `String` / `HEAD` | Delegar `read_validacion` / `verify_diff_seal` / `reseal_validacion`; inputs `PersistRef` + `GitSha40`; adapters L1 |
| `engine/parental_close_gate.rs` | Scan `docs/{features,fixes,refactors}`; `checks` solo mapa; parsers AC ad-hoc | `check_open_acs` + `ObjectivesManifest`/`ValidacionManifest`; resolución `PersistRef`; **sin** `SDDIA_LAB_SKIP_PARENTAL_CLOSE_GATE=1` en `refactor/` |
| `engine/apto_coherence.rs` | Prefijos + YAML `validacion` | Lectura tipada `ValidacionManifest` vía L1 |
| `engine/qa_attestation.rs` | Prefijos `docs/features` + `validacion.md` | `PersistRef` + manifiestos tipados |
| `engine/validacion_runtime_parity.rs` | Prefijo `docs/features` | `PersistRef` / L1 |
| `engine/ppr_review_verdict.rs` | `docs/fixes` + `validacion.md` | L1 read tipado |
| `engine/pull_request_review.rs` | Prefijos multi-kind + objectives/validacion | `resolve_persist_ref` + manifiestos |
| `engine/done_gate.rs` | Prefijos + parsers | Preferir L3 (`get_criteria_state` / `get_validation_verdict`) con fallback L1 si el gate necesita detalle de sello |
| `engine/accept_pr.rs` | Prefijos features/objectives | `PersistRef` + `ObjectivesManifest` |
| `engine/delivery_close.rs` | Prefijos features/refactors + validacion | `PersistRef` + L1 |
| `engine/route_domain_core.rs` | `Local_QA_Requested` infiere path con prefijos Cúmulo | Resolver `persist_ref` solo vía L1 (`resolve_persist_ref`) o L3 (`resolve_ref`); payload sin inventar roots |

API de fachada recomendada (thin wrappers en `cycle_persist/`, no duplicar ops):

```rust
// Pseudofirma — nombres exactos al implementar, ops = las de sw-cycle-persist
fn resolve_cycle_persist_ref(kind_or_path: Option<&str>, slug: Option<&str>) -> Result<PersistRef, _>;
fn read_cycle_validacion(fs: &dyn ArtifactFsPort, p: &PersistRef) -> Result<ValidacionManifest, _>;
fn verify_cycle_diff_seal(fs, git, p, base: &GitSha40, head: &GitSha40) -> Result<DiffSealVerdict, _>;
fn reseal_cycle_validacion(fs, git, p, base: &GitSha40, head: &GitSha40) -> Result<ValidacionManifest, _>;
fn open_acs(fs, p) -> Result<Vec<String>, _>; // check_open_acs
```

### 2.2 CLIs `sddia-qa`

| Fichero | Target |
|---------|--------|
| `reseal_diff_validacion.rs` | Tras resolver `PersistRef`, llamar L1 `reseal_validacion` (o fachada de `diff_seal` ya migrada). `validated_head_sha` **solo** `GitSha40` — rechazo de `HEAD`/corto en frontera CLI (`GitSha40::parse`). |
| `verify_diff_digest.rs` | L1 `verify_diff_seal` con SHAs tipados; sin path inventado ni YAML crudo. |
| `gate_allowlist_ratchet.rs` | Sustituir literales de prefijo por `PersistKind::canonical_root` / `PersistRef` al construir allowlists. |
| `gate_evolution.rs` | Idem — roots vía `PersistKind`, no string `docs/fixes`. |
| `migrate_evolution_history.rs` | Idem `docs/features`. |
| `iota_ci_smoke.rs` | Idem. |

### 2.3 Hooks y scripts

| Fichero | Target |
|---------|--------|
| `scripts/qa/git-hooks/hook_common.sh` | `resolve_persist_ref()` invoca cápsula L2 (`op: resolve_persist_ref`) con kind derivado del prefijo de rama **incluyendo** `refactor/` → `refactorization` / root `docs/refactors`, y acepta alias singular si la cápsula/lib lo reporta. Prohibido el bucle hardcode `features`/`fixes` actual. |
| `scripts/qa/git-hooks/pre_push_gate.sh` | Usa el nuevo `resolve_persist_ref`; `Local_QA_Requested` y `sddia-qa reseal-diff-validacion` reciben persist canónico tipado (string path **solo** como proyección de `PersistRef`, nunca inventado). |
| `scripts/qa/test-linear-todos-intake-gate.sh` | Sustituir literales `docs/features` / `objectives.md` por resolución vía cápsula o fixture que use `PersistRef` canónico. |

### 2.4 Fixture

| Fichero | Target |
|---------|--------|
| `tests/fixtures/fracture-corpus/d8310429-accept-pr-seal-hygiene.json` | Ajustar expectations a paths/manifiestos canónicos tipados; sin arrastrar escritores Bloque B. |

## 3. Contrato de adaptador `CycleArtifactStorePort` (productivo)

```rust
// store_adapter.rs — vive en execute-process (fuera de sddia-core)
struct SwCyclePersistStoreAdapter<F: ArtifactFsPort> { fs: F, /* … */ }

impl CycleArtifactStorePort for SwCyclePersistStoreAdapter<_> {
    fn resolve_ref(&self, req) -> Result<ArtifactRef, _>;
    // req opaco → resolve_persist_ref → ArtifactRef { id: persist.canonical_relative_path() }

    fn get_criteria_state(&self, req) -> Result<CriteriaState, _>;
    // ArtifactRef → PersistRef::parse_existing → check_open_acs / ObjectivesManifest

    fn get_validation_verdict(&self, req) -> Result<ValidationVerdict, _>;
    // read_validacion → map global/checks → Apto|NoApto|Inconcluso

    fn record_scope_trim(&self, req) -> Result<ScopeTrimEvidence, _>;
    // sin I/O de writers Bloque B; evidencia opaca mínima o stub documentado si no hay consumidor Bloque A
}
```

DI: patrón hermano de `EvolutionIngestPort` / EventManager — producción inyecta adaptador; tests inyectan `InMemoryCycleArtifactStore` o fakes L1.

## 4. Oráculos mecánicos (AC ↔ K)

| ID | Criterio | Oráculo mecánico |
| :--- | :--- | :--- |
| AC-1 `K-PREFIX` | Cero literales de prefijo/parser ad-hoc en corpus Bloque A | Ripgrep/determinista sobre la lista locked de 21 paths: sin `docs/features/`, `docs/fixes/`, `docs/refactors/`, `docs/refactor/` como literales de resolución; sin parsers YAML locales de validacion/objectives (solo vía manifests/lib) |
| AC-2 `K-PARENTAL` | Cierre parental en `refactor/` sin bypass lab | Suite parental / gate close: verde con `SDDIA_LAB_SKIP_PARENTAL_CLOSE_GATE` **unset**/`0` en fixture `refactor/` |
| AC-3 `K-RESEAL` | `reseal-diff-validacion` tipado `GitSha40` | Test: `HEAD` → error; SHA 40-hex → OK; artefacto escrito sin literal `HEAD` |
| AC-4 `K-QA-RESOLVE` | verify-diff-digest + Local_QA_Requested vía L1/L2/L3 | Asserts de resolución canónica; hooks llaman cápsula; `route_domain_core` sin inventar roots |
| AC-5 `K-REGRESS` | Regresión `feat/` / `fix/` / `refactor/` + legacy alias + checks mapa | Tests L1 con `Fake*` + fixtures; lectura `docs/refactor/…`; mapa legacy → secuencia |
| AC-6 `K-ISOLATE-B` | Cero diffs en corpus Bloque B (33 writers `MAN-62`) | Checklist diff: solo Bloque A + adapters nuevos + `Cargo.toml` scaffolding de `execute-process`/`sddia-qa`; **ningún** fichero writer/orquestador Bloque B |

Captura en rojo Ola 0 (antes de migrar productivos): `docs/refactors/man-61-sw-cycle-persist-ola-2a/oracle-red.log` (`KZ-PRM-01`).

## 5. Fuera de alcance (reafirmado)

- **Bloque B** → `MAN-62` / `PBI-SW-PERSIST-CLIENTS-OLA-2B` (33 ficheros; 214 refs).
- Reabrir `D-P*` / schemas Core / ops de cápsula fuera del conjunto cerrado `MAN-60`.
- Desacople total `execute-process` vs cápsulas ajenas (`MAN-30`).
- Reescritura masiva `docs/refactor/` → `docs/refactors/`.
- Semillas `docs/todos/` desde Tekton/Argos/Dedalo (solo `agent:cumulo` / `Kaizen_Alert_Required`).

## 6. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` cierran Diseño de refactor. Sin `*.json` paralelos de fase bajo `persist_ref`. No reescribir `_agent_handoff.md` (runtime).
