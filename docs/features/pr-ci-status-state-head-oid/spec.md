---
feature_name: pr-ci-status-state-head-oid
created: "2026-12-21"
updated: "2026-12-21"
process: feature
base: main
scope: "Campos aditivos pr_state/head_ref_oid/merge_commit_oid en RemoteCiAssessment + pr-ci-status --json; consulta gh ampliada state,headRefOid,mergeCommit,statusCheckRollup; 0 bypass F3"
branch_name: feat/pr-ci-status-state-head-oid
persist_ref: docs/features/pr-ci-status-state-head-oid
pbi_ref: AUT-314
document_id: AUT-314
uuid: c7e4a91b-3f28-4d6a-9b15-8a2e6f0d4c73
execution_id: "6ff11c3a-928c-47cd-81f8-5a5440006065"
refinement_execution_id: "9aee1fcb-ecb0-4983-9af7-3f1192fdbc67"
norm_ref: features-documentation-pattern
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: pr-ci-status-remote-ci-state-head-oid-no-bypass
depends_on: []
tracker_channel: ".SddIA/state/tracker-outbound/AUT-314.jsonl"
baseline_sha: "8ef775ac"
---

# Especificación técnica — pr-ci-status-state-head-oid

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla **AUT-314** (refine `9aee1fcb-…`, verdict `refined`). Esfuerzo **S**. Esta spec cierra el parseo de `mergeCommit` y el tipado `Option` en early-returns que Mayeuta dejó a Dedalo (**D5**).

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `RemoteCiAssessment` | Solo `ci_green`, `pr_url`, `friction_id`, `checks`, `blocked` | Añadir tres campos `Option<String>` aditivos (**L-FIELDS** / **L-COMPAT**) |
| `assess_remote_pr_ci` | `gh pr view <url> --json statusCheckRollup` | Sustituir `--json` por `state,headRefOid,mergeCommit,statusCheckRollup` (**L-GH**) |
| Parseo rollup | `serde_json` → `statusCheckRollup` o fallback array | Tras ampliación, payload es **objeto**; rollup sigue en clave `statusCheckRollup`; identidad se lee del mismo objeto |
| Early-returns | skip_lab / URL ausente / lab simulated / stdout vacío / rollup vacío / pending / failed / `GhViewFailed` | Todos deben inicializar los tres campos a `None` (no inventar OIDs) |
| `assessment_json` / `pr_ci` | Serializa solo campos actuales | Emitir `pr_state` / `head_ref_oid` / `merge_commit_oid` (JSON `null` si `None`) sin tocar claves previas (**L-COMPAT**) |
| Consumidores | `assess_for_accept_merge` → `accept_pr` / F3; `collect_pr_ci_status` | Compilación: actualizar **todos** los literales `RemoteCiAssessment { … }` del módulo |
| `gh` JSON | `state` string; `headRefOid` string; `mergeCommit` = `{ "oid": "…" }` \| `null` | Parseo canónico Dedalo §3 |
| Baseline DoR | `8ef775ac` | Rama `feat/pr-ci-status-state-head-oid` |
| Tracker | **AUT-314** / canal `.SddIA/state/tracker-outbound/AUT-314.jsonl` | Sin `docs/todos/` (**L-TRACKER**) |

## 1. Contexto y decisión

Exponer estado de PR y OIDs de head/merge en el assessment F3 para decidir `MERGED_EDA` vs `accept-pr` **sin** `[BYPASS_PROVISIONAL_IDE]` `gh pr view`.

| Vector | Laudo |
|--------|-------|
| Misión | **L-MISSION** — `pr_state` / `head_ref_oid` / `merge_commit_oid` en struct + JSON |
| Transporte | **L-GH** — misma vía `invoke_shell_executor` + `gh`; solo ampliar `--json` |
| Campos | **L-FIELDS** — mapeo `state`→`pr_state`, `headRefOid`→`head_ref_oid`, `mergeCommit.oid`→`merge_commit_oid` |
| Retrocompat | **L-COMPAT** — `ci_green`/`blocked`/`checks`/`pr_url`/`friction_id` intactos |
| Alcance | **L-SCOPE** — solo `accept_pr_remote_ci.rs` + `pr_ci_status.rs`; 0 flags/CLI nuevos |
| Bypass | **L-NO-BYPASS** — métrica `0` bypasses F3 `gh pr view` por PBI |
| Tests | **L-TESTS** — unitarios en ambos módulos + 0 DA-2 |
| Cápsulas | **L-CAPSULE** — `binary_count == crate_count`; stale/missing 0; success true |
| DA-2 | **L-DA2** — 0 rutas absolutas de host en JSON |
| Tracker | **L-TRACKER** — AUT-314; sin `docs/todos/` |
| Git | **L-GIT** — solo `skill:git-manager` |

## 2. Arquitectura objetivo

```mermaid
flowchart LR
  CLI["sddia-qa pr-ci-status --json"] --> COL["collect_pr_ci_status"]
  COL --> ASM["assess_for_accept_merge"]
  ASM --> ARC["assess_remote_pr_ci"]
  ARC --> GH["gh pr view --json\nstate,headRefOid,mergeCommit,statusCheckRollup"]
  GH --> PARSE["parse identidad + rollup"]
  PARSE --> RCA["RemoteCiAssessment\n+ pr_state/head_ref_oid/merge_commit_oid"]
  RCA --> JSON["assessment_json → pr_ci"]
  JSON --> OUT["stdout F3\n(ci_green… + 3 campos)"]
```

Reglas de capas:

1. **Motor (`accept_pr_remote_ci`):** struct + consulta + parseo; helper puro de identidad testeable sin `gh` real.
2. **QA (`pr_ci_status`):** `assessment_json` aditivo; CLI/flags sin cambios.
3. **Prohibido:** REST/SDK GitHub; nuevos subcomandos; romper semántica de rollup/`ci_green`/`blocked`; KM en `docs/todos/`.

## 3. Contrato de datos (**L-FIELDS** / **L-COMPAT** / **L-GH**)

### 3.1 Struct ampliado

```rust
pub struct RemoteCiAssessment {
    pub ci_green: bool,
    pub pr_url: Option<String>,
    pub friction_id: Option<String>,
    pub checks: Vec<Value>,
    pub blocked: bool,
    pub pr_state: Option<String>,
    pub head_ref_oid: Option<String>,
    pub merge_commit_oid: Option<String>,
}
```

| Campo | Tipo | Semántica |
|-------|------|-----------|
| `pr_state` | `Option<String>` | Valor crudo `state` de `gh` (p.ej. `OPEN` / `MERGED` / `CLOSED`); `None` si ausente o early-return |
| `head_ref_oid` | `Option<String>` | OID de `headRefOid`; `None` si ausente/vacío o early-return |
| `merge_commit_oid` | `Option<String>` | OID del merge; `None` si PR no mergeado, campo `null`, o early-return |

**Early-returns / caminos sin payload `gh`:** los tres campos = `None` (skip_lab, URL unresolvable, lab simulated URL, stdout vacío, `GhViewFailed`, y cualquier construcción previa a parseo exitoso).

**Tras parseo exitoso del objeto `gh`:** poblar identidad **aunque** el rollup deje `blocked=true` / `ci_green=false` (pending/failed/empty rollup). Así el operador ve state/OIDs también en fricción CI.

### 3.2 Parseo de `mergeCommit` (decisión Dedalo — cierra D5)

Canónico `gh`:

```json
{ "mergeCommit": { "oid": "<sha>" } }
```

o `"mergeCommit": null` si no hay merge.

Algoritmo único (`extract_pr_identity` / equivalente):

```text
pr_state       = payload.state as non-empty string → Some, else None
head_ref_oid   = payload.headRefOid as non-empty string → Some, else None
merge_commit_oid =
  if mergeCommit is object with non-empty string .oid → Some(oid)
  else if mergeCommit is non-empty string → Some(that)   // tolerancia defensiva
  else → None   // null, missing, empty, shape inesperado
```

**No** fallar el assessment por shape raro de `mergeCommit`: degradar a `None` y continuar con el rollup (fail-soft en identidad; fail-closed en CI sigue igual).

### 3.3 Consulta `gh` (**AC-1**)

```text
gh pr view <pr_url> --json state,headRefOid,mergeCommit,statusCheckRollup
```

Misma invocación `invoke_shell_executor(repo, "gh", &args)`. **Prohibido** cambiar a API REST/SDK (**L-GH**).

### 3.4 JSON F3 (`assessment_json` — **AC-3**)

```json
{
  "ci_green": true,
  "blocked": false,
  "pr_url": "https://github.com/org/repo/pull/N",
  "friction_id": null,
  "checks": [ … ],
  "pr_state": "OPEN",
  "head_ref_oid": "abc…",
  "merge_commit_oid": null
}
```

- Claves nuevas **siempre** presentes bajo `pr_ci` (valor `null` si `None`).
- Claves previas **no** renombrar ni eliminar.
- DA-2: reutilizar `json_has_absolute_host_paths` sobre el envelope completo (**L-DA2**).

## 4. Helper testeable (**L-TESTS**)

Extraer lógica pura (nombre orientativo):

```rust
fn extract_pr_identity(payload: &Value) -> (Option<String>, Option<String>, Option<String>);
// opcional: fn apply_rollup(...) intacta
```

`assess_remote_pr_ci`:

1. Invoca `gh` con los cuatro campos.
2. Parsea stdout → `Value`.
3. `extract_pr_identity` → campos struct.
4. Lee `statusCheckRollup` (array) y aplica la lógica de pending/failed **existente** sin cambiar fricciones (`remote_ci_*`).

**Nota de compat:** el fallback histórico `.or(Some(&rollup))` cuando no hay clave `statusCheckRollup` sigue válido; con el nuevo `--json` la clave estará presente (array, posiblemente vacío).

## 5. Criterios de aceptación (trazabilidad)

| ID | Criterio | Verificación Tekton |
|----|----------|---------------------|
| **AC-1** | `assess_remote_pr_ci` solicita `state,headRefOid,mergeCommit,statusCheckRollup` | Assert del vector args / string `--json` en test o grep estático del literal |
| **AC-2** | Struct expone y pobla `pr_state` / `head_ref_oid` / `merge_commit_oid` | Tests `extract_pr_identity` + literales early-return `None` |
| **AC-3** | `pr-ci-status --json` incluye los tres bajo `pr_ci` sin eliminar claves previas | `assessment_json` + collect skip_lab / fixture |
| **AC-4** | Tests en ambos módulos; 0 fugas DA-2 | `--lib` `aut314_*` + `!json_has_absolute_host_paths` |
| **AC-5** | KA-TOR-01: `binary_count == crate_count`, stale/missing 0, success true; sin número mágico | `verify-compiled-capsules --json` |

### 5.1 Oráculos unitarios sugeridos

| Test | Expectativa |
|------|-------------|
| `aut314_gh_json_fields_include_state_oids` | Literal/args contienen los cuatro campos |
| `aut314_extract_identity_from_object_merge_commit` | `{state,headRefOid,mergeCommit:{oid}}` → tres `Some` |
| `aut314_extract_identity_null_merge_commit` | `mergeCommit: null` → `merge_commit_oid == None` |
| `aut314_early_return_fields_are_none` | skip_lab / unresolvable → tres `None` |
| `aut314_assessment_json_emits_additive_fields` | JSON tiene claves nuevas + antiguas |
| `aut314_assessment_json_no_absolute_host_paths` | `!json_has_absolute_host_paths` |

## 6. Touchpoints (mapa de forja)

| Path | Rol |
|------|-----|
| `SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs` | Struct + `--json` + `extract_pr_identity` + actualizar **todos** los `RemoteCiAssessment { … }` + tests `aut314_*` |
| `SddIA/tools/sddia-qa/src/pr_ci_status.rs` | `assessment_json` aditivo + tests `aut314_*` |
| `docs/features/pr-ci-status-state-head-oid/{spec,plan,implementation,execution,validacion}.md` | Blueprint + forja + validación |

**Fuera de touchpoints:** nuevos flags CLI; redesign resolución rama/PR; proofs EDA; sustituir `gh`; `docs/todos/`; semántica de fricciones rollup.

## 7. Fuera de alcance

- Reescribir F3 más allá de los tres campos.
- Cambiar semántica de `ci_green` / `blocked` / fricciones de rollup.
- Sustituir `gh` / `invoke_shell_executor` por REST/SDK.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## 8. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-AUT-314, O1–O5, AC-1…5) |
| Semilla | `.SddIA/workspaces/refine-item/9aee1fcb-ecb0-4983-9af7-3f1192fdbc67/item.refined.md` |
| Tracker | **AUT-314** → `.SddIA/state/tracker-outbound/AUT-314.jsonl` |
| SSOT código | `accept_pr_remote_ci.rs`, `pr_ci_status.rs` |
| Norma | `features-documentation-pattern` |
