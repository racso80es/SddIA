---
feature_name: aut-150-accept-pr-fail-closed
created: "2026-12-01"
process: bug-fix
branch_name: fix/aut-150-accept-pr-fail-closed
persist_ref: docs/fixes/aut-150-accept-pr-fail-closed
tracker_ref: AUT-150
historia_ref: AUT-131
document_id: PBI-4a02aa58
uuid: 973d5bda-386d-4efa-9bcf-f4ccc0cedb89
execution_id: "ee194fe4-a77a-45ec-adbd-409c482ca75d"
empirical_execution_id: "66bdbbfb-5639-4ce4-be1c-31c86230da55"
empirical_correlation_id: "78c08d86-de60-49f4-84a9-80365b62af92"
base: main
scope: accept-pr-fail-closed-phase1
---

# Spec — AUT-150 accept-pr fail-closed tras Auditoría Genómica

## Hecho empírico

Ejecución `accept-pr` `66bdbbfb-5639-4ce4-be1c-31c86230da55` (correlation `78c08d86-de60-49f4-84a9-80365b62af92`, PR `#494` / `AUT-139`, rama `fix/aut-139-refine-item-resolve-item-type-dor`):

| Fase | status | Efecto |
|------|--------|--------|
| 1 Auditoría Genómica | `failed` (`qa_attestation_required`) | Aduana correcta; **sin** `qa_attestation_execution_id` en `state` |
| 2 Fusión Soberana | `executed` | Merge `585fd3da20ad5f6964b84894f8154fd776f8ba78` |
| 3 Sello Criptográfico | `executed` | `PullRequest_Merged` `eda://domain/91227b62-…` + `ReviewCiGreen` AUT-139 |
| 4 Sync/Limpieza | `executed` | `push` `072df915..585fd3da` + delete rama fuente |

Sobre terminal: `status_code: 1` / `success: false` **después** de mutar `main`. Fail-open de integridad en la puerta soberana.

Evidencia: `.SddIA/workspaces/accept-pr/66bdbbfb-5639-4ce4-be1c-31c86230da55/execution_report.json`.

## Causa raíz

| Pieza | Hecho |
|-------|--------|
| F1 | `execute_accept_pr_phase` (`accept_pr.rs` L188–L239) valida con `qa_attestation::validate_for_accept_pr_with_state` y retorna `Some(Err(…))` / `qa_attestation_required` sin escribir `qa_attestation_execution_id`. |
| Marcado local | `execute_phase` (`residual_runner.rs` L801–L829) ante `Err` pone `status: "failed"` y **devuelve** el `Value` (no aborta el orquestador). |
| Bucle | `run_generic` (L1024; bucle L1057–L1127) empuja a `phase_reports` y **continúa** con la siguiente fase. `phase_terminal::aggregate_execution_terminal` solo corre al final (L1141–L1142). |
| F2 sin guarda | Rama `"Fusión Soberana"` (L240–L248) no exige éxito de F1 ni `qa_attestation_execution_id`; recupera `source_branch` desde `inputs` y ejecuta merge. |

Familia previa: AUT-53 dejó **fuera de alcance** el rediseño del bucle de `residual_runner` (mitigó Sync vía umbral `merge_commit_hash`). AUT-150 cierra ese hueco: F1 fallida no debe permitir F2–F4.

## Solución

### L1 — Cortocircuito hard-fail en `run_generic` (obligatorio)

En `residual_runner::run_generic`, tras materializar el report de cada fase de `accept-pr`:

1. Si `status ∈ {"failed", "blocked"}` **y** la entrada **no** está autorizada como fail-soft contractual (`fail_soft: true` / adjudicación post-merge ya existente), **cortocircuitar**:
   - No invocar `execute_phase` para el resto de fases del genoma.
   - Empujar reports sintéticos para cada fase restante con:
     - `status: "skipped"`
     - `skipped: true`
     - `reason: "prior_phase_failed"` (estable)
     - `prior_phase: "<nombre fase causal>"`
     - `delegates_to` del genoma (si disponible) para trazabilidad
   - `break` del bucle.
2. Conservar la fase causal como `failed`/`blocked` (sin reescritura).
3. Seguir aplicando `adjudicate_seal_fail_soft_post_merge` / `adjudicate_sync_fail_soft_post_merge` **después** del bucle: no deben convertir un skip pre-merge en executed; solo aplican cuando ya hubo merge físico.
4. El agregador `phase_terminal` sigue produciendo `success: false` / `status_code: 1` por la fase causal.

**Alcance del cortocircuito:** obligatorio para `process_name == "accept-pr"`. Extender a todo residual en el mismo PR **solo** si Tekton demuestra (tests) que no rompe procesos que hoy dependen de continuar tras un `failed` local; si hay duda, acotar a `accept-pr` y dejar nota Kaizen/Cumulo (no sembrar `docs/todos/` desde Tekton).

**Semántica fail-soft:** un `failed` marcado `fail_soft: true` (higiene/sello post-merge) **no** dispara este cortocircuito. Un `blocked` de CI remoto en F2 **sí** corta F3–F4 (sin `merge_commit_hash` no hay sello ni push).

### L2 — Guarda en Fusión Soberana (defensa en profundidad, obligatoria)

En `accept_pr.rs` rama `"Fusión Soberana"`, **antes** de `diff_seal` / remote CI / `merge`:

1. Exigir `state.qa_attestation_execution_id` no vacío (escrito solo por F1 exitosa, incl. lab-skip `"lab-skip"`).
2. Si falta → `Err` con friction estable, p. ej. `qa_attestation_gate_missing: Fusión Soberana exige qa_attestation_execution_id de Auditoría Genómica` — **sin** mutar `main`.
3. Excepción: caminos `merge_already_done` / idempotencia post-merge ya sellada pueden omitir la guarda **solo** si el contrato vigente documenta que la aduana F1 no aplica a ese reingreso; si no está documentado, aplicar la misma guarda o fallar cerrado.

L2 no sustituye L1: sin L1, F3 podría aún intentar sello si un futuro cambio reintrodujera merge por otra vía; L1 es la barrera del runner.

### L3 — Contrato documental `accept-pr.md`

Actualizar `SddIA/library/codexes/codex-software-engineering/process/accept-pr.md`:

- Fase 1: fallo de aduana/topología → proceso abortado; F2–F4 `skipped` (`reason: prior_phase_failed`); 0 mutaciones en `main`.
- Nota explícita de fail-closed del runner residual (AUT-150), complementaria al umbral físico AUT-53.
- Refresh `hash_signature` / versión de proceso vía `entity-manager` (no forja manual de hash).

### L4 — Test de regresión (obligatorio)

Test unitario/integración en el crate `execute-process` que certifique el flujo completo `accept-pr` ante fallo F1:

| Assert | Valor |
|--------|--------|
| F1 | `status: "failed"` con `qa_attestation_required` (u otro Err de aduana) |
| F2–F4 | `status: "skipped"`, `reason: "prior_phase_failed"` |
| Invocaciones | 0 llamadas a handlers F2–F4 (`accept-merge-sovereign`, `accept-emit-merged`, `accept-sync-cleanup`) / 0 `merge`/`push`/`delete_branch` |
| State | sin `merge_commit_hash`; sin `qa_attestation_execution_id` si F1 abortó antes de escribirlo |
| Terminal | `success: false`, `status_code != 0` |

Implementación preferente: helper puro extraíble del bucle (p. ej. `accept_pr_should_short_circuit` + `materialize_skipped_tail`) + test del helper **y** un test del camino `run_generic`/`execute_phase` con repo temporal sin atestación (patrón `ka_ppr_1_genomic_audit_aborts_without_attestation`, elevado al runner). El test existente a nivel fase **no** basta: no cubre el fail-open del bucle.

Comando de evidencia (Validación): `cargo test -p execute-process --lib` filtrado al nombre del test AUT-150 / short-circuit.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AUT150-CA1 | Cualquier `failed`/`blocked` hard en Fase 1 (`Auditoría Genómica`) cortocircuita el bucle de `run_generic` **antes** de invocar Fase 2. |
| AUT150-CA2 | Tras CA1: F2, F3 y F4 aparecen como `skipped` (`reason: prior_phase_failed`); 0 merge, 0 `PullRequest_Merged`, 0 transición `ReviewCiGreen`/`Done`, 0 push, 0 delete de rama. |
| AUT150-CA3 | Defensa L2: sin `qa_attestation_execution_id` en `state`, Fusión Soberana no ejecuta merge. |
| AUT150-CA4 | Test de regresión del flujo completo runner (no solo `execute_accept_pr_phase`) en verde con evidencia citada en `validacion.md`. |
| AUT150-CA5 | `accept-pr.md` documenta fail-closed AUT-150; integridad de entidad vía `entity-manager`. |
| AUT150-CA6 | Envelope terminal sigue `success: false` / `status_code: 1` cuando F1 falla (parity con `phase_terminal`; no blanquear). |
| AUT150-CA7 | Fail-soft post-merge (sello/sync) no se usa para saltar la aduana F1; path feliz con atestación válida sigue merge→sello→sync. |

## Fuera de alcance

- Revertir el merge empírico `585fd3da…` / restaurar `AUT-139` / reabrir PR `#494` (remediación operativa aparte).
- Cambiar la semántica de `qa_attestation` / criterios MAN-45 (solo propagación fail-closed).
- Rediseñar fail-soft post-merge AUT-53/146 más allá de no interferir con el cortocircuito pre-merge.
- Sembrar Kaizen bajo `docs/todos/` desde Tekton/Argos (solo Cumulo / evento `Kaizen_Alert_Required`).
- Instanciar proceso genómico nuevo (no hay blueprint de proceso; solo corrección del runner + guarda + contrato).

## Touchpoints (Tekton)

| Módulo | Acción |
|--------|--------|
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | L1: cortocircuito en `run_generic` + test(s) |
| `SddIA/engine/execute-process/src/engine/accept_pr.rs` | L2: guarda `qa_attestation_execution_id` en Fusión Soberana + test guarda |
| `SddIA/library/codexes/codex-software-engineering/process/accept-pr.md` | L3: doc fail-closed + refresh entidad |
| `docs/fixes/aut-150-accept-pr-fail-closed/{implementation,execution,validacion}.md` | Cierre documental del ciclo |

## Nota Dedalo

No se instancia blueprint de proceso nuevo. `plan.md` acompaña como checklist de implementación Tekton (fases de código), no como genoma.
