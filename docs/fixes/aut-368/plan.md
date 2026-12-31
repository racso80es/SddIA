---
feature_name: aut-368
created: "2026-12-31"
process: bug-fix
phase: design
agent: dedalo
consumer: tekton
persist_ref: docs/fixes/aut-368
pbi_ref: AUT-368
execution_id: "6efce64e-c991-4c2b-9f34-52bf6bcbb75f"
phases:
  - id: paso0
    name: Línea base P7
    status: done
  - id: paso1
    name: Migrar tests inline
    status: done
  - id: paso2
    name: as_of_utc en state
    status: done
  - id: paso3
    name: Marcador or_workspace_file
    status: done
  - id: paso4
    name: Procesos wave-zero / system-deep-audit
    status: done
  - id: paso5
    name: Tests aut368
    status: done
  - id: paso6
    name: Verificación y commit git-manager
    status: done
---

# Plan (blueprint) — AUT-368

Orden obligatorio: primero liberar LOC (P7), luego añadir lógica. Rutas relativas a `SddIA/engine/execute-process/` salvo indicación.

## Paso 0 — Línea base

1. `cargo test -p execute-process aut354_ac3_p7_line_budget` y anotar total (esperado 108998).

## Paso 1 — Migrar tests inline (P7)

1. Crear `tests/phase_invocation_stdio.rs` con los dos tests existentes (`resolves_stdin_json_for_phase`, `nested_stdin_spec_resolves_persist_request`) reescritos contra `execute_process::engine::phase_invocation_stdio::resolve_invocation_payload` (proceso demo en `tempfile::tempdir()` con `SddIA/core/cumulo.paths.json` → `{"directories":{"process":"SddIA/process"}}`).
2. Eliminar `#[cfg(test)] mod tests` de `src/engine/phase_invocation_stdio.rs`.
3. Re-ejecutar P7: debe bajar ~93 líneas.

## Paso 2 — `as_of_utc` en state

`src/engine/workspace.rs`, bloque `if let Some(obj) = state.as_object_mut()` que inserta `execution_id`/`workspace_path`:

```rust
obj.entry("as_of_utc").or_insert_with(|| json!(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)));
```

(ajustar import `json!`/`Value::String` al idioma del fichero; sin sobrescribir si existe).

## Paso 3 — Marcador `or_workspace_file`

`src/engine/phase_invocation_stdio.rs`:

1. `build_from_stdin_spec(repo: &Path, spec, inputs, state)`; propagar `repo` en recursión y desde `resolve_invocation_payload`.
2. Nueva rama (antes de la rama `obj.len() == 1`): si `obj` tiene `from_process_input` **y** `or_workspace_file`:
   - input presente y no `null` → devolverlo;
   - si no → `read_workspace_artifact(repo, inputs, state, name)`.
3. `read_workspace_artifact`: validar nombre plano (rechazar `/`, `\\`, `..`, vacío); ruta `repo.join(workspace_path).join(name)`; ausente → `PHASE2_ARTIFACT_MISSING: {workspace_path}/{name}`; `.json` → parse; resto → `Value::String`.
4. `is_marker_object` incluye `or_workspace_file`.

## Paso 4 — Procesos

`SddIA/process/wave-zero-probe.md` y `SddIA/process/system-deep-audit.md`:

1. Snapshot: `stdin_json` → `stdin_spec`; `as_of: { from_process_state: as_of_utc }`.
2. Persist: `as_of: { from_process_state: as_of_utc }`; `payload` y `narrative_md` con `or_workspace_file` (`audit_report_payload.json`, `narrative.md`).
3. `phases[cognitive_audit].intent`: añadir contrato de salida (“escribe `audit_report_payload.json` y `narrative.md` en el workspace de ejecución”).
4. Cuerpo Markdown §Operación: documentar `as_of_utc` y el encadenado.
5. Recalcular `hash_signature` con `sha256_phases_integrity` (vía verificador de integridad del ecosistema, no a mano).

## Paso 5 — Tests nuevos (en `tests/phase_invocation_stdio.rs`)

- AC-3: con los procesos reales del repo, snapshot y persist resuelven `request.as_of == state.as_of_utc`.
- AC-4/AC-5/AC-6: workspace temporal con/ sin ficheros, input explícito, nombre malicioso, JSON inválido.
- AC-2: idempotencia de `as_of_utc` (si la función de workspace no es invocable públicamente, cubrir vía `run_process` o test de formato mínimo; no añadir API pública solo para test).

## Paso 6 — Verificación local (Tekton) y entrega a Argos

1. `cargo test -p execute-process` (incluye `aut354_*`, `verify_process_integrity`).
2. Reportar total P7 final en evidencia.
3. Commit sólo vía `skill:git-manager` en `fix/aut-368`.

## Condiciones de bloqueo

- P7 > 109000 tras el Paso 3 → `blocked` (no tocar umbral).
- `state` no disponible en `workspace.rs` para resume → documentar y proponer punto alternativo antes de continuar.
