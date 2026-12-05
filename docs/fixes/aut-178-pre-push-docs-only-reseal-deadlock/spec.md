---
feature_name: aut-178-pre-push-docs-only-reseal-deadlock
created: "2026-12-05"
process: bug-fix
phase: design
branch_name: fix/aut-178-pre-push-docs-only-reseal-deadlock
persist_ref: docs/fixes/aut-178-pre-push-docs-only-reseal-deadlock
document_id: PBI-CORE-PRE-PUSH-DOCS-ONLY-RESEAL-DEADLOCK
tracker_ref: AUT-178
related:
  - AUT-169
  - AUT-176
  - AUT-177
execution_id: "98ab5508-1911-4c9f-b4fa-11279f0b797b"
priority: high
---

# Spec — AUT-178 doble deadlock pre-push (docs-only + reseal no-atómico)

## Misión

Desbloquear `pre-push` sobre PR `OPEN` eliminando dos deadlocks encadenados: (1) perfil `docs-only` que salta Argos pero el gate AUT-141 exige `verdict.json`; (2) `reseal-diff-validacion` que commitea antes de validar/emitir y puede dejar HEAD fantasma o abortar push válido cuando falta `PullRequest_Presented` local.

## Diagnóstico (causa raíz)

### F1 — `docs-only` × `verdict.json`

| Pieza | Hecho |
|-------|--------|
| Hook | `pre_push_gate.sh` `handle_pre_push_pr_open`: delta `passive` → `qa_profile: docs-only` → `Local_QA_Requested`. |
| Salto legítimo | `qa_profile::skip_agent_phase_entry` omite «Veredicto y bloqueo» (`handler: qa-profile-skip`); no hay `verdict.json`. Blame salto: `5e7f1f89`. |
| Gate post-fase | Tras esa fase, `residual_runner` solo exime `ppr_verdict_skip_llm` (triaje documental *blocked*). Si no, llama `materialize_validacion_after_veredicto` → exige `{workspace}/verdict.json` → `review_verdict_contract_invalid`. Blame gate: `dc623b69` (AUT-141). |
| Regresión | Cruce AUT-141 + salto docs-only latente; `missing_verdict_json_blocks_with_friction` sin caso docs-only; 0 tests que crucen perfil × veredicto. |
| Testigo | `.SddIA/workspaces/pull-request-review/215dcff4-…/execution_report.json` |

Triaje docs-only ya marca `verdict=aprobado` vía `documental_triage_deterministic`; el fallo es **solo** el gate Imprenta post-fase, no el salto de Argos.

### F2 — reseal no-atómico

| Pieza | Hecho |
|-------|--------|
| Hook | Tras atestación hit, siempre invoca `reseal-diff-validacion --head $local_sha` (sin short-circuit por digest ya verde). |
| Commit primero | `diff_seal::reseal_validacion_for_branch` escribe `validacion.md`, `git add`, `git commit` («pre-push: re-sello…»), luego CLI emite `PullRequest_Resealed`. |
| Emisión | `emit_pr_resealed_after_branch_reseal`: Presented por rama / fallback `validacion.md`; si ausente → `Err` → CLI `exit 2` **sin rollback**. |
| Efecto | Push bloqueado + HEAD local ≠ `qa-attestation.head_sha` (commit fantasma). |
| Cobertura | Camino feliz en `reseal_commits_when_digest_changes`; 0 tests de fallo post-commit; 0 herméticos de `handle_pre_push_pr_open`. |
| Testigo | PPR full aprobado `742a6e4a` / `18d32ac4` / `dcda7959fda6`. |

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1** | Eximir Imprenta/`verdict.json` cuando `is_docs_only_profile(inputs)` (y/o fase con `handler: qa-profile-skip` en «Veredicto y bloqueo»). Paridad con la exención `ppr_verdict_skip_llm`; **no** inventar `verdict.json` sintético. |
| **D2** | Atestación docs-only permanece sujeta a delta: `passive` admite `docs-only`; `active` + `docs-only` sigue denegado (MAN-45 / `read_qa_attestation_hit`). No debilitar ese contrato. |
| **D3** | Idempotencia hook: si atestación vigente para el `tree`/`HEAD` del push **y** `verify-diff-digest --head $local_sha` → `ok: true`, **no** invocar reseal (no alterar HEAD). |
| **D4** | Atomicidad reseal: **pre-validar** correlación `PullRequest_Presented` **antes** de `git commit`. Si Presented ausente → outcome soft `skipped_presented_absent` / exit 0 (coherente con AUT-177: no bloquear push válido PR OPEN + digest verde). Si commit ocurre y emit falla por otra causa → **rollback** al SHA pre-reseal (`git reset --hard <pre_sha>` o equivalente tipado vía skill/git-manager en runtime; en lib, `Command` git local del reseal). |
| **D5** | Vacuna rojo-primero: tests execute-process (docs-only sin verdict.json), sddia-qa (atomicidad + idempotencia), hermético bare `pre_push_gate.sh` (PR OPEN + passive + atestación). |

## Solución

### L1 — Gate residual docs-only (AC-1)

En `residual_runner.rs`, bloque post-fase «Veredicto y bloqueo»:

```text
if ppr_verdict_skip_llm(...) {
  validacion_imprenta.skipped = documental_triage_blocked
} else if is_docs_only_profile(&inputs_mut) {
  validacion_imprenta.skipped = true
  reason = "qa_profile_docs_only"   // NO materialize_validacion_after_veredicto
} else {
  materialize_validacion_after_veredicto(...)  // full: exige verdict.json
}
```

Reglas:

- Perfil `full` sin `verdict.json` **sigue** bloqueando (`review_verdict_contract_invalid`).
- Docs-only: continuar `promote_ppr_verdict_after_veredicto` + `maybe_emit_qa_attestation_before_handoff` (triaje ya puso `aprobado`).
- No cambiar `qa_profile.rs` salvo tests; el salto de fase ya es correcto.

### L2 — Idempotencia en `pre_push_gate.sh` (AC-2a)

En `handle_pre_push_pr_open`, **después** del hit de atestación y con `persist_ref`:

1. Resolver `sddia-qa`.
2. Si `verify-diff-digest --json --head "$local_sha" --persist-ref …` (o API existente que fije persist vía validacion en HEAD) reporta `ok: true` **y** la atestación ya hizo hit para ese SHA/tree → **return 0 sin reseal**.
3. Si digest no OK → reseal como hoy (sujeto a L3).

Nota de implementación: reutilizar binario ya resuelto; no duplicar lógica Python de atestación. Si `verify-diff-digest` no acepta `--persist-ref`, invocar la forma canónica ya usada en CI y documentar flags en `implementation.md`.

### L3 — Atomicidad + soft Presented (AC-2b, AUT-177)

**Orden canónico en `reseal_diff_validacion.rs` (+ soporte en `diff_seal` / `actions`):**

```text
1. preflight: presented_event_id_for_branch | from_validacion
   - None → Ok outcome skipped_presented_absent (exit 0); NO commit
2. head_before = HEAD (o --head tipado)
3. reseal_validacion_for_branch (puede Unchanged / Committed / SkippedNoScope)
4. si Committed → emit_pr_resealed_after_branch_reseal
   - Err → reset hard a head_before → exit 2 (0 fantasma)
5. Unchanged / Skipped* → exit 0 sin emit obligatorio
```

Alternativa equivalente aceptable: mover la resolución de Presented **dentro** de `reseal_validacion_for_branch` antes de `git commit`, devolviendo `ResealOutcome::SkippedPresentedAbsent`. Preferir un solo SSOT de outcome.

**No** tratar ausencia de Presented como éxito silencioso si el digest **no** está verde y el reseal era necesario para alinear sello: en ese caso el hook ya fallaría por atestación/digest; L3 solo evita bloquear cuando el peaje de calidad ya está satisfecho o cuando el commit no debe materializarse.

### L4 — Tests (AC-3)

| ID | Crate / sitio | Caso | Expectativa |
|----|---------------|------|-------------|
| T1 | `execute-process` | PPR `qa_profile: docs-only`, fase Veredicto `qa-profile-skip`, sin `verdict.json` | No `friction_id=review_verdict_contract_invalid`; `validacion_imprenta.skipped` + reason docs-only |
| T2 | `execute-process` | PPR `full` sin `verdict.json` | Sigue bloqueo contrato (no-regresión AUT-141) |
| T3 | `sddia-qa` / `diff_seal` | Emit falla post-commit (Presented mock ausente forzado tras commit) o preflight | `0` commits netos fantasma vs SHA previa |
| T4 | `sddia-qa` / hook logic | Digest ya OK + Unchanged | No nuevo commit; outcome `unchanged` / skip hook |
| T5 | Hermético bash | repo temp `--bare` + hook `pre_push_gate` PR OPEN + `passive` + attestation fixture | exit 0; HEAD inalterado si digest verde |

### L5 — Higiene (AC-4)

- `cargo test` verde (filtros crates tocados + suite razonable del peaje).
- `KA-TOR-01` 41/41, `stale_count: 0`.
- `0` paths `.SddIA/` en `origin/main...HEAD`; DA-2 íntegro.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-1 | Docs-only + salto Veredicto no exige `verdict.json` ni dispara `review_verdict_contract_invalid`; atestación sigue discriminando `passive` vs `active`. | T1 + contrato MAN-45 intacto (T2 / tests existentes profile) |
| AC-2 | Hook no re-commitea si digest OK + atestación vigente; reseal sin fantasmas; Presented ausente no bloquea push válido (AUT-177). | T3–T5 + escenario hook |
| AC-3 | Vacunas T1–T5 materializadas y verdes. | `cargo test` + hermético |
| AC-4 | Suite/higiene/DA-2. | Evidencia en `validacion.md` (fase posterior) |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | Rama `is_docs_only_profile` en gate post-Veredicto. |
| `SddIA/engine/execute-process/src/engine/qa_profile.rs` | Solo si hace falta helper/test; semántica de skip intacta. |
| `SddIA/engine/execute-process/src/engine/ppr_review_verdict.rs` | Opcional: documentar/test que materialize no se llama en docs-only. |
| `SddIA/engine/execute-process/src/engine/diff_seal.rs` | Outcome skip Presented / rollback helper; tests atomicidad. |
| `SddIA/engine/execute-process/src/engine/actions.rs` | Reutilizar resolución Presented; no endurecer a hard-fail en preflight soft. |
| `SddIA/tools/sddia-qa/src/reseal_diff_validacion.rs` | Preflight → reseal → emit + rollback; nuevos outcomes JSON. |
| `SddIA/scripts/qa/git-hooks/pre_push_gate.sh` | Short-circuit verify-diff-digest + attestation. |
| Tests herméticos hook | Extender suite QA hooks / nuevo script bajo `SddIA/scripts/qa/`. |

## Fuera de alcance

- Reabrir AUT-169 / re-ejecutar Parada Forense live (basta regresión).
- Cambiar genomas PPR, Imprenta AUT-141 para perfil `full`, o relajar `docs-only`+`active`.
- Semillas Kaizen en `docs/todos/` (solo Cumulo / evento).
- Reescritura íntegra de `_agent_handoff.md`.
- Bypass git raw destructivo fuera de skill:git-manager en runtime de entrega.

## Riesgos / no-regresión

- No saltar Imprenta en `full`.
- Soft-skip Presented no debe ocultar digest rojo.
- Rollback solo del commit de reseal (no `reset` arbitrario de historial ajeno).
- Paridad `HEAD == attestation.head_sha` tras push exitoso.

## Dependencias

- AUT-141 (contrato `verdict.json` / Imprenta) — se **exime** solo en docs-only.
- AUT-42/43 (reseal + Resealed) — se vuelve atómico.
- AUT-177 (related) — semántica soft ante Presented local ausente.
- AUT-169 — testigo empírico del síntoma; no bloqueante de código.
