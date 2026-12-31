---
feature_name: aut-365
created: "2026-12-31"
process: bug-fix
branch_name: fix/aut-365
persist_ref: docs/fixes/aut-365
pbi_ref: AUT-365
execution_id: "12ef72dc-f4d3-4b0a-8a1f-000a4bec55c7"
agent: dedalo
phase: design
status: design-ready
norm_ref: features-documentation-pattern
phases:
  - id: T0
    name: Ola 0 oráculos en rojo
    status: done
  - id: T1
    name: Enum, schema y mapper
    status: done
  - id: T2
    name: Normalizador y builder
    status: done
  - id: T3
    name: Vacunas aut365_ y regresión
    status: done
  - id: T4
    name: Rebuild consumidores y bitácora
    status: in_progress
---

# Plan — AUT-365

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: builder copia message blocked sin normalizar; mapper deja P1–P6 en UNCLASSIFIED (rollups 2026-12-30/31). Confirmar si sddia-telemetry-rollup re-mapea Unclassified."
    delegates_to: ["agent:tekton"]
  - id: enum_schema_mapper
    name: "Enum, schema y mapper"
    intent: "AgentVerdictBlocked (aditivo, 1.1.0); token en schema; classify_agent_prose en fallback; literales gate-entity-no-anemia failed y SNAPSHOT_DIRTY_SKIPPED."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: normalizer_builder
    name: "Normalizador y builder"
    intent: "normalize_friction_prose (markdown, viñeta, DA-2, 200 chars por char) y extracción de token canónico solo en la rama message blocked de extract_raw_codes."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: vaccines
    name: "Vacunas aut365_"
    intent: "Vacunas --lib aut365_ (P1–P6, builder, DA-2, idempotencia, multibyte, token, serde, schema version) + regresión completa de sddia-io --lib."
    delegates_to: ["agent:tekton", "skill:shell-executor"]
  - id: rebuild_close
    name: "Rebuild y oráculos verdes"
    intent: "Recompilar workspace debug/release (KA-TOR-01); AC-1..AC-7; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "skill:git-manager"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | `oracle-red.log` **antes** de mutar producto: `fs_read` de builder, mapper y filas P1–P6 de rollups. Vacuna `aut365_` en rojo permitida. Verificar re-map de `Unclassified` en `sddia-telemetry-rollup` y dejar el hallazgo en el log. | AC-1, AC-2 |
| **T1** | `execution_telemetry_contracts.rs`: variante `AgentVerdictBlocked` antes de `Unclassified` (D1); literales D5 en `match trimmed`; `classify_agent_prose` en el brazo `_ =>` con el orden de D4. Schema: `AGENT_VERDICT_BLOCKED` antes de `UNCLASSIFIED`, resto intacto. | AC-1, AC-4, AC-5 |
| **T2** | `normalize_friction_prose` (D2) reutilizando `token_is_absolute_host_path` / `token_is_timestamp` + prefijos DA-2 de instancia; corte a 200 `char`. Builder: `normalize_friction_raw_message` en la rama `message` de `extract_raw_codes` (D3). `CODE_KEYS` sin cambios. | AC-2, AC-3, AC-4 |
| **T3** | Vacunas `aut365_*` en ambos ficheros. Las rutas de host en vacunas DA-2 se construyen por concatenación (patrón `aut261_`). Regresión `sddia-io --lib` completa. | AC-1..AC-6 |
| **T4** | Rebuild workspace debug + release; `verify-compiled-capsules`; `verify-contracts-parity`; `oracle-green.log`, `implementation.md`, `execution.md`. Git solo `skill:git-manager`. Cero `docs/todos/`. Cero rewrite de `.SddIA/telemetry/`. | AC-5, AC-7 |

## Vacunas mínimas (T3)

| Vacuna | Fichero | Verifica |
|--------|---------|----------|
| `aut365_pareto_prose_maps_to_canonical_codes` | contracts | P1–P6 literales originales → códigos de AC-1 |
| `aut365_stale_rebuild_precedes_verdict` | contracts | P2 → `KaTor01Drift`, no `AgentVerdictBlocked` |
| `aut365_exact_literals_reject_affixes` | contracts | `x SNAPSHOT_DIRTY_SKIPPED`, `gate-entity-no-anemia failed x` → `Unclassified`; D7 intactos |
| `aut365_normalize_prose_strips_markdown_and_bullets` | contracts | `**`, backticks, `- ` fuera; idempotencia |
| `aut365_normalize_prose_drops_da2_paths` | contracts | sin host abs, timestamps, `.SddIA/workspaces|telemetry|state/` |
| `aut365_normalize_prose_caps_on_char_boundary` | contracts | P3 (504 B con `…`) → ≤ 200 chars, sin panic |
| `aut365_agent_verdict_blocked_serde_token_abi_110` | contracts | cable `AGENT_VERDICT_BLOCKED`; `SCHEMA_VERSION == "1.1.0"` |
| `aut365_builder_blocked_message_normalized_raw_code` | build | `project_phase_telemetry` P1/P3/P6 → código + raw normalizado |
| `aut365_builder_extracts_canonical_token_from_prose` | build | `HEADLESS_SHELL_DENIED` extraído de prosa blocked |
| `aut365_builder_dedups_typographic_variants` | build | P1 y `Veredicto: blocked.` → 1 entrada en `collect_friction_codes` |
| `aut365_builder_non_blocked_message_ignored` | build | fase `executed` con message → `friction_code == None` |

## Orden

```text
T0 → T1 → T2 → T3 → T4
```

T0 es puerta. T1 y T2 exigen rojo capturado. T3 puede solaparse con T1/T2 si las vacunas se añadieron en T0; el verde solo cuenta tras T2. T4 cierra.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` builder + mapper + rollups 12-30/31 | rojo documentado en `oracle-red.log` |
| Post T3 | `sddia-qa run-cargo-test --json -- -p sddia-io --lib aut365_` | verde |
| Post T3 | `sddia-qa run-cargo-test --json -- -p sddia-io --lib` | regresión completa verde (AC-6) |
| Post T4 | rebuild workspace + `sddia-qa verify-compiled-capsules --json` | KA-TOR-01 |
| Post T4 | `sddia-qa verify-contracts-parity --json` | verde |
| Post T4 | porcelain de entrega vía `skill:git-manager` | alcance AC-7 |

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
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
- `SCHEMA_VERSION` y `x-sddia.version` permanecen `1.1.0`; cero campos nuevos; `deny_unknown_fields` intacto.
- `map_friction_code` conserva `raw_code = raw` y la precedencia de todas las reglas existentes.
- Extracción de token solo en el builder (rama `message` blocked).
- Cero rewrite de `.SddIA/telemetry/`.
