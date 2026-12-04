---
feature_name: aut-166-tekton-headless-shell-resume
created: "2026-12-04"
process: bug-fix
branch_name: fix/aut-166-tekton-headless-shell-resume
persist_ref: docs/fixes/aut-166-tekton-headless-shell-resume
tracker_ref: AUT-166
document_id: PBI-CORE-TEKTON-HEADLESS-SHELL-RESUME
execution_id: "9bab89de-fa30-47d4-89c7-9958907d9ce1"
base: main
base_sha: 3c6bb821
---

# Spec — AUT-166 Tekton headless: Shell Rejected + resume `forge_already_present`

## Problema

En ciclos `bug-fix` / `feature` / `refactorization` con Tekton headless (`SDDIA_AGENT_RUNTIME_COMMAND` → `kalma2-agent-runtime-cursor.py` + MCP Workspace 1×N):

1. **Capacidad.** Cerbero (`cerbero.rs`) solo gobierna `sddia-qa` y `sddia-run.sh --process entity-manager`; deniega `git` y `cargo` en `run_check`. Tekton documenta baseline/oráculos como **NO EJECUTADO (Shell Rejected)** (evidencia AUT-159 `execution.md` L32–36).
2. **Orquestación.** `persist_forge_artifacts_ready` (`lifecycle_phase_action.rs` L55) es existencial (`implementation.md` + `execution.md`). `try_skip_forge_agent_phase` (`executor.rs` L83) emite `skipped` / `forge_already_present` (L105); `barrier_from_phase_entry` no arma barrera con esa razón (L181). Resume convierte un bloqueo de capacidad en skip silencioso y el ciclo alcanza Verificación/Cierre sin oráculos.

Nota de auditoría (refino Mayeuta): la hipótesis del sandbox `antigravity-cli-executor` es incorrecta para este runtime; no interviene en la fase Ejecución observada.

## Causa raíz

| Capa | Hecho verificado @ `3c6bb821` |
|------|-------------------------------|
| Runtime | `kalma2-agent-runtime-cursor.py`: `_ensure_mcp_cli_flags` (≈L249), `is_tekton_execution_phase` (≈L450), aduana «Prohibido Write/Shell…» (≈L1049). |
| Cerbero | `governed_executable_kind` (L92) solo `sddia-qa` / entity-manager; `validate_governed_run_check` deniega `git` (L137–139); test `cargo_denied_even_if_whitelisted_in_manifest` (L197). |
| Git gobernado ya expuesto | MCP `git_status` → `git-manager` (`server.rs`); Tekton no lo usa para baseline. |
| Cargo gobernado | **Ausente**: `sddia-qa` no ofrece subcomando de `cargo test`; Cerbero no debe abrir `cargo` crudo (Filtro A). |
| Skip existencial | `persist_forge_artifacts_ready` no lee el cuerpo de `execution.md`. |
| Resume | `resume_skip_or_block` conserva `forge_already_present` sin revalidar veredicto (test L1681). |

## Solución

Sin forja genómica ni blueprint de proceso. Tres capas locales + tests (MAN-30: la lógica de skip vive en el motor Rust).

### L1 — Predicado de veredicto de Ejecución (`lifecycle_phase_action.rs` + `executor.rs`)

**Contrato de estado (refino locked):** el predicado inspecciona **marcadores canónicos en el cuerpo** de `execution.md` (tras frontmatter), **sin exigir** frontmatter adicional mientras estén presentes:

| Marcador | Semántica |
|----------|-----------|
| `NO EJECUTADO` | Oráculo/baseline no corrido |
| `Shell Rejected` | Denegación de capacidad Shell/MCP |
| `Oráculos pendientes` / `oráculos pendientes` | Sección/lista de oráculos aún debidos |

Matching: substring case-insensitive sobre el cuerpo (strip frontmatter `---`).

API propuesta:

```text
pub fn execution_body_oracles_incomplete(body: &str) -> bool
pub fn persist_execution_oracles_incomplete(repo, inputs) -> bool
  // true si execution.md existe y el cuerpo dispara el predicado
  // false si no hay execution.md o el cuerpo está limpio de marcadores
```

Comportamiento del motor:

| Sitio | Cambio |
|-------|--------|
| `try_skip_forge_agent_phase` | Si `phase_name == "Ejecución"` y `persist_execution_oracles_incomplete` → **no** emitir `forge_already_present` (`None` → re-ejecutar Tekton). Otras fases forge siguen con `persist_forge_artifacts_ready` existencial. |
| `resume_skip_or_block` | Si prior `skipped` + `reason == forge_already_present` y la fase es Ejecución y oráculos incompletos → **`Ok(None)`** (relanzar). Si oráculos completos → conservar skip (AC-2). |
| `maybe_apply_forge_closed` | Exigir `!persist_execution_oracles_incomplete` además de archivos presentes (no sellar `ForgeClosed` con oráculos fallidos). |
| Atajo Verificación que consulta `persist_forge_artifacts_ready` | No tratar forge como listo si oráculos incompletos (misma conjunción). |
| `barrier_from_phase_entry` | Sin cambio para `forge_already_present` legítimo (AC-2). Si se elige barrera explícita en lugar de relaunch: emitir `blocked` con `friction_id` canónico `forge_execution_oracles_incomplete` (ver L1b). |

**L1b — Semántica AC-1 (elección primaria):** **re-ejecución** (predicado abre Tekton otra vez). La barrera con `friction_id: forge_execution_oracles_incomplete` queda como alternativa fail-closed documentada si el runtime devolviera `executed` con cuerpo aún incompleto (post-check opcional en la misma PR solo si el relaunch no basta para el oráculo de integración).

### L2 — Vía gobernada de oráculos en MCP (`sddia-qa` + runtime + Cerbero)

**Git (AC-3a):** la vía ya existe — tool MCP `git_status` → cápsula `git-manager`. Actualizar el prompt/aduana de fase Ejecución en `kalma2-agent-runtime-cursor.py` para **obligar** baseline `git status` vía `git_status` (MCP), nunca Shell/`git`/`run_check git`.

**Cargo test (AC-3b):** nuevo subcomando QA gobernado (JSON/texto auditable, sin abrir `cargo` en Cerbero):

```text
sddia-qa run-cargo-test -- -p <crate> [--lib] [--exact] [<filter>…] [-- --test-threads=N]
```

Requisitos:

- Implementación en `SddIA/tools/sddia-qa` (p. ej. módulo `run_cargo_test.rs`): invoca `cargo test` con argv acotado (deny flags peligrosos: `--manifest-path` fuera de repo, env bypass, shell wrapping).
- Working directory: raíz del repo SddIA (o `SddIA/` según convención del crate `-p`).
- Salida: exit code de cargo + resumen; telemetría vía el camino MCP `run_check` existente.
- Invocación Tekton: `run_check` con `executable: sddia-qa`, `arguments: ["run-cargo-test", ...]`.
- **Cerbero:** `cargo` sigue DENY (`cargo_denied_…` verde). No añadir `cargo` a `governed_executable_kind`. Opcional (no bloqueante): validar que argv de `sddia-qa` que empiece por `run-cargo-test` no escape el subcomando; hoy Cerbero acepta cualquier argv de `sddia-qa`.

**Prompt Tekton (mismo fichero runtime):** en `is_tekton_execution_phase`, listar oráculos obligatorios gobernados:

1. `git_status` (MCP)
2. `run_check` → `sddia-qa run-cargo-test …` según crates del diff/spec
3. Prohibido declarar «ok» / omitir marcadores si algún oráculo no corrió; si falla la vía gobernada, dejar `NO EJECUTADO` / `Shell Rejected` (el motor L1 impedirá skip).

### L3 — Tests rojo→verde (AC-4)

| ID | Dónde | Caso | Expectativa |
|----|-------|------|-------------|
| T1 | `lifecycle_phase_action.rs` | cuerpo con `NO EJECUTADO` / `Shell Rejected` | `execution_body_oracles_incomplete == true` |
| T2 | idem | cuerpo verde (sin marcadores; p. ej. veredicto ok + oráculos citados) | `false` |
| T3 | `executor.rs` | archivos presentes + cuerpo incompleto + fase Ejecución | `try_skip_forge_agent_phase` → `None` |
| T4 | idem | mismos archivos + cuerpo limpio | skip `forge_already_present` (AC-2) |
| T5 | idem | `resume_skip_or_block` prior `forge_already_present` + cuerpo incompleto | `Ok(None)` relaunch |
| T6 | actualizar | `resume_skip_keeps_forge_already_present` | fixture con `execution.md` **completo** (sin marcadores) bajo `persist_ref` |
| T7 | `forge_already_present_skips_barrier` | sin cambio de semántica de barrera para skip legítimo | sigue `None` |
| T8 | `cerbero.rs` | `cargo` / `git` denegados | tests existentes verdes + assert explícito git DENY |
| T9 | `sddia-qa` | `run-cargo-test` argv mínimo / deny flag fuera de allowlist | unit tests del parser |
| T10 | integración ligera | ciclo sintético: incomplete → no Verificación vía skip forge | assert secuencia de statuses (patrón tests barrier existentes) |

Oráculos de forja: `cargo test -p execute-process --lib` (filtros `forge_already_present` / `oracles_incomplete` / `resume_skip`) y `cargo test -p sddia-qa --lib` / `cargo test -p sddia-workspace-server --lib`.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Resume con `execution.md` que contiene `NO EJECUTADO` / `Shell Rejected` (u «oráculos pendientes») **no** produce `forge_already_present`; re-ejecuta Ejecución o barre con `friction_id: forge_execution_oracles_incomplete`. |
| AC-2 | Resume con `execution.md` sin marcadores de incompleto mantiene skip `forge_already_present` (sin regresión de `forge_already_present_skips_barrier` / keep-resume). |
| AC-3 | Tekton en MCP dispone de vía gobernada: `git_status` → git-manager; `run_check` → `sddia-qa run-cargo-test`. Cerbero sigue denegando `git`/`cargo` crudos. |
| AC-4 | Tests T1–T10 rojo→verde; contratos de tests legacy actualizados al nuevo predicado. |
| AC-5 | Un ciclo AUT de prueba (mínimo: fixture de motor + bitácora en `execution.md` de este fix) no alcanza Verificación con oráculos no ejecutados vía skip existencial. |

## Fuera de alcance

- Gate `resume_design_artifacts_missing` sin `persist_ref` (AUT-145).
- Cambio de proveedor LLM o de `antigravity-cli-executor`.
- Fracturas `delivery-close-cycle` (AUT-155 y serie).
- Abrir `cargo`/`git` en Cerbero o bypass por variable de entorno (Filtro A).
- Reescritura íntegra de `{persist}/_agent_handoff.md`.
- Semillas Kaizen en `docs/todos/` (solo `agent:cumulo` / evento).

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/lifecycle_phase_action.rs` | Predicado de marcadores; endurecer `maybe_apply_forge_closed`; tests T1–T2. |
| `SddIA/engine/execute-process/src/engine/executor.rs` | Skip/resume fase Ejecución sensibles a predicado; tests T3–T7/T10; actualizar T6. |
| `SddIA/tools/sddia-qa/src/` (+ `main.rs`) | Subcomando `run-cargo-test` + tests T9. |
| `SddIA/tools/sddia-workspace-server/src/cerbero.rs` | Mantener DENY cargo/git; refuerzo T8 si hace falta. |
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | Prompt Ejecución: oráculos vía `git_status` + `sddia-qa run-cargo-test`. |
| `docs/fixes/aut-166-tekton-headless-shell-resume/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores. |

## Nota blueprint

No se emite `plan.md`: fix quirúrgico sin blueprint genómico; este `spec.md` es el contrato suficiente para Tekton.
