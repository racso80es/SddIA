---
feature_name: aut-372-diff-seal-v2
created: "2027-01-01"
updated: "2027-01-01"
process: feature
purpose: "Estabilización Mayeuta de AUT-372 (PBI-4d): sellado criptográfico diff_seal v2, delivery_close, accept_pr y CI sddia-diff-digest"
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-372-diff-seal-v2
persist_ref: docs/features/aut-372-diff-seal-v2
pbi_ref: AUT-372
tracker_ref: AUT-372
refinement_execution_id: "2bb45f3d-f6a0-4187-ae85-6e4ffe8f84dc"
norm_ref: features-documentation-pattern
value_class: SEGURIDAD
effort_est: M
priority: high
mayeuta_verdict: ok
laudo: aut-372-diff-seal-v2-invert-exclusion-json-seal-orphan-anchors
open_decisions: 0
audit_source: .SddIA/audits/1970-01/9c8b5eb8-0dc5-46ba-b897-35ac4bd4bf6e/audit-report.json
audit_findings:
  - WZ-E3-01
  - WZ-E3-02
depends_on:
  - AUT-370
  - AUT-371
execution_id: "ba6cedb9-8c24-452f-8b42-421d74e25de1"
---
# Clarificación — aut-372-diff-seal-v2

Fase **Estabilización de Requisitos** del proceso `feature`. Parada posterior: diseño Dedalo (`spec.md`, `plan.md`; `stop_after: [design]`).

Semilla canónica: requisitos refinados de **AUT-372** (PBI-4d) en `item.refined.md` del EXEC `refine-item` `2bb45f3d-f6a0-4187-ae85-6e4ffe8f84dc` (verdict `refined`, `open_questions: []`). Provider Linear: no existe fichero de PBI bajo `docs/todos/`; el canal único pedido (`AUT-372`) se resolvió leyendo ese refinamiento (el jsonl de tracker-outbound para `AUT-372` solo registra operaciones, no el cuerpo). Hallazgos de origen: `WZ-E3-01` y `WZ-E3-02` del acta `9c8b5eb8`.

Anclaje git (MCP `git_status` + `sddia-qa repo-baseline-status --json`): rama `feat/aut-372-diff-seal-v2`, `HEAD @ 2ada36a3`, `head_eq_main_eq_origin: true`, porcelain único `?? docs/features/aut-372-diff-seal-v2/`.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `aut-372-diff-seal-v2` |
| Rama | `feat/aut-372-diff-seal-v2` |
| `persist_ref` | `docs/features/aut-372-diff-seal-v2` (`PersistKind::Feature`) |
| Tracker | **AUT-372** (Linear), `project_slug: core` |
| `execution_id` | `ba6cedb9-8c24-452f-8b42-421d74e25de1` |
| Refine previo | `2bb45f3d-f6a0-4187-ae85-6e4ffe8f84dc` — DoR cerrado |
| Dependencias | **AUT-370** (PBI-4b, productores v2; `accept-pr` 2026-12-31) y **AUT-371** (PBI-4c, gates binarios; DCC `completed` 2027-01-01, `validacion.md` `global: APTO`) |
| Relación | Habilita **PBI-4e** (suite E2E v1/v2). AUT-371 dejó `diff_seal.rs` inmutable y trazó la asimetría de exclusión de `validacion.json` a este PBI |

**Peaje:** un `persist_ref`, un PR.

---

## D1 — Estado actual verificado (lectura directa de fuentes en `HEAD @ 2ada36a3`)

Las anclas de línea del PBI están locked sobre `baseline_sha: 02fe1e0f`. Tras AUT-370/371 el árbol avanzó; D1 cita el estado **actual**.

| Hecho | Evidencia |
|-------|-----------|
| `recompute_digest_excluding_validacion` excluye `{persist}/validacion.md` y `docs/**/validacion.md`; **no** excluye `validacion.json` | `diff_seal.rs` L698-L722 |
| `read_seal_from_validacion_at` / `validacion_requires_ci_seal_check_at` / `verify_diff_seal_at_head` leen **solo** frontmatter YAML de `validacion.md` en `HEAD`. Si `load_frontmatter_at` falla (narrativa v2 sin YAML) el check CI devuelve `Ok(false)` y `verify_diff_seal_ci` **omite** el persist (`skipped`) | `diff_seal.rs` L109-L186, L188-L248, L437-L445 |
| `list_persist_refs_with_validacion` solo reconoce `validacion.md` en `git ls-tree` | `diff_seal.rs` L333-L351 |
| `apply_diff_seal_to_validacion` parchea YAML de `validacion.md`; `reseal_validacion_for_branch` hace `git add` de ese `.md` y `git commit` directo | `diff_seal.rs` L586-L653, L676-L695 |
| DCC `capsule_diff_seal_validacion` llama `validacion_ready_for_seal` → `compute_diff_seal` → `apply_diff_seal_to_validacion` y commitea **solo** `{persist}/validacion.md` vía `skill_git_invoke` | `delivery_close.rs` L739-L854 |
| `validacion_ready_for_seal` exige existencia de `validacion.md` y `global == APTO` vía `read_cycle_validacion` (ya epoch-aware en lectura) | `diff_seal.rs` L655-L674 |
| `qa_attestation::worktree_violations_except_validacion` solo permite suciedad en `{persist}/validacion.md` | `qa_attestation.rs` L478-L506; DCC L645 |
| `sddia-qa verify-diff-digest` delega en `diff_seal::verify_diff_seal_ci`; `reseal-diff-validacion` delega en `reseal_validacion_for_branch` | `verify_diff_digest.rs`; `reseal_diff_validacion.rs` |
| Job CI `sddia-diff-digest` invoca `sddia-qa verify-diff-digest --json --head --target-branch` | `.github/workflows/sddia-index-qa.yml` job `sddia-diff-digest` |
| `RepoGitRevResolver::diff_digest` delega en el mismo `recompute_digest_excluding_validacion` | `cycle_persist/git_rev_resolver.rs` |
| AUT-371 ya verifica sello v2 en PPR/`qa_attestation` vía `verify_diff_seal_epoch_aware` → `verify_diff_seal_v2_strict` (`MissingSeal` si `diff_digest: None`). Esa ruta **sigue** el digest v1 (incluye `validacion.json` en el diff) | `cycle_persist/resolve.rs`; `ops/epoch_gates.rs` `verify_diff_seal_v2_strict`; spec AUT-371 §5.6 |
| `ValidacionPayloadV2` ya tiene `validated_*_sha: Option<GitSha40>` y `diff_digest: Option<String>`; AUT-370 permite `None` hasta este PBI | `dto_v2/validacion.rs` |
| `FsDualArtifactStore::patch_state` escribe solo `.json` y preserva `narrative_sha256`; `seal` exige `sealed.payload_sha256 == integrity.state_sha256` y **rechaza** reseal si ya hay `sealed` con digest distinto (`ya sellado con digest distinto`) | `fs_dual_store.rs` `patch_state` / `seal` |
| `reseal_validacion` (ops) y `reseal_forbidden_in_v2` fallan cerrado en época v2 (`reseal_validacion prohibido en época v2`) | `ops/reseal_validacion.rs`; `fs_dual_store.rs` |
| `presented_anchors_in_validacion` y `presented_event_id_from_validacion` leen solo frontmatter YAML de `validacion.md`. `orphan_merge_for_branch` usa proof `.SddIA/proofs/` como primario y esas anclas como fallback | `pr_cycle_proofs.rs` `presented_anchors_in_validacion`; `tracker_pbi_meta.rs` L112-L134; `accept_pr.rs` L135-L148 |
| `ArtifactProducer.execution_id` existe en el envelope v2; `ValidacionPayloadV2` no declara `pr_presented_event_id` / `correlation_id` (`deny_unknown_fields`) | `sddia-core/.../envelope.rs`; `dto_v2/validacion.rs` |
| `accept_pr` ya invoca `diff_seal::validate_for_accept_pr_merge` (L366), que a su vez usa `verify_diff_seal_at_head` (ruta YAML v1) | `accept_pr.rs` L366-L376; `diff_seal.rs` L498-L549 |
| Barrera P7: `aut354_ac3_p7_line_budget` verde en vivo (`<= 109_000`); AUT-371 cerró implementación en `106240 / 109000`. `sddia-qa verify-contracts-parity --json` → `ok: true`, 19 schemas | `run_check` MCP; `docs/features/aut-371-epoch-gates-v1-v2/implementation.md` |
| `sw-cycle-persist` ya es dependencia de `execute-process` y de `sddia-qa` | ambos `Cargo.toml` |

---

## D2 — Fisuras detectadas

| ID | Fisura | Efecto hoy sobre v2 | Resolución |
|----|--------|---------------------|------------|
| **F-01** | Digest excluye `validacion.md` e incluye `validacion.json` | El sello v2 vive en JSON (debe excluirse) y la narrativa `.md` queda fuera del digest (tamper de `validacion.md` no altera `diff_digest`) | **L-DIGEST** |
| **F-02** | CI/`verify_diff_seal_at_head` omiten el persist si `validacion.md` no tiene YAML | Expediente v2 APTO pasa `sddia-diff-digest` sin verificar sello | **L-CI** |
| **F-03** | `list_persist_refs_with_validacion` ignora `validacion.json` | Un `validacion.json` huérfano (`PairIncomplete`) no entra al barrido CI | **L-LIST** |
| **F-04** | DCC y reseal escriben/commitean solo `validacion.md` | En v2 mutarían la narrativa (`NarrativeIntegrityMismatch`) y no sellarían el payload | **L-SEAL-WRITE** |
| **F-05** | `seal()` rechaza un segundo sello con `state_sha256` distinto | Tras `patch_state` de los 4 campos, el envelope ya sellado no puede resealarse | **L-RESEAL** |
| **F-06** | `reseal_validacion` ops prohíbe v2 | Correcto como guarda; DCC/pre-push deben usar `patch_state`+`seal`, no esa op | **L-SEAL-WRITE** |
| **F-07** | Anclas `orphan_merge` solo YAML de `validacion.md` | v2 sin YAML → falso `orphan_merge` si el proof local expiró | **L-ANCHOR** |
| **F-08** | Gate worktree DCC solo exceptúa `validacion.md` | Tras sellar v2, `validacion.json` sucio abortaría el pre-PR | **L-WORKTREE** |
| **F-09** | `verify_diff_seal_v2_strict` (PPR/QA) recomputa digest con exclusión v1 | Tras invertir exclusión, PPR/QA/CI/DCC/accept-pr deben compartir el mismo algoritmo epoch-aware | **L-PARITY** |
| **F-10** | `accept_pr::validate_for_accept_pr_merge` usa verificación YAML | Fusión v2 sin sello JSON o con digest v1 | **L-ACCEPT** |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-EPOCH** | Digest, verificación, sello, reseal, listado CI y anclas `orphan_merge` determinan la época con `detect_epoch` / `inspect_gate_epoch` (`V1ReadOnly` / `V2Strict`). `MixedSchemaVersion` es fail-closed. En `V1ReadOnly` se preserva al 100 % el flujo histórico (exclusión de `validacion.md`, sello YAML, anclas YAML). |
| **L-DIGEST** | En `V2Strict`, `recompute_digest_excluding_validacion` (y por tanto `RepoGitRevResolver::diff_digest`) **excluye** `:(exclude)docs/**/validacion.json` (y el `validacion.json` del `persist_ref`) e **incluye** `validacion.md` en el diff. En `V1ReadOnly` se mantiene la exclusión actual de `validacion.md`. Dedalo fija el pathspec exacto multi-scope (hermanos v1 vs v2 en el mismo PR) sin reacoplar sellos. Tamper de `validacion.md` en v2 cambia el digest. |
| **L-INTEGRITY** | Toda verificación v2 de sello lee `validacion` con `ReadMode::Full` y exige `integrity.state_sha256`, `integrity.narrative_sha256`, `derived` coherente y, si existe `sealed`, convergencia estricta `sealed.payload_sha256 == integrity.state_sha256`. `PairIncomplete`, `DerivedMismatch`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch` y `MixedSchemaVersion` bloquean fail-closed. |
| **L-SEAL-WRITE** | En `V2Strict`, DCC (`capsule_diff_seal_validacion`) y `reseal_validacion_for_branch` escriben los cuatro campos (`validated_base_sha`, `validated_head_sha`, `validated_tree_sha`, `diff_digest`) en `ValidacionPayloadV2` mediante `FsDualArtifactStore::patch_state` y cierran con `seal`, **sin mutar** `validacion.md`. El commit de sello incluye `validacion.json` (DCC sigue usando `skill:git-manager`; el reseal pre-push conserva su contrato de commit vigente). `V1ReadOnly` sigue parcheando/commiteando `validacion.md`. |
| **L-RESEAL** | El reseal v2 debe poder actualizar un envelope ya sellado: `patch_state` cambia `state_sha256`, y `seal()` hoy rechaza `ya sellado con digest distinto`. Dedalo cierra el mecanismo (p. ej. helper de reseal en `sw-cycle-persist` que retire `sealed` y vuelva a sellar, o extensión acotada de `seal`) **sin** tocar `SddIA/sddia-core/`. Tras reseal, `sealed.payload_sha256 == integrity.state_sha256` y `narrative_sha256` permanece intacto. La op `reseal_validacion` sigue prohibida en v2. |
| **L-READY** | `validacion_ready_for_seal` en `V2Strict` exige par `validacion.{json,md}`, lectura `Full` y `global == apto` (`GlobalVerdictV2`); no exige frontmatter YAML. `V1ReadOnly` sin cambios. |
| **L-CI** | `verify_diff_seal_ci`, `verify_diff_seal_at_head` y `sddia-qa verify-diff-digest` bifurcan por época. En `V2Strict` un persist tocado con `validacion` presente **nunca** se omite por falta de YAML: `global: apto` o sello presente exige verificación; sello ausente, digest divergente, tamper de `validacion.md` o mezcla de épocas → rojo. El job `sddia-diff-digest` puede conservar la invocación actual si el binario ya es epoch-aware; Dedalo confirma si el YAML del workflow necesita ajuste. |
| **L-LIST** | El barrido CI/`accept-pr` reconoce un persist v2 por `validacion.md` **o** `validacion.json`. `validacion.json` sin par entra al alcance y falla `PairIncomplete` (no se silencia como skip). Fixtures `fixture-lab-*` conservan el skip vigente. |
| **L-ACCEPT** | `validate_for_accept_pr_merge` usa la verificación epoch-aware (**L-PARITY**). En `V2Strict` no degrada a la ruta YAML. |
| **L-PARITY** | PPR y `qa_attestation` (ya en `verify_diff_seal_epoch_aware`) recomputan el digest con **L-DIGEST**. Un solo algoritmo SHA-256 epoch-aware para DCC, reseal, CI, accept-pr, PPR y atestación. |
| **L-ANCHOR** | `.SddIA/proofs/` (`pr-presented`) sigue siendo la fuente primaria de `orphan_merge`. Si el proof falta, el fallback v2 lee el sobre `validacion.json` en `Full`: `producer.execution_id` no vacío y/o `payload.diff_digest` presente cuentan como ancla; no se exige YAML en `validacion.md` ni se añaden campos al DTO (`deny_unknown_fields`). `V1ReadOnly` conserva las claves YAML actuales (`pr_presented_event_id`, `pr_url`, `diff_digest`, `audit_event_reference`, `correlation_id`). |
| **L-WORKTREE** | En `V2Strict`, `worktree_violations_except_validacion` (gate pre-PR DCC) permite suciedad en `{persist}/validacion.json` además de, o en lugar de, `validacion.md` según el artefacto que el sello v2 deje dirty. Cualquier otra ruta sucia sigue bloqueando. |
| **L-P7** | Barrera P7: `0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/`, `0` handlers nuevos en `execute-process/src/engine/handlers/`, `0` dependencias nuevas en `execute-process/Cargo.toml` ni `sw-cycle-persist/Cargo.toml`. Helpers de sello/reseal v2 pueden residir en `sw-cycle-persist` (ya dependencia). Techo `109_000` LOC; Dedalo mide el `HEAD` actual y presupuesta delta en `spec.md`/`plan.md`. AUT-371 reportó `106240 / 109000`; el oráculo P7 pasó en vivo en esta fase sin imprimir el total. |
| **L-GIT** | Git de producto vía `skill:git-manager`. Esta fase Mayeuta no muta git. No invocar la cápsula `git-manager` como tool del agente. |
| **L-LAB** | `SDDIA_LAB_SKIP_DIFF_SEAL` y skips de laboratorio vigentes conservan su semántica. |
| **L-TEST** | Suite de integración `SddIA/engine/execute-process/tests/aut372_diff_seal_v2.rs` (fuera de P7 `walkdir_rs`) cubriendo AC-1..AC-4, `V1ReadOnly`, `V2Strict` sellado, tamper de `validacion.md`, `MixedSchemaVersion`, `PairIncomplete`, reseal v2, DCC commit de `validacion.json`, anclas `orphan_merge` v2 sin YAML, y regresión CI v1. `--lib` de `execute-process` **siempre filtrado** (no `--lib` sin filtro). `sddia-qa --lib` en alcance. Prohibido encadenar tests a pipes sin `set -o pipefail`. |
| **L-BUILD** | Blast radius `KA-TOR-01`: recompilar en `release+debug` (`CARGO_TARGET_DIR=SddIA/target`, sin `--workspace`) al menos `sw-cycle-persist-capsule`, `execute-process`, `sddia-qa`, `sddia-artifacts`, y sellar ambos perfiles. Invariante `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| **L-SCOPE** | Fuera: suite E2E completa v1/v2 (PBI-4e); retirada de scraping v1 (PBI-5); escritores v2 de agentes `plan`/`execution`; cambio de esquema DTO v2; migración de históricos; opt-in de génesis (sigue default v1 hasta PBI-4e si aplica); semillas Kaizen en `docs/todos/`. |
| **L-TRACKER** | Canal AUT-372; sin fichero nuevo en `docs/todos/`. KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo. |

---

## D4 — Criterios de aceptación y oráculos de cierre

| ID | Criterio |
|----|----------|
| **AC-1** | En `V2Strict`, `recompute_digest_excluding_validacion` excluye `docs/**/validacion.json` e incluye `validacion.md`; cualquier tamper sobre `validacion.md` o `MixedSchemaVersion` falla cerrado en `verify_diff_seal_at_head` y `sddia-qa verify-diff-digest`. |
| **AC-2** | `reseal_validacion_for_branch` y `delivery_close` sellan `validacion.json` mediante `FsDualArtifactStore::patch_state` + `seal` verificando convergencia `sealed.payload_sha256 == integrity.state_sha256` e integridad de `narrative_sha256`. |
| **AC-3** | `accept_pr` y `tracker_pbi_meta` resuelven anclas `orphan_merge` en expedientes v2 sin frontmatter YAML en `validacion.md` (sin falsos `orphan_merge`), manteniendo `.SddIA/proofs/` como fuente primaria. |
| **AC-4** | `.github/workflows/sddia-index-qa.yml` y `sddia-qa verify-diff-digest` pasan en repositorios/ramas v1 y v2 y fallan ante tamper de `validacion.md` o mezcla de épocas. |

**Oráculos de cierre verificables:**
1. Vacunas `--lib` filtradas de `execute-process` y `sddia-qa`, más `tests/aut372_diff_seal_v2.rs`, vía `sddia-qa run-cargo-test` en verde (volcado a `/tmp/*.log`, nunca `--lib` de `execute-process` sin filtro).
2. `sddia-qa verify-contracts-parity --json` en verde.
3. `KA-TOR-01`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
4. Barrera P7: `0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/`, `0` handlers/deps nuevas, `aut354_ac3_p7_line_budget` (`<= 109_000`) en verde.

---

## D5 — Preguntas abiertas, riesgos y limitaciones de evidencia

Sin preguntas bloqueantes (`open_decisions: 0`). Dedalo cierra en diseño: pathspec multi-scope v1/v2; mecanismo de reseal frente a `seal()` ya convergido; si el workflow CI requiere cambio de YAML; matriz de `friction_id`; y delta LOC P7.

| Riesgo | Mitigación / Nota |
|--------|-------------------|
| Opt-in v2 sigue default V1 | Los productores AUT-370 no emiten v2 por defecto; la cobertura de este PBI es fixtures `--lib`/integración, no un ciclo E2E v2 (PBI-4e). |
| `diff_digest: None` post AUT-370 | Hasta sellar v2, PPR/QA ya bloquean `MissingSeal`. Este PBI debe **escribir** el sello, no solo verificarlo. |
| Reseal vs `seal()` inmutable | **L-RESEAL** es obligatorio para AC-2; no relajar la convergencia `payload_sha256 == state_sha256`. |
| Presupuesto P7 | Medir en diseño; alojar dominio en `sw-cycle-persist` / `tests/`. |
| Ancla `producer.execution_id` | No es el `event_id` de Presented; el proof sigue primario. Dedalo documenta el predicado exacto del fallback. |

**Limitaciones de evidencia en fase Mayeuta:** no se ejecutó `verify-diff-digest` ni la suite de sello (fuera de estabilización). D1 está contrastado por lectura de fuentes vía MCP; P7 y parity se comprobaron en vivo (`aut354_ac3_p7_line_budget` ok; `verify-contracts-parity` ok). El total LOC P7 no lo imprime el oráculo.

---

## D6 — Handoff a Dedalo

**Entradas:** este `clarify.md`, `objectives.md`, `item.refined.md` (AUT-372), acta `9c8b5eb8` (`WZ-E3-01`, `WZ-E3-02`), `diff_seal.rs`, `delivery_close.rs` L739-L854, `accept_pr.rs` L135-L148 y L366-L376, `tracker_pbi_meta.rs`, `pr_cycle_proofs.rs`, `qa_attestation.rs` (`worktree_violations_except_validacion`, `try_write_from_ppr`), `cycle_persist/{resolve.rs,git_rev_resolver.rs}`, `sw-cycle-persist` (`fs_dual_store.rs`, `ops/{verify_diff_seal,reseal_validacion,epoch_gates}.rs`, `dto_v2/validacion.rs`), `sddia-qa` (`verify_diff_digest.rs`, `reseal_diff_validacion.rs`), `.github/workflows/sddia-index-qa.yml`, custodia AUT-370/371.

**Puntos que Dedalo debe cerrar en `spec.md` y `plan.md`:**
1. Pathspec epoch-aware de **L-DIGEST** (incluye multi-scope AUT-40).
2. Mecanismo **L-RESEAL** compatible con `seal()` actual y P7 (sin `sddia-core`).
3. Predicado exacto de **L-ANCHOR** sobre envelope v2.
4. Si `sddia-index-qa.yml` cambia o solo el binario.
5. Delta LOC P7, blast radius de 4 binarios, comandos filtrados de `sddia-qa run-cargo-test` y plan de fixtures v1/v2.

---

## Fuera de alcance

- Suite E2E completa v1/v2 (`PBI-4e`).
- Retirada de scraping v1 (`PBI-5`).
- Escritores v2 de agentes (`plan`, `execution`), cambios de esquema DTO v2, migración de expedientes históricos.
- Cambios en `SddIA/sddia-core/`, `SddIA/sddia-io/`, nuevos handlers o dependencias en `Cargo.toml`.
- Semillas Kaizen bajo `docs/todos/`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter canónico).
- Git exclusivamente vía `skill:git-manager`.
- KM solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- Aduana MCP `sddia-workspace-server` exclusiva para artefactos del piloto.
