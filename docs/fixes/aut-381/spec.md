---
feature_name: aut-381
created: "2027-01-01"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-381
persist_ref: docs/fixes/aut-381
pbi_ref: AUT-381
tracker_ref: AUT-381
base: "624c57b7"
head: "135a03be"
status: ready_for_execution
norm_ref: features-documentation-pattern
dedalo_verdict: ok
execution_id: "a9661b94-22d4-492c-96bb-f9b4b50b5640"
cycle_kind: revalidation_via2
---
# Spec — AUT-381: revalidación en `fix/aut-381` tras Laudo Opción C (Vía 2)

Entrada: `docs/fixes/aut-381/objectives.md` + `async_inputs.json` (semilla de revalidación). Canal tracker: `.SddIA/state/tracker-outbound/AUT-381.jsonl` (solo operaciones; sin cuerpo). Fichero local `AUT-381` ausente. `docs/audits/AUT-381.md` es peaje LLM, no PBI.

Este ciclo (`execution_id` `a9661b94-22d4-492c-96bb-f9b4b50b5640`) reabre **Diseño del fix** sobre la misma rama. El defecto original (Catch-22 `CRITERIA_EXTRACTION_EMPTY` + rollback post-rama) y la enmienda Vía 2 (BUG #1 / BUG #2 del sello diff V2) **ya están en HEAD** `135a03be`. Dedalo no produce código. **No** se emite `plan.md`: sin blueprint genómico ni mutación de `bug-fix.md`. Persistencia: **V2** (`objectives` / `execution` / `validacion` pareados). `spec.md` permanece solo `.md`.

Raíces: `EP = SddIA/engine/execute-process/src/engine`; `SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión Catch-22 + AC-1..AC-3 (`open` en tabla md) |
| `objectives.json` | OK — mismos AC con `status: closed` (cierre post-Argos del ciclo `cd5623c5…`). Discrepancia md/json: **no** la corrige Dedalo; DEUDA V2 #3 diferida |
| Semilla `async_inputs.bug_summary` | OK — hidratar Linear + rollback + revalidación Vía 2 + commits `e0506c9c` / `135a03be` + 0 LOC `execute-process/src` + DEUDA V2 #3 fuera de PR `#699` |
| Canal `AUT-381.jsonl` | OK — último `bug-fix` @ `2027-01-01T18:27:19Z`; sin cuerpo SSOT |
| Fichero PBI `AUT-381` | **Ausente** |
| Código vivo | OK — anclas abajo |
| Baseline git (MCP `git_status` + refs) | Rama `fix/aut-381`; HEAD `135a03be701ad74085d1627a2200f47d25ad8ee3`; `main` `624c57b71360f8261fcf287d16755ec4130a9ca7`; `origin/fix/aut-381` `2b8da24eeb1c012f873117fd0dbef26fb332c707` (local adelantado: Vía 2 aún no empujada) |
| Porcelain MCP | `M` en `docs/fixes/aut-381/{execution,implementation,objectives,spec,validacion}.md` (reentrada `workspace_init` + artefactos del ciclo previo) |
| Oráculos de diseño (esta sesión) | Ver tabla de baseline |
| `oracle-red.log` / `oracle-green.log` | Presentes del ciclo previo; Tekton **anexa** revalidación, no borra Ola 0 histórica |
| `plan.md` | **No emitido** |

### Baseline de diseño (live, sin inventar)

| Oráculo | Resultado |
|---------|-----------|
| `sddia-qa verify-process-integrity` | `verify-process-integrity: OK` |
| `-p execute-process --lib aut381` | **3/3** (`brief_summary_hydrates_linear`, `summary_with_acs_skips_fetch`, `wire_objectives_failure_rolls_back_ephemeral_branch`) |
| `-p execute-process --lib aut237` | **6/6** (`aut237_bug_summary_required_on_fresh_start` ok) |
| `-p execute-process --lib workspace_init` | **44/44** |
| `-p execute-process --lib aut286` / `aut283` | **4/4** / **6/6** |
| `-p sw-cycle-persist --lib aut381` | **4/4** (`vh_ancestor…coherent`, `vh_not_ancestor…fail_closed`, `tree_sha_uses_validated_head_anchor`, `tree_sha_mismatch_on_anchor`) |
| `-p sw-cycle-persist --lib` | **98 passed / 0 failed / 1 ignored** |
| `aut354_ac3_p7_line_budget` | ok |
| `verify-compiled-capsules --json` | `binary_count==crate_count==43`, `stale_count: 0`, `missing_count: 0`, `success: true` |

## Problema (contrato de objetivos + semilla)

### A — Catch-22 de génesis (AC-1..AC-3 de `objectives.md`)

1. `bug-fix` v2 fresco exige `bug_summary` (AUT-237).
2. Un `bug_summary` breve (sin `AC-*` ni `## Criterio de cierre`) no puede cortocircuitar `hydrate_refined_body` antes de FS / `fetch_issue`.
3. Si `extract_criteria("bug-fix", …)` queda vacío, `wire_objectives_relative` falla; el init debe rollback: rama previa, borrar solo efímera nueva sin commits, retirar `docs/audits/<PBI>.md` untracked creado en esa corrida.
4. AUT-237, P7 y KA-TOR-01 intactos.

### B — Revalidación Vía 2 (semilla / Laudo Opción C, PR `#699`)

Tras el primer APTO, el sello diff V2 fallaba en reentrada porque:

- **BUG #1** (`verify_diff_seal`): `validated_head_sha` distinto de `head` se trataba como incoherente aunque `vh` fuera ancestro real del tip (p. ej. sello en `2b8da24e` y tip posterior).
- **BUG #2** (`verify_diff_seal_v2_strict` / `epoch_gates`): `validated_tree_sha` se resolvía contra el tip, no contra `anchor = validated_head_sha.unwrap_or(head)`, rompiendo paridad con `EP/diff_seal.rs` L404–416.

Laudo autorizó Vía 2 **solo** en `sw-cycle-persist`, **0 LOC** en `execute-process/src`. Commits locales: `e0506c9c` (fix) + `135a03be` (rehash evolution `bae39883`). **DEUDA V2 #3** (`close_objectives_criteria_from_validacion` no cableado en `materialize_agent_slot_epoch_aware`) queda **fuera** de este PR.

## Causa raíz (estado vivo en HEAD `135a03be`)

| Pieza | Hecho verificado |
|-------|------------------|
| AC-1 | `bug_summary_suppressed_for_hydrate` L461–470: `bug-fix` + ancla hidratable + `extract_criteria("bug-fix", summary).is_err()` → `explicit_refined_body` L740–743 hace `continue` y no usa el summary como SSOT. `hydrate_refined_body` L758–807 sigue FS → `fetch_issue`. Summary con ACs sigue ganando. `workspace_init_mission_summary` L472 / L1114 destila Misión desde el summary breve. |
| AC-2 | `workspace_init_abort` L581–605 envuelve dirty L989, génesis V2 L1096 y `wire_objectives_relative` L1143. `rollback_stranded_work_branch` L411–437: checkout `prior` + `delete_branch` solo si `!resume && !branch_existed`. `executor` snapshot L796/L1000 y `maybe_cleanup_audit_after_peaje_if_init_failed` L69 / L1751 tras peaje. |
| BUG #1 | `SWCP/verify_diff_seal.rs` L32–40: si `vh != head`, `git.is_ancestor(vh, head)`; si no es ancestro → `AncestorViolation` (fail-closed aunque el digest coincida). `vb != base` sigue fail-closed (`DigestMismatch`). |
| BUG #2 | `SWCP/epoch_gates.rs` L352–360: `anchor = validated_head_sha.unwrap_or(head)`; `resolve_tree_sha(anchor)`. Paridad con `EP/diff_seal.rs` L404–416 **sin** mutar ese fichero en Vía 2. |
| DEUDA V2 #3 | `close_objectives_criteria_from_validacion` existe en `agent_writers.rs` L347; `materialize_agent_slot_epoch_aware` L327–331 **no** la invoca. `objectives.md` de esta reentrada vuelve a `open`; `objectives.json` sigue `closed`. Fuera de alcance. |

Residuales **no bloqueantes** heredados (no reabren AC si los oráculos locked siguen verdes): vacuna T-ROLL-2 de limpieza audit ausente; algunos `?` post-checkout (`dirty_paths_outside_scope` L976–983, `checkout_base` L1030–1035, `pull_base_step` L1040, recreate L1074) no pasan por `workspace_init_abort`. El camino locked de AC-2 (`wire_objectives_relative`) sí aborta.

## Directrices (D1–D10)

| ID | Decisión |
|----|----------|
| **D1** | Conservar AC-1: summary breve + `tracker_ref` **no** es cuerpo SSOT; hidratar Linear. Summary con ACs sí cortocircuita. |
| **D2** | Feature / refactorization: **0** cambio de hidratación (`aut286_*`, `aut283_*`). |
| **D3** | Conservar AC-2 en el camino locked: fallo `wire_objectives_relative` → rollback + limpieza audit de la corrida. |
| **D4** | Conservar BUG #1: `vh` ancestro de `head` es coherente si el digest `base..head` coincide; `vh` ajeno → fail-closed. |
| **D5** | Conservar BUG #2: árbol sellado se resuelve en `anchor`, no en el tip. |
| **D6** | Vía 2: **0 LOC** en `execute-process/src`. Prohibido “alinear” `diff_seal.rs` en este ciclo. |
| **D7** | Si el baseline de diseño se mantiene verde, Tekton **no** reescribe producto. Ejecución = revalidación + persist (`implementation.md` / `execution.md` / `oracle-green.log`). Cualquier regresión → parche quirúrgico solo en la superficie rota, con Ola 0 roja **antes**. |
| **D8** | **0** mutación de `agent_writers.rs`, `ppr_review_verdict.rs`, `epoch_intercept.rs`. DEUDA V2 #3 diferida (`depends_on: [AUT-381]`). Dedalo / Tekton / Argos **no** cierran a mano `objectives.*`. |
| **D9** | No relajar AUT-237. **0** `SddIA/sddia-core/`, **0 B** `SddIA/sddia-io/`, **0** handlers/deps nuevas en `execute-process/Cargo.toml`. No mutar genoma. Git de producto solo `skill:git-manager`. |
| **D10** | Residuales T-ROLL-2 y `?` post-checkout: **fuera** salvo que un oráculo AC-2 locked falle. No ampliar alcance en revalidación. |

## Solución (Tekton)

### L0 — Custodia de oráculos

Ola 0 histórica ya está en `oracle-red.log` (ciclo producto). En **esta** revalidación:

1. Reejecutar el baseline de diseño (tabla arriba) **antes** de cualquier write productivo.
2. Si todo verde: no hay rojo nuevo que capturar; anotar en `execution.md` que Ola 0 de revalidación es el verde de partida (prohibido inventar un rojo).
3. Si algún filtro `aut381` / `aut237` / Vía 2 falla: capturar rojo en `oracle-red.log` (append) y solo entonces parchear.

### L1 — AC-1 (hidratación) — ya materializado

No reimplementar. Oráculo: `aut381_bugfix_brief_summary_hydrates_linear_criteria` + contraste `aut381_bugfix_summary_with_acs_skips_fetch`.

### L2 — AC-2 (rollback locked) — ya materializado

No reimplementar. Oráculo: `aut381_wire_objectives_failure_rolls_back_ephemeral_branch`.

### L3 — Vía 2 BUG #1 / #2 — ya materializado en `e0506c9c`

No reimplementar. Oráculos: los 4 tests `aut381_*` de `sw-cycle-persist --lib`. Superficie permitida si hay regresión: solo `SWCP/verify_diff_seal.rs` y `SWCP/epoch_gates.rs` (+ tests `--lib`). Evolution `bae39883` ya cubre el cambio; `135a03be` es rehash.

### L4 — AC-3 / higiene

| Gate | Criterio |
|------|----------|
| Tests | `aut381` execute-process 3/3; `aut381` sw-cycle-persist 4/4; `aut237` 6/6; `workspace_init` 44/44; `sw-cycle-persist --lib` 98+ |
| P7 | `0` `sddia-core/`; `0 B` `sddia-io/`; `aut354_ac3_p7_line_budget` ≤ 109000 |
| KA-TOR-01 | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. Si Vía 2 ya sellada y sin diff de crate, no rebuild cosmético |
| LOC Vía 2 | `0` en `execute-process/src` respecto al tip pre-Vía 2 (`2b8da24e`) para esa enmienda |
| Genoma | `0` mutación `bug-fix.md` / agents / norms |
| KM | `0` writes `docs/todos/**` |
| Persist | `implementation.md` + `execution.md` (+ par json V2) de **este** `execution_id`; no recrear `plan.md` |

### L5 — Entrega local vs remoto

HEAD local `135a03be` ≠ `origin/fix/aut-381` `2b8da24e`. El push de Vía 2 es fase de cierre / operador, no de Dedalo. Tekton no force-push.

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `bug-fix` v2 + `tracker_ref` + `bug_summary` breve sin `AC-*` / `Criterio de cierre` hidrata SSOT desde Linear (`fetch_issue`) y `extract_criteria` no devuelve `CRITERIA_EXTRACTION_EMPTY` | `sddia-qa run-cargo-test --json -- -p execute-process --lib aut381_bugfix_brief_summary_hydrates_linear_criteria` (+ contraste `…summary_with_acs_skips_fetch`) |
| **AC-2** | Fallo en `wire_objectives_relative` o init posterior al alta de rama: HEAD = rama previa; solo se borra efímera nueva; audit untracked de la corrida no queda como residuo de init fallido | `sddia-qa run-cargo-test --json -- -p execute-process --lib aut381_wire_objectives_failure_rolls_back_ephemeral_branch` |
| **AC-3** | `aut237_bug_summary_required_on_fresh_start` y regresión `--lib` verdes; Barrera P7; KA-TOR-01 | `--lib aut237`; `--lib workspace_init`; `aut354_ac3_p7_line_budget`; `verify-compiled-capsules --json` |
| **AC-V2-1** | `vh` ancestro de `head` + digest coherente → `Coherent`; `vh` no ancestro → `AncestorViolation` aunque el digest coincida | `-p sw-cycle-persist --lib aut381_vh_` |
| **AC-V2-2** | `validated_tree_sha` se contrasta con `resolve_tree_sha(validated_head_sha \|\| head)` | `-p sw-cycle-persist --lib aut381_tree_sha_` |

AC-V2-1/2 no están en la tabla truncada de `objectives.md`; vienen de la semilla de revalidación y del Laudo. Argos debe medirlos en esta pasada. No se añaden a mano en `objectives.json` (D8).

## Superficies (Tekton)

| Archivo | Cambio en esta revalidación |
|---------|------------------------------|
| `EP/workspace_init.rs`, `EP/executor.rs`, `EP/llm_interaction_audit.rs` | **0** si baseline AC-1..AC-3 verde |
| `EP/diff_seal.rs` | **0** (D6) |
| `SWCP/verify_diff_seal.rs`, `SWCP/epoch_gates.rs` | **0** si 4/4 `aut381` swcp verde |
| `SWCP/agent_writers.rs` | **0** (D8) |
| `docs/fixes/aut-381/` | `implementation.md`, `execution.md` (+ json), append `oracle-green.log`; `spec.md` ya emitido |
| `SddIA/sddia-core/`, `sddia-io/`, `execute-process/Cargo.toml`, `bug-fix.md` | **0** |

## Fuera de alcance

- Relajar AUT-237 en fresco sin `tracker_ref`.
- DEUDA V2 #3: cablear `close_objectives_criteria_from_validacion` en writers / `epoch_intercept`.
- Vacuna T-ROLL-2 y abort de `?` post-checkout (residuales no bloqueantes).
- Mutar `execute-process/src` para la enmienda Vía 2.
- Reescribir `extract_criteria` / umbral `NAME_MAX_CHARS`.
- Convertir persist ni mutar genoma.
- Semillas Kaizen bajo `docs/todos/`.
- Push / force-push / edición de `_agent_handoff.md`.
- Cierre manual de criterios en `objectives.md` / `objectives.json`.

## Riesgos / no-regresión

- Reentrada `workspace_init` reescribió `objectives.md` (AC `open`) mientras `objectives.json` sigue `closed`: no “arreglar” a mano; es DEUDA V2 #3.
- `validacion.json` aún sella `validated_head_sha` `1d3678da…` / tree `3703345a…` del ciclo previo; Vía 2 existe precisamente para que un `vh` ancestro del tip no tumbe el sello. Argos / DCC resealan; Dedalo no inventa digest.
- Porcelain documental sucio en `docs/fixes/aut-381/`: in-scope de persist; no mezclar con producto.
- Local adelantado respecto a origin: no declarar PR actualizado hasta push gobernado.
- Fetch Linear fail-soft sigue pudiendo derivar en EMPTY + rollback; no inventar criterios.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-237 | `bug_summary` required en fresco |
| AUT-283 / AUT-286 | hidratación FS / Linear |
| AUT-370 / AUT-371 / AUT-372 / AUT-373 | productores V2, epoch gates, sello diff V2, génesis v2 |
| AUT-174 | fixtures git / rama efímera |
| Laudo Opción C / PR `#699` | autoriza Vía 2 BUG #1+#2 |
| Evolution `6b79bfe4` | fix producto original |
| Evolution `bae39883` | Vía 2 sello diff |

## Remisiones

| Ítem | Destino |
|------|---------|
| Hidratación | `workspace_init.rs` L461–470, L728–807 |
| Wire / abort | L581–605, L1131–1153 |
| Rollback rama | L411–437 |
| Peaje audit | `executor.rs` L59–69, L796–822, L1741–1751 |
| BUG #1 | `verify_diff_seal.rs` L16–54 |
| BUG #2 | `epoch_gates.rs` L328–362 |
| Paridad árbol | `diff_seal.rs` L404–416 |
| DEUDA V2 #3 | `agent_writers.rs` L290–345 vs L347 |
| Commits | `87173ef8` producto; `e0506c9c` Vía 2; `135a03be` rehash |

## Nota blueprint

No se emite `plan.md`: revalidación quirúrgica; contrato Ola 0/L1–L5 y AC en este `spec.md`.

## Ley aplicada

- `features-documentation-pattern`; proceso `bug-fix`; Dedalo no produce código de producto.
- Git de producto exclusivamente vía `skill:git-manager`. Evidencia de esta fase: MCP `git_status` + refs `.git` materializadas (cápsula `git-manager` no está en whitelist `run_check`; no se invocó git raw).
- KM / `docs/todos/`: esta fase no escribe semillas. `pending/` vacío.
- Aduana MCP `sddia-workspace-server` para artefactos bajo `persist_ref` (`PersistKind::Fix` → `docs/fixes/aut-381`).
