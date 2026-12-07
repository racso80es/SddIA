---
feature_name: aut-185-dcc-fail-closed-early-abort
created: "2026-12-07"
process: feature
purpose: Blueprint mecanizable — corte temprano fail-closed general en delivery_close::run ante aduana previa blocked/failed
base: main
scope: delivery_close::run halt unificado + skips prior_aduana_not_ok + vacunas --lib
branch_name: feat/aut-185-dcc-fail-closed-early-abort
persist_ref: docs/features/aut-185-dcc-fail-closed-early-abort
tracker_ref: AUT-185
document_id: PBI-CORE-DCC-FAIL-CLOSED-EARLY-ABORT
related:
  - AUT-38
  - AUT-130
  - AUT-143
execution_id: "2bcf6dda-24f1-495a-91a3-fb716b922da3"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-185-dcc-fail-closed-early-abort (`AUT-185`)

Laudos bloqueados: `L-SCOPE-HALT`…`L-SCOPE-OUT` (`clarify.md`). Esta spec fija control de flujo, reasons canónicos y oráculos; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Halt solo suite + push | `SddIA/engine/execute-process/src/engine/delivery_close.rs` — `pub fn run`: `halt_after_push` se setea únicamente tras `Gate suite pre-PR` / `Publicación remota` si `dcc_push_terminal_halt(st)` |
| Skip post-halt | Mismo `run`: con flag, solo salta si `dcc_post_push_phase(phase_name) \|\| phase_name == "Publicación remota"` con `reason: "prior_push_not_ok"` |
| Post-push set | `dcc_post_push_phase`: `Apertura en forja` \| `Sello Presentación ECST` \| `Higiene local` |
| Terminal helper | `dcc_push_terminal_halt`: `failed` \| `blocked` |
| Orden canónico | `SddIA/library/codexes/codex-software-engineering/process/delivery-close-cycle.md` v2.1.0 `phases` |
| Vacuna regresión push | test `dcc_push_blocked_skips_post_push_phases_prior_push_not_ok` (shape skipped + `prior_push_not_ok`) |
| Fracturas | `emit_dcc_phase_fractures` solo sobre blocked/failed sin fail_soft; skipped no fracturan (`L-FRACTURE`) |

## 1. Modelo de control de flujo (`AC-1`…`AC-4` / `L-SCOPE-HALT` / `L-EARLY` / `L-SUITE` / `L-BOUNDARY`)

### 1.1 Preferencia de diseño — halt unificado con reason

Reemplazar el booleano único `halt_after_push` por un **halt tipado** que conserve el contrato observable de suite/push:

```rust
/// None = continuar; Some(reason) = saltar el resto del bucle sin execute_phase.
let mut halt_reason: Option<String> = None;
```

Al inicio de cada iteración, **antes** de `execute_phase`:

```text
if let Some(reason) = halt_reason.as_deref() {
  push phase_reports { phase_name, status:"skipped", skipped:true, reason }
  continue
}
```

Tras `execute_phase`, decidir halt:

| Fase que acaba de ejecutarse | `status ∈ {blocked,failed}` | Acción |
|------------------------------|-----------------------------|--------|
| Cualquier fase **estrictamente anterior** a `Publicación remota` **excepto** `Gate suite pre-PR` | sí | `halt_reason = Some("prior_aduana_not_ok:<phase_name>")` |
| `Gate suite pre-PR` | sí | `halt_reason = Some("prior_push_not_ok")` (`L-SUITE` — contrato observable idéntico) |
| `Publicación remota` | sí | `halt_reason = Some("prior_push_not_ok")` (`L-BOUNDARY`) |
| Fases post-push | sí | **no** setear halt por este PBI (comportamiento actual de fractura/fricción sin re-halt genérico) |
| Cualquier fase | `executed` / otros no terminales | no halt |

`<phase_name>` = `name` exacto del manifiesto (p. ej. `Aduana evolution`, `Sello diff validacion`).

### 1.2 Helpers

```rust
fn dcc_push_terminal_halt(status: &str) -> bool; // existente — sin cambio semántico

fn dcc_post_push_phase(phase_name: &str) -> bool; // existente — sin cambio

/// Fases del manifiesto estrictamente anteriores a Publicación remota.
fn dcc_pre_remote_phase(phase_name: &str) -> bool {
    !matches!(
        phase_name,
        "Publicación remota"
            | "Apertura en forja"
            | "Sello Presentación ECST"
            | "Higiene local"
    )
}

fn dcc_skip_report(phase_name: &str, reason: &str) -> Value {
    json!({
        "phase_name": phase_name,
        "status": "skipped",
        "skipped": true,
        "reason": reason,
    })
}

fn dcc_early_abort_reason(phase_name: &str) -> String {
    if phase_name == "Gate suite pre-PR" {
        "prior_push_not_ok".to_string()
    } else {
        format!("prior_aduana_not_ok:{phase_name}")
    }
}
```

Wire post-`execute_phase` (pseudocódigo):

```text
st = entry.status
if dcc_push_terminal_halt(st) {
  if phase_name == "Publicación remota" {
    halt_reason = Some("prior_push_not_ok")
  } else if dcc_pre_remote_phase(phase_name) {
    halt_reason = Some(dcc_early_abort_reason(phase_name))
  }
}
phase_reports.push(entry)
```

**Equivalencia suite/push:** tras suite blocked, las fases restantes del codex v2.1.0 son exactamente `Publicación remota` + post-push; saltarlas todas con `prior_push_not_ok` es observacionalmente idéntico al `halt_after_push` actual (`L-SUITE`). Tras push blocked, solo quedan post-push — idem.

**Fallback permitido (si Tekton prefiere diff mínimo):** conservar `halt_after_push` para suite/push y añadir `halt_early: Option<String>` solo para aduanas pre-remote ≠ suite. El contrato de reasons debe ser el de la tabla §1.1.

### 1.3 Flujo

```mermaid
flowchart TD
  A[phase en manifiesto] --> B{halt_reason set?}
  B -->|sí| C[skip report con reason almacenado\n0 execute_phase]
  B -->|no| D[execute_phase]
  D --> E{status blocked\|failed?}
  E -->|no| F[continuar]
  E -->|sí| G{fase?}
  G -->|pre-remote ≠ suite| H["halt = prior_aduana_not_ok:name"]
  G -->|Gate suite pre-PR| I[halt = prior_push_not_ok]
  G -->|Publicación remota| J[halt = prior_push_not_ok]
  G -->|post-push| F
  H --> K[siguientes iteraciones → skip total]
  I --> K
  J --> L[siguientes → skip post-push]
```

### 1.4 Efectos colaterales prohibidos (`AC-2` / `L-NO-SIDE`)

Tras corte por aduana previa (`prior_aduana_not_ok:*`):

- **0** invocaciones reales de handlers de `Publicación remota`, `Apertura en forja`, `Sello Presentación ECST`.
- Sin push, sin `gh pr`, sin `PullRequest_Presented`.
- Sin reintentar sellos intermedios ni higiene como compensación.
- El corte se decide **en el bucle**, **antes** de `adjudicate_eda_fail_soft_post_physical` (`L-FAILSOFT`).

### 1.5 Fracturas (`L-FRACTURE`)

- No cambiar catálogo de suppressions ni política de `emit_dcc_phase_fractures` salvo lo necesario para que `skipped` no emita fractura (ya implícito).
- La fase causal `blocked`/`failed` conserva el tratamiento actual de fractura/fricción.

## 2. Documentación de proceso (`L-SCOPE-OUT` — sin reordenar)

En `delivery-close-cycle.md` (notas operativas; **sin** reordenar/`rename` de `phases`):

- Documentar invariante fail-closed: aduana previa a Publicación remota en `blocked`/`failed` → resto `skipped` con `prior_aduana_not_ok:<name>`; suite/push conservan `prior_push_not_ok`.
- Bump de `version` documental menor solo si la política del códice lo exige al tocar notas; `hash_signature` **solo** si cambian `phases` (este PBI **no** debe alterar el array `phases` → no recalc salvo drift ajeno).

## 3. Oráculos mecánicos (`AC-1`…`AC-5` / `L-TESTS`)

Vacunas unitarias Rust `--lib` en `execute-process` (módulo `delivery_close`), vía `sddia-qa run-cargo-test` (**sin** `--test` ni bash crudo en MCP).

Preferencia: tests que ejerciten el **bucle** de `run` con manifiesto mínimo sintético + stubs/lab skips, o helper puro extraído del wire de halt si se factoriza para testabilidad. No acoplar a red/gh reales.

| ID | Caso | Expectativa |
|----|------|-------------|
| AC-1a | Manifiesto sintético: fase pre-remote (p. ej. `Aduana evolution`) → `blocked`; fases posteriores presentes incl. Publicación remota / forja / Presentación | posteriores `status:skipped`, `skipped:true`, `reason: "prior_aduana_not_ok:Aduana evolution"` |
| AC-1b | Misma matriz con otra aduana (p. ej. `Gate pre-PR QA` / `Sello diff validacion`) | reason nombra la fase causal exacta |
| AC-2 | Spy/harness o asserts de reports: tras AC-1, 0 entradas `executed`/`failed` en Publicación remota / Apertura / Sello Presentación | solo skipped |
| AC-3a | `Gate suite pre-PR` blocked → restantes con `reason: "prior_push_not_ok"` | sin regresión contrato suite |
| AC-3b | `Publicación remota` failed/blocked → post-push skipped `prior_push_not_ok` | paridad test existente / extender |
| AC-4 | Camino nominal: todas fases `executed` (lab skips OK) | 0 skips introducidos por halt temprano |
| AC-5 | Suite `--lib` verde + paridad documental | `KA-TOR-01`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |

Helpers unitarios adicionales (baratos):

- `dcc_pre_remote_phase` table-driven (true para Snapshot…Gate suite; false para Publicación remota + post-push).
- `dcc_early_abort_reason` (suite → `prior_push_not_ok`; resto pre-remote → `prior_aduana_not_ok:…`).

Captura en rojo previa a cambios productivos: `docs/features/aut-185-dcc-fail-closed-early-abort/oracle-red.log` (Ola 0 / Tekton).

## 4. Archivos locked (touch list)

| Path | Cambio |
|------|--------|
| `SddIA/engine/execute-process/src/engine/delivery_close.rs` | Wire halt unificado (o dual-flag); helpers `dcc_pre_remote_phase` / `dcc_skip_report` / `dcc_early_abort_reason`; vacunas `--lib` |
| `SddIA/library/codexes/codex-software-engineering/process/delivery-close-cycle.md` | Nota operativa fail-closed; **sin** reordenar `phases` |

**Prohibido tocar** (salvo necesidad mínima de compilación de tests): semántica de handlers de aduana individuales, accept-pr / AUT-143 attestation, catálogo de suppressions, fan-out EDA.

## 5. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan Diseño de Blueprint. Sin `*.json` paralelos de fase bajo `persist_ref`. **No** reescribir `_agent_handoff.md`.

## 6. Fuera de alcance (reafirmado)

- Reordenar o renombrar fases del códice `delivery-close-cycle`.
- Nuevos eventos EDA o cambios en `PullRequest_Presented` más allá de no emitirlo tras corte.
- Cambios en accept-pr / atestación diferida AUT-143.
- Relajar o redefinir semántica de aduanas existentes.
- Reabrir laudos Mayeuta `L-SCOPE-HALT`…`L-SCOPE-OUT`.
