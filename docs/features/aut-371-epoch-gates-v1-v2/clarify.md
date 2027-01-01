---

feature_name: aut-371-epoch-gates-v1-v2
created: "2027-01-01"
updated: "2027-01-01"
process: feature
purpose: "Estabilización Mayeuta de AUT-371 (PBI-4c): gates deterministas binarios V1ReadOnly / V2Strict en execute-process"
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-371-epoch-gates-v1-v2
persist_ref: docs/features/aut-371-epoch-gates-v1-v2
pbi_ref: AUT-371
tracker_ref: AUT-371
refinement_execution_id: "1f007e48-b73e-44b8-bee1-76adbb33891c"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: aut-371-epoch-gates-v1-readonly-v2-strict-readmode-full-fail-closed
open_decisions: 0
audit_source: .SddIA/audits/1970-01/9c8b5eb8-0dc5-46ba-b897-35ac4bd4bf6e/audit-report.json
audit_findings:
  - WZ-E2-04
depends_on:
  - AUT-369
execution_id: "657be651-7892-4adb-8ad4-a0c6f1f08cf8"
---
# Clarificación — aut-371-epoch-gates-v1-v2

Fase **Estabilización de Requisitos** del proceso `feature`. Parada posterior: diseño Dedalo (`spec.md`, `plan.md`).

Semilla canónica: requisitos refinados de **AUT-371** (PBI-4c) recibidos como input de ejecución (tracker Linear; no existe fichero de PBI bajo `docs/todos/`; el único fichero `AUT-371` en el árbol es `docs/audits/AUT-371.md`, registro de auditoría LLM). Hallazgo de origen: `WZ-E2-04` del acta `9c8b5eb8` (`.SddIA/audits/1970-01/9c8b5eb8-0dc5-46ba-b897-35ac4bd4bf6e/audit-report.json`).

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `aut-371-epoch-gates-v1-v2` |
| Rama | `feat/aut-371-epoch-gates-v1-v2` |
| `persist_ref` | `docs/features/aut-371-epoch-gates-v1-v2` |
| Tracker | **AUT-371** (Linear), `project_slug: core` |
| `execution_id` | `66861a72-d644-4b0a-ba3f-cfb9be87e304` |
| Dependencia | **AUT-369** (`PBI-4a`: hardening Piso 2 `sw-cycle-persist` y `RepoArtifactFs`, ya integrado en el árbol) |
| Relación | Ejecutable en paralelo con **AUT-370** (`PBI-4b`, productores v2 opt-in ya presentes en el árbol con default `V1` hasta `AUT-372`/`AUT-373`); habilita **PBI-4d** |

**Peaje:** un `persist_ref`, un PR.

---

## D1 — Estado actual verificado (lectura directa de fuentes)

| Hecho | Evidencia |
|-------|-----------|
| `detect_epoch` devuelve `ExpedienteEpoch::V2Strict` si existe algún `{slot}.json` en `PAIRED_SLOTS`; si hay `.json` junto a `.md` huérfano o `schema_version != "2.0.0"` devuelve `Err(CycleArtifactStoreError::MixedSchemaVersion)` | `sw-cycle-persist/src/epoch.rs` L10-L62 |
| `detect_epoch` NO detecta `.json` sin `.md`; `PairIncomplete` solo aflora al leer ese slot con `FsDualArtifactStore::read(ReadMode::Full)` | `epoch.rs` L35-L62; `fs_dual_store.rs` L243-L270 |
| `ReadMode::Full` exige existencia de par en slots pareados (`PairIncomplete`), valida `state_sha256` (`StateIntegrityMismatch`), `narrative_sha256` (`NarrativeIntegrityMismatch`) y derivados (`DerivedMismatch`); `StateOnly` omite par y narrativa | `fs_dual_store.rs` L206-L270; `sddia-core/src/ports/cycle_artifact_store/error.rs` L15-L23 |
| `sw-cycle-persist/src/ops/epoch_io.rs` ya contiene `census` y `read_payload` (con `ReadMode::Full`), pero convierte errores a `String` perdiendo la variante tipada `CycleArtifactStoreError` | `sw-cycle-persist/src/ops/epoch_io.rs` L53-L116 |
| `read_validacion` y `check_open_acs` bifurcan por `detect_epoch` usando `ReadMode::Full` en v2 y propagando errores en `V2Strict` | `sw-cycle-persist/src/ops/read_validacion.rs`; `ops/check_open_acs.rs` |
| Los cuatro DTO v2 (`objectives`, `plan`, `execution`, `validacion`) usan `#[serde(deny_unknown_fields)]` y no definen campos legacy de frontmatter (`resolution`, `milestone`, `*_deferred`, `verdict`, `ppr_verdict`, `tracker_ref`, sellos de refine) | `sw-cycle-persist/src/dto_v2/{objectives,plan,execution,validacion}.rs` |
| `apto_coherence.rs` (`L85` `validate_apto_coherence`, `L172` `validate_doc_closure_coherence`) solo importa `ArtifactFsPort`, retorna `Ok` temprano si falta `validacion.md` (`L103`) o si `validacion_global_apto` devuelve `false` (`L196`, `L276-L290`), y exige frontmatter YAML en `validacion.md` (`L119`, `L204-L274`) | `SddIA/engine/execute-process/src/engine/apto_coherence.rs` L85-L290 |
| `parental_close_gate.rs` solo importa `ArtifactFsPort`; `resolve_persist_ref` comprueba solo `.md` (`L113-L120`); `open_acs_for_persist` retorna `objectives_missing` si falta `objectives.md` antes de `detect_epoch` (`L183-L186`); lee `validacion.md` con `unwrap_or_default` y busca `ciclo cerrado` en prosa (`L290-L345`) | `SddIA/engine/execute-process/src/engine/parental_close_gate.rs` L113-L345 |
| `done_gate.rs` (`L94` `resolve_done_gate`) no invoca `detect_epoch` ni verifica integridad v2; `pre_push_check` degrada cualquier error con `.unwrap_or(DoneGate::Git)` (`L116`) | `SddIA/engine/execute-process/src/engine/done_gate.rs` L94-L125 |
| `pull_request_review.rs`: `promote_ppr_verdict_after_veredicto` (`L120-L156`) retorna `true` si `state.verdict == "aprobado"` (`L143`) o si `veredicto_phase_indicates_approval` (`L147`); `documental_triage_deterministic` (`L392-L437`) fija `verdict: "aprobado"` solo comprobando existencia de `.md` (`L405-L418`); `verify_diff_digest_ppr_from_inputs` (`L32-L47`) delega a `diff_seal::verify_diff_seal_ppr_gate`; `handoff_accept_pr` (`L666-L693`) permite `state.verdict == "aprobado"` si `validate_apto_coherence` fue no-op | `SddIA/engine/execute-process/src/engine/pull_request_review.rs` L32-L47, L120-L156, L392-L437, L666-L693 |
| `qa_attestation.rs`: `ppr_verdict_aprobado` (`L312-L339`) aprueba por `state.verdict`/`state.argos_verdict` antes de disco y lee frontmatter YAML de `validacion.md`; `try_write_from_ppr` (`L363-L435`) invoca `diff_seal::verify_diff_seal_ppr_gate` (`L386`), que lee frontmatter en `HEAD` y hace no-op si no hay frontmatter | `SddIA/engine/execute-process/src/engine/qa_attestation.rs` L312-L435 |
| `RepoGitRevResolver::diff_digest` (`engine/cycle_persist/git_rev_resolver.rs:L76-L86`) delega directamente a `diff_seal::recompute_digest_excluding_validacion` (`engine/diff_seal.rs:L698-L722`). Por tanto `verify_cycle_diff_seal` comparte el mismo algoritmo SHA-256 que `diff_seal.rs`, con el matiz de que `recompute_digest_excluding_validacion` excluye `validacion.md` pero no `validacion.json` (inmutable hasta PBI-4d) | `engine/cycle_persist/git_rev_resolver.rs` L76-L86; `engine/diff_seal.rs` L698-L722; `sw-cycle-persist/src/ops/verify_diff_seal.rs` L18-L46 |
| `sw-cycle-persist` ya es dependencia de `execute-process` (`Cargo.toml:L26`). Presupuesto P7 `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0 = 109_000` (excluye directorio `tests/`) | `SddIA/engine/execute-process/Cargo.toml` L26; `SddIA/engine/execute-process/src/engine/aut354_oracles.rs` L6, L56-L86 |
| Estado git del piloto: solo archivos no rastreados `?? docs/audits/AUT-371.md` y `?? docs/features/aut-371-epoch-gates-v1-v2/` | `git_status` vía `sddia-workspace-server` |

---

## D2 — Fisuras detectadas

| ID | Fisura | Efecto hoy sobre v2 | Resolución |
|----|--------|---------------------|------------|
| **F-01** | `validate_apto_coherence` retorna `Ok` si falta `validacion.md` (`L103`) | `validacion.json` sin par (`PairIncomplete`) pasa en verde | **L-ORDER** |
| **F-02** | `validacion_global_apto` convierte cualquier error en `false` (`L285-L289`) y `validate_doc_closure_coherence` retorna `Ok` (`L196`) | Fail-open ante corrupción, mezcla de épocas o `PairIncomplete` | **L-ORDER** |
| **F-03** | `check_validacion_global_schema` (`L204`) y `validate_apto_coherence` (`L119`) exigen frontmatter YAML en `validacion.md` | Todo expediente v2 legítimo sin frontmatter YAML bloquea | **L-DOC** |
| **F-04** | `done_gate::pre_push_check` degrada con `resolve_done_gate(..).unwrap_or(DoneGate::Git)` (`L116`) | Error de integridad v2 o época mixta degrada silenciosamente a `Git` | **L-DONE** |
| **F-05** | `qa_attestation::ppr_verdict_aprobado` (`L313-L318`) y `pull_request_review::promote_ppr_verdict_after_veredicto` (`L143-L147`) aprueban por `state.verdict`/`argos_verdict`/mensaje antes de leer disco | Expediente v2 con integridad rota o `global != apto` se aprueba | **L-VERDICT** |
| **F-06** | `pull_request_review::documental_triage_deterministic` (`L405-L418`) fija `verdict: "aprobado"` comprobando solo existencia de `.md` | Aprobación docs-only sin verificar sobres v2 ni integridad | **L-VERDICT** |
| **F-07** | `parental_close_gate` resuelve solo por `.md` (`L113`, `L184`), usa `unwrap_or_default` sobre `validacion.md` (`L329-L335`) y busca `ciclo cerrado` en prosa | `objectives.json` sin par oculto como `objectives_missing`, estado vacío o scraping textual | **L-PARENTAL** |
| **F-08** | `qa_attestation::try_write_from_ppr` (`L386`) y `pull_request_review::verify_diff_digest_ppr_from_inputs` (`L45`) invocan `diff_seal::verify_diff_seal_ppr_gate`, que hace no-op si `validacion.md` carece de frontmatter YAML en `HEAD` | Expediente v2 emite `qa-attestation` o pasa triaje sin verificación de sello | **L-SEAL** |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-EPOCH** | Los cinco módulos de aduana (`apto_coherence`, `parental_close_gate`, `done_gate`, `pull_request_review`, `qa_attestation`) determinan la época explícitamente mediante `detect_epoch` (`ExpedienteEpoch::{V1ReadOnly, V2Strict}`, directo o vía helper compartido en `sw-cycle-persist`). En `V1ReadOnly` se preserva al 100 % el flujo determinista histórico sin regresiones. |
| **L-ORDER** | La detección de época (`detect_epoch`) y la verificación de integridad `Full` en `V2Strict` preceden a todo retorno temprano (ausencia de `.md`, `global != APTO`, `state.verdict`, degradación de `done_gate`, resolución de `objectives.md` en `parental_close_gate`). |
| **L-FULL** | Los cinco gates son puertas de cierre: en `V2Strict` leen todos los slots pareados presentes con `FsDualArtifactStore::read(ReadMode::Full)` sobre `RepoArtifactFs`/`ArtifactFsPort`. Queda prohibido usar `ReadMode::StateOnly` en cierre. |
| **L-FAIL** | Las 4 variantes de integridad (`MixedSchemaVersion`, `PairIncomplete`, `DerivedMismatch`, `StateIntegrityMismatch`) producen bloqueo fail-closed determinista en los cinco gates, sin degradar a `Git` ni retornar `Ok` silencioso. También bloquean el resto de errores de lectura v2 (`NarrativeIntegrityMismatch`, `Storage`, `InvalidRequest`, payload inválido). El motivo/error propagado identifica de forma explícita la variante fallida (conservando el tipo `CycleArtifactStoreError` en el helper compartido de `sw-cycle-persist`). |
| **L-PRESENCE** | En `V2Strict`: `objectives` es obligatorio (su ausencia o falta de par bloquea). `validacion` completamente ausente (ni `.json` ni `.md`) conserva el no-op de `validate_apto_coherence`, pero nunca cuenta como aprobación en PPR/atestación. `validacion.json` con `global: apto` sin `execution.json` bloquea (C2). `plan.json` sin `execution.json` bloquea en `doc_closure` si hay fases abiertas/no `done`. Cualquier slot `.json` presente sin `.md` es `PairIncomplete`; cualquier slot `.md` pareado sin `.json` en directorio v2 es `MixedSchemaVersion`. |
| **L-C2** | En `V2Strict`, C2 lee `execution.json` en `Full` y bloquea si `derived.blocked_ids` no está vacío (o si falta `execution.json` cuando `validacion.global == apto`). |
| **L-C3** | En `V2Strict`, C3 solo aplica si existe `plan.json` (leído en `Full`): fase `done` está cerrada; `pending` y `blocked` están abiertas; `in_progress` está cerrada únicamente si su `id` figura en `execution.payload.phases_closed` (paridad con v1). |
| **L-C5** | En `V2Strict`, C5 reutiliza `check_open_acs` v2 (`objectives.json` criterios `open` + `validacion.json` checks no cerrados con la exención vigente de `non_blocking_findings` cuando `global == apto`), sin escaneo de tablas o listas Markdown. |
| **L-TRUNK** | En `V2Strict`, los checks troncales (`F2_DOC_GATE`, `F3_TECH_GATE`, `F4_RBAC_GATE`, `ROOT_TOPOLOGY_CLEAN` y prefijo `DOC_HONESTY_*`) presentes en `validacion.payload.checks` deben tener outcome `apto` o `not_applicable`; no admiten exención vía `non_blocking_findings`. |
| **L-DOC** | En `V2Strict` no se exige ni se evalúa frontmatter YAML ni prosa Markdown para determinar estado de cierre: C4 (elevadores YAML), literales textuales en `execution.md` y `check_validacion_global_schema` no aplican; `global` es el enum tipado `GlobalVerdictV2`. |
| **L-DONE** | En `V2Strict`, `done_gate::resolve_done_gate` ejecuta `detect_epoch` y verifica integridad `Full` de los slots presentes antes de resolver el gate; `pre_push_check` propaga el error fail-closed sin degradar con `.unwrap_or(DoneGate::Git)`. `tracker_ref` y `project_slug` (ausentes en `ObjectivesPayloadV2`) se leen como metadatos de enlace desde la narrativa ya verificada por `narrative_sha256` en `ReadMode::Full`; su ausencia en un expediente v2 íntegro conserva la degradación legítima `L-DEGRADE` a `DoneGate::Git`. En `V1ReadOnly` sin cambios. |
| **L-VERDICT** | En `V2Strict`, `ppr_verdict_aprobado`, `promote_ppr_verdict_after_veredicto`, `documental_triage_deterministic` y `handoff_accept_pr` solo admiten aprobación si los sobres presentes pasan `ReadMode::Full` y `validacion.json` tiene `global == apto` sin checks abiertos no exentos. `state.verdict`, `argos_verdict: pass`, el texto del `phase_report` o la mera existencia de `.md` en triaje docs-only nunca sustituyen ni anticipan la lectura `Full` de sobres v2. Un `argos_verdict: block` mantiene precedencia de bloqueo. Sin `persist_ref` se preserva el comportamiento actual. |
| **L-PARENTAL** | En `V2Strict`, `parental_close_gate`: (a) `resolve_persist_ref` reconoce un `persist_ref` v2 también por presencia de `objectives.json`/`validacion.json` para no ocultar `PairIncomplete` ni `MixedSchemaVersion`; (b) ejecuta `detect_epoch` y validación `Full` de slots presentes antes de comprobar `objectives.md`; (c) evalúa AC abiertos vía `check_open_acs` v2; (d) `claims_success` equivale a `validacion.json` con `global == apto`; (e) los elevadores de hito YAML y el scraping de `ciclo cerrado` en prosa no aplican en v2; (f) la evidencia de refine de reducción de alcance solo se admite desde artefactos no pareados (`clarify.md`, `scope_refine_proof.md`); (g) la resolución por `pbi_ref`/`tracker_ref` sigue como búsqueda de identidad, seguida de detección de época y lectura `Full`. |
| **L-SEAL** | En `V2Strict`, ni `qa_attestation::try_write_from_ppr` ni `pull_request_review::verify_diff_digest_ppr_from_inputs` aceptan un no-op de `diff_seal::verify_diff_seal_ppr_gate` por falta de frontmatter YAML. Verifican el sello desde el payload tipado `ValidacionPayloadV2` vía `verify_cycle_diff_seal` (`RepoGitRevResolver::for_persist` + `ReadMode::Full`): `MissingSeal` (p. ej. `diff_digest: None` emitido hoy por AUT-370), `DigestMismatch`, `AncestorViolation` o error de integridad bloquean fail-closed. `diff_seal.rs` no se modifica en AUT-371; se deja trazada la asimetría de exclusión de `validacion.json` en `recompute_digest_excluding_validacion` para PBI-4d. |
| **L-P7** | Barrera P7 «Cero Engorde» (§9.2, 5.º Pilar v1.2.1): `0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/` (incluido `imprenta.rs`), `0` handlers nuevos en `execute-process/src/engine/handlers/`, `0` dependencias nuevas en `execute-process/Cargo.toml` (ni en `sw-cycle-persist/Cargo.toml`). Los helpers compartidos residen en el crate librería `sw-cycle-persist` (ya en `execute-process/Cargo.toml:26`), sin cambiar el esquema de los DTO v2. Respeto del techo `109_000` LOC (`aut354_ac3_p7_line_budget`; `106_025 / 109_000` reportado en `HEAD @ 1d1a39f8`, `2_975` LOC libres) con estimación explícita de delta LOC en `spec.md` y `plan.md`. |
| **L-LAB** | Las variables de skip de laboratorio (`SDDIA_LAB_SKIP_*`) conservan su semántica vigente. |
| **L-TEST** | Suite de integración en `SddIA/engine/execute-process/tests/aut371_epoch_gates.rs` (fuera del cómputo P7 `walkdir_rs`) cubriendo `AC-1..AC-3`, los 5 gates, `V1ReadOnly`, `V2Strict` válido, los 4 errores fail-closed (`MixedSchemaVersion`, `PairIncomplete`, `DerivedMismatch`, `StateIntegrityMismatch`) más `NarrativeIntegrityMismatch`, y las fisuras `F-01`, `F-02`, `F-04`, `F-05`, `F-06`, `F-07`, `F-08`. Regresión `--lib` ejecutada **siempre filtrada** (bug P1/P2 abierto en `kalma2.rs:504-526` `plumb-cid` / `tracker_stamp.rs:1443` `LAB-*`): NUNCA `cargo test -p execute-process --lib` sin filtro; NUNCA encadenar `cargo test` a pipes sin `set -o pipefail` (volcar a `/tmp/*.log` + `rc=$?` + `python3`). |
| **L-BUILD** | Para el plan de Tekton (`plan.md`): distinción nominal Cargo entre librería `-p sw-cycle-persist` y cápsula `-p sw-cycle-persist-capsule` (`[[bin]] name = "sw-cycle-persist"`, slug F5 `sw-cycle-persist`, `elf_rel: "SddIA/target/release/sw-cycle-persist"`). Blast radius `KA-TOR-01`: recompilar 4 binarios en `release+debug` (`CARGO_TARGET_DIR=SddIA/target`, sin `--workspace`): `sw-cycle-persist-capsule`, `execute-process`, `sddia-qa`, `sddia-artifacts`, más `--seal-capsules --inputs-file` en `release` y `profile: "debug"`. |

---

## D4 — Criterios de aceptación y oráculos de cierre

| ID | Criterio |
|----|----------|
| **AC-1** | `validate_apto_coherence` y `validate_doc_closure_coherence` invocan `detect_epoch`; en `V2Strict` evalúan C2, C3, C5 y checks troncales exclusivamente sobre sobres v2 vía `FsDualArtifactStore::read(ReadMode::Full)` sin exigir frontmatter YAML en `validacion.md`. |
| **AC-2** | Cualquier condición `MixedSchemaVersion`, `PairIncomplete`, `DerivedMismatch` o `StateIntegrityMismatch` produce bloqueo fail-closed determinista en los gates de cierre (sin degradar a `Git` ni retornar `Ok`). |
| **AC-3** | `parental_close_gate`, `done_gate`, `pull_request_review` (`ppr_verdict_aprobado`, promoción de veredicto, triaje documental y handoff) y `qa_attestation` operan en `V2Strict` con `ReadMode::Full` en cierre y mantienen 100 % verde la regresión en fixtures `V1ReadOnly`. |

**Oráculos de cierre verificables:**
1. Vacunas filtradas `--lib` y suite `--test aut371_epoch_gates` vía `sddia-qa run-cargo-test` en verde para `execute-process` (y pruebas unitarias de `sw-cycle-persist`), cubriendo `V1ReadOnly`, `V2Strict` válido y los 4 modos fail-closed (con `set -o pipefail` / volcado a `/tmp/*.log`, nunca `--lib` sin filtro).
2. `sddia-qa verify-contracts-parity --json` en verde.
3. Invariante `KA-TOR-01`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (tras compilar los 4 binarios del blast radius en `release+debug` y sellar en ambos perfiles).
4. Barrera P7 verificada: `0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/`, `0` handlers/deps nuevas en `execute-process`, y `aut354_ac3_p7_line_budget` (`<= 109_000` LOC) en verde.

---

## D5 — Preguntas abiertas, riesgos y limitaciones de evidencia

Sin preguntas bloqueantes (`open_decisions: 0`). Las decisiones **L-VERDICT**, **L-PARENTAL** y **L-SEAL** aplican el criterio conservador fail-closed sobre áreas no pormenorizadas por el cuerpo del PBI; el operador puede ajustarlas antes de congelar `spec.md`.

| Riesgo | Mitigación / Nota |
|--------|-------------------|
| Ciclo E2E v2 aún incompleto | Los escritores de agentes de `plan` y `execution` no emiten v2 todavía; un `.md` sin `.json` en expediente v2 dispara `MixedSchemaVersion` (comportamiento esperado). El opt-in v2 de `AUT-370` sigue en default `V1` hasta `AUT-372`/`AUT-373`. |
| Cierre de criterios v2 | La génesis v2 crea criterios `open`; cerrarlos en fixtures/ciclos requiere `patch_state` sobre `objectives.json`. |
| Sello `diff_digest` v2 y `validacion.json` | `diff_seal.rs` está fuera de alcance (PBI-4d) y su `recompute_digest_excluding_validacion` excluye `validacion.md` pero no `validacion.json`. En `V2Strict`, expedientes con `diff_digest: None` quedan fail-closed (`MissingSeal`) y el ajuste de exclusión en `diff_seal.rs` se traslada a PBI-4d. |
| Presupuesto P7 (`109_000` LOC) | La semilla declara `106_025 / 109_000` (`2_975` LOC libres en `HEAD @ 1d1a39f8`). Dedalo debe confirmar la medida actual y presupuestar el delta LOC explícito en `spec.md` y `plan.md`, manteniendo la lógica de dominio en `sw-cycle-persist`. |
| Fallos preexistentes en `--lib` sin filtro | Bug P1/P2 abierto (`kalma2.rs:504-526` `plumb-cid`, `tracker_stamp.rs:1443` `LAB-*`): ejecutar siempre filtros explícitos en `--lib` más el binario de integración `aut371_epoch_gates`. |

**Limitaciones de evidencia en fase Mayeuta:** no se ejecutó `cargo`, `git rev-parse` ni `sddia-qa` (fuera de alcance de la fase de estabilización); todo D1 está contrastado por lectura directa de código vía `sddia-workspace-server` (`fs_read`, `fs_list`, `git_status`), y el conteo LOC `106_025 / 109_000` / `HEAD @ 1d1a39f8` proviene de la semilla y debe re-verificarse en diseño/ejecución.

---

## D6 — Handoff a Dedalo

**Entradas:** este `clarify.md`, `objectives.md`, los 5 módulos de aduana (`apto_coherence.rs`, `parental_close_gate.rs`, `done_gate.rs`, `pull_request_review.rs`, `qa_attestation.rs`), `sw-cycle-persist/src/{epoch.rs,fs_dual_store.rs,slots.rs,domain_computer.rs,dto_v2/,ops/}`, `engine/cycle_persist/{mod.rs,git_rev_resolver.rs,frontmatter.rs}`, `engine/aut354_oracles.rs`, y `engine/diff_seal.rs` (solo lectura).

**Puntos que Dedalo debe cerrar en `spec.md` y `plan.md`:**
1. Firma y ubicación del helper compartido en `sw-cycle-persist` conservando la variante tipada `CycleArtifactStoreError` (para evitar degradación a `String` como en `epoch_io.rs`).
2. Matriz exacta de `friction_id` por gate y por variante de error (`MixedSchemaVersion`, `PairIncomplete`, `DerivedMismatch`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch`).
3. Estimación explícita de delta LOC sobre `execute-process` (presupuesto P7 `<= 109_000`) y distribución de código hacia `sw-cycle-persist` y `tests/aut371_epoch_gates.rs`.
4. Detalle de `L-SEAL` con `verify_cycle_diff_seal` (`RepoGitRevResolver::for_persist`) y nota de transferencia a PBI-4d sobre la exclusión de `validacion.json` en `diff_seal.rs`.
5. Plan completo de compilación, sellado (`release` + `debug`), blast radius de los 4 binarios `KA-TOR-01`, comandos filtrados de `sddia-qa run-cargo-test` (sin `--lib` sin filtro y con volcado a `/tmp/*.log` + `rc=$?`) y verificación de Barrera P7 para Tekton.

---

## Fuera de alcance

- `diff_seal.rs` v2, DCC, `accept-pr` y CI (`PBI-4d`).
- Suite E2E completa v1/v2 (`PBI-4e`).
- Retirada de scraping v1 (`PBI-5`).
- Escritores v2 de agentes (`plan`, `execution`), cambios de esquema DTO v2, migración de expedientes históricos.
- Cambios en `SddIA/sddia-core/`, `SddIA/sddia-io/`, nuevos handlers o dependencias en `execute-process/Cargo.toml`.
- Semillas Kaizen bajo `docs/todos/`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter canónico).
- Git exclusivamente vía `skill:git-manager`.
- KM solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- Aduana MCP `sddia-workspace-server` exclusiva para artefactos del piloto.
