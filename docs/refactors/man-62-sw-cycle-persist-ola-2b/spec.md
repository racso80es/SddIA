---
feature_name: man-62-sw-cycle-persist-ola-2b
created: "2026-12-02"
process: refactorization
purpose: "Blueprint mecanizable — Ola 2B Bloque B: migrar escritores/orquestadores de ciclo a sw-cycle-persist (MAN-62)"
base: main
branch_name: refactor/man-62-sw-cycle-persist-ola-2b
persist_ref: docs/refactors/man-62-sw-cycle-persist-ola-2b
tracker_ref: MAN-62
document_id: PBI-SW-PERSIST-CLIENTS-OLA-2B
execution_id: "35859ccb-8819-41f8-ad2c-82f62a046e5e"
agent: dedalo
phase: diseno-refactor
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — man-62-sw-cycle-persist-ola-2b (`MAN-62` / Ola 2B)

Decisiones bloqueadas: `D-B1`..`D-B7` (`clarify.md`). Esta spec fija cableado de escritores, mapa fichero→API y oráculos; **no** reabre el laudo, ni `D-P1`..`D-P8` de `MAN-60`, ni `D-A1`..`D-A8` de `MAN-61`.

Base consumida: `MAN-60` `Done` @ `e193ee6b`. Prerrequisito `MAN-61` Ola 2A `APTO` (adapters `engine/cycle_persist/` ya desplegados). Auditoría de corpus Bloque B: HEAD `4544c0ec`.

## 0. Inventario de evidencia (pre-migración)

| Hecho | Evidencia |
|-------|-----------|
| Superficie `MAN-60` desplegada | Crate `sw-cycle-persist`, cápsula `SddIA/tools/sw-cycle-persist`, puerto `CycleArtifactStorePort` |
| Adapters L1/L3 de `MAN-61` vivos | `engine/cycle_persist/` (`RepoArtifactFs`, `RepoGitRevResolver`, `SwCyclePersistStoreAdapter`, `resolve*`, `frontmatter`) |
| Escritores Bloque B aún con literales/YAML ad-hoc | Top deuda: `workspace_init.rs` (28/33), `phase_capsules.rs` (22/24), `agent_runtime.rs` (18/18), `tracker_pbi_meta.rs` (18/18) |
| `workspace_init` default docs | Fallback features/fixes vía Cúmulo; **no** usa `PersistKind` → `refactorization` cae a features si falta `persist_ref` |
| Ops cápsula cerradas (sin write genérico) | `resolve_persist_ref` \| `read_validacion` \| `check_open_acs` \| `verify_diff_seal` \| `reseal_validacion` — **no** ampliar ops (`D-P7`/`D-B2`) |
| Escritura tipada disponible | `ArtifactFsPort::write_text` + `PersistRef::canonical` + `ValidacionManifest::to_canonical_yaml` / `ObjectivesManifest` |
| Bloque A cerrado | 21 ficheros `MAN-61` — **no tocar** (`D-B7` / AC-5) |
| Histórico singular | Lectura vía `PersistRef::parse_existing` / alias; **sin** mover `docs/refactor/` |

## 1. Arquitectura de cableado (reuso, sin reabrir dominio)

### 1.1 Tres vías de consumo (heredadas de `MAN-61`, cerradas)

| Vía | Cuándo (Bloque B) | Qué consume |
|-----|-------------------|-------------|
| **L1 — librería in-process** | Rust en `execute-process` / `sddia-artifacts` que materializa o lee ciclo | `sw_cycle_persist` + fachada `engine/cycle_persist/` + `ArtifactFsPort` |
| **L2 — cápsula JSON v2** | Shell/Python/`kalma2-*` sin link Rust al crate | Binario `sw-cycle-persist` — ops cerradas; resolución de path vía `resolve_persist_ref` |
| **L3 — puerto Core `DOMAIN_BLIND`** | Handlers que solo necesitan criterio/veredicto opaco | `CycleArtifactStorePort` vía `SwCyclePersistStoreAdapter` (ya en `MAN-61`) |

Invariante: en los **33** ficheros del Bloque B **no** quedan literales de resolución `docs/features/`, `docs/fixes/`, `docs/refactors/`, `docs/refactor/` ni parsers YAML ad-hoc de `validacion.md`/`objectives.md`. Toda semántica de path/manifiesto sale de L1/L2; L3 solo ve DTOs opacos.

### 1.2 Extensión de fachada writer (scaffolding permitido)

**Reusar** `engine/cycle_persist/` de `MAN-61`. Añadir helpers de escritura **solo si** evitan duplicar lógica en N callers (no son corpus Bloque A ni ops nuevas de cápsula):

```text
SddIA/engine/execute-process/src/engine/cycle_persist/
  … (existente MAN-61)
  write.rs                 # NUEVO opcional — thin wrappers writer
    persist_file_rel(persist, "objectives.md"|"validacion.md"|…)
    materialize_objectives(fs, persist, body_or_manifest)
    write_validacion_canonical(fs, persist, ValidacionManifest)
    ensure_persist_dir(fs/repo, persist)  # mkdir sobre canonical_relative_path
```

Reglas:

- **Prohibido** nuevas ops en cápsula / crate `sw-cycle-persist` (`D-B2`).
- `sddia-core` permanece ciego.
- Escritura **siempre** sobre `PersistRef::canonical` / `canonical_relative_path()` (plural).
- Lectura de existentes: `parse_existing` (acepta alias singular) **sin** renombrar en disco.
- Tests unitarios con `FakeArtifactFs` — sin Git real.

### 1.3 Resolución canónica de `PersistRef` (fuente única)

Reemplaza defaults Cúmulo hardcodeados, `format!("docs/features/{slug}")`, y bucles ad-hoc de roots:

```text
entrada: process | branch_prefix | path existente | slug
     ↓
cycle_persist::resolve_cycle_persist_ref / resolve_from_branch
  ó PersistKind::from_process + PersistRef::canonical
  ó PersistRef::parse_existing (plural + alias singular)
salida: PersistRef { canonical plural | legacy_alias para lectura }
```

| Rama / proceso | `PersistKind` | Raíz canónica (vía `PersistKind::canonical_root`) |
|----------------|---------------|-----------------------------------------------------|
| `feat/` / `feature` | `Feature` | `docs/features` |
| `fix/` / `bug-fix` / … | `Fix` | `docs/fixes` |
| `refactor/` / `refactorization` | `Refactor` | `docs/refactors` |

**Corrección explícita:** `workspace_init` debe resolver default `persist_ref` con `PersistKind::from_process(process_label)` + `PersistRef::canonical`, **no** el binario features/fixes actual que deja `refactorization` en features.

### 1.4 Patrones writer / reader tipados

| Deuda | Target |
|-------|--------|
| Literal `"docs/features"` / `fixes` / `refactors` / `refactor/` | `PersistKind::canonical_root()` / `persist_kind_roots()` / proyección de `PersistRef` |
| `format!("{root}/{slug}")` inventado | `PersistRef::canonical(kind, slug)?.as_relative_path()` |
| `fs::write(…/objectives.md)` + YAML string ad-hoc | `RepoArtifactFs` + path `persist_file_rel` + cuerpo con frontmatter; parse tipado vía `ObjectivesManifest` cuando se lea |
| Parser YAML local de `validacion.md` | `read_cycle_validacion` / `ValidacionManifest::from_yaml_or_json` |
| Escritura `validacion.md` | `ValidacionManifest::to_canonical_yaml` + `ArtifactFsPort::write_text` (checks secuencia) |
| Frontmatter `tracker_ref` / `project_slug` | `cycle_persist::frontmatter::*` (ya tipado) |
| Shell/Python path roots | L2 `op: resolve_persist_ref` o proyección documentada desde kind/slug |

## 2. Mapa de migración — corpus Bloque B (33 ficheros)

### 2.1 Cluster W1 — alta densidad (orquestación / init)

| Fichero | Deuda actual | Target |
|---------|--------------|--------|
| `engine/workspace_init.rs` | Default docs features/fixes; literales en tests/fixtures; materializa `objectives.md` con `std::fs` | Default `PersistRef::canonical` por `process_label`; I/O vía `RepoArtifactFs` (+ helper write); asserts con proyección `PersistRef` |
| `engine/phase_capsules.rs` | Prefijos features/fixes + parsers validacion/objectives | L1 `resolve*` + manifiestos tipados / frontmatter |
| `engine/agent_runtime.rs` | Prefijos features/fixes + validacion | `PersistRef` + `read_cycle_validacion` / paths tipados |
| `engine/tracker_pbi_meta.rs` | objectives/validacion + prefijos | `frontmatter` + `ObjectivesManifest` / `PersistRef::parse_existing` |
| `engine/eda_bus_topology.rs` | Prefijos features/fixes/refactors | `persist_kind_roots()` / `PersistKind` |
| `engine/lifecycle_phase_action.rs` | Prefijos fixes + parsers | L1 resolve + manifiestos |

### 2.2 Cluster W2 — media densidad (engine)

| Fichero | Target |
|---------|--------|
| `engine/executor.rs` | Paths/manifiestos vía L1 |
| `engine/domain_authority.rs` | Roots vía `PersistKind` |
| `engine/handlers/task_queue_manager.rs` | `PersistRef` / roots tipados |
| `engine/handlers/tracker_stamp.rs` | `PersistRef` + objectives tipado |
| `engine/linear_direct_cycle_e2e.rs` | Fixtures con proyección canónica |
| `engine/project_binding.rs` | Anclaje sin literales de prefijo docs |
| `engine/tracker_lifecycle_port.rs` | Roots/`PersistRef` tipados |
| `engine/actions.rs` | Prefijos → `PersistKind` / resolve |
| `engine/materialize_fracture_pbi.rs` | Escritura canónica plural + validacion tipada |
| `engine/materialize_kaizen_alert_doc.rs` | Idem features vía `PersistRef` |

### 2.3 Cluster W3 — baja densidad (handlers / registry / tests EP)

| Fichero | Target |
|---------|--------|
| `engine/capability_di_reactor.rs` | Un literal → `PersistKind` / resolve |
| `engine/execution_registry.rs` | Idem |
| `engine/tracker_outbound.rs` | Idem |
| `engine/handlers/forge_hu.rs` | Prefijos → `PersistRef` |
| `engine/handlers/forge_pbi.rs` | Idem |
| `engine/handlers/phagocyte_recovered_fracture_pbis.rs` | `PersistKind::Fix` / resolve |
| `engine/handlers/refine.rs` | Prefijos → `PersistRef` |
| `tests/common/mod.rs` | Helper de test usa `PersistRef::canonical` |

### 2.4 Cluster W4 — tools / scripts / normas

| Fichero | Vía | Target |
|---------|-----|--------|
| `tools/sddia-artifacts/src/main.rs` | L1 | Dependencia/`PersistRef` al emitir paths de ciclo |
| `scripts/build-release-bundle.sh` | L2 o proyección | Sin literal de resolución; kind→root vía cápsula o comentario+helper shell que invoque cápsula |
| `scripts/common/sddia_shell_lib.sh` | L2 | Helper `resolve_persist_ref` → cápsula (paridad hooks `MAN-61`) |
| `scripts/tools/kalma2-agent-runtime-cursor.py` | L2 | Resolver persist/objectives/validacion vía cápsula o paths ya tipados en inputs; sin inventar roots |
| `scripts/tools/test_kalma2_runtime_timeout.py` | L2/fixture | Expectations desde proyección canónica |
| `scripts/tools/kalma2-agent-phase-smoke.sh` | L2 | Idem |
| `scripts/tools/kalma2-evidence-bridge-smoke.sh` | L2 | Idem |
| `scripts/starter-kit/.../features-documentation-pattern.md` | Doc | Citar roots canónicos como proyección de `PersistKind` / norma de escritura plural; sin enseñar hardcode como mecanismo de resolución |
| `scripts/starter-kit/.../openapi-contract-rest-frontend.md` | Doc | Alinear mención `docs/features` al patrón canónico |

### 2.5 API de fachada writer recomendada

```rust
// Pseudofirma — thin wrappers sobre PersistRef + ArtifactFsPort (sin nuevas ops de crate)
fn persist_artifact_rel(persist: &PersistRef, file: &str) -> String;
// "{persist.as_relative_path()}/{file}"  — lectura respeta alias; escritura usa canonical

fn write_cycle_objectives(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef, // debe ser !is_legacy_alias para escritura nueva
    raw_or_body: &str,
) -> Result<(), _>;

fn write_cycle_validacion(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    manifest: &ValidacionManifest,
) -> Result<(), _>; // to_canonical_yaml + write_text
```

Escritura nueva: si el caller solo tiene alias legacy, **materializar** en `canonical_relative_path()` (plural) sin borrar el singular.

## 3. Uso de `CycleArtifactStorePort` (L3)

No reabrir el adaptador. En Bloque B, L3 aplica donde el handler solo necesita:

- `resolve_ref` (id opaco),
- `get_criteria_state` / `get_validation_verdict`,

sin construir paths. Escritores que crean directorios/archivos **permanecen en L1**. `record_scope_trim` no exige I/O writer nuevo en esta ola.

## 4. Oráculos mecánicos (AC ↔ K)

| ID | Criterio | Oráculo mecánico |
| :--- | :--- | :--- |
| AC-1 `K-PREFIX` | Cero literales de prefijo/parser ad-hoc en corpus Bloque B | Ripgrep/determinista sobre la lista locked de **33** paths: sin `docs/features/`, `docs/fixes/`, `docs/refactors/`, `docs/refactor/` como literales de resolución; sin parsers YAML locales de validacion/objectives (solo vía manifests/lib/frontmatter). Asserts de test deben obtener el path esperado desde `PersistRef::canonical(…).as_relative_path()` / `PersistKind::canonical_root()`, no desde string suelto de resolución. |
| AC-2 `K-WRITE-CANON` | Escritura canónica plural | Tests Fake*/integration: materialización bajo `docs/{features,fixes,refactors}/<slug>`; **cero** `write` hacia `docs/refactor/` singular |
| AC-3 `K-READ-LEGACY` | Lectura alias + checks mapa sin mutar histórico | Fixtures `docs/refactor/…` leídos vía `parse_existing`; árbol singular intacto; mapa legacy `checks` → secuencia vía `ValidacionManifest` |
| AC-4 `K-REGRESS` | Regresión `feat/` / `fix/` / `refactor/` | Suite `execute-process` + tools/scripts auxiliares exit 0 en los tres prefijos |
| AC-5 `K-ISOLATE-A` | Cero diffs en corpus Bloque A (21 ficheros `MAN-61`) | Checklist diff: solo Bloque B + extensión opcional `cycle_persist/write.rs` (+ `mod.rs` reexports) + ajustes Cargo menores si hace falta; **ningún** fichero del Bloque A locked |

Captura en rojo Ola 0 (antes de migrar productivos): `docs/refactors/man-62-sw-cycle-persist-ola-2b/oracle-red.log` (`KZ-PRM-01`).

## 5. Fuera de alcance (reafirmado)

- **Bloque A** → `MAN-61` (21 ficheros cierre/QA/hooks) — aislamiento duro.
- Reabrir `D-P*` / schemas Core / ops de cápsula fuera del conjunto cerrado `MAN-60`.
- Desacople total `execute-process` vs cápsulas ajenas (`MAN-30`).
- Reescritura masiva `docs/refactor/` → `docs/refactors/`.
- Semillas `docs/todos/` desde Tekton/Argos/Dedalo (solo `agent:cumulo` / `Kaizen_Alert_Required`).

## 6. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` cierran Diseño de refactor. Sin `*.json` paralelos de fase bajo `persist_ref`. No reescribir `_agent_handoff.md` (runtime).
