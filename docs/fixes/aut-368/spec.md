---
feature_name: aut-368
created: "2026-12-31"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-368
persist_ref: docs/fixes/aut-368
pbi_ref: AUT-368
execution_id: "6efce64e-c991-4c2b-9f34-52bf6bcbb75f"
status: ready_for_execution
---

# Spec — AUT-368: `as_of` real y encadenado Fase 2 → Fase 3 en auditorías

> Fuente del PBI: semilla de `objectives.md` (el fichero `AUT-368` no fue localizable vía MCP en la raíz del piloto ni en el cwd neutro; se usa la semilla como SSOT).

## 1. Diagnóstico (evidencia leída)

| # | Defecto | Evidencia |
|---|---------|-----------|
| D1 | `as_of: 1970-01-01T00:00:00Z` literal en snapshot y persist | `SddIA/process/wave-zero-probe.md`, `SddIA/process/system-deep-audit.md` (frontmatter `phase_invocations`, 2 ocurrencias por fichero) |
| D2 | El snapshot usa `stdin_json`, que se envía **literal** sin resolver marcadores | `engine/execute-process/src/engine/phase_invocation_stdio.rs` → `resolve_invocation_payload` devuelve `lit.clone()` |
| D3 | Consecuencia en disco: `persist` deriva `YYYY-MM` de `as_of` → informes bajo `.SddIA/audits/1970-01/<execution_id>/` | `tools/sddia-audit-kit/src/persist.rs` (`parse(&req.as_of)?.year_month()`) |
| D4 | Fase 3 (`Persist report`) solo lee `audit_report_payload` / `narrative_md` de `process_inputs`; nadie los produce desde Fase 2 → `from_process_input missing` o carga manual | `phase_invocation_stdio.rs::resolve_from_process_input`; ambos inputs están en `DEFAULTABLE` (`core/resolver.rs`) |
| D5 | Fase 2 (`agent:argos`, `read_only`) no tiene contrato de salida; el guard sí permite escribir dentro del workspace | `engine/read_only_phase_guard.rs::path_allowed_during_read_only` |

Restricciones duras:

- **Cápsula sin reloj:** `sddia-audit-kit` declara “0 reloj en salida determinista” → el timestamp lo inyecta el **orquestador**, nunca la cápsula.
- **P7:** `aut354_oracles.rs::aut354_ac3_p7_line_budget` cuenta `*.rs` + `Cargo.toml` del crate `execute-process` **excluyendo `tests/`** (pero incluyendo módulos `#[cfg(test)]` inline). Estado: 108998/109000 → margen 2 líneas.
- `hash_signature` de procesos = `sha256_phases_integrity(phases)` (`verify_process_integrity.rs`): cualquier cambio en `phases` exige recalcular.

## 2. Diseño del fix

### 2.1 `as_of` único por ejecución (orquestador)

- En `engine/workspace.rs`, junto a la inserción de `execution_id` / `workspace_path` en `state`, insertar `as_of_utc` **solo si no existe** (idempotente para `resume`):
  `chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)` → formato `YYYY-MM-DDTHH:MM:SSZ` (compatible con `sddia-audit-kit::clock::parse`).
- Un único valor por `execution_id`: snapshot y persist comparten el mismo `as_of` (coherencia `YYYY-MM` del directorio de auditoría).

### 2.2 Procesos: de literal a marcador

En **ambos** procesos (`wave-zero-probe`, `system-deep-audit`):

- Fase `Deterministic snapshot`: `stdin_json` → `stdin_spec` (mismo contenido) con `as_of: { from_process_state: as_of_utc }`. `stdin_spec` con valores literales ya se resuelve idénticamente (sin coste de motor).
- Fase `Persist report`: `as_of: { from_process_state: as_of_utc }`.
- Fase `Persist report`: encadenado Fase 2 → Fase 3:
  - `payload: { from_process_input: audit_report_payload, or_workspace_file: audit_report_payload.json }`
  - `narrative_md: { from_process_input: narrative_md, or_workspace_file: narrative.md }`
- Fase `cognitive_audit` (`intent`): declarar contrato de salida de Argos: escribir `audit_report_payload.json` (JSON `AuditReportPayload`) y `narrative.md` en la raíz del workspace de ejecución (`.SddIA/workspaces/{process_name}/{execution_id}/`). Permitido por el guard `read_only`.
- Recalcular `hash_signature` (cambian los `intent` de `phases`).
- El literal `1970-01-01T00:00:00Z` debe desaparecer de `SddIA/process/`.

### 2.3 Motor: marcador `or_workspace_file` (`phase_invocation_stdio.rs`)

Semántica (precedencia determinista):

1. Si `process_inputs[from_process_input]` existe y no es `null` → se usa (retrocompatible con invocación manual).
2. Si no, y hay `or_workspace_file: <nombre>` → leer `{repo}/{workspace_path}/{nombre}` (`workspace_path` de `state`, fallback `inputs`):
   - extensión `.json` → `serde_json::from_str` (error tipado si inválido);
   - otra extensión → `Value::String` con el contenido UTF-8.
3. Si falta el fichero → `Err("PHASE2_ARTIFACT_MISSING: <ruta relativa>")` → con `on_error: abort` aborta la fase (no éxito inventado).

Seguridad: `<nombre>` debe ser un nombre de fichero plano (sin `/`, `\\`, `..`); si no → `Err("or_workspace_file: nombre inválido")`. Sin lectura fuera del workspace.

Cambio de firma: `build_from_stdin_spec` recibe `repo: &Path` (ya disponible en `resolve_invocation_payload`). `is_marker_object` reconoce `or_workspace_file`. La rama `obj.len() == 1` de `from_process_input` se mantiene; el par `{from_process_input, or_workspace_file}` se trata en una rama dedicada.

### 2.4 Presupuesto P7 (obligatorio, LOC-negativo)

- Mover el módulo `#[cfg(test)] mod tests` inline de `phase_invocation_stdio.rs` (~93 líneas) a `engine/execute-process/tests/phase_invocation_stdio.rs` (fuera del cómputo P7), reescrito contra la API pública `execute_process::engine::phase_invocation_stdio::resolve_invocation_payload` (repo temporal con `cumulo.paths.json` + proceso demo, patrón ya usado en el test existente).
- Neto estimado en `src/`: −93 (tests) + ~30 (marcador) + ~2 (`as_of_utc`) ≈ **−60 LOC** → ~108940 ≤ 109000.
- Prohibido: subir `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0`, compactar código ajeno al fix o mover lógica productiva a `tests/`.

## 3. Fuera de alcance

- `sddia-audit-kit` (sin cambios: sigue sin reloj).
- Generación del contenido de la auditoría por Argos (solo se fija el contrato de salida).
- Otros procesos con `phase_invocations`.

## 4. Criterios de aceptación

| AC | Criterio | Oráculo |
|----|----------|---------|
| AC-1 | 0 ocurrencias de `1970-01-01T00:00:00Z` en `SddIA/process/wave-zero-probe.md` y `system-deep-audit.md` | búsqueda literal |
| AC-2 | `state.as_of_utc` se fija una vez por ejecución, RFC3339 `Z` sin fracción, y no se sobrescribe si ya existe | test unitario/integración en `tests/` |
| AC-3 | Snapshot y persist resuelven el **mismo** `as_of` desde `from_process_state: as_of_utc` | test de `resolve_invocation_payload` con ambos procesos reales |
| AC-4 | Sin inputs manuales, persist toma `payload` de `audit_report_payload.json` (objeto JSON) y `narrative_md` de `narrative.md` (string) del workspace | test integración con workspace temporal |
| AC-5 | Input explícito en `process_inputs` tiene precedencia sobre el fichero de workspace | test |
| AC-6 | Fichero ausente → `PHASE2_ARTIFACT_MISSING`; nombre con `/` o `..` → error; JSON inválido → error | tests |
| AC-7 | `aut354_ac3_p7_line_budget` verde (≤109000) y el total reportado en evidencia | `cargo test -p execute-process aut354` |
| AC-8 | `verify_process_integrity` verde (hash_signature recalculado) | CLI integridad / test |
| AC-9 | Tests previos de `phase_invocation_stdio` siguen cubiertos (migrados, no eliminados) y `rust-warning-gate` sin warnings nuevos | `cargo test -p execute-process` |

## 5. Riesgos

- **Resume:** si `state` no se rehidrata en resume, `as_of_utc` cambiaría entre fases; mitigación: inserción idempotente + (si el runtime persiste `state`) se conserva. Tekton debe verificar en qué punto se rehidrata `state` y documentarlo en evidencia.
- **Argos no produce artefactos:** Fase 3 aborta con `PHASE2_ARTIFACT_MISSING` (fallo explícito, no silencioso).
- **Margen P7:** si el neto real supera el presupuesto, Tekton debe detenerse y reportar `blocked`, no ajustar el umbral.
