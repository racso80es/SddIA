---
feature_name: aut-236-execute-process-lib-fixtures
created: "2026-12-13"
process: bug-fix
phase: design
branch_name: fix/aut-236-execute-process-lib-fixtures
persist_ref: docs/fixes/aut-236-execute-process-lib-fixtures
tracker_ref: AUT-236
execution_id: "d877daf9-3cbd-404f-9f4e-0c365e0e1361"
priority: medium
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
---

# Spec — AUT-236: fixtures `--lib` (AC-17 done_gate + PPR promote/attestation)

Entrada: `objectives.md` + semilla orquestador (dos vacunas rojas preexistentes en `execute-process --lib`).
Fix **solo de fixtures/tests** desalineados con gates productivos posteriores. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / rama / `execution_id` / alcance fixtures-only |
| Semilla orquestador | OK — dos tests nombrados; sin ampliar alcance |
| Código vivo (`done_gate.rs`, `phase_capsules.rs`, `pull_request_review.rs`, `qa_attestation.rs`, `apto_coherence.rs`, `diff_seal.rs`) | OK — anclas abajo |
| Buffer AUT-233/AUT-230 | OK — mismos dos tests listados como rojos preexistentes |
| Corrida `--lib` en esta sesión Dedalo | **No materializada** — `cargo`/`sddia-qa` bloqueados por aduana shell; Ola 0 obligatoria en Ejecución (Tekton) |

## Problema

Dos tests unitarios del crate `execute-process` fallan por **desalineación de fixture** con gates añadidos después de la vacuna original:

1. `engine::done_gate::tests::ac17_git_still_requires_pbi_archived`
2. `engine::pull_request_review::tests::promote_verdict_after_veredicto_enables_pre_handoff_attestation`

Impacto: `cargo test -p execute-process --lib` rojo; contaminan baseline/oráculos de fixes ajenos (AUT-230/233).

## Reproducción (locked)

```text
sddia-qa run-cargo-test -- -p execute-process --lib \
  engine::done_gate::tests::ac17_git_still_requires_pbi_archived

sddia-qa run-cargo-test -- -p execute-process --lib \
  engine::pull_request_review::tests::promote_verdict_after_veredicto_enables_pre_handoff_attestation
```

Ola 0: capturar salida → `{persist_ref}/oracle-red.log` **antes** de editar tests.

## Causa raíz

### V1 — AC-17: `doc_closure` intercepta antes de `pbi_archived`

| Pieza | Hecho verificado |
|-------|------------------|
| Oráculo | Espera `capsule_feature_pbi_archive` → `reason == "pbi_archived != true"` con `validacion.md` temporal `pbi_archived: false` + `global: APTO`. |
| Persist vivo | Usa `feat("linear-hu-b-05-done-gate")` → árbol real `docs/features/linear-hu-b-05-done-gate/` con **`plan.md`** y **sin** `execution.md`. |
| Gate nuevo | `capsule_feature_pbi_archive` llama primero `validate_doc_closure_coherence` (`phase_capsules.rs` ≈L1823). |
| Fallo estructural | `collect_doc_closure_structural_faults`: `plan.md` presente + `execution.md` ausente → `execution_missing` → retorno `status: blocked` **antes** del chequeo `pbi_archived` (≈L1906–1919). |
| Degradación Linear | Sin `tracker_ref` en persist → `resolve_done_gate` degrada a `Git` (L-DEGRADE). **No** es la causa del rojo; el corto-circuito es doc_closure. |

Cadena:

```text
ac17 escribe validacion (APTO, pbi_archived=false)
  → capsule_feature_pbi_archive
  → validate_doc_closure_coherence(plan sin execution)
  → blocked / execution_missing
  → NUNCA reason "pbi_archived != true"
  → assert falla
```

### V2 — Promote/attestation: `validacion` APTO **commiteada** sin sello

| Pieza | Hecho verificado |
|-------|------------------|
| Flujo test | `promote_ppr_verdict_after_veredicto` → `maybe_emit_qa_attestation_before_handoff` → `handoff_accept_pr`. |
| Promote | Debe pasar: F5 `executed` + mensaje sin rechazo → `state.verdict=aprobado`. |
| Atestación | `try_write_from_ppr` exige, con `persist_ref`: (1) `validate_apto_coherence` FS; (2) `verify_diff_seal_ppr_gate` sobre **HEAD**. |
| Fixture actual | Escribe `validacion.md` (`global: APTO`) + `execution.md` **antes** del `git add/commit` → quedan en HEAD sin campos `SEAL_KEYS`. |
| Seal | `validacion_requires_ci_seal_check_at`: APTO en HEAD → `true` → `verify_diff_seal_at_head` exige sello → `Err` → `maybe_emit` → `None` → `assert!(path.is_some())` falla. |
| Contraste verde | `try_write_from_ppr_happy_path_with_clear_phase_reports` (AUT-182): `init_repo_with_branch` **primero**, luego escribe `validacion`/`execution` **sin** re-commit → seal lee HEAD sin APTO → no-op; FS apto sigue viable. |

Cadena:

```text
commit incluye validacion APTO sin sello
  → promote OK (verdict=aprobado)
  → try_write_from_ppr → verify_diff_seal_ppr_gate FAIL
  → attestation None → panic assert
```

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1** | **Solo fixtures/tests.** Prohibido debilitar `validate_doc_closure_coherence`, `verify_diff_seal_*`, `capsule_feature_pbi_archive` productivo, ni `#[ignore]`. |
| **D2** | AC-17: **desacoplar** del árbol histórico `linear-hu-b-05-done-gate`. Fixture aislado (tempdir bajo `PersistRef` canónico **o** slug `_fixture-*` efímero) con **solo** `validacion.md` (sin `plan.md`). Conservar aserción `reason == "pbi_archived != true"`. |
| **D3** | Promote: **alinear orden** con AUT-182 happy_path — init+commit seed **antes** de materializar `validacion.md`/`execution.md` en worktree (no incluir APTO sin sello en HEAD). Alternativa aceptable: omitir `global: APTO` y anclar promote solo en `state.verdict` (menos realista; preferir D3 orden). |
| **D4** | No ampliar a `ac7_branch_pr_full_cycle_with_comments` ni otros rojos. No tocar genoma. |
| **D5** | Ola 0 obligatoria (`oracle-red.log`) antes del parche; Ola 1 = solo los dos filtros verdes + `--lib` sin nuevos fallos atribuibles. |

## Solución

### F1 — `ac17_git_still_requires_pbi_archived` (`done_gate.rs`)

1. Dejar de usar `feat("linear-hu-b-05-done-gate")` como sustrato vivo.
2. Construir persist aislado:
   - **Preferido:** `TempDir` + layout mínimo `docs/features/_fixture-ac17-git-pbi/` (o slug `_fixture-…`) con únicamente `validacion.md` baseline; o escribir validacion in-place bajo temp repo con `find_repo_root` sustituido vía `SDDIA_REPO_ROOT` **solo si** el patrón ya existe en vecinos; si el test sigue en repo real, crear dir `_fixture-ac17-git-pbi` bajo `docs/features/` en el test y borrarlo en `Drop` (RAII), **sin** `plan.md`.
3. Mantener Restore RAII sobre `validacion.md`.
4. Escribir `global: APTO`, `pbi_archived: false`.
5. Llamar `capsule_feature_pbi_archive` y asertar `reason == "pbi_archived != true"`.
6. Asegurar ausencia de `tracker_ref` (sigue degradando a Git) — no hace falta forzar `done_gate: git` en manifiesto Core.

### F2 — `promote_verdict_after_veredicto_enables_pre_handoff_attestation` (`pull_request_review.rs`)

Reordenar el montaje del temp repo:

```text
1. mkdir persist
2. git init + config + commit seed (README u otro)  // SIN validacion APTO en HEAD
3. branch -m fix/promote
4. escribir validacion.md (global: APTO) + execution.md (verdict: ok, status: complete)  // solo worktree
5. promote → maybe_emit → handoff
```

Conservar asserts:

- `state["verdict"] == "aprobado"`
- `path.is_some()` tras `maybe_emit_qa_attestation_before_handoff`
- `handoff` reason ≠ `verdict_not_aprobado`

No añadir sello real ni `SDDIA_LAB_SKIP_*` para castrar gates.

### F3 — Verificación (Tekton / Argos)

| Paso | Comando |
|------|---------|
| Ola 0 | filtros de los dos tests → `oracle-red.log` |
| Ola 1 | mismos filtros verdes |
| Regresión | `sddia-qa run-cargo-test -- -p execute-process --lib` — 0 fallos en estos dos; no introducir nuevos |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `ac17_git_still_requires_pbi_archived` verde; sigue exigiendo `pbi_archived != true` en camino Git. | filtro `--lib` del test |
| **AC-2** | AC-17 **no** depende de `docs/features/linear-hu-b-05-done-gate` ni de presencia/ausencia de `plan.md` histórico. | lectura del test / fixture aislado |
| **AC-3** | `promote_verdict_after_veredicto_enables_pre_handoff_attestation` verde; emite atestación post-promote. | filtro `--lib` del test |
| **AC-4** | Fixture promote: `validacion` APTO **no** está en HEAD sin sello (paridad AUT-182). | orden git del test |
| **AC-5** | Sin `#[ignore]`; sin cambios productivos fuera de `#[cfg(test)]` en los dos módulos citados. | diff |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/done_gate.rs` | Solo test `ac17_git_still_requires_pbi_archived` — fixture aislado |
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | Solo test `promote_verdict_after_veredicto_enables_pre_handoff_attestation` — orden git/fixture |
| `docs/fixes/aut-236-execute-process-lib-fixtures/` | `oracle-red.log` (Ola 0); `implementation.md` / `execution.md` / `validacion.md` en fases posteriores |

## Fuera de alcance

- Mutar `validate_doc_closure_coherence`, `capsule_feature_pbi_archive`, `try_write_from_ppr`, `verify_diff_seal_*`.
- `ac7_branch_pr_full_cycle_with_comments` u otros tests.
- Forja genómica / `entity-manager` / normas.
- Semillas `docs/todos/` (tracker Linear; solo Cúmulo / Kaizen_Alert).
- Restaurar o editar artefactos de `linear-hu-b-05-done-gate` productivos.

## Riesgos / no-regresión

- Tempdir + `find_repo_root`: si AC-17 permanece en repo real, el RAII de borrado del `_fixture-*` debe ser a prueba de panic (DA-2).
- `SDDIA_LAB_SKIP_APTO_COHERENCE` **prohibido** como atajo: ocultaría el propio gate que se quiere rodear solo en fixture.
- Handoff puede seguir `blocked` por invoke `accept-pr` en temp (Cerbero/runtime); el AC solo niega `verdict_not_aprobado` — no exigir merge real.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-193 / doc_closure | introdujo gate que rompe AC-17 acoplado a feature con `plan.md` |
| AUT-40 / diff_seal + AUT-136/182 | sello + promote/attestation; happy_path es plantilla de fixture |
| AUT-233 buffer §3.4 | documentó estos rojos como ajenos |

## Remisiones

| Ítem | Destino |
|------|---------|
| Archive + doc_closure | `phase_capsules.rs` ≈L1823–1919 |
| AC-17 actual | `done_gate.rs` ≈L348–376 |
| Promote/attestation test | `pull_request_review.rs` ≈L985–1034 |
| Seal PPR | `diff_seal.rs` `verify_diff_seal_at_head` / `validacion_requires_ci_seal_check_at` |
| Happy path | `qa_attestation.rs` `try_write_from_ppr_happy_path_with_clear_phase_reports` |
| Oráculo | `sddia-qa run-cargo-test -- -p execute-process --lib <filtros>` |

## Nota blueprint

No se emite `plan.md`: reparación quirúrgica de dos vacunas/`#[cfg(test)]`. Contrato completo (Ola 0/1, F1–F3, AC-1..5) en este `spec.md`.
