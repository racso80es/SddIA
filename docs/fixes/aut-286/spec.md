---
feature_name: aut-286
created: "2026-12-19"
process: bug-fix
phase: design
branch_name: fix/aut-286
persist_ref: docs/fixes/aut-286
pbi_ref: AUT-286
tracker_ref: AUT-286
execution_id: "6333bdb3-81e9-4212-a6a1-81fa0a3be811"
priority: high
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-283
  - AUT-294
  - AUT-235
friction:
  - EVIDENCE_EROSION_DETECTED
---

# Spec — AUT-286: hidratar cuerpo refinado en Solo-Linear vía `tracker_lifecycle_port`

Entrada: `objectives.md` + semilla orquestador (anclas ~L560–579) + código vivo en `workspace_init.rs` / `tracker_lifecycle_port.rs` / patrón `refine_item::fetch_issue`.
Fix quirúrgico en hidratación de `workspace_init`. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; `bug-fix` no exige plan; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión Solo-Linear / `persist_ref` / `execution_id` / `branch_name` / proceso alineados |
| Semilla orquestador | OK — `hydrate_refined_body` no llama al puerto lifecycle; solo FS local |
| Código vivo | OK — anclas verificadas en HEAD de diseño |
| Precedentes | OK — AUT-283 (hidratación FS + fail-soft; **fuera de alcance explícito** el fetch Linear); AUT-294 (inyección `project_id` en el puerto); AUT-235 (`persist_ref` relativo intacto) |
| `plan.md` | **No emitido** — 1 touchpoint productivo (`workspace_init.rs`) + vacunas `#[cfg(test)]` |

Nota MCP 1×N: `fs_*` materializa bajo el `project_root` del piloto (cwd Core / cache workspace). Este `spec.md` se proyecta a `docs/fixes/aut-286` (PersistKind::Fix). No editar `_agent_handoff.md`.

## Problema

En modo **Solo-Linear** (`tracker.provider: linear`, sin réplica markdown bajo buckets locales), `workspace_init` sigue el contrato AUT-283 y solo hidrata el cuerpo desde FS. El ancla opaca (`item_ref` / `tracker_ref` / `issue_ref` / `pbi_ref`) no tiene fichero local → misión genérica.

| Pieza | Hecho verificado |
|-------|------------------|
| `explicit_refined_body` ≈L547–559 | Inputs de cuerpo explícitos ganan (inalterado). |
| `hydrate_refined_body` ≈L566–587 | Tras cuerpo vacío: ruta fichero → `load_pbi_body`; opaco → `resolve_markdown_by_tracker_ref` + `read_to_string`. Si el resolutor FS falla → `String::new()`. |
| `resolve_markdown_by_tracker_ref` | Solo `file_tracker_adapter::dispatch(fetch_issue)` — **no** el puerto remoto. |
| `run` ≈L706–708 + L847–851 | Con `refined` vacío → `summary = "{process_label} {task_name}"`. |
| Contraste `refine_item::fetch_issue` | Remoto vía `tracker_lifecycle_port::invoke(..., operation: fetch_issue)` + campo `description`. |
| AUT-283 D4 / fuera de alcance | «Sin fetch Linear de red en este fix» — el hueco Solo-Linear quedó abierto a propósito. |

Cadena defectuosa:

```text
./sddia-run.sh --process bug-fix|feature \
  --input item_ref=AUT-286   # o tracker_ref / issue_ref
  # manifiesto tracker.provider: linear
  # sin refined_requirements / pbi_body / markdown local

workspace_init::run
  → hydrate_pbi_ref → Some("AUT-286")     (OK, AUT-283)
  → hydrate_refined_body
       → explicit? no
       → anchor_is_file_path? no
       → resolve_markdown_by_tracker_ref → None   ★ Solo-Linear
       → ""                                      ★ sin puerto
  → objectives.md Misión = "bug-fix <slug>"     ★ hueco
```

## Reproducción (locked)

```text
# Lab: ParallelLabGuard + isolated_repo + LabOutboundEnvGuard
# + manifiesto project_slug con tracker.provider: linear + lab-linear-store
# Issue AUT-286-FIXTURE con description destilable; SIN docs/todos/** para ese ref

workspace_init::run(repo, json!({
  "feature_name": "aut286-solo-linear",
  "branch_name": "feat/aut286-solo-linear",
  "persist_ref": "docs/features/aut286-solo-linear",
  "item_ref": "AUT-286-FIXTURE",   // sin refined_* ni markdown local
  "project_slug": "<slug-linear>",
  "execution_profile": { "git_required": false }
}), "feature")

# Pre-fix (rojo):
#   Misión == "feature aut286-solo-linear" (fallback genérico)
# Post-fix (verde):
#   Misión = distill_mission(description del fetch_issue remoto)
#   pbi_ref: AUT-286-FIXTURE en frontmatter (ya AUT-283)
```

Anclas (Tekton ancla a símbolos; líneas = tipado al diseño):

| Zona | Rol |
|------|-----|
| `hydrate_refined_body` L566–587 | ★ Añadir fallback remoto tras miss FS |
| `explicit_refined_body` L547–559 | Precedencia inalterada |
| `hydrate_pbi_ref` L534–545 | Ancla documental inalterada |
| `run` L706–708 / L847–851 | Consume `refined` ya hidratado |
| `tracker_lifecycle_port::invoke` / `resolve_target` | Canal remoto; AUT-294 inyecta `project_id` |
| `refine_item::fetch_issue` L239–254 | Patrón a reutilizar (no copiar crate) |
| `resolve_markdown_by_tracker_ref` | Sigue siendo primer intento FS |

## Causa raíz

1. **AUT-283 acotó a FS** por lab/file-provider; Solo-Linear no materializa réplica local del ítem.
2. **`hydrate_refined_body` trata miss FS como terminal** (fail-soft a vacío) sin consultar el sustrato remoto ya disponible en el mismo proceso.
3. **El puerto lifecycle ya unifica** file/linear; el hueco es de cableado en `workspace_init`, no de capacidad del adaptador.

## Directrices (D1–D6)

| ID | Decisión |
|----|----------|
| **D1** | Extender **solo** `hydrate_refined_body` (y firma si hace falta `process_name`). No mover hidratación a Mayeuta ni al runtime Python. |
| **D2** | Precedencia de cuerpo (cadena única): (1) inputs explícitos AUT-283; (2) ancla ruta → `load_pbi_body`; (3) opaco → FS `resolve_markdown_by_tracker_ref`; (4) **nuevo** si miss FS y `resolve_target` = `LifecycleTarget::Remote` → `tracker_lifecycle_port::invoke(fetch_issue)` y tomar `description` trim no vacío. |
| **D3** | Detectar Solo-Linear / remoto con `tracker_lifecycle_port::resolve_target` (o `is_remote` equivalente). **No** invocar remoto si el target es `File` o `Unconfigured`. FS gana cuando existe réplica (DoneGate::Both / dual-write). |
| **D4** | Fail-soft: error de `invoke`, descripción vacía o issue ausente → `""` (misión genérica actual). **No** tumbar `workspace_init`. |
| **D5** | Pasar `process_name` de `run` al helper para la cápsula (`invoke(..., process)`). Incluir `project_slug` en el request si ya está en inputs; el puerto (AUT-294) inyecta `project_id` si falta. |
| **D6** | Vacunas `aut286_*`. Oráculo: `sddia-qa run-cargo-test -- -p execute-process --lib aut286`. Ola 0: `oracle-red.log` bajo este `persist_ref` antes del parche. Git solo `skill:git-manager`. KM/`docs/todos/` solo Cúmulo / `Kaizen_Alert_Required`. |

## Solución (parche local; sin blueprint)

### L1 — Fallback remoto en `hydrate_refined_body`

Tras el brazo FS actual (L577–586), si el cuerpo sigue vacío:

```text
match tracker_lifecycle_port::resolve_target(repo, inputs) {
  Ok(LifecycleTarget::Remote { .. }) => {
    let fetched = tracker_lifecycle_port::invoke(
      repo, inputs,
      json!({ "operation": "fetch_issue", "issue_ref": anchor, /* project_slug si hay */ }),
      process_name,
    );
    // Ok + description trim no vacío → return
    // Err / vacío → String::new()  (D4)
  }
  _ => String::new()
}
```

- Reutilizar el shape de `refine_item::fetch_issue` / `snapshot_from_fetch` (solo el campo `description`; no hace falta snapshot completo).
- `distill_mission` sigue aplicando en L847–851 sin cambios.
- No persistir réplica local del issue como efecto secundario de init (fuera de alcance).

### L2 — Firma / cableado en `run`

1. Añadir `process_name: &str` a `hydrate_refined_body` (o capturar en closure local) desde el `process_name` de `run`.
2. Llamada L708 actualizada; resto de peaje / `inputs_with_hydrated_anchors` **sin cambio semántico**.

### L3 — Vacunas unitarias

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **O-1** | Linear lab + issue con `description` + `item_ref` opaco + **sin** markdown local | Misión destilada del `description` remoto; `pbi_ref:` presente |
| **O-2** | Cuerpo explícito (`refined_requirements`) + remoto disponible | Explícito gana (no fetch necesario / no pisa) |
| **O-3** | Markdown local presente + provider linear | FS gana; no depender del remoto para la misión |
| **O-4** | Opaco sin FS y sin tracker remoto (`Unconfigured` / sin slug) | Init OK; misión genérica (fail-soft; no-regresión AUT-283 T4) |
| **O-5** | Remote configurado pero `fetch_issue` falla / description vacía | Init OK; misión genérica |

Nombres sugeridos: `aut286_hydrate_from_linear_fetch`, `aut286_explicit_refined_wins_over_remote`, `aut286_local_markdown_wins_over_remote`, `aut286_remote_miss_fail_soft`.

**Ola 0 (KZ-PRM-01):** capturar rojo del filtro `aut286` **antes** del parche → `{persist_ref}/oracle-red.log`.

```text
sddia-qa run-cargo-test -- -p execute-process --lib aut286
```

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | En Solo-Linear, con solo ancla opaca y description remota destilable, `objectives.md` no usa el fallback `{process} {task}`. | O-1 |
| **AC-2** | Inputs explícitos de cuerpo no se pisan por el fetch. | O-2 |
| **AC-3** | Réplica FS local sigue teniendo precedencia sobre el remoto. | O-3 |
| **AC-4** | Miss remoto / Unconfigured / error de invoke = fail-soft (init no falla). | O-4 / O-5 + `aut283_missing_markdown_fail_soft` verde |
| **AC-5** | `tracker_lifecycle_port` es el único canal remoto (no `std::env` Linear ni HTTP directo desde `workspace_init`). | review diff |
| **AC-6** | Vacunas `aut286_*` verdes; sin `plan.md` / sin proceso nuevo. | filtro `aut286` |

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/engine/execute-process/src/engine/workspace_init.rs` | Fallback `fetch_issue` en `hydrate_refined_body`; cablear `process_name`; tests `aut286_*` |
| `tracker_lifecycle_port.rs` | **Sin cambio** obligatorio (AUT-294 ya inyecta scope) |
| `refine_item/run.rs` | Solo referencia de patrón; no tocar |
| `docs/fixes/aut-286/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores; `oracle-red.log` en Ola 0 |

## Fuera de alcance

- Reabrir AUT-283 salvo colisión de test (mantener D2/D3/D4 FS + fail-soft).
- Escribir/actualizar markdown local como side-effect del fetch de init.
- Cambiar `distill_mission`, AUT-235 relativización, o genoma de proceso.
- Fetch en caminos no-delivery (`process_name` fuera de feature/bug-fix/refactorization) salvo que compartan el mismo helper — el helper puede quedar genérico; no ampliar semántica de peaje.
- Semillas Kaizen / `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).

## Blueprint

No aplica (fix localizado en `hydrate_refined_body` + vacunas). Cascada: Tekton → `implementation.md` / `execution.md`; Argos → `validacion.md`. **No** se materializa `plan.md`.

## Riesgos / no-regresión

- No convertir miss remoto en hard-fail (rompe lab sin fixture / CI sin Linear).
- No invertir precedencia FS→remoto (Both gate con réplica local debe seguir leyendo fichero).
- No bypassear el puerto con llamadas directas al adaptador Linear.
- Tests lab: `SDDIA_LAB_SKIP_GIT=1` + guards EDA existentes; no exigir git-manager en vacunas AUT-286.
- Git solo vía `skill:git-manager`; evidencia nativa / PPR — sin bypass raw destructivo.

## Veredicto de diseño

design-ready — contrato quirúrgico suficiente; `plan.md` no requerido.
