---
feature_name: aut-372-diff-seal-v2
created: "2027-01-01"
updated: "2027-01-01"
process: feature
phase: Diseño de Blueprint
agent: dedalo
branch_name: feat/aut-372-diff-seal-v2
persist_ref: docs/features/aut-372-diff-seal-v2
pbi_ref: AUT-372
tracker_ref: AUT-372
norm_ref: features-documentation-pattern
depends_on:
  - AUT-370
  - AUT-371
status: ready_for_execution
dedalo_verdict: ok
execution_id: "ba6cedb9-8c24-452f-8b42-421d74e25de1"
base: "2ada36a3"
scope: "PBI-4d sellado criptográfico diff_seal v2, DCC, accept_pr y CI sddia-diff-digest"
---
# Spec — AUT-372 (PBI-4d): sellado criptográfico `diff_seal` v2, `delivery_close`, `accept_pr` y CI `sddia-diff-digest`

Entradas: `objectives.md`, `clarify.md` (D0–D6, AC-1…AC-4), semilla refinada `AUT-372` (`refine-item` `2bb45f3d-f6a0-4187-ae85-6e4ffe8f84dc`, hallazgos `WZ-E3-01` y `WZ-E3-02`, acta `9c8b5eb8`).
Abreviaturas de ruta:
- `EP = SddIA/engine/execute-process/src/engine`
- `SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src`

Línea base verificada en diseño: rama `feat/aut-372-diff-seal-v2`, `HEAD @ 2ada36a3`, `head_eq_main_eq_origin: true`. Oráculo `aut354_ac3_p7_line_budget` verde. `sddia-qa verify-contracts-parity --json` → `ok: true`, 19 schemas. AUT-371 cerró implementación en `106240 / 109000`.

---

## 1. Evidencia verificada (Filtro A)

| Hecho verificado | Impacto de diseño | Fuente |
|---|---|---|
| `recompute_digest_excluding_validacion` excluye `{persist}/validacion.md` y `docs/**/validacion.md`; **no** excluye `validacion.json` | En `V2Strict` hay que invertir la exclusión: el sello vive en JSON y la narrativa `.md` debe entrar al digest | `EP/diff_seal.rs` `recompute_digest_excluding_validacion` |
| Git trata un path que coincide con `:(exclude)` como excluido aunque otro pathspec lo nombre; **no** hay re-include | El pathspec v2 **no** puede usar `:(exclude)docs/**/validacion.md` si debe incluir `{persist}/validacion.md`. Dedalo enumera exclusiones de `validacion.md` ajenas | git pathspec; AC-1 |
| `read_seal_from_validacion_at` / `validacion_requires_ci_seal_check_at` / `verify_diff_seal_at_head` leen solo YAML de `validacion.md` en `HEAD`. Si `load_frontmatter_at` falla, CI devuelve `Ok(false)` y `verify_diff_seal_ci` omite el persist | En `V2Strict` un persist tocado con `validacion` presente **nunca** se omite por falta de YAML | `EP/diff_seal.rs` L109-L248, L437-L445 |
| `list_persist_refs_with_validacion` solo reconoce `validacion.md` en `git ls-tree` | El barrido CI/`accept-pr` debe reconocer `validacion.md` **o** `validacion.json` | `EP/diff_seal.rs` L333-L351 |
| DCC `capsule_diff_seal_validacion` llama `validacion_ready_for_seal` → `compute_diff_seal` → `apply_diff_seal_to_validacion` y commitea solo `{persist}/validacion.md` vía `skill_git_invoke` | En v2 hay que sellar `validacion.json` con `patch_state`+`seal` y commitear ese JSON, sin mutar `.md` | `EP/delivery_close.rs` L739-L854 |
| `validacion_ready_for_seal` exige `validacion.md` y `global == APTO` vía `read_cycle_validacion` (lectura ya epoch-aware) | En v2 exigir par `{json,md}`, `ReadMode::Full` y `global == apto`; no exigir YAML | `EP/diff_seal.rs` L655-L674; `SWCP/ops/read_validacion.rs` |
| `FsDualArtifactStore::patch_state` escribe solo `.json`, preserva `narrative_sha256` y **conserva** el bloque `sealed` previo. `seal()` es idempotente si `payload_sha256 == state_sha256` y rechaza `ya sellado con digest distinto` | Tras `patch_state` de los 4 campos, un envelope ya sellado no puede resealarse con `seal()` directo. Hace falta helper que retire `sealed` y vuelva a sellar | `SWCP/fs_dual_store.rs` `patch_state` / `seal` |
| `reseal_validacion` (ops) y `reseal_forbidden_in_v2` fallan cerrado en época v2 | DCC/pre-push usan el helper nuevo; la op `reseal_validacion` sigue prohibida en v2 | `SWCP/ops/reseal_validacion.rs`; `SWCP/fs_dual_store.rs` |
| `RepoGitRevResolver::diff_digest` delega en `recompute_digest_excluding_validacion`. `verify_diff_seal_epoch_aware` ya bifurca PPR/QA hacia `verify_diff_seal_v2_strict`, que recomputa digest vía ese resolver | Un solo algoritmo epoch-aware en `recompute_digest_*` alinea DCC, reseal, CI, accept-pr, PPR y atestación (**L-PARITY**) | `EP/cycle_persist/git_rev_resolver.rs`; `EP/cycle_persist/resolve.rs` |
| `presented_anchors_in_validacion` y `presented_event_id_from_validacion` leen solo YAML. `orphan_merge_for_branch` usa proof `.SddIA/proofs/` como primario | Fallback v2 sobre envelope `Full`: `producer.execution_id` no vacío y/o `payload.diff_digest` presente. `producer.execution_id` **no** es `event_id` de Presented | `EP/pr_cycle_proofs.rs`; `EP/tracker_pbi_meta.rs`; `EP/accept_pr.rs` L135-L148 |
| `ValidacionPayloadV2` declara `deny_unknown_fields` y no tiene `pr_presented_event_id` / `correlation_id`. `ArtifactProducer.execution_id` sí existe en el sobre | El fallback v2 no añade campos al DTO | `SWCP/dto_v2/validacion.rs`; `sddia-core/.../envelope.rs` |
| `accept_pr` invoca `diff_seal::validate_for_accept_pr_merge`, que usa `verify_diff_seal_at_head` (ruta YAML) | En v2 el gate de fusión debe usar verificación epoch-aware, sin degradar a YAML | `EP/accept_pr.rs` L366-L376 |
| `worktree_violations_except_validacion` solo permite suciedad en `{persist}/validacion.md` | Tras sellar v2, `validacion.json` sucio abortaría el pre-PR | `EP/qa_attestation.rs` L478-L506; DCC L645 |
| Job CI `sddia-diff-digest` invoca `sddia-qa verify-diff-digest --json --head --target-branch`. El binario delega en `verify_diff_seal_ci` | Si el binario es epoch-aware, el YAML del workflow **no** cambia | `.github/workflows/sddia-index-qa.yml`; `SddIA/tools/sddia-qa/src/verify_diff_digest.rs` |
| `sw-cycle-persist` ya es dependencia de `execute-process` y de `sddia-qa`. `DualArtifactStore` vive en `sddia-core` | Helper de sello/reseal v2 en `SWCP`; `0` cambios en `sddia-core/`; `0` deps nuevas | ambos `Cargo.toml` |
| `detect_epoch` devuelve `MixedSchemaVersion` si hay `.json` con `schema_version != "2.0.0"` o `.json` junto a `.md` huérfano; `V2Strict` si hay algún `.json`; `V1ReadOnly` si solo `.md` | Digest, listado, sello, CI y anclas bifurcan por época; mezcla = fail-closed | `SWCP/epoch.rs` |

---

## 2. Decisiones de diseño vinculantes (trazadas a `clarify.md` D3)

| ID | Regla normativa |
|---|---|
| **DD-EPOCH** (`L-EPOCH`) | Digest, verificación, sello, reseal, listado CI y anclas `orphan_merge` determinan la época con `detect_epoch` / `inspect_gate_epoch`. `MixedSchemaVersion` es fail-closed. En `V1ReadOnly` se preserva al 100 % el pathspec, el sello YAML, las anclas YAML y el commit de `validacion.md`. |
| **DD-DIGEST** (`L-DIGEST`) | Pathspec exacto en §3. En `V2Strict` el digest **excluye** todo `validacion.json` bajo raíces de ciclo e **incluye** `{persist}/validacion.md`. Tamper de esa narrativa cambia el digest. |
| **DD-INTEGRITY** (`L-INTEGRITY`) | Toda verificación v2 lee `validacion` con `ReadMode::Full` y exige `integrity.state_sha256`, `integrity.narrative_sha256`, `derived` coherente y, si existe `sealed`, convergencia estricta `sealed.payload_sha256 == integrity.state_sha256`. `PairIncomplete`, `DerivedMismatch`, `StateIntegrityMismatch`, `NarrativeIntegrityMismatch` y `MixedSchemaVersion` bloquean fail-closed. |
| **DD-SEAL-WRITE** (`L-SEAL-WRITE`) | En `V2Strict`, DCC y `reseal_validacion_for_branch` escriben los cuatro campos en `ValidacionPayloadV2` mediante `patch_state` + helper de sello/reseal, **sin mutar** `validacion.md`. El commit de sello incluye `validacion.json`. DCC sigue usando `skill:git-manager`. El reseal pre-push conserva su contrato de `git add`/`git commit` vigente, cambiando el path a `.json`. `V1ReadOnly` sigue parcheando/commiteando `validacion.md`. |
| **DD-RESEAL** (`L-RESEAL`) | Helper `seal_or_reseal_validacion_v2` en `SWCP` (§4): `patch_state` → si `sealed` existe y no converge, retirar `sealed` reescribiendo solo el JSON → `seal()`. No se modifica el trait `DualArtifactStore` ni `sddia-core`. Tras reseal, `sealed.payload_sha256 == integrity.state_sha256` y `narrative_sha256` permanece intacto. La op `reseal_validacion` sigue prohibida en v2. |
| **DD-READY** (`L-READY`) | `validacion_ready_for_seal` en `V2Strict` exige par `validacion.{json,md}`, lectura `Full` y `global == apto`. No exige frontmatter YAML. `V1ReadOnly` sin cambios. |
| **DD-CI** (`L-CI`) | `verify_diff_seal_ci`, `verify_diff_seal_at_head` y `sddia-qa verify-diff-digest` bifurcan por época. En `V2Strict` un persist tocado con `validacion` presente nunca se omite por falta de YAML. El job `sddia-diff-digest` **conserva** la invocación actual: `0` cambios en `.github/workflows/sddia-index-qa.yml`. |
| **DD-LIST** (`L-LIST`) | El barrido CI/`accept-pr` reconoce un persist v2 por `validacion.md` **o** `validacion.json`. `validacion.json` sin par entra al alcance y falla `PairIncomplete`. Fixtures `fixture-lab-*` conservan el skip vigente. |
| **DD-ACCEPT** (`L-ACCEPT`) | `validate_for_accept_pr_merge` usa verificación epoch-aware. En `V2Strict` no degrada a la ruta YAML. |
| **DD-PARITY** (`L-PARITY`) | PPR y `qa_attestation` (ya en `verify_diff_seal_epoch_aware`) recomputan el digest con **DD-DIGEST** porque `RepoGitRevResolver::diff_digest` delega en `recompute_digest_excluding_validacion`. Un solo algoritmo SHA-256 epoch-aware. |
| **DD-ANCHOR** (`L-ANCHOR`) | Predicado exacto en §5. Proof `.SddIA/proofs/` sigue primario. Fallback v2 no exige YAML ni campos nuevos en el DTO. |
| **DD-WORKTREE** (`L-WORKTREE`) | En `V2Strict`, `worktree_violations_except_validacion` permite suciedad en `{persist}/validacion.json` **y** en `{persist}/validacion.md`. Cualquier otra ruta sucia sigue bloqueando. En `V1ReadOnly` solo se exceptúa `validacion.md`. |
| **DD-P7** (`L-P7`) | `0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/`, `0` handlers nuevos, `0` deps nuevas. Helpers en `SWCP`. Techo `109_000` LOC. Presupuesto en §8. |
| **DD-LAB** (`L-LAB`) | `SDDIA_LAB_SKIP_DIFF_SEAL`, `SDDIA_LAB_SKIP_DIFF_SEAL_ACCEPT` y skips de laboratorio vigentes conservan su semántica. |
| **DD-GIT** (`L-GIT`) | Git de producto vía `skill:git-manager`. Esta fase Dedalo no muta git de producto. |

---

## 3. Pathspec epoch-aware de digest (D6.1 / L-DIGEST / AUT-40 multi-scope)

`recompute_digest_excluding_validacion(repo, base, head, persist_ref)` pasa a ser epoch-aware. Sigue usando `git -c diff.renames=false diff {base}..{head} -- . <exclusiones>` y SHA-256 del texto del diff con prefijo `sha256:`.

Detección de época: `PersistRef::parse_existing` + `detect_epoch(&RepoArtifactFs::new(repo), &pref)`.
- `Err(MixedSchemaVersion)` → `Err` fail-closed (el digest no se calcula).
- Parse fallido → pathspec `V1ReadOnly` histórico (compatibilidad de callers que pasan persist no canónico).
- `V1ReadOnly` → pathspec histórico **byte-idéntico**:
  ```
  :(exclude){persist}/validacion.md
  :(exclude)docs/**/validacion.md
  ```
- `V2Strict` → pathspec:
  ```
  :(exclude){persist}/validacion.json
  :(exclude)docs/features/**/validacion.json
  :(exclude)docs/fixes/**/validacion.json
  :(exclude)docs/refactor/**/validacion.json
  :(exclude)docs/refactors/**/validacion.json
  ```
  más, para cada ruta `Q/validacion.md` listada por `git ls-tree -r --name-only {head}` bajo `cycle_persist::persist_kind_roots()` cuyo directorio padre **no** es `{persist}`:
  ```
  :(exclude){Q}/validacion.md
  ```
  `{persist}/validacion.md` **no** se excluye: entra al diff. Tamper de esa narrativa cambia el digest.

**Por qué no** `:(exclude)docs/**/validacion.md` en v2: git no re-incluye un path ya excluido; AC-1 exige incluir `validacion.md`.

**Por qué** enumerar `validacion.md` ajenos: un hermano v1 sella mutando su `validacion.md`. Si ese `.md` entrara al digest del persist v2, los sellos se reacoplarían (regresión AUT-40). Los `validacion.json` ajenos se excluyen en bloque porque en v2 el sello vive ahí.

**Residual aceptado:** un persist `V1ReadOnly` conserva el pathspec histórico, que **incluye** `validacion.json` ajenos. En repos solo-v1 no hay `.json` de ciclo y el digest no cambia. El acoplamiento mixto v1←sello-v2 queda fuera de este PBI (opt-in v2 sigue default V1 hasta PBI-4e).

`RepoGitRevResolver::diff_digest` no cambia de firma: al delegar en la función epoch-aware, PPR/QA heredan **L-PARITY**.

---

## 4. Mecanismo L-RESEAL (D6.2)

Ubicación: **`SWCP/ops/seal_validacion_v2.rs`**, exportado en `SWCP/ops/mod.rs` y reexportado en `EP/cycle_persist/mod.rs`. Cero dependencias nuevas. Cero cambios en `SddIA/sddia-core/`.

Además, en `SWCP/fs_dual_store.rs`, función pública acotada (no forma parte del trait):

```rust
/// Retira `sealed` del envelope v2 reescribiendo solo `{slot}.json`.
/// No muta `{slot}.md` ni `integrity.narrative_sha256`.
/// No-op si `sealed` ya es `None`.
pub fn clear_sealed_block(
    fs: &dyn ArtifactFsPort,
    locator: &DualLocator,
) -> Result<(), CycleArtifactStoreError>;
```

Contrato del helper:

```rust
pub struct ValidacionSealV2 {
    pub validated_base_sha: GitSha40,
    pub validated_head_sha: GitSha40,
    pub validated_tree_sha: GitSha40,
    pub diff_digest: String,
}

/// 1. `inspect_gate_epoch` + `require_objectives` + `validacion` presente.
/// 2. Exige `global == Apto` y lectura `Full` ya hecha por inspect.
/// 3. Si los 4 campos del payload ya coinciden con `seal` **y**
///    `sealed.payload_sha256 == integrity.state_sha256` → Ok (Unchanged).
/// 4. `patch_state` con payload clonado y los 4 campos actualizados;
///    `producer` se preserva del envelope leído (no se inventa productor).
/// 5. Si tras el patch existe `sealed` y `payload_sha256 != state_sha256`,
///    `clear_sealed_block`.
/// 6. `seal` con `sealer` y `sealed_at` aportados por el caller.
/// 7. Relee `Full` y exige convergencia + `narrative_sha256` intacto
///    respecto al valor previo al patch.
/// 8. Nunca escribe `validacion.md`.
pub fn seal_or_reseal_validacion_v2(
    fs: &dyn ArtifactFsPort,
    persist: &PersistRef,
    seal: &ValidacionSealV2,
    sealer: &str,
    sealed_at: Rfc3339Timestamp,
) -> Result<ValidacionPayloadV2, V2SlotError>;
```

`seal()` del trait **no** se relaja: sigue rechazando un segundo sello con digest distinto. El helper es el único camino de reseal v2. `reseal_validacion` ops permanece prohibido en v2.

Callers:
- DCC `capsule_diff_seal_validacion`: `sealer = "delivery-close"`.
- `reseal_validacion_for_branch`: `sealer = "reseal-pre-push"`.

`chrono` ya está en `execute-process`; `SWCP` recibe `Rfc3339Timestamp` desde `sddia-core` (el caller construye el timestamp).

---

## 5. Predicado exacto de L-ANCHOR (D6.3)

`.SddIA/proofs/` (`pr-presented` por `branch`) sigue siendo la fuente primaria de `orphan_merge_for_branch`. Si el proof existe → `orphan_merge = false`.

Si el proof falta y hay `persist_ref`:

```text
presented_anchors_in_validacion(repo, persist_ref) =
  match detect_epoch / inspect:
    Err(_)                         -> false   # fail-closed: no hay ancla válida
    V1ReadOnly                     -> alguna de las claves YAML actuales no vacía:
                                      pr_presented_event_id | pr_url | diff_digest
                                      | audit_event_reference | correlation_id
    V2Strict                       -> Full(validacion.json) Ok AND (
                                      producer.execution_id.trim() no vacío
                                      OR payload.diff_digest es Some(s) con s.trim() no vacío
                                    )
```

Notas vinculantes:
- `producer.execution_id` **no** se interpreta como `event_id` de `PullRequest_Presented`.
- `presented_event_id_from_validacion` en `V2Strict` devuelve `None`. El `event_id` de Presented sigue saliendo del proof (`presented_event_id_for_branch`). Así el emit `PullRequest_Resealed` no atribuye un execution_id de productor como Presented.
- `presented_id_for_reseal` conserva `proof.or_else(presented_event_id_from_validacion)`: en v2 sin proof, el emit se omite (`resealed_event_skipped_presented_absent`), igual que AUT-178.
- No se añaden campos al DTO (`deny_unknown_fields`).
- `V1ReadOnly` conserva las claves YAML actuales.

---

## 6. Diseño detallado por superficie

### 6.1 `EP/diff_seal.rs`

1. **`recompute_digest_excluding_validacion`**: pathspec de §3.
2. **`list_persist_refs_with_validacion`**: `git ls-tree` acepta sufijo `/validacion.md` **o** `/validacion.json`; deriva el `persist_ref` recortando cualquiera de los dos; `sort` + `dedup`.
3. **`read_seal_from_validacion_at`**: si época v2 (worktree; CI hace checkout de `head`), proyectar los 4 campos desde `read_cycle_validacion` / payload v2. Si `diff_digest` es `None` y los SHA son `None` → `Ok(None)`. `V1ReadOnly` intacto.
4. **`validacion_requires_ci_seal_check_at`**:
   - `V2Strict`: `inspect_gate_epoch`. `Err` → `Err` (CI lo registra en `errors`, no en `skipped`). Si `validacion` ausente → `Ok(false)`. Si `global == apto` **o** sello presente (`diff_digest` Some) → `Ok(true)`. En otro caso `Ok(false)`.
   - `V1ReadOnly`: flujo YAML actual, incluido `Ok(false)` si no hay frontmatter.
5. **`verify_diff_seal_at_head`**:
   - `V2Strict`: no retorna `Ok(())` por falta de YAML. Exige sello completo (4 campos). Recomputa digest epoch-aware. Comprueba base, ancestro de `validated_head_sha` y `validated_tree_sha` con la misma semántica que v1. Además exige integridad `Full` y convergencia `sealed` si el bloque existe. Tamper de `validacion.md` → `NarrativeIntegrityMismatch` o digest divergente → `Err`.
   - `V1ReadOnly`: flujo actual.
6. **`verify_diff_seal_ci`**: usa el listado **L-LIST**. Scope JSON: `"persist_ref tocados en merge-base..head con validacion.md o validacion.json"`. `PairIncomplete` / `MixedSchemaVersion` → `errors`, nunca `skipped`. Fixtures `fixture-lab-*` siguen en `skipped`.
7. **`validacion_ready_for_seal`**: **L-READY**.
8. **`apply_diff_seal_to_validacion`**: permanece v1. En v2 los callers **no** la invocan.
9. **`reseal_validacion_for_branch`**: bifurca por época. v2: ready → compute → helper §4 → `git add {persist}/validacion.json` → commit con el mismo mensaje vigente. `SDDIA_RESEAL_NO_COMMIT` intacto. v1: flujo actual sobre `.md`.
10. **`validate_for_accept_pr_merge`**: listado **L-LIST**; por cada persist, `cycle_persist::verify_diff_seal_epoch_aware` (o bifurcación equivalente) en lugar de solo `verify_diff_seal_at_head` YAML. Lab skip intacto. Tras sello coherente, `apto_coherence` y `parental_close_gate` ya epoch-aware (AUT-371).

### 6.2 `EP/delivery_close.rs`

`capsule_diff_seal_validacion`:
- Lab skip intacto.
- `validacion_ready_for_seal` epoch-aware.
- Tras coherencia y parental: `compute_diff_seal` (digest ya epoch-aware).
- `V2Strict`: `seal_or_reseal_validacion_v2`; `skill_git_invoke("commit", files: ["{persist}/validacion.json"])`. Mensaje de commit vigente.
- `V1ReadOnly`: `apply_diff_seal_to_validacion` + commit de `validacion.md`.
- Tras commit, void de atestación AUT-143 intacto.

### 6.3 `EP/qa_attestation.rs`

`worktree_violations_except_validacion`: resolver época del `persist_ref`. v2: paths permitidos `{persist}/validacion.json` y `{persist}/validacion.md`. v1: solo `validacion.md`. El gate pre-PR DCC (L645) no cambia de firma.

### 6.4 `EP/accept_pr.rs`, `tracker_pbi_meta.rs`, `pr_cycle_proofs.rs`

- `orphan_merge_for_branch` no cambia de control: proof primario, luego `presented_anchors_in_validacion`.
- `presented_anchors_in_validacion` implementa el predicado de §5.
- `presented_event_id_from_validacion` / `presented_anchors_in_validacion` delegan o duplican mínimo el predicado epoch-aware; una sola función de ancla v2 en `pr_cycle_proofs`.
- Gate de fusión: **L-ACCEPT** vía `validate_for_accept_pr_merge`.

### 6.5 `sddia-qa` y workflow

- `verify_diff_digest.rs` y `reseal_diff_validacion.rs` **no** cambian de CLI: delegan en `diff_seal`, que ya es epoch-aware.
- `.github/workflows/sddia-index-qa.yml` job `sddia-diff-digest`: **0** cambios. El binario `native-debug` del PR incorpora el comportamiento nuevo al recompilar `native-build`.

### 6.6 `EP/cycle_persist/{mod.rs,resolve.rs,git_rev_resolver.rs}`

- Reexportar `seal_or_reseal_validacion_v2` y `clear_sealed_block` si el caller de `execute-process` los necesita.
- `git_rev_resolver.rs`: `0` LOC de algoritmo; el digest cambia solo por delegación.
- `verify_diff_seal_epoch_aware` ya cubre PPR/QA; al cambiar el digest compartido queda alineado (**L-PARITY**).

---

## 7. Matriz canónica de `friction_id`

Prefijo `diff_seal_v2_*` ya definido en AUT-371 (`V2SealFault::friction_id`). Esta feature reutiliza esos códigos y añade los de escritura/CI sin tocar `sddia-io`.

| Superficie | Condición | `friction_id` / error |
|---|---|---|
| Digest / CI / accept-pr / PPR | `MixedSchemaVersion` | `diff_seal_v2_mixed_schema` |
| Digest / CI / accept-pr / PPR | `PairIncomplete` | `diff_seal_v2_pair_incomplete` |
| Integridad Full | `DerivedMismatch` / `StateIntegrityMismatch` / `NarrativeIntegrityMismatch` | `diff_seal_v2_derived_mismatch` / `diff_seal_v2_state_integrity` / `diff_seal_v2_narrative_integrity` |
| Sello v2 ausente (`diff_digest: None`) | PPR/QA/CI/accept | `diff_seal_v2_missing_seal` |
| Digest divergente o tamper de `validacion.md` que altere el diff | CI / accept / PPR | `diff_seal_v2_digest_mismatch` (o mensaje CI que cite `diff_digest`) |
| DCC ready | par incompleto / no apto / época mixta | `validacion_not_apto` (mensaje incluye la variante) |
| DCC commit | fallo `skill:git-manager` | `diff_seal_commit_failed` |
| DCC worktree | suciedad fuera de validacion permitida | `worktree_not_closed` |
| accept-pr sello | mismatch epoch-aware | `diff_seal_mismatch: ...` (prefijo vigente) |
| `orphan_merge` | proof ausente y ancla v2 falsa | flag `orphan_merge: true` (semántica AUT-218; no se inventa código nuevo) |

`map_friction_code` no se modifica (`0 B` en `sddia-io`). Los códigos `diff_seal_v2_*` ya circulan desde AUT-371.

---

## 8. Barrera P7 y presupuesto delta LOC (D6.5)

Restricciones:
- `0` ficheros en `SddIA/sddia-core/`.
- `0 B` en `SddIA/sddia-io/`.
- `0` handlers nuevos en `EP/handlers/`.
- `0` deps nuevas en `execute-process/Cargo.toml` ni `sw-cycle-persist/Cargo.toml`.
- `0` cambios de esquema DTO v2.

Línea base: AUT-371 cerró **`106240 / 109000`**. En diseño, `aut354_ac3_p7_line_budget` verde en `HEAD @ 2ada36a3` (el oráculo no imprime el total). Tekton mide el total exacto en T0. Colchón estimado `~2760` LOC.

| Fichero en ámbito `walkdir_rs` (`execute-process`) | Delta objetivo | Delta máx | Propósito |
|---|---:|---:|---|
| `SddIA/engine/execute-process/Cargo.toml` | `0` | `0` | 0 deps nuevas |
| `EP/diff_seal.rs` | `+180` | `+280` | Digest, listado, CI, reseal, ready, accept |
| `EP/delivery_close.rs` | `+40` | `+70` | Sello y commit v2 de `validacion.json` |
| `EP/qa_attestation.rs` | `+20` | `+35` | Worktree epoch-aware |
| `EP/pr_cycle_proofs.rs` | `+30` | `+50` | Predicado de ancla v2 |
| `EP/tracker_pbi_meta.rs` | `+20` | `+40` | Fallback event_id v2 = `None` |
| `EP/accept_pr.rs` | `+8` | `+20` | Gate fusión epoch-aware si no queda encapsulado en `diff_seal` |
| `EP/cycle_persist/mod.rs` | `+8` | `+16` | Reexports del helper |
| `EP/cycle_persist/git_rev_resolver.rs` | `0` | `+8` | Delegación ya existente |
| `EP/handlers/*` | `0` | `0` | Inmutables |
| **Total `execute-process` (`walkdir_rs`)** | **`+306`** | **`+519`** | **`~106_546` obj / `<= 106_759` máx (`>= 2_241` LOC libres)** |

| Fuera de `walkdir_rs` (0 LOC P7) | Delta estimado | Propósito |
|---|---:|---|
| `SWCP/ops/seal_validacion_v2.rs` + `mod.rs` + `fs_dual_store.rs` (`clear_sealed_block`) | `+180..+280` | Helper reseal + unit tests `--lib` |
| `SddIA/engine/execute-process/tests/aut372_diff_seal_v2.rs` | `+550..+800` | Suite AC-1..AC-4 |
| `sddia-qa` / workflow YAML | `0` | Delegación; YAML intacto |

---

## 9. Matriz de pruebas y oráculos mecánicos (L-TEST / KZ-PRM-01)

Cada AC tiene oráculo ejecutable. Ola 0 captura rojo **antes** de cambios productivos (`oracle-red.log` bajo `persist_ref`).

| AC | Oráculo mecánico |
|---|---|
| **AC-1** | `tests/aut372_diff_seal_v2.rs::ac1_v2_digest_excludes_json_includes_md_and_tamper_fails` + `--lib` filtro `diff_seal` (`digest_excludes_validacion_md_from_diff` regresión v1) + `sddia-qa verify-diff-digest` sobre fixture v2 |
| **AC-2** | `ac2_dcc_and_reseal_seal_validacion_json_preserve_narrative` (convergencia `sealed.payload_sha256 == integrity.state_sha256`, `validacion.md` intacto) |
| **AC-3** | `ac3_orphan_merge_v2_without_yaml_uses_envelope_anchor` (proof primario; fallback `execution_id` / `diff_digest`; sin falso orphan) |
| **AC-4** | `ac4_ci_verify_v1_v2_and_fails_on_md_tamper_or_mixed` + `sddia-qa verify-diff-digest --json --head <HEAD> --target-branch main` con `ok: true` en fases **pre-PR** (Ejecución / Verificación / `delivery_close`). El job remoto GitHub Actions `sddia-diff-digest` con `run_id` verde es compuerta **post-PR** exclusiva (`pull-request-review` / `accept-pr` tras apertura de PR); no bloquea el cierre de Ejecución ni Verificación ni la apertura de PR. |

### 9.1 Unitarias `sw-cycle-persist --lib`

- `clear_sealed_block_preserves_narrative_hash`
- `seal_or_reseal_v2_first_seal_and_reseal_after_patch`
- `seal_or_reseal_v2_rejects_narrative_tamper`
- `reseal_validacion_still_forbidden_in_v2`

### 9.2 Integración `tests/aut372_diff_seal_v2.rs`

Fixtures v2 con `FsDualArtifactStore::write` sobre `tempfile::TempDir`. Sin `--lib` de `execute-process` sin filtro. Prohibido pipe sin `set -o pipefail`.

| Caso | Cubre |
|---|---|
| `ac1_v2_digest_excludes_json_includes_md_and_tamper_fails` | AC-1, L-DIGEST |
| `ac1_v2_mixed_schema_fails_closed_digest_and_ci` | AC-1, MixedSchemaVersion |
| `ac1_v1_digest_pathspec_unchanged` | L-EPOCH |
| `ac1_v2_sibling_v1_seal_does_not_recouple_digest` | AUT-40 multi-scope |
| `ac2_dcc_and_reseal_seal_validacion_json_preserve_narrative` | AC-2, L-SEAL-WRITE, L-RESEAL |
| `ac2_reseal_v2_after_already_sealed` | L-RESEAL |
| `ac2_worktree_allows_dirty_validacion_json_in_v2` | L-WORKTREE |
| `ac3_orphan_merge_v2_without_yaml_uses_envelope_anchor` | AC-3, L-ANCHOR |
| `ac3_orphan_merge_proof_remains_primary` | AC-3 |
| `ac4_ci_verify_v1_v2_and_fails_on_md_tamper_or_mixed` | AC-4, L-CI, L-LIST |
| `ac4_ci_pair_incomplete_json_without_md_is_error_not_skip` | L-LIST |
| `ac4_lab_fixture_still_skipped` | L-LAB / AUT-54 |
| `accept_pr_v2_uses_epoch_aware_seal_not_yaml` | L-ACCEPT |

### 9.3 Regresión `--lib` filtrada

Filtros: `diff_seal`, `delivery_close`, `accept_pr`, `tracker_pbi_meta`, `pr_cycle_proofs`, `qa_attestation`, `cycle_persist`, `aut354_ac3_p7_line_budget`. Más `-p sw-cycle-persist --lib` y `-p sddia-qa --lib`.

---

## 10. Oráculos de cierre y KA-TOR-01

1. Tests vía `sddia-qa run-cargo-test`, `RUSTFLAGS="-Dwarnings"`, volcado a `/tmp/*.log` + `rc=$?`.
2. `sddia-qa verify-contracts-parity --json` → `ok: true`.
3. Compilar y sellar en `release`+`debug` (`CARGO_TARGET_DIR=SddIA/target`, sin `--workspace`) `sw-cycle-persist-capsule`, `execute-process`, `sddia-qa`, `sddia-artifacts`. `verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
4. Barrera P7: `0` cambios en `sddia-core/`, `0 B` en `sddia-io/`, `0` handlers/deps nuevas, `aut354_ac3_p7_line_budget` ≤ `109_000`.

Blast radius de 4 binarios: el helper vive en la lib `sw-cycle-persist`; `execute-process` y `sddia-qa` la enlazan; `sddia-artifacts` se recompila por invariante KA-TOR-01 aunque no cambie su fuente.

---

## 11. Fuera de alcance y riesgos

- **Fuera:** suite E2E completa v1/v2 (PBI-4e); retirada de scraping v1 (PBI-5); escritores v2 de agentes `plan`/`execution`; cambio de esquema DTO v2; migración de históricos; opt-in de génesis; semillas Kaizen en `docs/todos/`; cambios en `sddia-core/` / `sddia-io/`.
- **Riesgos:**
  - Opt-in v2 default V1: cobertura por fixtures `--lib`/integración, no E2E v2.
  - `diff_digest: None` post AUT-370: este PBI **escribe** el sello; hasta entonces PPR/QA bloquean `MissingSeal`.
  - Pathspec v2 mal enumerado reacoplaría sellos hermanos: el test `ac1_v2_sibling_v1_seal_does_not_recouple_digest` es gate.
  - Presupuesto P7: dominio en `SWCP` / `tests/`.
  - **Pre-PR:** no se declara APTO el job remoto `sddia-diff-digest` sin `run_id` verde, pero eso **no** bloquea Ejecución, Verificación ni `delivery_close` si AC-4 local (`ac4_ci_verify_*` + `verify-diff-digest` en verde). **Post-PR:** `run_id` verde del check remoto es obligatorio antes de `accept-pr`.

## Ley aplicada

- `features-documentation-pattern`; proceso `feature`; `CONSTITUTION_CORE`.
- Git exclusivamente vía `skill:git-manager`; Barrera P7; `KA-TOR-01`; aduana MCP `sddia-workspace-server`.
- KM solo `agent:cumulo` o `Kaizen_Alert_Required`.
