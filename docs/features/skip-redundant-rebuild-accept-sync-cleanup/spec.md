---
feature_name: skip-redundant-rebuild-accept-sync-cleanup
created: "2026-12-21"
updated: "2026-12-21"
process: feature
base: main
scope: "Filtro de frescura KA-TOR-01 post-compute_recycle_targets en maybe_recycle_after_merge; skip/parcial de cargo build --release + resello; daemon restart sobre plan de impacto"
branch_name: feat/skip-redundant-rebuild-accept-sync-cleanup
persist_ref: docs/features/skip-redundant-rebuild-accept-sync-cleanup
pbi_ref: AUT-311
document_id: AUT-311
execution_id: "1daebd12-d4b0-4a53-9683-bc321919bc4e"
refinement_execution_id: "89b2912f-2d1c-4bbf-8f1f-22127883daf2"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: skip-redundant-rebuild-accept-sync-cleanup-ka-tor-01-fresh-skip
baseline_sha: "8ef775ac"
depends_on: []
tracker_channel: ".SddIA/state/tracker-outbound/AUT-311.jsonl"
---

# Especificación técnica — skip-redundant-rebuild-accept-sync-cleanup

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **AUT-311** (refine `89b2912f-…`, verdict `refined`). Dependencias: ninguna bloqueante.

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `runtime_recycle.rs` → `maybe_recycle_after_merge` | Tras `compute_recycle_targets`, si `!plan.skipped` ejecuta **incondicionalmente** `cargo build --release -p <todos plan.targets>` + `capsule_seal::run_batch` + restart si aplica | Insertar filtro de frescura **antes** del spawn cargo (**L-GATE**) |
| `compute_recycle_targets` | Solo impacto paths / deps inversas / fan-out manifiesto; `skipped` solo si `targets` vacío (`merge_sin_capsulas_afectadas`) | **No** mutar selección path-based; solo consumir `plan.targets` (**L-SCOPE**) |
| `targets_require_daemon_restart` | Intersección con `SYSTEMD_DAEMON_ORGANS` sobre el set pasado | Seguir pasando **`&plan.targets`** (impacto), no el subconjunto rebuild (**L-DAEMON**) |
| Call site `accept_pr.rs` handler `accept-sync-cleanup` | Con `merge_commit_hash` → `maybe_recycle_after_merge`; Ok → `state["runtime_recycle"]`; Err → `state["runtime_recycle_error"]` (no aborta fase) | Sin cambio de contrato del handler; telemetría vive en el `Value` recycle (**L-ACCEPT** / **L-TELEM**) |
| `capsule_paths::{compute_capsule_source_digest, read_capsule_witness, CapsuleWitness}` | Digest bundle = mismo que `seal_one`; witness lateral `{elf}.sha256` con `source_sha256` / `elf_sha256` | Reusar estas APIs en helper local; **no** reabrir inventario/genoma (**L-SCOPE**) |
| `release_elf_path` (local recycle) | `repo/SddIA/target/release/{name}` | Contraste frescura solo perfil **release** (**L-ACCEPT**) |
| `sddia_runtime_parity::check_organ` | Contraste digest↔witness↔ELF acotado a `LIVE_ORGANS` + drift live | **No** reusar tal cual para inventario arbitrario |
| Tests `runtime_recycle` | AUT-186 paths; AUT-281 targets/fan-out; **0** casos frescura pre-build | Oráculos nuevos AC-1…5 en `--lib` |
| Baseline DoR | `8ef775ac` | Ancla semilla |

## 1. Contexto y decisión

Omitir `cargo build --release` (y el resello asociado) en el reciclado post-merge cuando ELF release + witness ya cumplen KA-TOR-01 frente al digest actual de fuentes; recompilar/resellar solo `stale`/`missing`. El reinicio de daemons permanece acoplado al plan de impacto.

| Vector | Laudo |
|--------|-------|
| Misión | **L-MISSION** — skip build/resello de frescos; build solo no-frescos |
| Gate | **L-GATE** — filtro post-`compute_recycle_targets`, pre-`cargo build` |
| Fresco | **L-FRESH** — ELF + witness + `source_sha256` == digest actual |
| Fail-closed | **L-FAILCLOSED** — ausencia/mismatch ⇒ no fresco |
| All-fresh | **L-ALL-FRESH** — 0× cargo; sin resello; skip telemetrado |
| Parcial | **L-PARTIAL** — `-p` + `run_batch` solo sobre no-frescos |
| Daemon | **L-DAEMON** — restart sobre `plan.targets` |
| Lab | **L-LAB** — `SDDIA_LAB_SKIP_RUNTIME_RECYCLE` intacto |
| Telemetría | **L-TELEM** — schema machine-readable (§5) |
| Cápsulas | **L-CAPSULE** — igualdad binarios/crates; sin número mágico |
| Alcance | **L-SCOPE** — filtro (+ helper) en `runtime_recycle`; no genoma/inventario |
| Accept | **L-ACCEPT** — solo camino `accept-sync-cleanup` / profile release |
| Tracker | **L-TRACKER** — AUT-311; sin `docs/todos/` |
| Git | **L-GIT** — solo `skill:git-manager` |

## 2. Arquitectura objetivo

```mermaid
flowchart TD
  ASC["accept-sync-cleanup\nmerge_commit_hash"] --> MR["maybe_recycle_after_merge"]
  MR --> LAB{"SDDIA_LAB_SKIP_RUNTIME_RECYCLE?"}
  LAB -->|sí| SKLAB["JSON skipped lab"]
  LAB -->|no| PATHS["changed_paths_in_merge"]
  PATHS --> PLAN["compute_recycle_targets\n(path impact)"]
  PLAN -->|plan.skipped| SKPLAN["JSON merge_sin_capsulas_afectadas"]
  PLAN -->|targets| FRESH["classify_target_freshness\npor cada plan.targets"]
  FRESH --> SPLIT{"¿rebuild set vacío?"}
  SPLIT -->|sí all-fresh| SKF["JSON skip ka_tor_01_targets_fresh\n+ restart sobre plan.targets"]
  SPLIT -->|parcial/total stale| BUILD["cargo build --release\n-p solo rebuild"]
  BUILD --> SEAL["capsule_seal::run_batch\nnames = rebuild"]
  SEAL --> RST["targets_require_daemon_restart\n&plan.targets"]
  SKF --> RST
  RST --> OUT["JSON recycled / skip + freshness_*"]
```

Reglas de capas:

1. **Selección de impacto** (`compute_recycle_targets`): intacta.
2. **Clasificación de frescura**: helper nuevo en `runtime_recycle` (composición de APIs existentes).
3. **Build + seal**: solo subconjunto no fresco.
4. **Daemon restart**: set de impacto completo.
5. **Prohibido:** reabrir genoma/inventario; soft-skip sin telemetría; clasificar fresco ante gap; saltar daemon por frescura; perfiles `debug`; otros handlers `accept-pr`; TODOs en `docs/todos/`.

## 3. Clasificación de frescura (**AC-1** / **AC-5** / **L-FRESH** / **L-FAILCLOSED**)

### 3.1 Tipos

```text
pub(crate) enum TargetFreshness {
    Fresh,
    Stale,
    Missing,
}

pub(crate) fn classify_target_freshness(repo: &Path, name: &str) -> TargetFreshness

pub(crate) fn partition_recycle_targets(
    repo: &Path,
    plan_targets: &BTreeSet<String>,
) -> FreshnessPartition

// FreshnessPartition { fresh, rebuild /* stale∪missing */, stale_count, missing_count }
```

### 3.2 Algoritmo `classify_target_freshness` (fail-closed)

Orden estricto:

1. `elf = release_elf_path(repo, name)` (`SddIA/target/release/{name}`).
2. Si `!elf.is_file()` → **`Missing`**.
3. `read_capsule_witness(&elf)`:
   - Err (ausente / parse / campos) → **`Missing`**.
4. `compute_capsule_source_digest(repo, name)`:
   - Err (crate no localizable / digest) → **`Missing`** (fail-closed; no asumir fresco).
5. Si `witness.source_sha256 != digest` → **`Stale`**.
6. (Guarda opcional endurecida) Si `sha256_file_hex(elf)` disponible y `witness.elf_sha256 != actual` → **`Stale`**.
7. En caso contrario → **`Fresh`**.

**Nunca** se clasifica `Fresh` si falta ELF, falta witness, o hay mismatch de `source_sha256` (**AC-5**).

### 3.3 Reuso vs nuevo

| Opción | Veredicto Dedalo |
|--------|------------------|
| Reusar `check_organ` parity | **Rechazada** — acotada a `LIVE_ORGANS` + drift live/systemd |
| Reusar `artifact_satisfies_anchor` | **Rechazada** — compara genoma FM, no digest live de fuentes |
| Helper nuevo en `runtime_recycle` | **Elegida** — compone `release_elf_path` + `capsule_paths::{read_capsule_witness, compute_capsule_source_digest}` (+ `sha256_file_hex` si se endurece elf) |
| Mutar `capsule_seal` inventario | **Fuera** (**L-SCOPE**) |

## 4. Flujo `maybe_recycle_after_merge` (**AC-2** / **AC-3** / **AC-4**)

Tras obtener `plan` con `!plan.skipped`:

1. `part = partition_recycle_targets(repo, &plan.targets)`.
2. **All-fresh** (`part.rebuild.is_empty()`):
   - **No** invocar `Command::new("cargo")`.
   - **No** invocar `capsule_seal::run_batch`.
   - Evaluar restart: `targets_require_daemon_restart(&plan.targets)` → `restart_live_daemons` o skip systemd existente.
   - Devolver JSON §5.1 (`reason: "ka_tor_01_targets_fresh"`).
3. **Parcial / all-stale**:
   - `cargo build --release` con `-p` **solo** para `part.rebuild` (orden estable `BTreeSet`).
   - Verificar ELF release presente para cada rebuild (igual que hoy).
   - `run_batch` con `names = rebuild_list`, `profile: release`, `write_genome: false`, `write_witness: true`.
   - Restart sobre **`&plan.targets`**.
   - Devolver JSON §5.2.
4. Early returns lab / `plan.skipped` / errores de build: **sin cambio semántico** (**L-LAB**).

## 5. Schema JSON de telemetría (**L-TELEM**)

Campos nuevos son **aditivos** respecto al JSON actual. Consumidores existentes leen `skipped` / `recycled` / `restart`; no se eliminan claves previas en caminos legados.

### 5.1 Skip total por frescura (**AC-2**)

```json
{
  "skipped": true,
  "reason": "ka_tor_01_targets_fresh",
  "freshness_gate": "all_fresh",
  "build_skipped": true,
  "recycled": false,
  "merge_commit": "<sha>",
  "changed_count": 0,
  "target_count": 0,
  "targets_sample": [],
  "fresh_count": 0,
  "stale_count": 0,
  "missing_count": 0,
  "rebuild_count": 0,
  "fresh_targets_sample": [],
  "rebuild_targets_sample": [],
  "seal": { "skipped": true, "reason": "ka_tor_01_targets_fresh" },
  "restart": {}
}
```

Notas:

- `target_count` / `targets_sample` = plan de **impacto** (`plan.targets`), no el rebuild set.
- `changed_count` / samples de paths: mismo criterio de muestreo (≤12) que el camino recycled actual.
- `restart`: objeto real de `restart_live_daemons` o `{skipped, reason: "sin_interseccion_systemd_daemon_organs"}`.
- `reason` canónico literal: **`ka_tor_01_targets_fresh`** (estable para parsers).

### 5.2 Recycle con build (parcial o total stale) (**AC-3**)

```json
{
  "recycled": true,
  "freshness_gate": "partial",
  "build_skipped": false,
  "merge_commit": "<sha>",
  "touched_paths_sample": [],
  "target_count": 0,
  "targets_sample": [],
  "fresh_count": 0,
  "stale_count": 0,
  "missing_count": 0,
  "rebuild_count": 0,
  "fresh_targets_sample": [],
  "rebuild_targets_sample": [],
  "seal": {},
  "restart": {}
}
```

- `freshness_gate`: `"partial"` si `fresh_count > 0 && rebuild_count > 0`; `"all_rebuild"` si `fresh_count == 0`.
- `seal` = salida de `run_batch` (solo rebuild names).
- `rebuild_count == stale_count + missing_count`.

### 5.3 Caminos sin cambio de reason

| Camino | `reason` / forma |
|--------|------------------|
| Lab skip | `SDDIA_LAB_SKIP_RUNTIME_RECYCLE` (intacta) |
| Sin cápsulas afectadas | `merge_sin_capsulas_afectadas` (intacta) |

## 6. Criterios de aceptación (trazabilidad)

| ID | Criterio | Verificación Tekton |
|----|----------|---------------------|
| **AC-1** | Tras `compute_recycle_targets`, cada target → Fresh / Stale / Missing vía ELF+witness+digest | `--lib` `classify_target_freshness` + fixtures |
| **AC-2** | All-fresh ⇒ 0× `cargo build --release`; JSON `reason=ka_tor_01_targets_fresh`, `build_skipped=true` | `--lib` con build injectable / assert de rebuild set vacío + JSON |
| **AC-3** | Solo Stale/Missing en `-p` y `run_batch.names` | `--lib` partición + assert listas |
| **AC-4** | Daemon restart evaluado sobre `plan.targets` aunque rebuild vacío | `--lib` con target systemd fresco + assert llamada/flag restart |
| **AC-5** | ELF/witness ausente o mismatch `source_sha256` ⇒ no Fresh | `--lib` fail-closed |
| **AC-6** | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; sin número mágico | `verify-compiled-capsules --json` post-seal |

### 6.1 Oráculo Ola 0 (rojo capturable)

Antes de forja, evidencia de hueco:

1. Inspección / test que falle: tras un `plan` con targets, el camino productivo **no** expone `freshness_gate` ni omite cargo cuando fixtures ELF+witness alineados al digest.
2. Fixture mínimo (tempdir): ELF + witness con `source_sha256` = `compute_capsule_source_digest`; hoy `maybe_recycle_after_merge` aún spawnearía cargo (o, si se factoriza, `partition_recycle_targets` aún no existe → compile-fail / test-red).

Captura bajo `persist_ref` en ejecución Tekton (`oracle-red` / sección en `execution.md`); no inventar verde.

### 6.2 Invariantes de cierre

- **KA-TOR-01** / **L-CAPSULE:** igualdad; stale/missing 0; success true; prohibido conteo mágico de binarios.
- **`validacion.md`:** mapa plano `AC-n: APTO`.
- **Aislamiento:** 0 secretos; 0 ficheros nuevos `docs/todos/`; Git solo `skill:git-manager`.

## 7. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/engine/execute-process/src/engine/runtime_recycle.rs` | **Principal** — `TargetFreshness`, `classify_target_freshness`, `partition_recycle_targets`; cablear filtro en `maybe_recycle_after_merge`; schema JSON; tests AC-1…5 |
| `SddIA/engine/execute-process/src/engine/capsule_paths.rs` | **Solo consumo** de `compute_capsule_source_digest` / `read_capsule_witness` / (opcional) `sha256_file_hex` vía digest |
| `SddIA/engine/execute-process/src/engine/capsule_digest.rs` | **Solo consumo** si se endurece contraste `elf_sha256` |
| `SddIA/engine/execute-process/src/engine/accept_pr.rs` | **Sin cambio funcional** esperado (ya persiste `runtime_recycle` en state) |
| `SddIA/engine/execute-process/src/engine/capsule_seal.rs` | **Sin** reabrir inventario; `run_batch` con `names` filtrados |
| `docs/features/skip-redundant-rebuild-accept-sync-cleanup/{spec,plan,implementation,execution,validacion}.md` | Blueprint + forja + validación |

**Fuera de touchpoints:** genoma/patch inventario; otros handlers accept-pr; perfiles debug; saltar daemon por frescura; materializar `docs/todos/`; mutar `SYSTEMD_DAEMON_ORGANS`.

## 8. Estrategia de test (inyección cargo)

`Command::new("cargo")` está hardwired. Para AC-2 sin flaky I/O:

1. **Unidad pura (obligatoria):** `classify_*` + `partition_*` con fixtures ELF/witness/digest en tempfile (sin spawn cargo).
2. **Observabilidad de build (obligatoria para AC-2 e2e del orquestador):** factorizar el tramo build a un hook interno testeable, p.ej. `fn run_release_build(repo, packages: &[String]) -> Result<(), String>` marcado `#[cfg_attr(test, …)]` **o** parámetro/`BuildRunner` `pub(crate)` sustituible en tests que registre `-p` invocados y **no** ejecute cargo real.
3. **Daemon (AC-4):** assert de que con `rebuild` vacío y `plan.targets` ∩ systemd ≠ ∅, el JSON `restart` **no** lleva `reason: sin_interseccion_systemd_daemon_organs` por el hecho de estar fresco (puede mockearse `restart_live_daemons` o validar la condición `targets_require_daemon_restart(&plan.targets)` antes del branch).

Nombres de fixture `file_name.len() <= 128` B (`ecryptfs`).

## 9. Fuera de alcance

- Saltar reinicio de daemons cuando ELF están frescos.
- Reabrir diseño de inventario sellable o patch de genoma.
- Extender skip a perfiles `debug` u otros pasos de `accept-pr`.
- Relajar fail-closed ante witness ausente/mismatch.
- Semillas Kaizen en `docs/todos/` desde Tekton/Argos.
- Contar binarios con número mágico en ACs/docs.

## 10. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-AUT-311, O1–O6, AC-1…6) |
| Semilla | AUT-311 / refine `89b2912f-2d1c-4bbf-8f1f-22127883daf2` |
| Tracker | **AUT-311** → `.SddIA/state/tracker-outbound/AUT-311.jsonl` |
| Anclas código | `runtime_recycle.rs`, `accept_pr.rs` (`accept-sync-cleanup`), `capsule_paths.rs`, `capsule_seal.rs` |
| Métrica semilla | 0 rebuilds redundantes; p90 `accept-pr` `< 120,000 ms` si rama llega sellada (**L-METRIC**; oráculo operativo post-merge, no bloqueante del blueprint) |
