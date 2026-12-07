---
feature_name: aut-185-dcc-fail-closed-early-abort
created: "2026-12-07"
purpose: Estabilización de requisitos — corte temprano fail-closed en delivery_close::run (AUT-185)
process: feature
branch_name: feat/aut-185-dcc-fail-closed-early-abort
persist_ref: docs/features/aut-185-dcc-fail-closed-early-abort
document_id: PBI-CORE-DCC-FAIL-CLOSED-EARLY-ABORT
tracker_ref: AUT-185
related:
  - AUT-38
  - AUT-130
  - AUT-143
execution_id: "2bcf6dda-24f1-495a-91a3-fb716b922da3"
phase: mayeuta-stabilization
agents: mayeuta
---

# Clarificación — aut-185-dcc-fail-closed-early-abort

Semilla `PBI-CORE-DCC-FAIL-CLOSED-EARLY-ABORT` (type: `kaizen`, value_class: `BLINDAJE`, effort_est: `S`). Este artefacto fija laudos de requisitos; no es blueprint de implementación.

## D0 — Problema

En `delivery_close::run`, el flag `halt_after_push` solo se enciende cuando **Gate suite pre-PR** o **Publicación remota** terminan `blocked`/`failed`. Si falla antes otra aduana (Snapshot final, Materializar evolution, Aduana evolution, Aduana EDA genómica, Aduana integridad índices, Sello diff validacion, Gate pre-PR QA — e Impacto SddIA condicional si devolviera blocked/failed), el bucle **sigue** ejecutando fases posteriores (sellos, push, PR, `PullRequest_Presented`) sobre estado no apto.

Estado verificado del código (2026-12-07):

- `SddIA/engine/execute-process/src/engine/delivery_close.rs` — `pub fn run`:
  - `halt_after_push` inicializado a `false`.
  - Tras `execute_phase`, solo `phase_name == "Gate suite pre-PR"` y `phase_name == "Publicación remota"` consultan `dcc_push_terminal_halt(st)` y setean el flag.
  - Con el flag activo, se saltan fases con `dcc_post_push_phase(phase_name)` **o** `phase_name == "Publicación remota"`, con `reason: "prior_push_not_ok"`.
- `dcc_post_push_phase` = `Apertura en forja` | `Sello Presentación ECST` | `Higiene local` (no incluye aduanas previas ni Publicación remota como post-push helper).
- Codex `delivery-close-cycle.md` v2.1.0 ordena fases: Snapshot final → Impacto SddIA → Materializar evolution → Aduana evolution → Aduana EDA genómica → Aduana integridad índices → Sello diff validacion → Gate pre-PR QA → Gate suite pre-PR → **Publicación remota** → Apertura en forja → Sello Presentación ECST → Higiene local.

## D1 — Laudos

| Ref | Pregunta | Laudo |
|-----|----------|-------|
| **L-SCOPE-HALT** | ¿Qué fases disparan corte temprano? | Cualquier fase **estrictamente anterior** a `Publicación remota` cuyo `status` ∈ {`blocked`,`failed`} tras `execute_phase` aborta de inmediato el resto del bucle. Incluye: Snapshot final, Impacto SddIA condicional, Materializar evolution, Aduana evolution, Aduana EDA genómica, Aduana integridad índices, Sello diff validacion, Gate pre-PR QA, Gate suite pre-PR. |
| **L-BOUNDARY** | ¿Qué pasa con Publicación remota? | `Publicación remota` **no** es «aduana previa»: conserva el comportamiento actual (`halt_after_push` al `blocked`/`failed`, skip de fases post-push con `reason: "prior_push_not_ok"`). El camino nominal (todas executed) no cambia. |
| **L-SUITE** | ¿Gate suite pre-PR? | Mantener corte existente vía `halt_after_push` (ya salta Publicación remota + post-push con `prior_push_not_ok`). Puede unificarse internamente con el mecanismo de L-EARLY siempre que el **contrato observable** de suite/push quede idéntico (mismos skips y reason canónico actual para el camino suite→push). |
| **L-EARLY** | ¿Qué se salta y con qué reason? | Al disparar corte por aduana previa (L-SCOPE-HALT), **todas** las fases restantes del manifiesto (incluida Publicación remota, Apertura en forja, Sello Presentación ECST, Higiene local y cualquier aduana intermedia aún no ejecutada) se materializan como `status: "skipped"`, `skipped: true`, con `reason` **determinista** que identifique la aduana causante. Forma canónica: `prior_aduana_not_ok:<phase_name>` donde `<phase_name>` es el `name` exacto de la fase que devolvió blocked/failed (p. ej. `prior_aduana_not_ok:Aduana evolution`). |
| **L-NO-SIDE** | ¿Efectos colaterales prohibidos tras el corte? | Tras el corte: **0** ejecuciones reales de Publicación remota, Apertura en forja y Sello Presentación ECST (sin push, sin `gh pr`, sin `PullRequest_Presented`). No reintentar sellos intermedios ni higiene como compensación. |
| **L-FAILSOFT** | ¿Interactúa con fail_soft / EDA post-físico? | El corte se decide **en el bucle** sobre el `status` de la fase recién ejecutada, **antes** de adjudicaciones post-loop (`adjudicate_eda_fail_soft_post_physical`). Si EDA/otras aduanas pre-push están `blocked`/`failed` sin umbral físico cruzado, el corte aplica (estado no apto → no push/PR). `fail_soft` secundario post-`pr_url`/`delivery_push` queda fuera de este PBI (comportamiento existente). |
| **L-FRACTURE** | ¿Fracturas? | No cambiar catálogo de suppressions ni política de `emit_dcc_phase_fractures` salvo lo necesario para que fases `skipped` no emitan fractura (ya implícito: solo blocked/failed sin fail_soft). La fase causal blocked/failed sigue el mismo tratamiento de fractura/fricción que hoy. |
| **L-TESTS** | ¿Oráculo? | Vacunas unitarias Rust `--lib` vía `sddia-qa run-cargo-test` (sin `--test` ni bash crudo en MCP), cubriendo: (1) aduana previa blocked → skip de Publicación remota / forja / sello Presentación con reason que nombra la aduana; (2) regresión `halt_after_push` suite/push (`prior_push_not_ok`); (3) camino nominal sin skips indebidos. Paridad `KA-TOR-01` limpia en ciclo de validación. |
| **L-SCOPE-OUT** | ¿Fuera? | Rediseño del orden de fases del codex; nuevos eventos EDA; cambios en accept-pr / pre-push attestation (AUT-143); relajar gates existentes; reescritura de fricciones accionables ya tipadas. |

## D2 — Criterios observables

| ID | Criterio |
|----|----------|
| AC-1 | Si cualquier fase anterior a Publicación remota termina `blocked`\|`failed`, el bucle no ejecuta fases posteriores: quedan `skipped` con `reason` = `prior_aduana_not_ok:<phase_name>`. |
| AC-2 | 0 ejecuciones de Publicación remota, Apertura en forja o Sello Presentación ECST tras aduana previa blocked/failed (sin push, sin PR, sin `PullRequest_Presented`). |
| AC-3 | Sin regresión: Gate suite pre-PR o Publicación remota blocked/failed siguen cortando post-push (y Publicación remota tras suite) con `reason: "prior_push_not_ok"` en el camino actual. |
| AC-4 | Camino nominal (todas las aduanas `executed`) sin skips introducidos por este PBI. |
| AC-5 | Tests `--lib` vía `sddia-qa run-cargo-test` cubren AC-1..AC-4; `KA-TOR-01` en verde (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |

## D3 — Fuera de alcance

- Reordenar o renombrar fases del proceso `delivery-close-cycle`.
- Nuevos eventos EDA o cambios en `PullRequest_Presented` más allá de no emitirlo tras corte.
- Cambios en accept-pr / atestación diferida AUT-143.
- Debilitar aduanas existentes o ampliar skips de laboratorio.

## D4 — Dependencias

- **AUT-38** (Gate pre-PR QA), **AUT-130** (Gate suite pre-PR), **AUT-143** (sello/attestation deferral) — related; este PBI no altera su semántica de gate, solo el **control de flujo** post-bloqueo.
- Evidencia locked: `delivery_close.rs` (`run`, `halt_after_push`, `dcc_post_push_phase`, `dcc_push_terminal_halt`), `delivery-close-cycle.md` v2.1.0 `phases`.

## D5 — Evidencia verificada (Estabilización)

| Hecho | Evidencia |
|-------|-----------|
| Halt solo suite + push | `delivery_close::run`: set de `halt_after_push` únicamente tras Gate suite pre-PR / Publicación remota |
| Skip post-halt | `reason: "prior_push_not_ok"` + `dcc_post_push_phase` \| Publicación remota |
| Post-push set | `dcc_post_push_phase`: Apertura en forja, Sello Presentación ECST, Higiene local |
| Orden canónico fases | `delivery-close-cycle.md` v2.1.0 frontmatter `phases` |
| Terminal halt helper | `dcc_push_terminal_halt`: `failed`\|`blocked` |
