---
feature_name: aut-182-ppr-no-attestation-on-triaje-fail
created: "2026-12-06"
process: bug-fix
phase: design
branch_name: fix/aut-182-ppr-no-attestation-on-triaje-fail
persist_ref: docs/fixes/aut-182-ppr-no-attestation-on-triaje-fail
document_id: PBI-CORE-PPR-NO-ATTESTATION-ON-TRIAJE-FAIL
tracker_ref: AUT-182
related:
  - AUT-178
  - AUT-146
  - AUT-136
  - AUT-134
execution_id: "2c2021bf-9cf0-47cd-8533-a54b3f04312c"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-182 PPR no emite qa-attestation aprobado si Triaje falla

## Misión

Cuando `pull-request-review` (`qa_profile: full`) falle en `Triaje técnico` (p. ej. `runtime_binary_parity: NO_APTO` / `execute-process:live_drift`) o en cualquier fase previa/crítica `failed`/`blocked` sin fail-soft, el motor **no** debe materializar ni sobrescribir `.SddIA/proofs/qa-attestations/<slug>.json` con `verdict: "aprobado"`, aunque exista `validacion.md` legacy con `global: APTO`.

## Diagnóstico (causa raíz)

Testigo: auditoría AUT-178 (`EXEC: ca4d9aa7` / workspace `4200b2bc…`, `HEAD: 57bad2b4`) — `exitCode: 1` global + atestación `aprobado` en disco para ese `head_sha`.

| Pieza | Hecho |
|-------|--------|
| Triaje | `tech_triage` invoca `check_runtime_binary_parity_gate`; si `ok != true` → `checks["runtime_binary_parity"]=NO_APTO` + `Err(...)` (`pull_request_review.rs`). |
| Report | Residual marca la fase `status: "failed"` y **continúa** el bucle hasta «Veredicto y bloqueo» (no short-circuit tipo AUT-150). |
| Promote | `promote_ppr_verdict_after_veredicto` ya consulta `ppr_prior_phases_clear` y devolvería `false` si Triaje quedó `failed` — **correcto**. |
| Defecto | Tras F5, `residual_runner` **ignora** el `bool` del promote e invoca **siempre** `maybe_emit_qa_attestation_before_handoff` → `qa_attestation::try_write_from_ppr`. |
| Fallback | `ppr_verdict_aprobado` acepta `state.verdict` / `argos_verdict=pass` **o** `{persist_ref}/validacion.md` con `global: APTO` + veredicto aprobado — puede ser **stale** de una corrida previa. |
| Terminal | Emisión tardía (`verdict.success`) sí está gated; el daño ocurre en la emisión **pre-handoff**, antes de `aggregate_execution_terminal`. |

Cadena causal (orden runtime):

```text
Triaje técnico Err (NO_APTO)
  → phase_reports[].status = failed
  → … continúa …
  → Veredicto y bloqueo
  → promote(...) → false   // ignorado
  → maybe_emit → try_write_from_ppr
       ↑ ppr_verdict_aprobado vía validacion.md stale
  → escribe qa-attestations/<slug>.json verdict=aprobado + head_sha actual
  → aggregate_execution_terminal → success=false / exitCode=1
```

## Directrices (D1–D4)

| ID | Decisión |
|----|----------|
| **D1** | Honrar el `bool` de `promote_ppr_verdict_after_veredicto`: **solo** llamar `maybe_emit_qa_attestation_before_handoff` cuando promote == `true`. Fix primario residual. |
| **D2** | Defensa en profundidad: `try_write_from_ppr` (y/o `maybe_emit`) debe rechazar escritura `aprobado` si `phase_reports` en `state` muestran fase previa/crítica `failed`/`blocked` sin `fail_soft` (reutilizar semántica de `ppr_prior_phases_clear`). No depender solo del caller. |
| **D3** | Integridad AC-2: en denegación, **no** sobrescribir atestación existente; no asociar el `HEAD` fallido a `verdict: aprobado`. Atestación previa de otro `HEAD` permanece intacta (no borrar, no reescribir). |
| **D4** | Vacuna rojo-primero: test unitario/integración en `execute-process` con Triaje `failed` + `runtime_binary_parity: NO_APTO` (o state/reports equivalentes) + `validacion.md` stale APTO → 0 ficheros `aprobado` nuevos/sobrescritos para el HEAD fallido. |

## Solución

### L1 — Gate residual al bool del promote (AC-1)

En `residual_runner.rs`, bloque post-«Veredicto y bloqueo»:

```text
let promoted = promote_ppr_verdict_after_veredicto(...);
if promoted {
    maybe_emit_qa_attestation_before_handoff(...);
}
// si !promoted: no emitir; no tocar proofs/qa-attestations
```

Conservar el fallback terminal existente (`if process_name == "pull-request-review" && verdict.success { try_write_from_ppr … }`): ya es fail-closed respecto a fases fallidas vía `aggregate_execution_terminal`.

### L2 — Fail-closed en emisor (AC-1, defensa)

En `qa_attestation.rs` / `pull_request_review.rs`:

1. Exponer `ppr_prior_phases_clear` como `pub(crate)` **o** duplicar chequeo mínimo en el emisor leyendo `state["phase_reports"]`.
2. En `try_write_from_ppr` (preferido SSOT) o al inicio de `maybe_emit_qa_attestation_before_handoff`:
   - Si hay reports y alguna fase previa a «Veredicto y bloqueo» (o cualquier fase crítica listada) está `failed`/`blocked` sin fail-soft → `Err("prior_phase_failed")` / no escribir.
3. Orden de gates en `try_write_from_ppr`:
   ```text
   prior phases clear?
     → ppr_verdict_aprobado?
       → apto_coherence
         → write JSON aprobado
   ```

Opcional (no bloqueante AC): al fallar paridad en `tech_triage`, reinsertar `state.tech_checks` con `runtime_binary_parity: NO_APTO` antes del `Err` (hoy el clone previo puede quedar sin esa clave).

### L3 — Integridad de atestación previa (AC-2)

- Camino denegado: **cero** `fs::write` al path de atestación.
- No implementar “reseal rechazado” ni borrar atestaciones ajenas.
- Test: pre-sembrar `<slug>.json` con `head_sha=OLD` + `verdict=aprobado`; simular Triaje failed en HEAD nuevo → fichero inalterado (`head_sha` sigue `OLD`).

### L4 — Tests e higiene (AC-3)

| ID | Caso | Expectativa |
|----|------|-------------|
| T1 | Promote con Triaje `failed` en reports | `promote_… == false` |
| T2 | Hook conceptual / `maybe_emit` tras promote false + `validacion.md` APTO | no escribe path; `qa_attestation_written` ausente/false |
| T3 | `try_write_from_ppr` con reports Triaje failed + stale APTO | `Err`; disco sin aprobado nuevo |
| T4 | AC-2: atestación previa otro HEAD | bytes/`head_sha` intactos |
| T5 | Camino feliz: prior clear + aprobado | sigue escribiendo (no-regresión AUT-134/136) |

Higiene de cierre (fase posterior / Argos): `cargo test -p execute-process --lib` verde; KA-TOR-01 (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`); 0 violaciones DA-2.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-1 | Fallo `Triaje técnico` / fase crítica `failed`/`NO_APTO` ⇒ no materializar ni sobrescribir atestación `verdict: aprobado`. | T1–T3 + inspección path proofs |
| AC-2 | Atestación previa de otro `HEAD` no queda falsamente asociada al HEAD fallido. | T4 |
| AC-3 | Tests + `cargo test` verde + paridad KA-TOR-01 limpia + 0 DA-2. | T1–T5 + evidencia `validacion.md` (fase posterior) |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | Condicionar `maybe_emit_…` al `bool` de promote. |
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | `pub(crate)` de `ppr_prior_phases_clear` si hace falta; opcional sync `tech_checks` en Err de paridad; tests promote/emit. |
| `SddIA/engine/execute-process/src/engine/qa_attestation.rs` | Gate prior-phases en `try_write_from_ppr`; tests T3–T5. |
| `SddIA/engine/execute-process/src/engine/validacion_runtime_parity.rs` | Sin cambio funcional requerido (contexto del gate; solo si se añade fixture de test). |

## Fuera de alcance

- Short-circuit del bucle PPR tras Triaje failed (estilo AUT-150 accept-pr): útil como mejora UX, **no** necesario para AC-1/2.
- Cambiar semántica de `SDDIA_ALLOW_STALE_RUNTIME` ni del assessor de paridad.
- Relajar o endurecer `accept-pr` / `pre-push` más allá de confiar en atestaciones íntegras.
- Reescribir atestaciones existentes a `rechazado`.
- Semillas Kaizen en `docs/todos/` (solo Cumulo / evento).
- Reescritura íntegra de `_agent_handoff.md`.
- Forjar entidad `process` / blueprint genómico nuevo.

## Riesgos / no-regresión

- No romper emisión pre-handoff del camino feliz (AUT-134/136): promote true ⇒ emit intacto.
- Fail-soft PPR (`is_ppr_fail_soft_friction`) no debe contar como bloqueo de emit si `ppr_prior_phases_clear` ya lo excluye.
- Docs-only (AUT-178): si promote es true legítimamente, emit sigue permitido bajo MAN-45.
- No inventar éxito de higiene/paridad en esta fase de Diseño.

## Dependencias

- AUT-136 — introduce promote + orden promote→emit; este fix **cierra el hueco** de ignorar el bool.
- AUT-134 — emisión pre-handoff; se mantiene condicionada.
- AUT-178 — testigo empírico / related; no reabre su alcance.
- AUT-146 — consumidor accept-pr del gate de atestación; se beneficia del invariante.
