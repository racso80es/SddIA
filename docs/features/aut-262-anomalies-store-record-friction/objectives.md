---
feature_name: aut-262-anomalies-store-record-friction
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Objetivos estabilizados — almacén atómico telemetry/anomalies y sddia-qa record-friction (Canal 1)
branch_name: feat/aut-262-anomalies-store-record-friction
persist_ref: docs/features/aut-262-anomalies-store-record-friction
document_id: AUT-262
tracker_ref: AUT-262
status: requisitos-estabilizados
mayeuta_verdict: ok
phase: mayeuta-stabilization
norm_ref: features-documentation-pattern
agents: mayeuta
related:
  - AUT-261
  - AUT-257
execution_id: "4bdfc613-4d72-4edd-9ec3-73b621b823c8"
anchor_sha: "48602be3"
effort_est: M
refine_item_id: "94c9130e-c2be-4536-be05-c70087dab5ca"
---

# Objetivos — aut-262-anomalies-store-record-friction

## Misión

Construir el **almacén atómico** de anomalías bajo `.SddIA/telemetry/anomalies/` en `sddia-telemetry-rollup` y exponer la primitiva JSON determinista de Canal 1 **`sddia-qa record-friction`** para registrar fricciones de frontera (`BoundaryBackend` / `Agent`) sin prosa libre y sin ensuciar el worktree versionado.

Consume AUT-261 (`AnomalyRecord` / `anomaly_fingerprint`); alinea `output_schema` para descubrimiento futuro AUT-257; talla **M**; ancla `48602be3`.

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Clarificaciones | `clarify.md` (laudos L-PATH…L-NON-GOALS; veredicto **ok**) |
| Gap Cúmulo | L127–L130 sin `telemetryAnomaliesRel` |
| Gap CLI | `usage`/`match` sin `record-friction` |
| Contrato | AUT-261 en `sddia-io` |
| DAG | `sddia-io → sddia-telemetry-rollup → {execute-process, sddia-qa}` |
| Evidencia locked | refine-input `94c9130e-…` + paths/line_refs/símbolos |
| `execution_id` | `4bdfc613-4d72-4edd-9ec3-73b621b823c8` |
| Rama | `feat/aut-262-anomalies-store-record-friction` |

## Alcance

| ID | Objetivo |
|----|----------|
| **C1** | Declarar `paths.telemetryAnomaliesRel: "anomalies/"` en `cumulo.paths.json` y resolver dinámicamente (DA-2). |
| **C2** | Persistencia atómica por `anomaly_fingerprint` en `sddia-telemetry-rollup` (`.json.tmp → rename`; basename ≤128 B). |
| **C3** | Acumulación idempotente (occurrences, duration, pareto, last_seen, unión de execution_ids/tracker_refs). |
| **C4** | 0 backfill histórico executions/clusters. |
| **C5** | Subcomando `record-friction [--request-file] --json`: entrada tipada, stdout JSON, DOMAIN_BLIND. |
| **C6** | Tests `--lib` aislados + KA-TOR-01 verde + 0 regresiones PD de semilla. |

## Objetivos medibles

| ID | Objetivo | Criterio de cierre |
|----|----------|-------------------|
| **O1** | Path Cúmulo + resolución relativa | `telemetryAnomaliesRel` presente; 0 abs host |
| **O2** | Persistencia/acumulación atómica | Un fingerprint → un fichero; 2ª llamada `occurrences == 2` |
| **O3** | Canal 1 operativo | `record-friction --json` rc=0; stdout JSON con campos canónicos |
| **O4** | Higiene FS / ecryptfs | `file_name.len() <= 128` B incl. `.json.tmp` |
| **O5** | Laboratorio hermético | Tests `--lib` sin mutar `.SddIA/` real |
| **O6** | Integridad de cápsulas | KA-TOR-01 verde; sin regresión PD citada |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `SddIA/core/cumulo.paths.json` incluye `paths.telemetryAnomaliesRel: "anomalies/"`; el almacén resuelve sin rutas absolutas de host (DA-2). |
| **AC-2** | `SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> record-friction --request-file <json> --json` persiste o acumula `AnomalyRecord` por fingerprint en `.SddIA/telemetry/anomalies/` y emite stdout 100 % JSON válido (`success: true`, `fingerprint`, `status`, `occurrences`, `output_schema` descubrible por AUT-257; 0 abs DA-2). |
| **AC-3** | Dos llamadas con la misma fricción acumulan en el mismo fichero (`occurrences == 2`) sin duplicar ficheros ni backfill histórico. |
| **AC-4** | Tests unitarios Rust `--lib` aislados (`TempDir` / `telemetry_fs_lab()`): escritura atómica, acumulación idempotente, `file_name.len() <= 128` B, rechazo fail-closed de JSON malformado, 0 fugas DA-2. |
| **AC-5** | `KA-TOR-01` verde (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`) y 0 regresiones respecto a la línea base PD de la semilla. |

## Semilla (tracker)

```yaml
type: feature
process: feature
project_slug: core
tracker_column: todo
refinement: refined
effort_est: M
value_class: FRICCION
priority: medium
depends_on:
  - AUT-261
aligned_with:
  - AUT-257
refined: 2026-12-16
refined_by: mayeuta
tracker_ref: AUT-262
execution_id: 4bdfc613-4d72-4edd-9ec3-73b621b823c8
anchor_sha: 48602be3
refine_item_id: 94c9130e-c2be-4536-be05-c70087dab5ca
```

## Ley aplicada

- Git exclusivamente vía `skill:git-manager` (operaciones de proceso/ecosistema).
- Documentación bajo `features-documentation-pattern` (`clarify.md` / `objectives.md`).
- Jerarquía: Acción → Agente → Skill → Tools.
- Persistencia piloto solo vía MCP `sddia-workspace-server` (aduana 1×N).
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
