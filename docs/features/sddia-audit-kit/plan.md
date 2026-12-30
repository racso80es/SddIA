---
feature_name: sddia-audit-kit
created: "2026-12-30"
updated: "2026-12-30"
process: feature
branch_name: feat/sddia-audit-kit
persist_ref: docs/features/sddia-audit-kit
pbi_ref: AUT-356
document_id: PBI-AUD-2
execution_id: "b31627c0-ef28-4fff-bba8-040a58175b17"
norm_ref: features-documentation-pattern
agent: dedalo
phase: implementacion-ide
spec_ref: docs/features/sddia-audit-kit/spec.md
status: implementation-done-pre-resume
depends_on:
  - AUT-355
---

# Plan de implementación — sddia-audit-kit

Blueprint ejecutable para Tekton. Cada tarea cita la sección de `spec.md` que la gobierna y su gate de salida. Orden estricto: no avanzar con un gate en rojo.

## Superficie de cambio (cerrada)

| Ruta | Acción |
|------|--------|
| `SddIA/tools/sddia-audit-kit/Cargo.toml` | crear |
| `SddIA/tools/sddia-audit-kit/src/{main,lib,ops,error,clock,sanitize,canal1,git_window,snapshot,store,persist}.rs` | crear |
| `SddIA/tools/sddia-audit-kit.md` | crear |
| `SddIA/tools/index.md` | +1 fila catálogo |
| `SddIA/Cargo.toml` | +1 entrada `default-members` |
| `SddIA/Cargo.lock` | regenerado por cargo (sin crates externos nuevos) |
| `docs/features/sddia-audit-kit/*` | artefactos de ciclo |

Cualquier otra ruta ⇒ parar y escalar (P7).

## Tareas

| # | Tarea | Spec | Gate de salida |
|---|-------|------|----------------|
| T0 | Pre-vuelo: `git_status` vía `skill:git-manager`; confirmar rama `feat/sddia-audit-kit` y árbol solo con artefactos de ciclo | §0 | estado limpio salvo `docs/` | done |
| T1 | Scaffold: `Cargo.toml` (lib + bin, 5 deps), `main.rs` delgado, `lib.rs` con `validate_meta`/`extract_request`/`run`, `ops.rs` con `CapsuleOp` + DTOs, `error.rs`. Registrar en `default-members` | §2, §3, §7.3 | `cargo build -p sddia-audit-kit` OK; O-META-1..4, O-DEPS verdes | done |
| T2 | `clock.rs`: parser estricto, civil days, `minus_days`, `year_month`, `to_rfc3339_z` | §6 | O-PER-8, O-CLOCK + tests unitarios de bordes (bisiesto, offset, cruce de año) | done |
| T3 | `sanitize.rs`: tokenizador, DA-2 (marcadores host ensamblados en runtime), catálogo de secretos, contadores, idempotencia | §4.5 | O-SAN-1, O-DA2-SRC, O-P7-2 | done |
| T4 | `git_window.rs`: ventana semiabierta, scope por segmento, orden, agregado | §4.4 | O-SNAP-5 | done |
| T5 | `canal1.rs`: `Canal1Source`, `SealedQaBinary` (resolución Cúmulo + testigo, spawn con hilo lector + timeout, clasificación). Verificación manual: ejecutar el binario sellado `sddia-qa <sub> --json` para los 7 subcomandos y anotar en `execution.md` cuáles emiten JSON (sin modificar `sddia-qa`) | §4.3 | O-SNAP-6, O-P7-1 | done |
| T6 | `snapshot.rs`: orquestación, gaps, response, saneado único final | §4.2, §4.6 | O-SNAP-1..4 | done |
| T7 | `store.rs`: `LocalAuditDualStore` (guard_locator + symlinks, write con idempotencia y rollback, read 3 modos, validate, patch_state/seal rechazados) | §5.4, §5.5 | O-PER-4..7, O-PER-9, O-ECR | done |
| T8 | `persist.rs`: pipeline completo + response | §5.1–§5.3 | O-PER-1..3 | done |
| T9 | Manifiesto `SddIA/tools/sddia-audit-kit.md` + fila en `SddIA/tools/index.md` | §7.1, §7.2 | `sddia-qa verify-tools-index --json` ⇒ `success: true` | done |
| T10 | Suite: `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-audit-kit -p sddia-audit-contracts --lib` | §9 | verde (AC-5) | done |
| T11 | Forja selectiva release + debug con `CARGO_TARGET_DIR=SddIA/target`; resellado ambos perfiles (`--seal-capsules`, `names`, `write_genome: false`, `write_witness: true`, inputs en `/tmp/`) incluyendo dependientes stale si los hubiera | §8 | binarios + testigos `.sha256` en ambos perfiles | done |
| T12 | Verificación Canal 1: `verify-compiled-capsules --json` (invariante por campos), `verify-contracts-parity --json` | §10 | AC-4, AC-5, AC-6 | done |
| T13 | Smoke de despacho: `tool:sddia-audit-kit#snapshot` vía `sddia-invoke` (preferencia nativa) con `as_of` fijo y sin `git_log_stat`; `#persist` con payload mínimo y `execution_id` de smoke en `.SddIA/audits/` | §7.4 | envelopes `success: true`; salida snapshot sin marcadores host ni secretos; par `.json`+`.md` creado. Si la aduana no despacha nativo ⇒ **blocked** | done |
| T14 | Barrera P7: `diff_name_only` (git-manager) contra `main`; lectura de `SddIA/tools/sddia-qa/Cargo.toml` | §10 | solo superficie cerrada; 0 deps prohibidas (AC-7) | done |
| T15 | Artefactos de ciclo: `execution.md` (evidencia T5/T11–T14), `validacion.md` | norma | Tekton/Argos; sin `docs/todos/` | done |

## Notas para Tekton

- El artefacto de smoke de T13 queda bajo `.SddIA/audits/` (instancia, no versionado por el PR salvo que la política de instancia lo indique); no limpiar con Git.
- `Cargo.lock`: aceptar el delta generado por cargo; si aparecen crates externos nuevos ⇒ parar (viola D-DEPS).
- No añadir `[dev-dependencies]`: los tests usan `std::env::temp_dir()`.
- Literales de marcadores host en código productivo: ensamblar en runtime (convención `repo_baseline_status::host_marker`); en `#[cfg(test)]` se permiten literales.
- Kaizen detectado (clave Cúmulo para `.SddIA/audits`; op `log` en git-manager): **no** materializar; queda para `agent:cumulo` / `Kaizen_Alert_Required`.

## Trazabilidad AC → tareas

| AC | Tareas |
|----|--------|
| AC-1 | T1, T9 |
| AC-2 | T2–T6, T13 |
| AC-3 | T7, T8, T13 |
| AC-4 | T11 |
| AC-5 | T10, T12 |
| AC-6 | T12 |
| AC-7 | T14 |
