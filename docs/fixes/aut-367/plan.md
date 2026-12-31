---
feature_name: aut-367
created: "2026-12-31"
process: bug-fix
branch_name: fix/aut-367
persist_ref: docs/fixes/aut-367
pbi_ref: AUT-367
execution_id: "167054cd-255e-45f7-8616-1685f1b130e3"
agent: dedalo
phase: design
status: design-ready
norm_ref: features-documentation-pattern
phases:
  - id: T0
    name: Ola 0 oráculos en rojo
    status: done
  - id: T1
    name: Normalizador relative_anchor
    status: done
  - id: T2
    name: Consulta acotada (semilla + resolve_source_uri)
    status: done
  - id: T3
    name: Proyección de cierre (snapshot + source_uri)
    status: done
  - id: T4
    name: Vacunas aut367_ y regresión
    status: done
  - id: T5
    name: Rebuild y bitácora
    status: done
---

# Plan — AUT-367

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "oracle-red.log: resolve_source_uri devuelve store_key para átomos file; semilla None con description/pbi_ref; snapshot acepta strings sucios; payload file sin source_uri. Muestra real de memory-queries si existe (solo lectura)."
    delegates_to: ["agent:tekton"]
  - id: relative_anchor
    name: "Normalizador relative_anchor"
    intent: "Módulo nuevo con normalize_relative_file_anchor (D1/D2): prefijos ??/-/*, delimitadores, ./ y / finales, rechazo de whitespace/control/metachars/../absolutas/prefijo no ancla/DA-2."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: bounded_query
    name: "Consulta acotada"
    intent: "memory_query_seed_from_inputs con fallback description → pbi_body → compuesta (D3); resolve_source_uri source_uri → identity normalizada → store_key/source_hint → memory:// (D4)."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: close_projection
    name: "Proyección de cierre"
    intent: "collect_relative_files_from_value y persist_ref vía normalizador (D6); project_passive_coactivation emite source_uri=identity para kind file y salta identities no rescatables (D5)."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: vaccines
    name: "Vacunas aut367_"
    intent: "Vacunas --lib aut367_ (tablas locked, idempotencia, E2E de cruce AC-6) + regresión completa execute-process --lib."
    delegates_to: ["agent:tekton", "skill:shell-executor"]
  - id: rebuild_close
    name: "Rebuild y oráculos verdes"
    intent: "Rebuild execute-process debug/release (KA-TOR-01); AC-1..AC-8; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "skill:git-manager"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | `oracle-red.log` **antes** de mutar producto: `fs_read` de `resolve_source_uri`, `memory_query_seed_from_inputs`, `collect_relative_files_from_value`, `project_passive_coactivation`; vacunas `aut367_` en rojo permitidas (puntos 1–3 de Reproducción). Si hay muestras en `.SddIA/telemetry/memory-queries/`, citar una con ancla `.SddIA/vector_store/lancedb` (solo lectura). | AC-2, AC-3, AC-4, AC-5 |
| **T1** | `engine/relative_anchor.rs` con `pub fn normalize_relative_file_anchor(raw: &str) -> Option<String>` siguiendo D2 en orden exacto; `pub mod relative_anchor;` en `engine/mod.rs` (orden alfabético no exigido; junto a `memory_provider_resolve`). Helper de absoluta de host local al módulo (mismo criterio que `store_key_is_absolute_host`). | AC-1 |
| **T2** | `bounded_agent_memory.rs`: D3 (lista de claves ampliada + semilla compuesta `pbi_ref∨tracker_ref`, `feature_name`, `persist_ref`; `truncate_chars` existente). D4: insertar paso `identity` vía `normalize_relative_file_anchor` entre `source_uri` y `store_key`; resto intacto. | AC-2, AC-3 |
| **T3** | `memory_atom_project.rs`: rama `Value::String` de `collect_relative_files_from_value` → normalizador (D6); `persist_ref`/`feature_persist_ref` del snapshot → normalizador (sustituye `path_token_is_relative`); `project_passive_coactivation`: para `kind == "file"` normalizar, `None` → `skipped`, `Some(p)` → `identity = p`, id lógico con `p` y `"source_uri": p` en el payload (D5). Payload de otros kinds sin cambios. Si `path_token_is_relative` queda sin uso, eliminarlo (sin `#[allow(dead_code)]`). | AC-4, AC-5 |
| **T4** | Vacunas `aut367_*` (tabla abajo). Rutas de host por concatenación. Regresión `execute-process --lib` completa. | AC-1..AC-7 |
| **T5** | Rebuild `execute-process` debug + release; `verify-compiled-capsules`; `oracle-green.log`, `implementation.md`, `execution.md`. Git solo `skill:git-manager`. Cero `docs/todos/`. Cero rewrite de `.SddIA/telemetry/` y `.SddIA/vector_store/`. | AC-8 |

## Vacunas mínimas (T4)

| Vacuna | Fichero | Verifica |
|--------|---------|----------|
| `aut367_anchor_accepts_clean_and_strips_prefixes` | `relative_anchor.rs` | filas `Some` de la tabla locked (`??`, `- `, backticks, `./`, `/` final, `.SddIA/agenda`) |
| `aut367_anchor_rejects_dirty_tokens` | `relative_anchor.rs` | filas `None`: salto de línea, espacios, dos rutas, `..`, no-ancla, vacíos |
| `aut367_anchor_rejects_host_abs_and_da2` | `relative_anchor.rs` | absolutas (concatenadas) y `.SddIA/workspaces|telemetry|state|vector_store/` |
| `aut367_anchor_idempotent` | `relative_anchor.rs` | `n(n(x)) == n(x)` sobre todas las filas `Some` |
| `aut367_seed_fallback_chain` | `bounded_agent_memory.rs` | tabla locked de semilla (precedencia, `description`, `pbi_body`, compuesta, `tracker_ref`, vacío → `None`) |
| `aut367_seed_truncates_on_char_boundary` | `bounded_agent_memory.rs` | > 512 chars multibyte → 512 `char`, sin panic |
| `aut367_source_uri_prefers_identity_over_store_key` | `bounded_agent_memory.rs` | tabla locked de `resolve_source_uri` vía `try_format_fragment` |
| `aut367_source_uri_explicit_and_abs_unchanged` | `bounded_agent_memory.rs` | `source_uri` explícito gana; absoluto → abstención; capsule y `rel/store` sin cambio |
| `aut367_e2e_projected_file_atom_crosses_evidence` | `bounded_agent_memory.rs` | AC-6: proyección (mock) → inject → anchor con `path_hint` → `anchor_crosses` true → `useful_hit_rate > 0.0` |
| `aut367_snapshot_filters_dirty_phase_strings` | `memory_atom_project.rs` | AC-5 (items exactos, dedupe, DA-2 fuera) |
| `aut367_coactivation_file_emits_source_uri` | `memory_atom_project.rs` | payload `file` con `source_uri == identity` y `store_key`; id lógico normalizado |
| `aut367_coactivation_dirty_file_skipped_capsule_unchanged` | `memory_atom_project.rs` | `file` no rescatable → skipped; `capsule` sin `source_uri` |

## Orden

```text
T0 → T1 → (T2 ∥ T3) → T4 → T5
```

T0 es puerta. T2 y T3 dependen de T1 y son independientes entre sí. El verde de T4 solo cuenta tras T2 y T3. T5 cierra.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` de las 4 funciones + vacunas `aut367_` | rojo documentado en `oracle-red.log` |
| Post T4 | `sddia-qa run-cargo-test --json -- -p execute-process --lib aut367_` | verde |
| Post T4 | `sddia-qa run-cargo-test --json -- -p execute-process --lib` | regresión completa verde (AC-7) |
| Post T5 | rebuild + `sddia-qa verify-compiled-capsules --json` | KA-TOR-01 |
| Post T5 | porcelain de entrega vía `skill:git-manager` | alcance AC-8 |

## Cruce RBAC

| `delegates_to` | Contexto | Tekton |
|----------------|----------|--------|
| `agent:tekton` | n/a (agente) | ejecutor de la fase Ejecución |
| `skill:filesystem-manager` | `filesystem-ops` | permitido |
| `skill:git-manager` | `source-control` | permitido |
| `skill:shell-executor` | `system-operations` | permitido (`sddia-qa` / cargo en host) |

## Invariantes

- Artefactos del piloto solo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required` (incluye el hallazgo colateral de `is_memory_query_phase`).
- Cero campos nuevos en `MemoryQuerySampleDto` / `InjectedAtomAnchorDto` / contrato de memoria; `sddia-telemetry-rollup` intacto.
- `normalize_relative_file_anchor` es la única fuente de validación de anclas de fichero en ambos productores.
- Cero rewrite de `.SddIA/telemetry/` y `.SddIA/vector_store/`.
