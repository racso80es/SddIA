---
feature_name: aut-318
created: "2026-12-21"
process: bug-fix
phase: design
branch_name: fix/aut-318
persist_ref: docs/fixes/aut-318
pbi_ref: AUT-318
tracker_ref: AUT-318
priority: medium
effort_est: S
value_class: HIGIENE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-317
  - AUT-243
  - AUT-197
execution_id: "5bd705b4-643c-40fb-ae82-fa3abb4fae48"
---

# Spec — AUT-318: seed DI en `write_min_repo` (`dlt_telemetry`)

Entrada: `objectives.md` + semilla orquestador (`write_min_repo` omite `capability_di.bindings` + `capability-bindings.md`).
Fix **solo harness de integración** en un archivo de tests. **No** se emite `plan.md`: sin blueprint genómico ni mutación productiva; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / rama / `execution_id` / acotar a `dlt_telemetry.rs` |
| Semilla orquestador | OK — L39–88 (`write_min_repo`); L129–196 (asserts `cumulo.memory-evolution-ingest`) |
| Código vivo `dlt_telemetry.rs` | OK — anclas abajo |
| `memory_provider_resolve.rs` / `capability_di_resolver.rs` | OK — cadena resolve + errores config |
| SSOT `SddIA/core/cumulo.paths.json` + `capability-bindings.md` | OK — fila `memory:evolution-store` |
| `tests/common/mod.rs` (`LAB_COPY`) | OK — precedente copia el MD real |
| Corrida tests en esta sesión Dedalo | **No materializada** — aduana shell MCP no expone `cargo`/`sddia-qa` aquí; Ola 0 obligatoria en Ejecución (Tekton) |

## Problema

`write_min_repo` en `SddIA/engine/execute-process/tests/dlt_telemetry.rs` siembra un temp-repo mínimo para fan-out fractal de `Domain_Entity_Telemetry_Captured`, pero:

1. El `cumulo.paths.json` lab **no** declara `capability_di.bindings`.
2. **No** escribe `SddIA/core/capability-bindings.md`.

Los tests `fractal_fanout_skip_config_does_not_dead_letter` y `fractal_fanout_simulate_persists_proof_then_purges` aserten `delivery_status["cumulo.memory-evolution-ingest"] == "success"`. El subscriber real invoca ingest → `resolve_memory_tool_id(..., memory:evolution-store)` → `load_binding_rows`, que falla fail-closed sin esa clave/fichero.

Impacto: integración DLT/telemetry roja por harness incompleto (no por regresión de sddia-core / sddia-io / lancedb-memory-adapter).

## Reproducción (locked)

```text
sddia-qa run-cargo-test -- -p execute-process --test dlt_telemetry

# Filtros puntuales:
sddia-qa run-cargo-test -- -p execute-process --test dlt_telemetry \
  fractal_fanout_skip_config_does_not_dead_letter
sddia-qa run-cargo-test -- -p execute-process --test dlt_telemetry \
  fractal_fanout_simulate_persists_proof_then_purges
```

Ola 0: capturar salida → `{persist_ref}/oracle-red.log` **antes** de editar `write_min_repo`.

Síntomas esperados (cualquiera basta como rojo locked):

- `capability_di.bindings ausente en Cúmulo` (`CAPABILITY_DI_CONFIG_ERROR`)
- `capability-bindings inaccesible: …`
- `memory provider unresolved: binding missing for memory:evolution-store`
- assert `ds["cumulo.memory-evolution-ingest"] == "success"` falla (valor `failed` / ausente)

## Causa raíz

### V1 — Harness temp-repo sin SSOT DI

| Pieza | Hecho verificado |
|-------|------------------|
| `write_min_repo` ≈L39–88 | Escribe `cumulo.paths.json` (capsules/eda/paths) + `event-domain-subscriptions.json` + dirs; **sin** `capability_di`. |
| Suscripción lab | `Domain_Entity_Telemetry_Captured` → `cumulo`/`memory-evolution-ingest` + `iota-immutable-publisher`. |
| Asserts | ≈L162 / ≈L185: `cumulo.memory-evolution-ingest` debe ser `success`. |
| Resolve | `resolve_memory_tool_id` → fallback binding → `load_binding_rows` (`memory_provider_resolve.rs`). |
| Path DI | `bindings_path`: exige `capability_di.bindings` o error `"capability_di.bindings ausente en Cúmulo"`. |
| Fichero MD | Si path no es file → `"capability-bindings inaccesible: …"`. |
| SSOT productivo | `SddIA/core/cumulo.paths.json` L16–18 + fila `memory:evolution-store` → `tool:lancedb-memory-adapter` en `capability-bindings.md`. |
| Precedente verde | `seed_bindings_repo` (unit) y `LAB_COPY` (common) **sí** materializan bindings; `dlt_telemetry` no. |

Cadena:

```text
write_min_repo(temp)
  → cumulo sin capability_di.bindings + sin capability-bindings.md
  → route_domain_fractal_event → memory-evolution-ingest
  → resolve_memory_tool_id(CAP_EVOLUTION_STORE)
  → load_binding_rows → ConfigError / unresolved
  → delivery_status cumulo.memory-evolution-ingest ≠ success
  → assert rojo (L162 / L185)
```

**No es** bug de producto en sddia-core, sddia-io ni lancedb-memory-adapter: el runtime DI es correcto; falta seed en el temp-repo del test.

## Directrices (D1–D6)

| ID | Decisión |
|----|----------|
| **D1** | **Solo** `SddIA/engine/execute-process/tests/dlt_telemetry.rs`. Prohibido tocar sddia-core, sddia-io, lancedb-memory-adapter, resolve productivo, o `#[ignore]`. |
| **D2** | En `write_min_repo`, añadir a `cumulo.paths.json`: `"capability_di": { "bindings": "SddIA/core/capability-bindings.md" }` (alineado SSOT / `seed_bindings_repo`). |
| **D3** | Escribir `SddIA/core/capability-bindings.md` mínimo con fila `memory:evolution-store` → `tool:lancedb-memory-adapter` (opcional `provider_version: ">=1.0.0"`; opcional filas gemelas pref-vector/thought-graph como en `seed_bindings_repo`). |
| **D4** | Preferir seed inline mínimo (como unit fixtures) frente a copiar el MD productivo completo; no acoplar el test a filas ajenas al ingest. |
| **D5** | No usar `SDDIA_LAB_SKIP_CAPABILITY_DI` / env override como “fix”: el oráculo debe ejercitar resolve por binding. |
| **D6** | Ola 0 (`oracle-red.log`) antes del parche; Ola 1 = `--test dlt_telemetry` verde. |

## Solución

### F1 — Ampliar `write_min_repo`

1. En el `json!` de `cumulo.paths.json`, añadir:

```text
"capability_di": {
  "bindings": "SddIA/core/capability-bindings.md"
}
```

2. Tras el write del JSON (mismo helper), materializar el MD:

```text
fs::write(
  repo.join("SddIA/core/capability-bindings.md"),
  r#"---
name: capability-bindings
bindings:
  - capability_id: "memory:evolution-store"
    contract: "memory.evolution_store"
    provider: "tool:lancedb-memory-adapter"
    provider_version: ">=1.0.0"
---
"#,
);
```

(Opcional: incluir `memory:pref-vector` / `memory:thought-graph` con el mismo provider, espejo de `seed_bindings_repo` — no requerido si solo se resuelve evolution-store.)

Conservar: `compiled_capsules.native_root` → `target` real; suscripciones; asserts DLT/IOTA existentes; locks `DltLabGuard` / `IOTA_ENV_LOCK`.

### F2 — Verificación (Tekton / Argos)

| Paso | Comando |
|------|---------|
| Ola 0 | `--test dlt_telemetry` (o filtros de ambos tests) → `oracle-red.log` |
| Ola 1 | mismos filtros verdes |
| Regresión | suite `dlt_telemetry` completa; sin nuevos fallos atribuibles a este seed |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `write_min_repo` declara `capability_di.bindings` → `SddIA/core/capability-bindings.md`. | lectura diff |
| **AC-2** | El temp-repo contiene MD con fila `memory:evolution-store` → `tool:lancedb-memory-adapter`. | lectura diff |
| **AC-3** | Ambos tests de `dlt_telemetry` verdes; asserts `cumulo.memory-evolution-ingest` / `cumulo.iota-immutable-publisher` intactos. | `sddia-qa` / `cargo test -p execute-process --test dlt_telemetry` |
| **AC-4** | Diff de código **solo** en `tests/dlt_telemetry.rs` (más docs del fix). Cero cambios en sddia-core, sddia-io, lancedb-memory-adapter. | diff |
| **AC-5** | Sin `#[ignore]`; sin `SDDIA_LAB_SKIP_CAPABILITY_DI` / `SDDIA_MEMORY_PROVIDER` como remedio del rojo. | review |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/tests/dlt_telemetry.rs` | Solo `write_min_repo`: clave `capability_di` + seed `capability-bindings.md` |
| `docs/fixes/aut-318/` | `oracle-red.log` (Ola 0); `implementation.md` / `execution.md` / `validacion.md` en fases posteriores |

## Fuera de alcance

- Mutar sddia-core, sddia-io, lancedb-memory-adapter, `memory_provider_resolve` / `capability_di_resolver` productivos.
- Refactorizar `dlt_telemetry` a `lab_repo()` / `LAB_COPY` (mejora opcional futura; no requerida).
- Cambiar semántica DLT/IOTA, skip sin bóveda, o asserts de proof digest.
- Forja genómica / `entity-manager` / normas.
- Semillas `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).
- Editar `_agent_handoff.md` (runtime).

## Riesgos / no-regresión

- El invoke de `lancedb-memory-adapter` sigue dependiendo de `compiled_capsules.native_root` → `target` real (ya sembrado); el binding solo desbloquea la resolución del tool id.
- MD mínimo con una sola fila es suficiente para evolution-store; si Ola 1 revela resolve de otra capability en el mismo fan-out, añadir filas gemelas (D3) sin abrir alcance a crates prohibidos.
- No inventar éxito de `cargo test` / oráculos en fase Diseño.

## Dependencias

| Ítem | Relación |
|------|----------|
| MAN-36 / capability DI | resolve memory provider vía bindings |
| AUT-317 | precedente fix solo-tests + sin `plan.md` |
| AUT-197 / DLT harness | contexto fan-out telemetry + IOTA lab |
| AUT-243 | higiene aislamiento labs execute-process |

## Remisiones

| Ítem | Destino |
|------|---------|
| Harness roto | `tests/dlt_telemetry.rs` `write_min_repo` ≈L39–88 |
| Asserts | ≈L162, ≈L185 (`cumulo.memory-evolution-ingest`) |
| Resolve | `memory_provider_resolve.rs` (`resolve_memory_tool_id` / `binding_tool_id`) |
| Path DI | `capability_di_resolver.rs` `bindings_path` / `load_binding_rows` |
| Seed patrón | `seed_bindings_repo` en `memory_provider_resolve.rs` tests |
| LAB_COPY | `tests/common/mod.rs` (incluye `capability-bindings.md`) |
| SSOT | `SddIA/core/cumulo.paths.json` + fila evolution-store en `capability-bindings.md` |
| Oráculo | `sddia-qa run-cargo-test -- -p execute-process --test dlt_telemetry` |

## Nota blueprint

No se emite `plan.md`: reparación quirúrgica de seed en un solo harness de integración. Contrato completo (Ola 0/1, F1–F2, AC-1..5) en este `spec.md`.
