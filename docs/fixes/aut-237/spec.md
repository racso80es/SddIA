---
feature_name: aut-237
created: "2026-12-13"
process: bug-fix
phase: design
branch_name: fix/aut-237
persist_ref: docs/fixes/aut-237
tracker_ref: AUT-237
execution_id: "f0179f11-dad3-4104-a71a-50fc6b543ded"
priority: high
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
---

# Spec — AUT-237: omitir `bug_summary` en resume bug-fix con workspace inicializado

Entrada: `objectives.md` + semilla orquestador (INPUT_VALIDATION en reanudaciones).
Fix quirúrgico en validación de inputs del motor genérico. **No** se emite `plan.md`: sin blueprint genómico ni mutación del proceso `bug-fix.md`; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / `persist_ref` / `execution_id` / rama alineados |
| Semilla orquestador | OK — resume exige `bug_summary` pese a `phase_reports` |
| Código vivo | OK — anclas abajo (`resolver.rs`, `executor.rs`, `execution_registry.rs`, `defaults.rs`, `workspace_init.rs`, genoma `bug-fix.md`) |
| Corrida oráculo en esta sesión Dedalo | **No materializada** — `cargo`/`sddia-qa`/`rg` bloqueados por aduana shell; Ola 0 obligatoria en Ejecución (Tekton) |
| `plan.md` | **No emitido** — fix de handler/validación existente |

## Problema

`validate_process_inputs` trata `bug_summary` como obligatorio siempre que esté declarado en el schema de `bug-fix` y no figure en `RUNTIME_INJECTED` / `DEFAULTABLE`. En reanudaciones (`resume: true`) con workspace ya materializado (`phase_reports.json` presente, p. ej. `workspace_init` executed), la semilla ya vive en `objectives.md` / contexto de ciclo, pero la validación **falla antes** de cargar reports:

```text
apply_deterministic_process_defaults
  → validate_process_inputs          ★ INPUT_VALIDATION missing: bug_summary
  → bootstrap_workspace
  → resume_requested + load_phase_reports   (nunca se alcanza si falta seed)
```

Asimetría con `feature`: `refined_requirements` está en `DEFAULTABLE` (+ alias `description`); `bug_summary` no. Impacto: reentrada IDE/orquestador a un bug-fix vivo queda bloqueada aunque el workspace esté sano.

## Reproducción (locked)

1. Workspace bug-fix existente con `phase_reports.json` (al menos `workspace_init` executed) y `persist_ref` con `objectives.md`.
2. Invocar motor genérico / `execute-process` con `process: bug-fix`, `resume: true`, `execution_id` del workspace, **sin** `bug_summary` (ni string vacío).
3. Observar error `INPUT_VALIDATION` con `missing: ["bug_summary"]`.
4. Contraste: mismo payload **con** `bug_summary` no vacío → pasa validación y entra en lógica de resume.

Ancla de pipeline (`executor::run_generic`):

```text
L992  apply_deterministic_process_defaults
L993  validate_process_inputs(...)          ★ ciego a resume / phase_reports
L1011 bootstrap_workspace
L1014 do_resume = resume_requested
L1026–1033 load_phase_reports solo si do_resume
```

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Schema | `bug-fix.md` declara `bug_summary` en `inputs` (semilla de Diseño). |
| Resolver | `DEFAULTABLE` **no** incluye `bug_summary` (`resolver.rs` L22–38). |
| Validación | Keys no injected/defaultable → required; blank/`null`/ausente → missing (`L240–287`). |
| Alias feature | Solo `description` → `refined_requirements` (`L267–274`); sin paridad para bug-fix. |
| Defaults | `apply_deterministic_process_defaults` rellena branch/persist; **no** toca `bug_summary` (`defaults.rs` L154–195). |
| Orden | Validate **antes** de bootstrap/resume/load reports (`executor.rs` L992–1033). |
| Resume | Solo gobierna skip/relanzamiento de fases (`resume_skip_or_block`); **0** efecto sobre required inputs. |
| workspace_init | Acepta semilla `pbi_body` \| `bug_summary` \| … para `objectives.md` (≈L518–521); más laxo que el resolver en arranque. |

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1** | **Prohibido** meter `bug_summary` en `DEFAULTABLE` global: arranques nuevos (executor/resolver sin workspace inicializado) deben seguir exigiendo la semilla. |
| **D2** | Omitir `bug_summary` del conjunto *required* **solo** cuando haya evidencia de **workspace inicializado**: `resume: true` **y** `phase_reports.json` cargable con ≥1 entrada (preferible: report `phase_id == workspace_init` con `status` ∈ {`executed`,`skipped`} que demuestre init consumido). Sin reports / resume falso → fail-closed (sigue obligatorio). |
| **D3** | Peek de reports **antes** de `validate_process_inputs` en `executor::run_generic` (resolver path workspace vía template + `execution_id` / lookup `active-executions` si hace falta). No esperar a `bootstrap_workspace` para decidir la exención. |
| **D4** | API preferida: extender `validate_process_inputs` con contexto explícito (p. ej. `InputValidationContext { waive_seed_keys: &["bug_summary"] }` o `workspace_initialized: bool`) en lugar de flags mágicos en el JSON de inputs. Callers sin contexto = comportamiento actual. |
| **D5** | Vacunas `aut237_*`. Ola 0: `oracle-red.log` bajo `persist_ref` **antes** del parche productivo. Sin mutar genoma `bug-fix.md` ni debilitar INPUT_VALIDATION en arranque. |

## Solución

### L1 — Evidencia de workspace inicializado (`execution_registry` / helper)

Añadir helper (nombre orientativo) reutilizable:

```text
pub fn workspace_initialized_for_seed_waiver(workspace_path: &str) -> bool
```

- `load_phase_reports(ws)` → `Some(arr)` no vacío.
- Criterio estricto preferido: existe report con `phase_id == "workspace_init"` y status terminal de init (`executed` o `skipped` con razón de resume ya ejecutado).
- Criterio mínimo aceptable (si el estricto complica fixtures): `arr` no vacío **y** `resume_requested` ya true en el caller.
- Fail-closed: path vacío, fichero ausente, JSON inválido → `false`.

Resolución de path **pre-bootstrap** (en executor):

1. Si inputs traen `workspace_path` usable → usarlo.
2. Else expandir `workspace_template` del process_def con `process_name` + `execution_id`.
3. Else `lookup_active_execution(repo, execution_id)` → `workspace_path`.
4. Si no hay path → no waivar.

### L2 — Exención condicionada en `validate_process_inputs` (AC-1, AC-2, AC-3)

```text
validate_process_inputs(def, inputs, canonical, ctx?)
  required = declared - injected - defaultable
  if ctx.waive_bug_summary (o canonical == "bug-fix" && ctx.workspace_initialized):
      missing.retain(|k| k != "bug_summary")
  // resto igual (incl. alias description → refined_requirements)
```

- **No** marcar `bug_summary` defaultable en la constante.
- Call sites productivos sin ctx: firma compatible (default `ctx = none` / overload) — comportamiento idéntico al actual.
- `executor::run_generic`: calcular `waive = resume_requested(&inputs) && workspace_initialized_for_seed_waiver(ws)` **después** de defaults y **antes** de validate; pasar ctx.
- `residual_runner` / `delivery_close` / `entity_manager` / smoke: sin waiver salvo que en el futuro reutilicen el mismo helper con evidencia real (fuera de alcance forzar waiver allí).

### L3 — Vacunas (AC-4 + Ola 0/1)

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T-NEW-1** | Def bug-fix mínima + inputs sin `bug_summary`, sin resume / sin reports | `Err` INPUT_VALIDATION con `missing` ⊇ `bug_summary` |
| **T-RESUME-1** | Tempdir con `phase_reports.json` (`workspace_init` executed) + inputs `resume: true` sin `bug_summary` + ctx waiver | `Ok(())` |
| **T-RESUME-2** | `resume: true` **sin** `phase_reports` / arr vacío | `Err` INPUT_VALIDATION (`bug_summary` sigue missing) |
| **T-FEATURE-1** | Regresión: `refined_requirements` / process-creator defaultable intactos | verde |

Nombres sugeridos: `aut237_bug_summary_required_on_fresh_start`, `aut237_bug_summary_waived_on_resume_with_phase_reports`, `aut237_bug_summary_still_required_resume_without_reports`.

**Ola 0 (KZ-PRM-01):** capturar rojo del filtro `aut237` **antes** del parche:

```text
sddia-qa run-cargo-test -- -p execute-process --lib aut237
```

Log → `docs/fixes/aut-237/oracle-red.log`.

### L4 — Higiene de entrega

| Gate | Criterio |
|------|----------|
| Tests | `0` fallos filtro `aut237` + no romper suite `resolver` / resume executor |
| Arranque nuevo | Sin `bug_summary` → sigue INPUT_VALIDATION |
| Resume + init | Sin `bug_summary` → no INPUT_VALIDATION por esa key |
| Genoma | **0** mutación Forja (`process/bug-fix.md`, agents, norms) |
| Alcance | `resolver.rs` + helper registry + cableado `executor.rs` (+ tests); no reordenar todo el pipeline salvo el peek pre-validate |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Arranque nuevo bug-fix sin `bug_summary` → `INPUT_VALIDATION` / missing incluye `bug_summary`. | T-NEW-1 |
| **AC-2** | `resume: true` + workspace con `phase_reports` (init evidenciado) sin `bug_summary` → validación OK. | T-RESUME-1 |
| **AC-3** | `resume: true` sin evidencia de workspace inicializado → sigue exigiendo `bug_summary`. | T-RESUME-2 |
| **AC-4** | Vacunas `aut237_*` verdes vía `sddia-qa run-cargo-test -- -p execute-process --lib aut237`. | comando QA |
| **AC-5** | `bug_summary` **no** añadido a `DEFAULTABLE`; genoma `bug-fix.md` sin cambio de schema. | diff |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/core/resolver.rs` | Contexto/exención condicionada `bug_summary`; tests `aut237_*` unitarios de validate |
| `SddIA/engine/execute-process/src/engine/execution_registry.rs` | Helper `workspace_initialized_for_seed_waiver` (+ test roundtrip mínimo si no cubierto) |
| `SddIA/engine/execute-process/src/engine/executor.rs` | Peek pre-validate + pasar ctx; opcional test de integración ligero del waiver en `run_generic` si el harness lo permite sin git real |
| `SddIA/engine/execute-process/src/core/defaults.rs` | **Sin cambio** productivo |
| `SddIA/library/.../process/bug-fix.md` | **Fuera de alcance** |
| `docs/fixes/aut-237/` | `oracle-red.log` (Ola 0); `implementation.md` / `execution.md` / `validacion.md` en fases posteriores |

## Fuera de alcance

- Añadir `bug_summary` a `DEFAULTABLE`.
- Relajar `workspace_init` / alinear `fix_name` como sustituto en el resolver para arranques nuevos (contrato init ya documenta `bug_summary\|fix_name`; no mezclar con AUT-237).
- Hidratar automáticamente `bug_summary` desde `objectives.md` (waive ≠ backfill; backfill opcional fail-soft no requerido).
- Cambiar semántica de `resume_skip_or_block` / fases.
- Mutar `residual_runner` salvo ajuste de firma de validate (pasar ctx vacío).
- Forja genómica / `entity-manager` / semillas `docs/todos/`.

## Riesgos / no-regresión

- Peek path incorrecto → falso negativo (sigue exigiendo seed) preferible a falso positivo (waive sin init).
- `flush_reports` post-bootstrap no debe confundirse con evidencia *previa*; el waiver usa solo reports **ya** en disco.
- Callers que llamen validate sin actualizar firma: mantener default sin waiver.
- No castrar INPUT_VALIDATION genérico para otras keys.

## Dependencias

| Ítem | Relación |
|------|----------|
| `execution_registry::resume_requested` / `load_phase_reports` | evidencia + flag resume |
| MAN-59 / `defaults.rs` | defaults pre-validate intactos |
| AUT-166 / resume fases | orthogonal; no tocar skip logic |
| Asimetría `refined_requirements` DEFAULTABLE | referencia de producto; no copiar a DEFAULTABLE |

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | AUT-237 / `docs/fixes/aut-237/objectives.md` |
| Validate | `resolver.rs` L22–38, L240–287 |
| Pipeline | `executor.rs` L992–1033 |
| Resume flag / reports | `execution_registry.rs` L46–51, L64–89 |
| Genoma inputs | `codex-software-engineering/process/bug-fix.md` inputs + § Precedencia Dedalo |
| Oráculo | `sddia-qa run-cargo-test -- -p execute-process --lib aut237` |

## Nota blueprint

No se emite `plan.md`: cambio acotado a exención condicionada de seed en validación + peek de workspace inicializado + vacunas. Contrato completo (Ola 0/1, L1–L4, AC-1..5) en este `spec.md`.
