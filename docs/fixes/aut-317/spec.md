---
feature_name: aut-317
created: "2026-12-21"
process: bug-fix
phase: design
branch_name: fix/aut-317
persist_ref: docs/fixes/aut-317
pbi_ref: AUT-317
tracker_ref: AUT-317
priority: medium
effort_est: S
value_class: HIGIENE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-243
  - MAN-36
execution_id: "82706519-d5f6-4cbd-ad14-3a61a0c0019b"
---

# Spec — AUT-317: serializar EnvRestore en `memory_provider_resolve` tests

Entrada: `objectives.md` + semilla orquestador (race en `SDDIA_MEMORY_PROVIDER` vía `EnvRestore` sin Mutex).
Fix **solo `#[cfg(test)]`** en un módulo. **No** se emite `plan.md`: sin blueprint genómico ni mutación productiva; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / rama / `execution_id` / semilla OnceLock+Mutex+poison |
| Semilla orquestador | OK — L130–L142 (`EnvRestore`), L195–L260 (5 tests que mutan env) |
| Código vivo `memory_provider_resolve.rs` | OK — anclas abajo |
| Corrida `--lib` en esta sesión Dedalo | **No materializada** — aduana shell MCP no expone `cargo`/`sddia-qa` aquí; Ola 0 obligatoria en Ejecución (Tekton) |

## Problema

Los tests de `memory_provider_resolve::tests` que ejercitan precedencia MAN-36 mutan la variable de proceso `SDDIA_MEMORY_PROVIDER` (`ENV_MEMORY_PROVIDER`) vía `EnvRestore` + `set_var` / `remove_var` **sin** serialización entre hilos.

Con `cargo test` en paralelo (default), dos o más de esos tests pueden:

1. Capturar/restaurar valores distintos del mismo env global.
2. Leer `resolve_memory_tool_id` bajo un valor ajeno → asserts flaky (`so-tool` / `instance-tool` / `global-tool` / binding / unresolved).

Impacto: flaky en `execute-process --lib`; contaminan baseline/oráculos ajenos.

## Reproducción (locked)

```text
# En paralelo (default threads) — stress del módulo:
sddia-qa run-cargo-test -- -p execute-process --lib memory_provider_resolve

# Filtros de los 5 tests que mutan env:
sddia-qa run-cargo-test -- -p execute-process --lib \
  memory_provider_resolve::tests::precedence_so_over_instance_and_binding
sddia-qa run-cargo-test -- -p execute-process --lib \
  memory_provider_resolve::tests::precedence_instance_over_global_and_binding
sddia-qa run-cargo-test -- -p execute-process --lib \
  memory_provider_resolve::tests::precedence_global_over_binding
sddia-qa run-cargo-test -- -p execute-process --lib \
  memory_provider_resolve::tests::binding_fallback_normalizes_default_provider
sddia-qa run-cargo-test -- -p execute-process --lib \
  memory_provider_resolve::tests::fail_closed_without_binding_row
```

Ola 0: capturar salida (idealmente bajo contención / repetición) → `{persist_ref}/oracle-red.log` **antes** de editar, o documentar flaky observado si el rojo no es determinista en una sola corrida.

## Causa raíz

### V1 — `EnvRestore` sin exclusión mutua sobre env de proceso

| Pieza | Hecho verificado |
|-------|------------------|
| Helper | `EnvRestore::capture` (≈L130–L134) lee `std::env::var(ENV_MEMORY_PROVIDER)` y guarda `Option<String>`. |
| Drop | `Drop for EnvRestore` (≈L136–L142) hace `set_var` o `remove_var` — **sin** lock. |
| Mutación en tests | Los 5 tests de precedencia/fallback/fail-closed (≈L195–L260) llaman `let _env = EnvRestore::capture()` y luego `set_var` / `remove_var` sobre la misma clave. |
| Tests fuera del quinteto | `normalize_strips_tool_prefix` y `ac1_oracle_no_hardcoded_adapter_in_productive_surfaces` **no** tocan env — no requieren el lock. |
| Productivo | `resolve_memory_tool_id` / `normalize_memory_provider` no introducen el race; el race es **solo** harness de test. |

Cadena:

```text
test A: capture → set_var("tool:so-tool") → resolve …
test B (paralelo): capture → remove_var → resolve …
  → A lee vacía o B restaura valor de A
  → assert flaky / env residual para el siguiente test
```

## Directrices (D1–D6)

| ID | Decisión |
|----|----------|
| **D1** | **Solo `#[cfg(test)]`** en `memory_provider_resolve.rs`. Prohibido cambiar semántica productiva MAN-36, `#[ignore]`, o forzar `--test-threads=1` como “fix”. |
| **D2** | Introducir `static ENV_LOCK: OnceLock<Mutex<()>>` (o nombre equivalente) en el módulo `tests`. Adquisición con recuperación de poison: `.lock().unwrap_or_else(|e| e.into_inner())`. |
| **D3** | Integrar el guard en `EnvRestore` (RAII): `capture()` adquiere el Mutex **antes** de leer el env; el `MutexGuard` vive hasta `Drop` (después de restaurar). Así los 5 tests quedan serializados sin tocar cada cuerpo de test. |
| **D4** | No ampliar a `ParallelLabGuard` / crate nuevo salvo que Tekton demuestre contención con **otros** módulos sobre la misma clave; alcance semilla = este módulo. |
| **D5** | Conservar asserts de negocio existentes (precedencia SO > instance > global > binding; fail-closed unresolved). |
| **D6** | Ola 0 (`oracle-red.log` o nota de flaky) antes del parche; Ola 1 = filtro `memory_provider_resolve` verde en paralelo (sin `--test-threads=1`). |

## Solución

### F1 — Lock + RAII en `EnvRestore` (`#[cfg(test)]`)

En `mod tests` de `memory_provider_resolve.rs`:

1. `use std::sync::{Mutex, MutexGuard, OnceLock};`
2. `static ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();`
3. Helper interno opcional:

```text
fn env_lock() -> MutexGuard<'static, ()> {
    ENV_LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
```

4. Ampliar `EnvRestore` para poseer el guard:

```text
struct EnvRestore {
    _guard: MutexGuard<'static, ()>,
    prev: Option<String>,
}

fn capture() -> Self {
    let _guard = env_lock();
    let prev = std::env::var(ENV_MEMORY_PROVIDER).ok();
    Self { _guard, prev }
}

// Drop: restaurar set_var/remove_var como hoy; luego Drop del guard libera el Mutex
```

Orden crítico: adquirir lock → capturar → (tests mutan) → Drop restaura → liberar lock.

Los cuerpos de los 5 tests (`let _env = EnvRestore::capture(); …`) **no** necesitan cambios si el lock vive dentro del helper.

### F2 — Verificación (Tekton / Argos)

| Paso | Comando |
|------|---------|
| Ola 0 | filtro `memory_provider_resolve` (idealmente paralelo / repetición) → `oracle-red.log` o evidencia de flaky documentada |
| Ola 1 | `sddia-qa run-cargo-test -- -p execute-process --lib memory_provider_resolve` — verde **sin** `--test-threads=1` |
| Regresión | mismos filtros + `--lib` razonable del crate; 0 nuevos fallos atribuibles a este harness |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Los 5 tests que mutan `SDDIA_MEMORY_PROVIDER` se serializan vía `OnceLock<Mutex<()>>` integrado en `EnvRestore`. | lectura diff + review |
| **AC-2** | Poison del Mutex se recupera con `unwrap_or_else(|e| e.into_inner())` (no `unwrap()` ciego). | review |
| **AC-3** | Suite `memory_provider_resolve` verde en paralelo (default threads). | `sddia-qa` / `cargo test -p execute-process --lib memory_provider_resolve` |
| **AC-4** | Sin `#[ignore]`; sin cambios productivos fuera de `#[cfg(test)]`; sin forzar `--test-threads=1` como remedio. | diff |
| **AC-5** | Asserts de precedencia / fail-closed / AC-1 oracle intactos en semántica. | mismos tests verdes |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/memory_provider_resolve.rs` | Solo `#[cfg(test)]` — `OnceLock<Mutex<()>>` + `EnvRestore` con guard + poison recovery |
| `docs/fixes/aut-317/` | `oracle-red.log` (Ola 0); `implementation.md` / `execution.md` / `validacion.md` en fases posteriores |

## Fuera de alcance

- Mutar `resolve_memory_tool_id` / vault / bindings productivos.
- Serializar **todos** los tests del crate o introducir `ParallelLabGuard` global.
- Forzar `--test-threads=1` en CI/oráculos como solución.
- Forja genómica / `entity-manager` / normas.
- Semillas `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).
- Editar `_agent_handoff.md` (runtime).

## Riesgos / no-regresión

- Hold del Mutex durante todo el test (I/O TempDir incluido) alarga un poco la sección crítica; aceptable frente a flaky; no abrir el lock entre capture y restore.
- Panic en un test: poison → `into_inner()` permite continuar; Drop del guard en panic path restaura env **si** el `EnvRestore` se dropea (RAII estándar).
- Tests que no usan `EnvRestore` siguen en paralelo entre sí y con el quinteto (solo el quinteto se serializa entre ellos).
- No inventar éxito de `cargo test` / oráculos en fase Diseño.

## Dependencias

| Ítem | Relación |
|------|----------|
| MAN-36 | contrato de precedencia que los tests validan |
| AUT-243 | precedente higiene/aislamiento tests execute-process (env/lab) |
| AUT-316 | precedente fix solo-tests + sin `plan.md` |

## Remisiones

| Ítem | Destino |
|------|---------|
| EnvRestore | `memory_provider_resolve.rs` ≈L130–L142 |
| Quinteto env | ≈L195–L260 (`precedence_*`, `binding_fallback_*`, `fail_closed_*`) |
| API productiva | `resolve_memory_tool_id` / `ENV_MEMORY_PROVIDER` |
| Oráculo | `sddia-qa run-cargo-test -- -p execute-process --lib memory_provider_resolve` |

## Nota blueprint

No se emite `plan.md`: reparación quirúrgica de harness en un solo módulo `#[cfg(test)]`. Contrato completo (Ola 0/1, F1–F2, AC-1..5) en este `spec.md`.
