---

feature_name: aut-315
created: "2026-12-21"
process: bug-fix
phase: design
branch_name: fix/aut-315
persist_ref: docs/fixes/aut-315
pbi_ref: AUT-315
tracker_ref: AUT-315
document_id: PBI-FIX-RUNTIME-PROOFS-QA-IS-VALID-SHA
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
project_slug: core
related:
  - AUT-256
  - AUT-136
  - AUT-146
  - AUT-267
execution_id: "161fd516-b9b9-4bba-aa5d-96fe985e1916"
---
# Spec — AUT-315: `is_valid` de `qa-attestation/1.0` debe anclar SHA a `--commit`/`--branch`

Entrada: `objectives.md` + semilla orquestador. Esfuerzo **S / BLINDAJE**. Se emite también `plan.md` (blueprint 2 olas): hay **fix productivo** en el evaluador de `is_valid` + **vacunas de contrato** en `sddia-qa`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / rama / `execution_id` / semilla TTL-only |
| Semilla orquestador | OK — `runtime_proofs_status.rs`; `is_valid` sin match `head_sha`/`tree_sha` vs filtros CLI |
| Código vivo `runtime_proofs_status.rs` (`attestation_item`, `list_attestations`, `collect_proofs_status`) | OK — anclas abajo |
| SSOT accept-pr `qa_attestation::validate_attestation_value` | OK — exige `tree_sha` exacto + TTL + schema + verdict + issuer; contraste contractual |
| Tests existentes `aut256_qa_attestations_detail_and_branch_filter` | OK — hoy solo asertan TTL/branch listing; no cubren commit→`is_valid` |
| Corrida `cargo test -p sddia-qa` / `sddia-qa run-cargo-test` en esta sesión Dedalo | **No materializada** — aduana MCP no expone `cargo`/`sddia-qa` bin aquí; Ola 0 obligatoria en Ejecución (Tekton) |

## Problema

`sddia-qa runtime-proofs-status --json [--commit <SHA>] [--branch <BRANCH>]` reporta `qa_attestations.items[].is_valid` como **válido** si el documento es `qa-attestation/1.0` y el TTL no ha expirado, **aunque** el `head_sha` / `tree_sha` del JSON no coincidan con el tip que el operador está consultando vía `--commit` / `--branch`.

Impacto: telemetría / aduana observacional miente (falso positivo de validez); operadores y gates que lean `is_valid` pueden tratar como vigente una atestación de otro HEAD/árbol.

## Reproducción (locked)

```text
# Lab unitario (TempDir + collect_proofs_status):
# 1) Escribir attestation schema ok, TTL fresco, head_sha="aaaabbbb", tree_sha="ccccdddd", branch="feat/demo"
# 2) collect_proofs_status(repo, None, Some("deadbeefcafebabe"), Some("feat/demo"))
# 3) Hoy: item.is_valid == true  (solo schema+TTL)
# 4) Esperado post-fix: item.is_valid == false (head_sha ≠ --commit)

# Contraste código actual:
#   attestation_item:
#     is_valid = schema_ok && age <= ttl
#   list_attestations(..., branch)  // commit nunca llega a is_valid
#   collect_proofs_status pasa filters.commit a DLT/reanchor, NO a qa_attestations
```

T0 (Tekton): test rojo de contrato que aserte `is_valid=false` con TTL fresco y `head_sha` distinto de `--commit`, **antes** o en la misma ola que el cableado (rojo-primero preferido).

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Evaluador | `attestation_item` calcula `is_valid = schema_ok && matches!((age, ttl), (Some(a), Some(t)) if a <= t)` — **omite** binding a filtros CLI. |
| Wiring | `list_attestations(proofs, filters.branch, …)` **no recibe** `filters.commit`. `attestation_item(name, doc)` **no recibe** commit/branch. |
| Filtro branch (listing) | `keep` usa `branch == b` **o** `slug(stem) == branch_slug` — un JSON con `branch` distinto puede listarse por slug y aún así `is_valid=true` solo por TTL. |
| Contraste SSOT | `validate_attestation_value` (accept-pr) exige coincidencia **exacta** de `tree_sha` + TTL + schema; el status observacional no replica el anclaje SHA. |
| Dominio del comando | Comentario de módulo: DOMAIN_BLIND / DA-2 — **0 mutaciones**; lectura de proofs en disco. El fix debe anclar SHA con los strings de filtro **sin** resolver tip vía git en este crate (sin ampliar a cápsula git). |

```text
runtime-proofs-status --json --commit C --branch B
  → collect_proofs_status(..., Some(C), Some(B))
       → list_attestations(..., Some(B))          // C descartado
            → attestation_item(name, doc)
                 → is_valid = schema && TTL        // sin head_sha/tree_sha vs C/B
```

## Directrices (D1–D7)

| ID | Decisión |
|----|----------|
| **D1** | Threading: pasar `commit` y `branch` sanitizados hasta `attestation_item` (vía `list_attestations`). |
| **D2** | Fórmula `is_valid` (AND): `schema_ok` ∧ `ttl_ok` ∧ `commit_bound` ∧ `branch_bound` ∧ `tree_present_when_commit`. |
| **D3** | `commit_bound`: si `--commit` ausente → true; si presente → **igualdad exacta** `doc.head_sha == commit` (tras sanitize ya aplicado). Sin match de prefijo parcial más allá del string sanitizado. |
| **D4** | `branch_bound`: si `--branch` ausente → true; si presente → **igualdad exacta** del campo `branch` (fallback `source_branch`) == `branch`. El listing por slug puede seguir incluyendo el ítem, pero `is_valid=false` si el campo branch diverge (cierra el hueco slug). |
| **D5** | `tree_present_when_commit`: si `--commit` presente → exigir `tree_sha` string no vacío en el doc (fail-closed; paridad con accept-pr que exige `tree_sha`). **No** exigir `tree_sha == commit` (tipos distintos HEAD vs tree; sin `commit^{tree}` en este comando). |
| **D6** | Sin filtros SHA/branch: conservar semántica AUT-256 (solo schema+TTL) para no romper `aut256_qa_attestations_detail_and_branch_filter`. |
| **D7** | KM/Git: Tekton/Argos **no** escriben `docs/todos/`; Git solo `skill:git-manager`; no editar `_agent_handoff.md`; DOMAIN_BLIND intacto (0 mutaciones proofs/git desde este comando). |

## Solución

### L1 — Binding en evaluador (AC-1, AC-2, AC-3)

1. Cambiar firma interna:
   - `list_attestations(proofs, branch, commit, success)`
   - `attestation_item(name, doc, commit, branch)`
2. En `collect_proofs_status`, pasar `filters.commit` además de `filters.branch`.
3. Implementar predicados D3–D5; `expired` permanece solo TTL (`age > ttl`), independiente de SHA.

Pseudocódigo:

```text
schema_ok = schema == SCHEMA
ttl_ok    = age.is_some() && ttl.is_some() && age <= ttl
commit_bound = commit.map_or(true, |c| head_sha.as_deref() == Some(c))
branch_bound = branch.map_or(true, |b| doc_branch.as_deref() == Some(b))
tree_ok = commit.is_none() || tree_sha.map(|t| !t.is_empty()).unwrap_or(false)
is_valid = schema_ok && ttl_ok && commit_bound && branch_bound && tree_ok
```

### L2 — Vacunas de contrato (AC-1..AC-4)

| ID | Caso | Expectativa |
|----|------|-------------|
| T1 | TTL fresco + `--commit` == `head_sha` + `--branch` == `branch` + `tree_sha` no vacío | `is_valid == true` |
| T2 | TTL fresco + `--commit` ≠ `head_sha` | `is_valid == false`; `expired == false` |
| T3 | TTL fresco + `--branch` ≠ campo branch (p. ej. listado por slug) | ítem puede aparecer; `is_valid == false` |
| T4 | TTL fresco + `--commit` set + `tree_sha` ausente/vacío | `is_valid == false` |
| T5 | Sin `--commit`/`--branch`: camino AUT-256 (fresh TTL → valid; old → expired) | no-regresión |
| T6 | `--commit` sanitizado inválido ya es `None` (sanitize_commit) → no aplica bound | no-regresión parse |

Sitio: `runtime_proofs_status.rs` `#[cfg(test)]` (TempDir, 0 literales de store real del piloto).

### L3 — Verificación (Tekton / Argos)

| Paso | Comando | Expectativa |
|------|---------|-------------|
| Ola 0 | filtro rojo T2 (o equivalente) → `{persist_ref}/oracle-red.log` | evidencia rojo pre-parche |
| Unit | `sddia-qa run-cargo-test -- -p sddia-qa --lib runtime_proofs_status` (o `cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa --lib runtime_proofs_status`) | T1–T6 verde |
| Cierre | `implementation.md` / `execution.md` / `validacion.md` | evidencia real; sin inventar APTO |

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | Con `--commit` activo, `is_valid` exige igualdad exacta `head_sha == commit`. | T1, T2 |
| **AC-2** | Con `--branch` activo, `is_valid` exige igualdad exacta del campo branch (no basta slug). | T3 |
| **AC-3** | Con `--commit` activo, `is_valid` exige `tree_sha` no vacío. | T4 |
| **AC-4** | Sin filtros commit/branch, semántica AUT-256 (schema+TTL) intacta. | T5 + test existente |
| **AC-5** | `expired` solo refleja TTL; DOMAIN_BLIND (0 mutaciones); sin git desde este evaluador. | T2 + diff |
| **AC-6** | 0 `docs/todos/` desde Tekton/Argos; sin genoma nuevo. | diff / proceso |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/tools/sddia-qa/src/runtime_proofs_status.rs` | Threading filtros → `is_valid`; tests T1–T6; ajustar asserts AUT-256 si hace falta claridad |
| `docs/fixes/aut-315/` | `oracle-red.log` (Ola 0); `implementation.md` / `execution.md` / `validacion.md` en fases posteriores |

## Fuera de alcance

- Resolver `branch`/`commit` → `commit^{tree}` vía git dentro de `runtime-proofs-status` (rompe el diseño disk-only / exigiría skill git).
- Flag nuevo `--tree` / cambiar contrato CLI de flags.
- Endurecer `validate_attestation_value` / accept-pr (ya ancla `tree_sha`).
- Filtrar **fuera del listado** por `--commit` (el ítem puede listarse; `is_valid` comunica el mismatch).
- Reescribir atestaciones históricas en disco.
- Forja genómica / proceso nuevo.
- Semillas Kaizen en `docs/todos/` (solo Cúmulo / evento).
- Editar `_agent_handoff.md` (runtime).

## Riesgos / no-regresión

- Tests AUT-256 que pasan `--branch` y asertan `is_valid` en ítems con branch distinto vía slug deben actualizarse a `is_valid=false` **o** usar docs cuyo campo `branch` coincida (preferible alinear fixtures a D4).
- Prefijos cortos de SHA: `sanitize_commit` admite 4..=64 hex; la igualdad es exacta al string filtrado vs `head_sha` del JSON (si el JSON guarda SHA completo y el filtro es corto → `is_valid=false` a propósito; documentar en validacion).
- No inventar éxito de `cargo test` / oráculos en fase Diseño.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-256 | introdujo `runtime-proofs-status` + tests base TTL/branch listing |
| AUT-136 / AUT-146 | emisión + consumo accept-pr de `qa-attestation/1.0` (SSOT tree_sha) |
| AUT-267 | contrato de campos del documento (author); no colisiona |

## Remisiones

| Ítem | Destino |
|------|---------|
| Evaluador | `SddIA/tools/sddia-qa/src/runtime_proofs_status.rs` `attestation_item` / `list_attestations` |
| SSOT gate | `qa_attestation::validate_attestation_value` (`tree_sha` exacto) |
| CLI | `sddia-qa runtime-proofs-status [--json] [--commit] [--branch]` |
| Oráculo unitario | `sddia-qa run-cargo-test -- -p sddia-qa --lib runtime_proofs_status` |

## Artefactos de diseño

Emitidos en esta fase: `spec.md` (este), `plan.md`.
