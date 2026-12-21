---
feature_name: aut-317
created: "2026-12-21"
process: bug-fix
phase: execution
branch_name: fix/aut-317
persist_ref: docs/fixes/aut-317
pbi_ref: AUT-317
execution_id: "82706519-d5f6-4cbd-ad14-3a61a0c0019b"
agent: tekton
status: implemented
---

# Implementation — AUT-317

## Cambio

Solo `#[cfg(test)]` en `SddIA/engine/execute-process/src/engine/memory_provider_resolve.rs`:

1. `static ENV_LOCK: OnceLock<Mutex<()>>` + helper `env_lock()` con poison recovery (`unwrap_or_else(|e| e.into_inner())`).
2. `EnvRestore` ampliado a poseer `_guard: MutexGuard<'static, ()>` + `prev: Option<String>`.
3. `capture()` adquiere el Mutex **antes** de leer `SDDIA_MEMORY_PROVIDER`; `Drop` restaura env y luego libera el guard (RAII).

Los 5 tests de precedencia/fallback/fail-closed siguen usando `let _env = EnvRestore::capture();` sin cambios de cuerpo — quedan serializados entre sí.

## Fuera de alcance (respetado)

- Sin mutación productiva de `resolve_memory_tool_id` / vault / bindings.
- Sin `#[ignore]` ni `--test-threads=1` como remedio.
- Sin semillas `docs/todos/`.

## AC mapping

| AC | Estado |
|----|--------|
| AC-1 serialización vía OnceLock+Mutex en EnvRestore | OK |
| AC-2 poison → into_inner | OK |
| AC-3 suite verde en paralelo | OK (Ola 1) |
| AC-4 solo cfg(test) | OK |
| AC-5 asserts intactos | OK |
