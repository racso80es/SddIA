---
feature_name: aut-215-dcc-post-push-clean-worktree
created: "2026-12-10"
process: bug-fix
phase: design
branch_name: fix/aut-215-dcc-post-push-clean-worktree
persist_ref: docs/fixes/aut-215-dcc-post-push-clean-worktree
document_id: PBI-CORE-DCC-POST-PUSH-CLEAN-WORKTREE
tracker_ref: AUT-215
related:
  - AUT-188
  - AUT-203
  - AUT-204
execution_id: "6cbbf89e-1182-43ef-a492-9377cb8450bb"
refinement_execution_id: "dfe4a7ce-cbf9-4e90-9bb6-50e226181cbf"
refined_by: mayeuta
priority: medium
effort_est: S
value_class: HIGIENE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
---

# Spec — AUT-215 DCC post-push clean worktree

## Misión

Tras un `delivery-close-cycle` exitoso (Snapshot + Publicación remota), el worktree local debe quedar limpio respecto a `docs/audits/<tracker_ref>.md` y `<persist_ref>/_agent_handoff.md`, sin exigir `git stash`/restore manual antes de PPR / `accept-pr` / siguiente ciclo.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — `tracker_ref: AUT-215`, `document_id: PBI-CORE-DCC-POST-PUSH-CLEAN-WORKTREE` |
| Semilla orquestador (síntoma / repro / AC-1..AC-3 + anclas) | OK |
| Código vivo | OK — `executor.rs` peaje post-ciclo; `thermodynamic::run` → peaje/fricción; `llm_interaction_audit` writes FS; `capsule_feature_invoke_delivery_close`; Snapshot/Higiene; kalma2 `append_*` handoff; PPR `restore_persist_ref_worktree` |
| Issue Linear AUT-215 | No re-fetch — diseño anclado a semilla refinada Mayeuta |
| `plan.md` | **No emitido** — fix de motor/cápsulas existentes; sin blueprint de proceso nuevo |

## Diagnóstico (causa raíz)

### Defecto A — Peaje LLM muta `docs/audits/` después del push (AC-1)

| Pieza | Hecho |
|-------|--------|
| Orden | DCC hijo: Snapshot final (commit) → … → Publicación remota (push) → PR/ECST/Higiene. |
| Retorno | `capsule_feature_invoke_delivery_close` copia `delivery_close` / `delivery_push` al `state` del padre y retorna. |
| Peaje padre | Al cerrar `feature`/`bug-fix`/`refactorization`, `executor` llama `thermodynamic::run` → `maybe_record_friction_on_failure` + `maybe_record_process_peaje`. |
| Escritura | `append_interaction` / `append_friction` / (agente) mutan `docs/audits/{tracker_ref}.md` en disco **después** del push. |
| Dedupe | Clave de fila incluye `timestamp` → un segundo peaje post-ciclo **no** es no-op frente a una fila adelantada. |

Cadena:

```text
DCC Snapshot final (commit limpio)
  → Publicación remota (push)
  → padre retorna de Cierre de entrega
  → thermodynamic::run
  → maybe_record_process_peaje / maybe_record_friction_on_failure
  → append_* → docs/audits/<ref>.md dirty|untracked
```

### Defecto B — `_agent_handoff.md` queda dirty/untracked al cerrar DCC (AC-2)

| Pieza | Hecho |
|-------|--------|
| Escritor | `kalma2-agent-runtime-cursor.py`: `append_runtime_evidence` / `append_handoff` abren en append `<persist_ref>/_agent_handoff.md`. |
| Momento | Cualquier fase de agente (p. ej. Verificación/Argos evidence gate) o append posterior a Snapshot deja el path modificado o `??`. |
| Snapshot | Incluye handoff si está en porcelain (no está en omit-list); no immuniza mutaciones **posteriores**. |
| Higiene local | `capsule_delivery_local_hygiene` es **stub** (solo nota lab / skip); **no** restaura worktree ni handoff. |
| PPR | Ya sabe limpiar: `restore_persist_ref_worktree` restaura `persist_ref` a HEAD y borra handoff untracked — síntoma tratado tarde, no en DCC. |

Cadena:

```text
append_handoff / append_runtime_evidence (post-Snapshot o untracked no sellado)
  → Higiene local no-op
  → DCC success + worktree sucio en _agent_handoff.md
  → fricción en PPR / siguiente ciclo
```

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1** | **Freeze post-publicación:** si el `state` del proceso lifecycle indica umbral físico remoto (`delivery_push` presente, o `delivery_close.pr_url` / `pr_url` no vacío, o fase hija «Publicación remota» `executed` — misma semántica que `envelope_has_physical_threshold`), `maybe_record_process_peaje` y `maybe_record_friction_on_failure` **no** mutan FS bajo `docs/audits/`. Devuelven JSON observable `skipped: true`, `reason: post_remote_publication_audit_freeze` (peaje) / early-return silencioso o spejo en toll (fricción). |
| **D2** | **Adelantar peaje al Snapshot:** al inicio de `capsule_delivery_snapshot_final_with_repo` (antes de listar/commitear porcelain), si `source_process ∈ {feature,bug-fix,refactorization}`, invocar `maybe_record_process_peaje(repo, source_process, …)` para que la fila `process` entre en el commit de Snapshot. El peaje del padre queda cubierto por D1 (freeze) o por ausencia de nueva escritura. |
| **D3** | **Higiene handoff en DCC:** implementar `capsule_delivery_local_hygiene(repo, inputs, state)` (pasar `repo`): tras camino con publicación remota exitosa (o siempre al final de DCC si `persist_ref` existe), sanitizar **solo** `<persist_ref>/_agent_handoff.md` — tracked dirty → `git restore --source=HEAD --worktree` vía invocación equivalente a PPR (preferible `invoke_git_manager` / mismo contrato que el resto DCC; si hoy PPR usa `Command::git` raw, **no** expandir raw nuevo: reutilizar helper compartido o git-manager). Untracked/`!!` → `remove_file` (paridad `restore_persist_ref_worktree`). **Prohibido** borrar contenido ya commiteado en HEAD; restore preserva evidencia del PR. |
| **D4** | **Sin gitignore de audits/handoff** como “fix”. Audits siguen siendo artefacto versionable del ciclo; handoff puede ir en el Snapshot. El defecto es **timing**, no taxonomía de vault. |
| **D5** | Alcance cerrado a peaje/fricción lifecycle + higiene handoff post-DCC + vacunas. Sin relajar gates pre-PR, sin semillas `docs/todos/`, sin mutar genoma de proceso salvo nota documental mínima en `delivery-close-cycle.md` § Higiene si el cuerpo contradice el comportamiento nuevo. |

## Solución

### L1 — Helper freeze + peaje/fricción (AC-1)

En `llm_interaction_audit.rs` (o módulo vecino reexportado):

```text
fn lifecycle_audit_fs_frozen(state: &Value) -> bool
  // true si delivery_push | pr_url no vacío en state/delivery_close
  //    | child phase "Publicación remota" status==executed (defensa)
```

- `maybe_record_process_peaje(..., state)`: si frozen → `{"skipped":true,"reason":"post_remote_publication_audit_freeze","tracker_ref":…}` sin `append_interaction`.
- `maybe_record_friction_on_failure(..., state)`: si frozen → return sin `append_friction`.
- Actualizar call sites en `thermodynamic::run` para pasar `state` (ya disponible).
- `maybe_record_agent_phase_execution` **fuera de alcance estricto** del AC (fases agente son pre-DCC); no congelar salvo que Tekton descubra caller post-push — opcional no-regresión: si frozen, skip también (defensa en profundidad, documentar en implementation).

### L2 — Flush peaje pre-Snapshot (AC-1)

En `capsule_delivery_snapshot_final_with_repo`:

```text
si source_process ∈ lifecycle:
  let _ = maybe_record_process_peaje(repo, source_process, inputs, true, 0)
  // success/exit del hijo aún no finales; fila process = peaje de ciclo padre en curso
  // objetivo: materializar audits en el commit; freeze padre evita segunda mutación
```

Notas:

- No bloquear Snapshot si el peaje falla (best-effort, igual que hoy el peaje padre).
- Incluir path de audit resultante en el porcelain que Snapshot ya consolida.

### L3 — Higiene local handoff (AC-2)

```text
capsule_delivery_local_hygiene(repo, inputs, state):
  si SDDIA_LAB_SKIP_HIGIENE → skipped (inalterado)
  persist = inputs.persist_ref | state.workspace.persist_ref
  si persist vacío → executed note sin handoff
  sanitize_agent_handoff(repo, persist):
    rel = persist/_agent_handoff.md
    si tracked dirty → restore --source=HEAD --worktree -- rel
    si untracked → remove_file
  return { status:executed, handler:delivery-local-hygiene, handoff_hygiene:… }
```

Preferible extraer `sanitize_persist_handoff` compartido con PPR para un solo contrato (PPR puede seguir restaurando todo `persist_ref`; DCC solo handoff para no pisar `validacion.md` post-sello si aún dirty permitido en gates previos — **AC-2 nombra únicamente handoff**).

Cablear firma con `repo` en `execute_delivery_close_phase` («Higiene local»).

### L4 — Vacunas / oráculo (AC-3 + Ola 0)

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T-FREEZE-1** | `state` con `delivery_push`; peaje activo | sin escritura FS en `docs/audits/`; JSON `post_remote_publication_audit_freeze` |
| **T-FREEZE-2** | sin umbral remoto; peaje activo | escribe fila `process` (regresión peaje) |
| **T-SNAP-1** | Snapshot con `source_process: bug-fix` + tracker; audit dirty previo vacío | tras flush, path audit entra en files commit (mock git-manager / temp repo) |
| **T-HYG-1** | handoff tracked modificado post-HEAD | higiene restaura contenido HEAD |
| **T-HYG-2** | handoff `??` | higiene elimina fichero; porcelain limpio en ese path |
| **T-INT-1** (AC-3) | lab/temp: simular ciclo con DCC success (push mock) + peaje padre + handoff dirty | `git status --porcelain` sin entradas bajo `docs/audits/` ni `…/_agent_handoff.md` |

Oráculo Ola 0 (rojo) / Ola 1 (verde):

```text
sddia-qa run-cargo-test -- -p execute-process --lib <filtro aut215|post_remote|handoff_hygiene|audit_freeze>
→ 0 fallos tras L1–L3
```

Capturar `oracle-red.log` en Ola 0 **antes** del cambio productivo si el harness lo exige el blueprint de ejecución Tekton.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | Peaje/fricción lifecycle no mutan `docs/audits/<ref>.md` tras Publicación remota exitosa; peaje adelantado al Snapshot o freeze post-push. | T-FREEZE-* + T-SNAP-1 + review `thermodynamic`/`llm_interaction_audit`/Snapshot |
| **AC-2** | Al finalizar DCC, `<persist_ref>/_agent_handoff.md` no queda `M` ni `??`; evidencia ya en HEAD intacta. | T-HYG-1..2 + review `capsule_delivery_local_hygiene` |
| **AC-3** | Integración: tras ciclo con DCC exitoso, porcelain limpio en audits + handoff. | T-INT-1 |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/llm_interaction_audit.rs` | Freeze helper; peaje/fricción respetan `state`; tests T-FREEZE-* |
| `SddIA/engine/execute-process/src/engine/thermodynamic.rs` | Pasar `state` a peaje/fricción (firma) |
| `SddIA/engine/execute-process/src/engine/phase_capsules.rs` | Flush peaje en Snapshot; higiene handoff con `repo`; tests T-SNAP/T-HYG/T-INT |
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | Opcional: factorizar sanitize handoff compartido; sin cambiar semántica PPR |
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | **Sin cambio obligatorio** si L3 sella; opcional guard documental / skip append si flag futuro |
| `SddIA/library/codexes/codex-software-engineering/process/delivery-close-cycle.md` | Nota mínima § Higiene: sanea `_agent_handoff.md` post-push sin destruir HEAD (recalc hash solo si muta `phases`) |

## Fuera de alcance

- Gitignore / untrack masivo de `docs/audits/**` o `_agent_handoff.md`.
- Relajar Gate pre-PR / suite / evolution aduanas.
- Reabrir AUT-188 (DLQ vault), AUT-203/204 salvo correlato de higiene worktree.
- Semillas bajo `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`).
- Hacer que Higiene local borre la rama feature en prod (sigue lab-gated).

## Riesgos / no-regresión

- Freeze demasiado amplio (sin push real) → peaje perdido en FS: exigir predicado alineado a `envelope_has_physical_threshold` / `delivery_push`.
- Flush Snapshot con `source_process` mal cableado desde padre → no-op; padre freeze igual evita dirty (AC-1 vía freeze solo).
- Higiene agresiva sobre todo `persist_ref` podría revertir `validacion.md` post-sello: **solo** handoff.
- Tests que asumen peaje FS al final del padre deben actualizarse a `skipped` + flush pre-Snapshot.

## Dependencias

- AUT-47 / peaje LLM (`maybe_record_process_peaje`) — conserva observabilidad JSON en `thermodynamic_toll`.
- AUT-134 / PPR restore persist — patrón de sanitize handoff.
- `paths.auditsPath` vía cumulo (no hardcodear `docs/audits` en producción; tests pueden fijar fixture).

## Evidencia locked

`executor.rs` L767–773 / L786–792 / `thermodynamic::run` L1196–1207; `thermodynamic.rs` L382–400; `llm_interaction_audit.rs` `append_interaction` L209–248, `append_agent_execution` L318–364, `maybe_record_friction_on_failure` L421–463, `maybe_record_process_peaje` L466–546; `phase_capsules.rs` Snapshot L998+, `capsule_delivery_local_hygiene` L1594–1611, `capsule_feature_invoke_delivery_close` L2084+, `envelope_has_physical_threshold` L1963–1988; `delivery-close-cycle.md` L21–68; `kalma2-agent-runtime-cursor.py` `append_runtime_evidence` L769–786, `append_handoff` L1304–1333; `pull_request_review.rs` `restore_persist_ref_worktree` L161–205.

## plan.md

No emitido — fix quirúrgico S sin blueprint de proceso; este `spec.md` es contrato suficiente para Tekton.
