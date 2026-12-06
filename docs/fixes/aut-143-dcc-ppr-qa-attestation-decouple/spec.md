---
feature_name: aut-143-dcc-ppr-qa-attestation-decouple
created: "2026-12-06"
process: bug-fix
phase: design
agents: dedalo
branch_name: fix/aut-143-dcc-ppr-qa-attestation-decouple
persist_ref: docs/fixes/aut-143-dcc-ppr-qa-attestation-decouple
document_id: PBI-6a4649fa
uuid: 5f1b9087-4ff8-4460-8365-1563ae45e5dd
tracker_ref: AUT-143
historia_ref: AUT-131
related:
  - AUT-62
  - AUT-134
  - AUT-136
  - AUT-146
  - AUT-178
  - AUT-182
execution_id: "a3b89606-2b2e-4231-bdd8-3b8c7642e888"
priority: high
effort_est: M
value_class: DESACOPLE
---

# Spec — AUT-143 Desacople DCC ↔ PPR en Gate pre-PR QA (qa-attestation/1.0)

## Misión

Romper el acoplamiento circular bloqueante entre `delivery-close-cycle` y `pull-request-review` en torno a `qa-attestation/1.0`:

| Caso | Síntoma |
|------|---------|
| **A** | DCC *Gate pre-PR QA* bloquea con `friction_id: qa_attestation_required` **antes** de *Apertura en forja*, exigiendo una atestación cuyo emisor canónico es solo PPR, proceso reactivo a `PullRequest_Presented` (PR aún inexistente). |
| **B** | Aunque se obtenga atestación previa, *Sello diff validacion* (posterior al Gate) commitea `{persist_ref}/validacion.md`, cambia `HEAD`/`tree_sha` e invalida `qa-attestation/1.0` (`tree_sha mismatch`) en pre-push / `accept-pr`. |

**Invariante duro:** no debilitar `accept-pr` ni el contrato `qa-attestation/1.0` (issuer = `pull-request-review`, `verdict: aprobado`, `tree_sha` del árbol a fusionar, perfil vs delta MAN-45).

## Diagnóstico (causa raíz)

### Orden contractual DCC (codex v2.1.0)

```text
… Aduanas …
→ Gate pre-PR QA          // exige attestation @ HEAD.tree_sha
→ Sello diff validacion   // commit validacion.md → NUEVO HEAD/tree_sha
→ Gate suite pre-PR
→ Publicación remota
→ Apertura en forja       // crea PR
→ Sello Presentación ECST // PullRequest_Presented → dispara PPR
```

### Caso A — dependencia temporal imposible en el camino EDA

| Pieza | Hecho |
|-------|--------|
| Emisor | `qa_attestation::ISSUER_PROCESS = "pull-request-review"`; `try_write_from_ppr` es el SSOT de escritura `aprobado`. |
| Consumidor DCC | `capsule_gate_pre_pr_qa` → `validate_attestation_for_branch_head` → fail-closed `qa_attestation_required`. |
| Disparo PPR | Codex PPR: reactivo a `PullRequest_Presented`, emitido por DCC **después** de abrir el PR. |
| Resultado | El Gate pre-PR exige el producto de un proceso que el propio DCC aún no puede estimular canónicamente. |

Lab `SDDIA_LAB_SKIP_PRE_PR_QA_GATE` no es remedio de producto (AUT-62 L-VERIFY-DCC).

### Caso B — mutación post-atestación dentro del mismo DCC

| Pieza | Hecho |
|-------|--------|
| Gate | Valida atestación contra `tree_sha` de HEAD **antes** del sello. |
| Sello | `capsule_diff_seal_validacion` escribe `validated_*` + `diff_digest` y `git-manager commit` de `validacion.md`. |
| Efecto | Nuevo commit ⇒ nuevo `tree_sha`; atestación previa queda stale. |
| Downstream | `validate_for_accept_pr` / pre-push: `FRICTION_TREE_MISMATCH` o `qa_attestation_required` — **correcto** como aduana, **incorrecto** como consecuencia de un commit interno del propio cierre. |

`diff_digest` ya excluye `validacion.md` del digest; el problema no es el sello documental en sí, sino exigir atestación **antes** de la única mutación git restante del ciclo de presentación.

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1 — Desacople Gate↔atestación** | *Gate pre-PR QA* **deja de exigir** `qa-attestation/1.0`. Conserva: árbol cerrado (`worktree_violations_except_validacion`) + topología raíz (`root_ephemeral_dir_violations`). Calidad pre-PR permanece en aduanas + *Sello diff* + *Gate suite pre-PR* (AUT-130). |
| **D2 — accept-pr intacto** | `validate_for_accept_pr` / `validate_for_accept_pr_with_state` **sin** relajar issuer, TTL, `tree_sha`, perfil/`delta_class`, ni lab-skip de producto. PPR sigue siendo el único emisor de `aprobado`. |
| **D3 — Orden sello → gate (higiene)** | Reordenar codex + dispatch: *Sello diff validacion* **antes** de *Gate pre-PR QA*, para que el Gate vea worktree ya limpio (sin depender del carve-out de `validacion.md` sucio) y no haya mutación git de presentación *después* de un peaje que alguien pudiera reintroducir. |
| **D4 — Invalidación explícita post-sello** | Tras commit exitoso del sello, invalidar atestación de la rama (`remove_attestation_for_branch` o equivalente tipado) si existía. Evita falsa confianza de un JSON pre-sello; fuerza re-emisión PPR post-`Presented` / pre-push. **No** reescribir `tree_sha` desde DCC (eso sí debilitaría el issuer). |
| **D5 — Vacuna rojo-primero** | Tests: Gate sin atestación → `executed` si worktree/topología OK; Gate sigue bloqueando dirty/root; sello borra/anula atestación previa; `validate_for_accept_pr` sigue fallando sin atestación o con mismatch; codex orden sello < gate. |

## Solución

### L1 — Gate pre-PR sin peaje de atestación (AC-1, Caso A)

En `delivery_close.rs` → `capsule_gate_pre_pr_qa`:

1. Mantener early-return lab `SDDIA_LAB_SKIP_PRE_PR_QA_GATE`.
2. Mantener resolución `branch` / `persist_ref`, bloqueos `worktree_not_closed` y `root_topology_dirty`.
3. **Eliminar** la llamada bloqueante a `validate_attestation_for_branch_head` (y el `friction_id: qa_attestation_required` en este capsule).
4. Status `executed` cuando worktree + topología pasan; opcional nota `qa_attestation_deferred: "accept-pr|pre-push"` (telemetría, no contrato duro).
5. Actualizar `dcc_pre_pr_qa_block_suppresses_fracture` / tests que asuman `qa_attestation_required` **desde este Gate** (el friction_id puede seguir existiendo en `qa_attestation.rs` para accept-pr).

### L2 — Reorden codex + wiring (AC-2, Caso B estructural)

1. En `SddIA/library/codexes/.../delivery-close-cycle.md` `phases[]`: mover `sello_diff_validacion` **antes** de `gate_pre_pr_qa` (suite sigue después del sello y antes de publicación).
2. Orden canónico resultante:

```text
… Aduanas …
→ Sello diff validacion
→ Gate pre-PR QA          // worktree + topología; SIN attestation
→ Gate suite pre-PR
→ Publicación remota → Apertura → Presented → PPR → attestation → accept-pr
```

3. Extender test `codex_orders_materializar_evolution_before_diff_seal` (o gemelo) para afirmar `sello < gate_pre_pr_qa`.
4. **Hash:** no inventar `hash_signature`; recalc vía `sddia-qa recalc-process-hash-signatures` (Argos / fase verificación) — MAN-58.

### L3 — Void atestación tras sello (AC-2, Caso B operativo)

En `capsule_diff_seal_validacion`, tras `invoke_git_manager(commit)` **Ok**:

```text
qa_attestation::remove_attestation_for_branch(repo, &branch);
entry["qa_attestation_voided"] = true; // si había fichero
```

- No emitir atestación desde DCC.
- No patch de `tree_sha` in-place.
- Camino lab `SDDIA_LAB_SKIP_DIFF_SEAL`: no void (no hubo commit).

### L4 — Contrato documental + tests (AC-3)

| ID | Caso | Expectativa |
|----|------|-------------|
| T1 | Gate sin fichero de atestación + worktree limpio + topología OK | `status: executed`; **no** `qa_attestation_required` |
| T2 | Gate con path dirty ≠ `validacion.md` | `worktree_not_closed` |
| T3 | Gate con dir efímero raíz | `root_topology_dirty` (no-regresión KA-ROOT) |
| T4 | Sello commit Ok con atestación previa en proofs | path de atestación ausente / voided; accept-pr sin re-PPR → `qa_attestation_required` o mismatch |
| T5 | `validate_for_accept_pr` con atestación válida post-PPR | sigue Ok (no-regresión) |
| T6 | Codex: índice `Sello diff` < `Gate pre-PR QA` | assert orden |

Higiene de cierre (fase posterior): `cargo test -p execute-process --lib` filtros DCC/attestation; KA-TOR-01 limpio; 0 DA-2; hash process coherente.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-1 | DCC completa *Gate pre-PR QA* sin atestación PPR ni PR abierto, si worktree/topología OK. | T1 + corrida lab DCC hasta post-Gate |
| AC-2 | Tras sello, no queda atestación stale usable; accept-pr sigue exigiendo `qa-attestation/1.0` íntegra del `tree_sha` a fusionar. | T4 + T5 |
| AC-3 | Codex/orden sello→gate materializado; suite pre-PR y aduanas intactas; vacunas T1–T6 verdes. | T6 + `validacion.md` (fase Argos) |
| AC-4 | Ningún bypass nuevo de accept-pr / issuer / MAN-45 profile×delta. | Revisión diff + tests accept-pr existentes |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/delivery_close.rs` | Gate sin validate attestation; void post-sello; tests T1–T4/T6; ajuste suppress fracture si aplica. |
| `SddIA/library/codexes/codex-software-engineering/process/delivery-close-cycle.md` | Reorden phases + notas operativas Gate/Sello; **sin** hash manual. |
| `SddIA/engine/execute-process/src/engine/qa_attestation.rs` | Sin relajar `validate_for_accept_pr*`; reutilizar `remove_attestation_for_branch`; tests T5 si faltan. |
| `docs/fixes/aut-143-…/{spec,plan,implementation,execution,validacion}.md` | Cascada bug-fix. |

## Fuera de alcance

- Permitir a DCC emitir o re-anclar `qa-attestation/1.0` (rompería issuer).
- Relajar `accept-pr`, pre-push attestation, o `docs-only`+`active`.
- Sustituir *Gate suite pre-PR* / aduanas por la atestación eliminada del Gate.
- Short-circuit PPR completo; cambios AUT-182 salvo no-regresión.
- Semillas `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).
- Reescritura íntegra de `_agent_handoff.md`.
- Inventar `hash_signature` del process a mano.

## Riesgos / no-regresión

- No reintroducir peaje de atestación en Gate «por costumbre» en docs/lab.
- Void post-sello no debe fallar el sello si el JSON no existía.
- Fractures: `qa_attestation_required` ya no debe originarse en este Gate; suppress lists/tests a actualizar sin silenciar accept-pr.
- Operadores que corrían PPR *antes* de DCC deberán re-correr PPR tras `Presented` (camino canónico); documentar en notas del codex.

## Dependencias

- AUT-62 — introdujo peaje Gate↔attestation; este fix **desacopla** el peaje pre-PR, no rehabilita Cerbero.
- AUT-134/136/182 — emisor PPR / promote / fail-closed; se conservan.
- AUT-146 — accept-pr post-checks; consumidor beneficiado del invariante D2.
- AUT-178 — reseal/pre-push; compatible (atestación post-Presented, void evita stale pre-sello).
