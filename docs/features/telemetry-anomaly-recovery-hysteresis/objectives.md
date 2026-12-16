---
feature_name: telemetry-anomaly-recovery-hysteresis
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Objetivos estabilizados — auto-recuperación determinista con histéresis para anomalías de telemetría (AUT-264)
branch_name: feat/telemetry-anomaly-recovery-hysteresis
persist_ref: docs/features/telemetry-anomaly-recovery-hysteresis
document_id: AUT-264
tracker_ref: AUT-264
status: requisitos-estabilizados
mayeuta_verdict: ok
phase: mayeuta-stabilization
norm_ref: features-documentation-pattern
agents: mayeuta
related:
  - AUT-263
  - AUT-262
  - AUT-261
execution_id: "5749a256-8b49-4ed5-a837-2d8273018721"
anchor_sha: "48602be3"
depends_on_sha: "402827a7"
effort_est: M
---

# Objetivos — telemetry-anomaly-recovery-hysteresis

## Misión

Implementar **auto-recuperación determinista con histéresis** para anomalías de telemetría en `sddia-telemetry-rollup`: tras `N` ventanas limpias consecutivas sin reaparición del `fingerprint`, transicionar `Observed` / `PendingTriage` → `Recovered` de forma idempotente, sin acoplar el fagocito heredado ni su ledger no idempotente.

Dependencia AUT-263 satisfecha (`main @ 402827a7`); ancla crate `48602be3`; talla **M**.

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Clarificaciones | `clarify.md` (laudos L-CONTRACT…L-NON-GOALS; veredicto **ok**) |
| Fricción | Bandeja `.SddIA/telemetry/anomalies/` sin cierre automático de transitorias |
| Herencia descartada | Fagocito L23–L91 + ledger 4081 entradas — fuera de base |
| Contrato | `AnomalyStatus::Recovered` + `AnomalyRecord` `deny_unknown_fields` (L208–L242) |
| Puerto actual | `AnomalyStorePort` sin listado/barrido de histéresis |
| Evidencia locked | Semilla AUT-264 + paths/line_refs/símbolos |
| `execution_id` | `5749a256-8b49-4ed5-a837-2d8273018721` |
| Rama | `feat/telemetry-anomaly-recovery-hysteresis` |

## Alcance

| ID | Objetivo |
|----|----------|
| **C1** | Extender `AnomalyRecord` con `recovered_at_utc` + contador de ventanas limpias (`#[serde(default)]`, retrocompat). |
| **C2** | Motor puro de histéresis en `sddia-telemetry-rollup` con `clean_windows_threshold` (`N >= 1`). |
| **C3** | Transiciones Observed/PendingTriage → Recovered; reset/reactivación ante reaparición; idempotencia sobre Recovered. |
| **C4** | Inmutabilidad estricta de Promoted/Linked/Dismissed. |
| **C5** | Extender `AnomalyStorePort` / `FsAnomalyStore` (list + update atómico; ≤128 B; DA-2; DOMAIN_BLIND). |
| **C6** | Desacoplamiento total del fagocito y `phagocytosed-fractures.json`. |
| **C7** | Tests `--lib` TempDir + KA-TOR-01 + 0 regresión PD. |

## Objetivos medibles

| ID | Objetivo | Criterio de cierre |
|----|----------|-------------------|
| **O1** | Retrocompat contrato | JSON legado sin campos nuevos deserializa; campos nuevos con default |
| **O2** | Histéresis N | `N-1` permanece activa; `N` → `Recovered` + `recovered_at_utc` |
| **O3** | Reset / reactivación | Reaparición reinicia contador; Recovered reaparece → reactivar |
| **O4** | Estados gobernados | 0 mutaciones a Promoted/Linked/Dismissed |
| **O5** | Idempotencia | Re-barrido Recovered = 0 escrituras redundantes |
| **O6** | Higiene / desacoplamiento | Atómica ≤128 B; 0 DA-2; 0 deps fagocito/ledger |
| **O7** | Integridad | KA-TOR-01 verde; 0 regresión PD citada |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | `AnomalyRecord` incluye `recovered_at_utc: Option<String>` y contador de ventanas limpias con `#[serde(default)]` (y `skip_serializing_if` en Option); registros JSON previos deserializan sin error bajo `deny_unknown_fields`. |
| **AC-2** | Con `clean_windows_threshold = N` (`N >= 1`): tras `N-1` ventanas limpias el estado permanece `Observed`/`PendingTriage`; en la ventana `N` transiciona a `Recovered` con `recovered_at_utc = Some(evaluated_at_utc)`. |
| **AC-3** | Reaparición del mismo `fingerprint` antes de `N` reinicia el contador a `0` y deja `recovered_at_utc = None`; si estaba `Recovered`, reactiva según regla determinista en `accumulate` / `record_pending_triage`. |
| **AC-4** | El barrido **no** modifica ni cierra anomalías en `Promoted`, `Linked` o `Dismissed`; re-ejecutar sobre `Recovered` produce **0** escrituras redundantes. |
| **AC-5** | `AnomalyStorePort` / `FsAnomalyStore` listan y aplican actualizaciones atómicas (`.json.tmp → rename`); `file_name.len() <= 128` B; 0 rutas absolutas de host (DA-2); DOMAIN_BLIND; **0** imports/deps hacia el fagocito o `phagocytosed-fractures.json`. |
| **AC-6** | Tests unitarios Rust `--lib` en `TempDir` cubren AC-1…AC-4; `KA-TOR-01` verde (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`); 0 regresiones PD de la semilla. |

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
  - AUT-263
refined: 2026-12-16
refined_by: mayeuta
tracker_ref: AUT-264
execution_id: 5749a256-8b49-4ed5-a837-2d8273018721
anchor_sha: 48602be3
depends_on_sha: 402827a7
```

## Ley aplicada

- Git exclusivamente vía `skill:git-manager` (operaciones de proceso/ecosistema).
- Documentación bajo `features-documentation-pattern` (`clarify.md` / `objectives.md`).
- Jerarquía: Acción → Agente → Skill → Tools.
- Persistencia piloto solo vía MCP `sddia-workspace-server` (aduana 1×N).
- KM / `docs/todos/`: solo `agent:cumulo` o `Kaizen_Alert_Required`.
