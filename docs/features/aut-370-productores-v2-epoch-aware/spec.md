---
feature_name: aut-370-productores-v2-epoch-aware
created: "2026-12-31"
updated: "2026-12-31"
process: feature
phase: Diseño de Blueprint
agent: dedalo
branch_name: feat/aut-370-productores-v2-epoch-aware
persist_ref: docs/features/aut-370-productores-v2-epoch-aware
pbi_ref: AUT-370
tracker_ref: AUT-370
execution_id: "6624254c-e539-42f2-82bf-7c50d699ca8c"
norm_ref: features-documentation-pattern
depends_on:
  - AUT-369
status: ready_for_execution
dedalo_verdict: ok
---

# Spec — AUT-370 (PBI-4b): productores y escritores de ciclo epoch-aware sobre `sw-cycle-persist` v2

Entradas: `objectives.md`, `clarify.md` (D0–D6, AC-1…AC-7), semilla refinada `AUT-370` (`refine-item` `37ebd309-1e15-41cc-885f-e57ef3bf8df2`).
Abreviaturas de ruta: `EP = SddIA/engine/execute-process/src/engine`, `SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src`.

## 1. Evidencia leída (Filtro A)

| Hecho | Consecuencia de diseño | Fuente |
|-------|------------------------|--------|
| `detect_epoch` → `V1ReadOnly` si no hay ningún `{slot}.json` (incluido directorio vacío); `V2Strict` si hay alguno; `Err(MixedSchemaVersion)` si `.json` + `.md` huérfano de otro slot o `schema_version != 2.0.0` | La génesis no puede decidirse por `detect_epoch`: hace falta un **censo** previo (nuevo / v1 / v2 / mixto) | `SWCP/epoch.rs` |
| `FsDualArtifactStore::write` pasa `directory_write_gate`: rechaza mixto (`MixedSchemaVersion`) y directorio legacy v1 (`InvalidRequest`); en directorio nuevo o v2 **sobrescribe** el par (narrativa primero, JSON después) | Génesis v2 y reescritura de `validacion` v2 = `write`; nunca se intenta `write` sobre un v1 | `SWCP/fs_dual_store.rs` |
| `SeDomainComputer::for_kind("objectives")` llama a `validate_objectives_payload` (`criteria` no vacío, `feature_name` no vacío) | `criteria >= 1` también lo impone el store; el extractor falla antes con un error de dominio legible | `SWCP/domain_computer.rs`, `SWCP/dto_v2/objectives.rs` |
| `ValidacionPayloadV2` (`deny_unknown_fields`): `feature_name`, `branch`, `global: Apto\|NoApto`, `checks: Vec<CheckV2>`, `git_changes`, `pbi_archived`, `validated_{base,head,tree}_sha: Option<GitSha40>`, `diff_digest: Option<String>`, `non_blocking_findings` | Mapeo cerrado campo a campo (§4.3); `blocking_findings` no tiene slot en el estado → solo narrativa | `SWCP/dto_v2/validacion.rs`, `dto_v2/check.rs` |
| `ReviewVerdictDto` (sin `deny_unknown_fields`): `global: String`, `checks: BTreeMap<String,String>`, `git_changes: Option<Vec<String>>`, `branch: Option<String>`, `formal_evidence_detail`, `verdict`, `blocking_findings`, `non_blocking_findings: Vec<String>`, `body_markdown`. **No** trae `pbi_archived` | `pbi_archived` v2 no puede venir del DTO (§4.3, L-ARCHIVE-SEED) | `SddIA/sddia-io/src/contracts.rs` (solo lectura) |
| `read_validacion` y `check_open_acs` ya bifurcan por `detect_epoch` y leen v2 con `ReadMode::Full` | `read_cycle_validacion` es ya epoch-aware: los consumidores de `global` no cambian | `SWCP/ops/read_validacion.rs`, `ops/check_open_acs.rs` |
| `ValidacionManifest` (proyección v1) **no** expone `pbi_archived` | El archivo v2 necesita una lectura tipada de `ValidacionPayloadV2` | `SWCP/validacion_manifest.rs` |
| `check_open_acs` en `V2Strict` trata como abierto todo criterio `open` de `objectives.json` | Los ids de `criteria` deben coincidir con los ids de check de Argos (`AC-n`) | `SWCP/ops/check_open_acs.rs` |
| `execute-process` ya depende de `sw-cycle-persist`, `sddia-core`, `sddia-io`, `regex` | 0 dependencias nuevas | `SddIA/engine/execute-process/Cargo.toml` |
| Presupuesto P7 de líneas de `execute-process` (`aut354_ac3_p7_line_budget`, `109_000`; `walkdir_rs` cuenta `.rs` + `Cargo.toml`, excluye `tests/`) | Línea base medida en `main @ 65472d38`: `108.924` (`180` `.rs` en `src/`) + `41` (`Cargo.toml`) = **`108.965 / 109.000`** (`35` LOC libres reales). Alojar lógica v2 en `sw-cycle-persist` y tests de integración en `execute-process/tests/`; prohibido subir el presupuesto | `EP/aut354_oracles.rs:56-91` |
| `sw-cycle-persist/Cargo.toml` no depende de `sddia-io` ni de `regex` | Extractor `criteria` en Rust `std` puro (0 deps nuevas) y DTO puente agnóstico `VerdictProjectionInput` en `sw-cycle-persist` (0 cambios en `sddia-io` ni `sddia-core`) | `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/Cargo.toml` |

## 2. Decisiones de diseño (las que Mayeuta delegó en Dedalo)

| ID | Decisión |
|----|----------|
| **DD-OPTIN** | Opt-in de génesis v2, por orden de precedencia: (1) input de proceso `cycle_schema` con valor `"v2"` o `"v1"` (trim, minúsculas); cualquier otro valor no vacío → error `CYCLE_SCHEMA_INVALID`; (2) si el input está ausente o vacío, variable de entorno `SDDIA_CYCLE_PERSIST_V2` truthy (`1`/`true`/`yes`/`on`, mismo `env_truthy` del módulo); (3) en otro caso, **v1**. `cycle_schema: "v1"` gana sobre la variable de entorno. CI no define ninguno de los dos → v1 (Protocolo de Acero). |
| **DD-CENSUS** | Censo previo a escribir, sobre el directorio del `PersistRef`: `New` = ningún `{slot}.md` ni `{slot}.json` de `PAIRED_SLOTS`; `Mixed` = `detect_epoch` → `Err`; `V2` = `detect_epoch` → `V2Strict`; `V1` = resto. El opt-in **solo** se consulta en `New`. |
| **DD-CRITERIA** | Extracción determinista (§4.1). Ids `AC-n` cuando existen (alinean con checks de Argos); si no, `CC-n` desde `Criterio de cierre` (solo `bug-fix`); si no, semilla única `OBJ-1` (`feature` / `refactorization`); `bug-fix` sin nada → error `CRITERIA_EXTRACTION_EMPTY`. Estado inicial `open`. |
| **DD-REENTRY-V2** | Reentrada sobre `V2`: `workspace_init` **no escribe nada**. Verifica el par `objectives` con `ReadMode::Full` (integridad de estado, narrativa y `derived`); error → fail-closed. El `execution_id` de la reentrada **no** se persiste en el expediente: queda en la salida de fase (`objectives_execution_id_channel: "phase_report"`) y en `phase_reports.json` del workspace. `producer.execution_id` del envelope conserva el de la génesis. |
| **DD-VAL-WRITE** | En `V2`, `validacion` se escribe con `FsDualArtifactStore::write` y **sobrescribe** el par en cada ronda PPR (el dictamen nuevo sustituye al anterior; narrativa y estado se regeneran juntos, sin `NarrativeIntegrityMismatch`). No se usa `patch_state`. |
| **DD-VAL-NARR** | Narrativa v2 de `validacion.md` = salida de Imprenta actual (`dto.to_imprenta_artifact` + `materialize_artifact_markdown`), byte a byte igual a la v1. Se **llama** a `sddia-io` sin modificarlo. |
| **L-ARCHIVE-SEED** | `pbi_archived` en el mapeo v2: si ya existe un `validacion.json` íntegro con `pbi_archived: true`, se conserva (`true` es monótono); si no, `false`. Activarlo a `true` en v2 es tarea de los escritores de agentes (PBI-4c). Mientras tanto, en v2 la cápsula de archivo hace *skip* (`pbi_archived != true`): fail-closed, sin archivar. |
| **DD-PRODUCER** | `ArtifactProducer.agent`: `"execute-process:workspace-init"` (objectives) y `"execute-process:ppr-review-verdict"` (validacion). `execution_id` desde `inputs.execution_id`, luego `state.execution_id`; ausente → error `V2_PRODUCER_EXECUTION_ID_MISSING` (solo en escrituras v2). |
| **DD-IDENTITY** | `ArtifactIdentity.artifact_id = "{persist_dir}/{slot}"` relativo (DA-2); `kind = slots::artifact_kind_for_slot(slot)`; locator con `slots::locator_for(persist_dir, slot)`. `persist_dir` = `canonical_relative_path()` en génesis y `as_relative_path()` en expedientes existentes (respeta alias legacy en lectura). |
| **DD-FAIL** | `MixedSchemaVersion` (y cualquier error de integridad v2) es fail-closed en los cuatro productores, sin fallback a v1: `workspace_init` y PPR → `Err`; `capsule_feature_pbi_archive` → `Err`; predicados booleanos de lifecycle → valor bloqueante (`forge_ready = false`, `blocks_delivery_close = true`). |
| **DD-PARSE** | Si `persist_ref` no parsea como `PersistRef`: sin opt-in → ruta v1 actual intacta (no hay censo posible); con opt-in v2 → error `V2_GENESIS_REQUIRES_PERSIST_REF`. En PPR, lifecycle y archivo: no parsea → v1 actual. |

## 3. Arquitectura (P7-compliant: `<= +35` LOC libres reales en `execute-process`)

Sin crate nuevo, sin handler nuevo, sin dependencia nueva en `execute-process/Cargo.toml` ni en `sw-cycle-persist/Cargo.toml`. Debido a que `aut354_ac3_p7_line_budget` mide `108.965 / 109.000` LOC en `main @ 65472d38` (`35` LOC libres reales), toda la lógica de dominio v2, extractores y proyección se alojan en `sw-cycle-persist/src/ops/` (crate de dominio SE), y `execute-process/src/engine/` conserva únicamente cableado quirúrgico de pocas líneas; todos los tests nuevos van en `sw-cycle-persist` (`--lib`) y en `SddIA/engine/execute-process/tests/aut370_epoch_producers.rs` (excluido por `walkdir_rs` en `aut354_oracles.rs:74`).

```
SWCP/ops/
  criteria.rs                (nuevo, std puro sin regex) extract_criteria + render_objectives_v2_narrative
  epoch_io.rs                (nuevo) ExpedienteCensus, GenesisSchema, resolve_genesis_schema_from, census,
                                     write_pair, read_payload, slot_json_exists,
                                     materialize_objectives_epoch_aware, VerdictProjectionInput,
                                     validacion_payload_from_verdict, write_validacion_v2,
                                     execution_oracles_state, archive_validacion_gate_v2
  mod.rs                     (+ reexports públicos)
EP/cycle_persist/mod.rs      (+ reexports de SWCP/ops)
EP/workspace_init.rs         cableado quirúrgico génesis/reentrada (L903–L952)
EP/ppr_review_verdict.rs     cableado quirúrgico V1 Imprenta / V2 dual vía VerdictProjectionInput (L73–L108)
EP/lifecycle_phase_action.rs cableado quirúrgico persist_forge_artifacts_ready / oracles / validacion_blocks_delivery_close
EP/phase_capsules.rs         cableado quirúrgico capsule_feature_pbi_archive (L1975–L2052)
SddIA/engine/execute-process/tests/aut370_epoch_producers.rs (nuevo, tests integración v1/v2, 0 LOC en P7)
```

### 3.1 `SWCP/ops/epoch_io.rs` (API pública en `sw-cycle-persist`)

```rust
pub enum ExpedienteCensus { New, V1, V2 }      // Mixed nunca se devuelve: es Err
pub enum GenesisSchema { V1, V2 }

pub fn resolve_genesis_schema_from(input: Option<&str>, env_truthy: bool) -> Result<GenesisSchema, String>;
pub fn census(fs: &dyn ArtifactFsPort, persist: &PersistRef) -> Result<ExpedienteCensus, String>;
//  1) dir = persist.as_relative_path(); si ningún {slot}.{md,json} existe → New
//  2) detect_epoch(fs, persist): Err(e) → Err(e.to_string()) (incluye MixedSchemaVersion)
//  3) V2Strict → V2 ; V1ReadOnly → V1

pub fn write_pair(fs: &dyn ArtifactFsPort, persist_dir: &str, slot: &str, payload: serde_json::Value,
                  narrative_md: &str, agent: &str, execution_id: &str)
    -> Result<(), String>;                   // FsDualArtifactStore::write + SeDomainComputer::for_kind(slot)

pub fn read_payload<T: DeserializeOwned>(fs: &dyn ArtifactFsPort, persist: &PersistRef, slot: &str)
    -> Result<(T, serde_json::Value /*derived*/), String>;  // ReadMode::Full; envelope None → Err

pub fn slot_json_exists(fs: &dyn ArtifactFsPort, persist: &PersistRef, slot: &str) -> bool;

// DTO puente agnóstico (sin importar sddia-io en sw-cycle-persist):
pub struct VerdictProjectionInput<'a> {
    pub feature_name: &'a str,
    pub branch: &'a str,
    pub global: &'a str,
    pub checks: &'a BTreeMap<String, String>,
    pub git_changes: Option<&'a [String]>,
    pub non_blocking_findings: &'a [String],
}

pub fn validacion_payload_from_verdict(
    input: &VerdictProjectionInput<'_>,
    prev: Option<&ValidacionPayloadV2>,
) -> Result<ValidacionPayloadV2, String>;

pub fn write_validacion_v2(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    input: &VerdictProjectionInput<'_>,
    narrative_md: &str,
    execution_id: &str,
) -> Result<ValidacionPayloadV2, String>;

pub enum ExecutionEpochCheck { LegacyV1, V2Ready, V2IncompleteOrError }
pub fn execution_oracles_state(fs: &dyn ArtifactFsPort, persist: &PersistRef) -> ExecutionEpochCheck;

pub enum ArchiveGateV2 { LegacyV1, Skip(&'static str), Proceed }
pub fn archive_validacion_gate_v2(fs: &dyn ArtifactFsPort, persist: &PersistRef) -> Result<ArchiveGateV2, String>;
```

Tipos usados de crates existentes: `sw_cycle_persist::{epoch::{detect_epoch, ExpedienteEpoch}, fs_dual_store::FsDualArtifactStore, domain_computer::SeDomainComputer, slots::{PAIRED_SLOTS, locator_for, artifact_kind_for_slot}, dto_v2::*}` y `sddia_core::ports::cycle_artifact_store::{DualArtifactStore, DualWriteRequest, DualReadRequest, ReadMode, ArtifactIdentity, ArtifactProducer}` (consumo, 0 cambios en `sddia-core`, 0 B en `sddia-io`).

### 3.2 `SWCP/ops/criteria.rs` (puro en Rust `std`, sin `regex`)

```rust
pub fn extract_criteria(process_label: &str, refined: &str, seed_name: &str)
    -> Result<Vec<CriterionV2>, String>;
pub fn render_objectives_v2_narrative(base_md: &str, criteria: &[CriterionV2]) -> String;
```

Reglas en §4.1 implementadas mediante parser determinista línea a línea en `std` (sin crate `regex`, 0 dependencias nuevas). Sin I/O, sin reloj, sin aleatoriedad.

### 3.3 Tabla de presupuesto LOC P7 (`aut354_ac3_p7_line_budget`, techo `109_000`)

Línea base empírica en `main @ 65472d38`: `180` `.rs` en `SddIA/engine/execute-process/src/` (`108.924` LOC) + `SddIA/engine/execute-process/Cargo.toml` (`41` LOC) = **`108.965 / 109.000` LOC** (`35` LOC libres reales).

| Fichero en ámbito `walkdir_rs` (`execute-process`) | LOC base | Delta estimado (objetivo / máx) | Justificación |
|---|---:|---:|---|
| `SddIA/engine/execute-process/Cargo.toml` | `41` | `0` | 0 dependencias nuevas |
| `EP/cycle_persist/mod.rs` | `34` | `+3` / `+4` | Reexport de `sw_cycle_persist::ops::{...}` |
| `EP/workspace_init.rs` | `2727` | `+6` / `+14` | Sustituye L903–L952 delegando en `materialize_objectives_epoch_aware` + `resolve_genesis_schema_from` |
| `EP/ppr_review_verdict.rs` | `235` | `+6` / `+10` | Bifurca por `census`; construye `VerdictProjectionInput` y delega en `write_validacion_v2` |
| `EP/lifecycle_phase_action.rs` | `829` | `+3` / `+4` | Delega en `execution_oracles_state` y `census` en `V2` |
| `EP/phase_capsules.rs` | `4227` | `+2` / `+3` | Delega lectura v2 de `pbi_archived` en `archive_validacion_gate_v2` |
| `EP/handlers/*` | sin cambios | `0` | 0 handlers nuevos (P7) |
| **Total `execute-process` (`walkdir_rs`)** | **`108.965`** | **`+20` / `+35` máx** | **`108.985` objetivo (`>= 15` LOC libres) / `<= 109.000` techo estricto** |
| `SWCP/ops/{criteria.rs, epoch_io.rs, mod.rs}` *(fuera de `walkdir_rs`)* | N/A | `+380..+450` | Dominio SE reutilizable + tests `--lib` |
| `SddIA/engine/execute-process/tests/aut370_epoch_producers.rs` *(excluido por `walkdir_rs` L74)* | `0` | `+350..+450` | Tests de integración v1/v2 vía `execute_process::engine::*` |

## 4. Diseño por productor

### 4.1 Extracción de `criteria` (DD-CRITERIA)

Entrada: `refined` (cuerpo hidratado por `hydrate_refined_body`), con el frontmatter YAML eliminado (`---…---` inicial).

1. **AC-***: recorrer líneas en orden. Una línea es *definitoria* si casa con
   `^\s*(?:[-*+]|\d+\.)?\s*\|?\s*\**\s*(AC-\d{1,3})\b\s*\**\s*(?:\([^)]*\))?\s*\**\s*[:|.—–-]\s*(.*)$`
   (lista, lista numerada, celda de tabla o línea suelta; `**AC-1**`, `AC-1 (D4)`).
   - `id` = `AC-n` tal cual (`AC-01` se conserva literal; no se normaliza).
   - `name` = resto de la línea; si es fila de tabla, la primera celda no vacía tras la del id; se quitan `|` y `*` de borde, se colapsan espacios, se trunca a 160 caracteres (en frontera de `char`). Vacío → `name = id`.
   - Duplicados: gana la primera aparición. Menciones en prosa (`ver AC-6 de AUT-369`) no son definitorias y se ignoran.
2. Si no hubo AC-* y `process_label == "bug-fix"`: sección cuyo encabezado casa `^#{1,6}\s*criterios?\s+de\s+cierre\b` (sin mayúsculas/minúsculas) hasta el siguiente encabezado de nivel ≤ al suyo. Cada viñeta (`-`, `*`, `+`, `n.`) → `CC-k` (k desde 1, orden de aparición), `name` con las mismas reglas de limpieza. Sección sin viñetas pero con texto → un único `CC-1` con la primera línea no vacía.
3. Si sigue vacío:
   - `bug-fix` → `Err("CRITERIA_EXTRACTION_EMPTY: bug-fix v2 exige AC-* o 'Criterio de cierre' en la semilla")`.
   - `feature` / `refactorization` (y cualquier otro) → `[CriterionV2 { id: "OBJ-1", name: seed_name, status: Open }]`, con `seed_name` = misión destilada (`distill_mission(refined)`) o, si vacía, `"{process_label} {task_name}"`; truncado a 160.
4. Todos los criterios nacen `status: open`. Mismo input → mismo vector (id, name, orden).

### 4.2 `workspace_init` (O-1, O-2; AC-1, AC-4)

Sustituye el bloque L903–L952 por:

```text
genesis = resolve_genesis_schema(inputs)?                       // DD-OPTIN → V1 | V2
view    = (fs_root, PersistRef::parse_existing(persist_ref).ok())
          fs_root = project_root si hay bind, si no repo         // RepoArtifactFs::new(fs_root)
match view.persist:
  None    => if genesis==V2 { Err(V2_GENESIS_REQUIRES_PERSIST_REF) } else { <bloque v1 actual, intacto> }
  Some(p) => match census(fs, p)?:                               // Mixed → Err (DD-FAIL)
     V2  => reentry_v2: read_payload::<ObjectivesPayloadV2>(fs, p, "objectives")? ; sin escritura
     New if genesis==V2 => genesis_v2
     _   => <bloque v1 actual, intacto>                           // New sin opt-in, o V1 (con o sin opt-in)
```

`genesis_v2`:

1. `criteria = extract_criteria(process_label, refined, seed_name)?`.
2. `payload = ObjectivesPayloadV2 { feature_name: task_name, process: process_label, criteria }`.
3. `narrative_md` = `objectives_body` v1 actual (mismo frontmatter y cuerpo, para que `tracker_ref`/`pbi_ref`/`related_todo` sigan leyéndose del frontmatter) + sección final:
   ```text
   \n## Criterios (v2)\n\n| id | nombre | estado |\n|----|--------|--------|\n| AC-1 | … | open |\n
   ```
4. `write_pair(fs, p.canonical_relative_path(), "objectives", payload, narrative_md, "execute-process:workspace-init", execution_id)?`.

`objectives_rel` devuelto: `"{canonical}/objectives.md"` en génesis v2; ruta del `.md` existente en reentrada v2.
Salida de fase en ramas v2 (sin rutas absolutas): `"objectives_epoch": "v2"`, `"objectives_genesis": "created"|"reentry_noop"`, `"criteria_count"` y, solo en reentrada, `"objectives_execution_id_channel": "phase_report"`. En la rama v1 la salida JSON queda **idéntica** a la actual (ninguna clave nueva), para garantizar AC-4.

Invariantes:
- v1 existente (`Census::V1`) conserva `upsert_execution_id_*` (L-V1RO: comportamiento vigente, no conversión).
- Reentrada v2: `objectives.json` y `objectives.md` byte-idénticos antes/después ⇒ `integrity.narrative_sha256` intacto.

### 4.3 `ppr_review_verdict::materialize_validacion_after_veredicto` (O-3; AC-2)

Tras `load_review_verdict` y `reject_source_code_target` (sin cambios):

```text
pref = PersistRef::parse_existing(persist).ok()
fs   = RepoArtifactFs::new(repo)
epoch = match pref { None => V1, Some(p) => match census(fs,p)? { V2 => V2, _ => V1 } }  // Mixed → Err (con FRICTION)
V1 => <ruta Imprenta actual, intacta (std::fs::write de validacion.md)>
V2 => validacion_v2
```

`validacion_v2`:

1. `prev = if slot_json_exists(fs,p,"validacion") { Some(read_payload::<ValidacionPayloadV2>(fs,p,"validacion")?.0) } else { None }` (si existe y está corrupto → `Err`, fail-closed).
2. `payload = validacion_payload_from_verdict(&dto, feature_name, branch, prev.as_ref())?` (función pura, §4.3.1).
3. `narrative_md = materialize_artifact_markdown(&dto.to_imprenta_artifact(persist))?` (DD-VAL-NARR).
4. `write_pair(fs, p.as_relative_path(), "validacion", payload, narrative_md, "execute-process:ppr-review-verdict", execution_id)?`.
5. Estado: misma clave `validacion_imprenta` y mismo `handler: "ppr-validacion-imprenta"` (0 handlers nuevos), añadiendo `"epoch": "v2"`, `"writer": "fs-dual-artifact-store"` y `target`/`target_json` **relativos** (`{persist}/validacion.md`, `{persist}/validacion.json`). Retorno: mismas claves + `validacion_json_path` relativo. Lógica `argos_verdict = block` idéntica a v1.

Todos los errores de la rama v2 se prefijan con `FRICTION_REVIEW_VERDICT_CONTRACT` para que `mark_veredicto_blocked` los trate igual que hoy.

#### 4.3.1 Mapeo `ReviewVerdictDto → ValidacionPayloadV2` (L-SEAL)

| Campo v2 | Origen | Regla |
|----------|--------|-------|
| `feature_name` | `PersistRef` | slug del `persist_ref` (último segmento de `as_relative_path()`) |
| `branch` | `dto.branch` → `inputs.branch_name` → `state.branch_name` | primero no vacío; ninguno → `Err("branch ausente")` |
| `global` | `dto.global` | trim + mayúsculas: `APTO` → `Apto`; `NO_APTO` / `NO-APTO` / `FAIL` → `NoApto`; otro → `Err` (fail-closed; v1 lo aceptaba como texto libre) |
| `checks` | `dto.checks` (BTreeMap → orden por clave, determinista) | `id = name = clave`; `outcome` vía `CheckResult::parse(valor)`: `Apto`/`Pass` → `Apto`; `NoApto`/`Fail` → `NoApto { reason: <valor original> }`; `NotApplicable` → `NotApplicable`; `Open` → `Open`; `Other(s)` con `s` = `PENDING_CI` / `PENDING-CI` → `PendingCi { run_id: None }`; cualquier otro `Other` → `Open` (no cierra). `evidence = []` |
| `git_changes` | `dto.git_changes.unwrap_or_default()` | cada entrada trim; si alguna es absoluta (`/…`, `\\…`, `X:`) o contiene `..` como segmento → `Err` (DA-2) |
| `pbi_archived` | `prev` | `prev.pbi_archived` si `prev` existe, si no `false` (L-ARCHIVE-SEED) |
| `validated_base_sha` / `validated_head_sha` / `validated_tree_sha` | — | `None` (PBI-4d) |
| `diff_digest` | — | `None` (PBI-4d) |
| `non_blocking_findings` | `dto.non_blocking_findings` | copia literal, mismo orden |
| *(sin slot)* `blocking_findings`, `verdict`, `formal_evidence_detail`, `body_markdown` | — | solo en la narrativa (frontmatter + cuerpo Imprenta) |

### 4.4 `lifecycle_phase_action` (O-4; AC-3)

Nuevo helper privado `fn persist_view(repo, inputs) -> Option<(RepoArtifactFs, PersistRef)>` (parse fallido → `None` → rama v1 actual).

| Función | `V1` / sin `PersistRef` | `V2` | Error de censo / integridad |
|---------|------------------------|------|-----------------------------|
| `persist_forge_artifacts_ready` | actual (`implementation.md` + `execution.md`) | `implementation.md` existe **y** `read_payload::<ExecutionPayloadV2>(…, "execution")` OK **y** `derived.blocked_ids` vacío | `false` |
| `persist_execution_oracles_incomplete` | actual (marcadores en cuerpo de `execution.md`) | `!derived.blocked_ids.is_empty()`; sin *scraping* del `.md` | `true` |
| `validacion_blocks_delivery_close` | actual (`validacion.md` + `global`) | `validacion.json` ausente → `false` (DCC espera, misma semántica que hoy); presente → `read_cycle_validacion` (proyección v2 `Full`) y `global != APTO` → `true` | `true` |

`implementation.md` no es slot pareado: sigue siendo un `.md` libre en ambas épocas. `read_validacion_global` y `maybe_apply_validation_from_validacion` no cambian: ya leen por `read_cycle_validacion` (epoch-aware).

### 4.5 `phase_capsules::capsule_feature_pbi_archive` (O-4; AC-3)

Tras `validate_doc_closure_coherence` y `SDDIA_LAB_SKIP_PBI_ARCHIVE` (sin cambios):

```text
epoch = census(art_fs, persist)  // Err → return Err(...) (fail-closed)
V1/New => bloque actual intacto (existencia validacion.md, global, done_gate, frontmatter pbi_archived)
V2     => existencia: slot_json_exists("validacion") (ausente → skip "validacion.json ausente")
          (payload, _) = read_payload::<ValidacionPayloadV2>(…, "validacion")?   // Err → Err
          global != Apto → skip "global=NO_APTO"
          done_gate: idéntico a v1
          !payload.pbi_archived → skip "pbi_archived != true"
          resto (related_todo, movimiento del PBI) idéntico a v1
```

En v2 `read_frontmatter_map(validacion.md)` **no** se usa. `related_todo` se sigue leyendo del frontmatter de la narrativa `objectives.md` (lectura, no muta, no rompe `narrative_sha256`); su retirada es PBI-5.

## 5. Pruebas (`--lib`, L-TEST)

Fake: `FakeArtifactFs` para módulos puros/adaptadores; `tempfile::TempDir` + `RepoArtifactFs` cuando la función recibe `repo: &Path`. Fixtures v2 escritos con `FsDualArtifactStore` (nunca JSON a mano, salvo el caso de corrupción). Sin mutar variables de entorno: `resolve_genesis_schema` se prueba como función pura `resolve_genesis_schema_from(input: Option<&str>, env_on: bool)`.

| Test | Módulo | Cubre |
|------|--------|-------|
| `optin_precedence_input_over_env` (`v1`+env → V1; `v2` sin env → V2; ausente+env → V2; ausente → V1; `"x"` → Err) | `workspace_init` | DD-OPTIN, AC-4 |
| `criteria_ac_table_and_bullets_deterministic` (tabla `\| **AC-1** \| …`, viñeta `AC-2: …`, duplicado, mención en prosa ignorada; dos llamadas → igual) | `criteria` | AC-1 |
| `criteria_bugfix_criterio_de_cierre_cc_ids` | `criteria` | AC-1 |
| `criteria_bugfix_empty_is_err` | `criteria` | AC-1, L-CRITERIA |
| `criteria_feature_seed_obj1` | `criteria` | L-CRITERIA |
| `genesis_without_optin_is_v1_byte_identical` (contenido de `objectives.md` == `objectives_body` actual; no existe `objectives.json`) | `workspace_init` | AC-4 |
| `genesis_with_optin_writes_valid_pair` (`read_payload` Full OK, `schema_version 2.0.0`, `criterion_count >= 1`, `detect_epoch == V2Strict`) | `workspace_init` | AC-1 |
| `genesis_bugfix_without_criteria_errs_and_writes_nothing` | `workspace_init` | AC-1 |
| `reentry_v2_preserves_bytes_and_narrative_sha` (snapshot `.json`/`.md` antes = después, con y sin `execution_id` nuevo, con y sin opt-in) | `workspace_init` | AC-1, L-REENTRY-V2 |
| `reentry_v1_with_optin_stays_v1` (no aparece `.json`; `execution_id` upsert como hoy) | `workspace_init` | AC-1, L-V1RO |
| `mixed_is_err_in_workspace_init` | `workspace_init` | AC-4, L-MIXED |
| `verdict_mapping_table` (global, checks ordenados, PENDING_CI, Other→Open, NoApto.reason, SHAs None, git_changes abs → Err, pbi_archived prev true se conserva) | `ppr_review_verdict` | AC-2, L-SEAL |
| `ppr_v1_uses_imprenta_unchanged` (test existente `materialize_roundtrip_colon_in_formal_evidence` sigue verde; no aparece `validacion.json`) | `ppr_review_verdict` | AC-2 |
| `ppr_v2_writes_dual_pair_and_reads_back` (expediente v2 con `objectives` par; tras veredicto: `read_cycle_validacion` Full OK; segunda ronda sobrescribe sin `NarrativeIntegrityMismatch`; `.md` == salida Imprenta) | `ppr_review_verdict` | AC-2, DD-VAL-WRITE |
| `ppr_mixed_is_err_with_friction` | `ppr_review_verdict` | AC-4 |
| `lifecycle_v2_forge_ready_from_execution_json` (applied → true; item `blocked` → false; par roto → false) | `lifecycle_phase_action` | AC-3 |
| `lifecycle_v2_delivery_gate_from_validacion_json` (APTO → false; NO_APTO → true; json ausente → false; mixto → true) | `lifecycle_phase_action` | AC-3, AC-4 |
| tests AUT-75/AUT-166/AUT-344 existentes verdes | `lifecycle_phase_action` | AC-3 (V1) |
| `archive_v2_reads_pbi_archived_from_json` (`pbi_archived:false` → skip aunque el `.md` diga `true`; `true` → continúa) | `phase_capsules` | AC-3, L-ARCHIVE |
| `archive_mixed_is_err` | `phase_capsules` | AC-4 |

## 6. Oráculos de cierre, compilación selectiva y sellado (`KA-TOR-01`)

| AC | Oráculo |
|----|---------|
| AC-1…AC-4 | Tests `--lib` de `sw-cycle-persist` + tests de integración `SddIA/engine/execute-process/tests/aut370_epoch_producers.rs` verdes (`§5`) |
| AC-5 | `timeout -k 5s 60s` con `RUSTFLAGS="-Dwarnings"` y `--manifest-path SddIA/Cargo.toml`: `SddIA/target/release/sddia-qa run-cargo-test --json -- -p sw-cycle-persist -p execute-process -p sddia-qa --lib` + `-p execute-process --test aut370_epoch_producers` → 0 failed; `sddia-qa verify-contracts-parity --json` → `ok: true` |
| AC-6 | Compilación selectiva con `CARGO_TARGET_DIR=SddIA/target` (sin `--workspace`) en **`release` y `debug`** para los 4 paquetes Cargo dependientes de `sw-cycle-persist`: `-p sw-cycle-persist-capsule -p execute-process -p sddia-qa -p sddia-artifacts`; sellado vía `execute-process --seal-capsules --inputs-file` en ambos perfiles (`release` y `profile: "debug"`) usando los **slugs F5** (`sw-cycle-persist`, `execute-process`, `sddia-qa`, `sddia-artifacts`); verificación `sddia-qa verify-compiled-capsules --json` → invariante `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (sin conteos hardcodeados) |
| AC-7 | diff de rama vía `skill:git-manager`: 0 ficheros bajo `SddIA/sddia-core/` y `SddIA/sddia-io/`; `SddIA/engine/execute-process/Cargo.toml` y `sw-cycle-persist/Cargo.toml` sin cambios; `aut354_ac3_p7_line_budget` verde (`<= 109_000`); `grep` de rutas absolutas de host DA-2 y fugas `.SddIA/` en artefactos/payloads nuevos = 0; nombres de ficheros de telemetría `<= 128` bytes (ecryptfs) |

## 7. Fuera de alcance (L-SCOPE)

Escritores de agentes de `plan`/`execution` y activación de `pbi_archived: true` en v2, gates `apto_coherence`/`parental`/`done`/PPR (PBI-4c); `diff_seal` v2, `validated_*_sha`, `diff_digest`, DCC, accept-pr, CI (PBI-4d); E2E v1/v2 (PBI-4e); retirada de *scraping* (`execution.md` en v1, frontmatter de `objectives.md`) (PBI-5); migración de históricos; `docs/todos/`; cambios en `SddIA/sddia-core/`, `SddIA/sddia-io/` o nuevas dependencias en `Cargo.toml`.

## 8. Riesgos

| Riesgo | Mitigación |
|--------|------------|
| Un expediente génesis v2 pasa a **mixto** en cuanto un agente escribe `plan.md`/`execution.md` sin `.json` (slots pareados); desde ese momento los cuatro productores fallan cerrado | Aceptado en `clarify.md` D5: opt-in apagado por defecto; cobertura solo `--lib`; E2E v2 depende de PBI-4c/4d/4e |
| En v2, `check_open_acs` deja abiertos todos los `criteria` hasta que alguien los cierre (PBI-4c) | Igual que el anterior: no afecta a CI (v1) |
| `global` desconocido en v2 ahora falla (v1 lo aceptaba) | Intencional (fail-closed); solo afecta a expedientes v2 opt-in |
| Presupuesto P7 de líneas | Módulos compactos; tests largos de I/O con `TempDir` pueden ir a `SddIA/engine/execute-process/tests/` si el presupuesto aprieta (siempre que usen API pública); prohibido subir el límite |
| Input `cycle_schema` no declarado en el contrato del proceso | `workspace_init` ya lee claves ad hoc de `inputs` (`process_label`, `source_process`, `pbi_body`…); si un validador de inputs lo rechazara, la variable de entorno sigue siendo canal suficiente. Tekton lo verifica en T0 |

## Ley aplicada

- `features-documentation-pattern`; proceso `feature`; `CONSTITUTION_CORE` (Verdad Objetiva, Protocolo de Acero).
- Git exclusivamente vía `skill:git-manager`; Barrera P7; DA-2; `KA-TOR-01`.
- Tracker Linear AUT-370; sin escritura en `docs/todos/`.
