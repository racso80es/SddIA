---
feature_name: sddia-io-contrato-unificado-anomalyrecord
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Contrato AnomalyRecord, huella sin ventana y tres códigos de frontera (AUT-261)
branch_name: feat/sddia-io-contrato-unificado-anomalyrecord
persist_ref: docs/features/sddia-io-contrato-unificado-anomalyrecord
tracker_ref: AUT-261
document_id: AUT-261
execution_id: "ef16ca51-a2c0-4a3e-9bef-3bc79d097b1f"
base_branch: main
anchor_sha: "a9f9e7d2"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Spec — AUT-261

## Contrato

`AnomalyRecord` vive solo en `execution_telemetry_contracts`. Campos obligatorios: `fingerprint`, `code` (`FrictionCodeDto`), `severity`, `origin`, `status`, `occurrences`, `duration_ms_impacted`, `pareto_score`, `execution_ids`, `tracker_refs`, `first_seen_at_utc`, `last_seen_at_utc`. Opcionales: `raw_code`, `tracker_ref`, `dismiss_reason`. `#[serde(deny_unknown_fields)]`.

Enums:

- `FrictionSeverity`: `friction` | `fracture`
- `FrictionOrigin`: `engine` | `gate` | `boundary_backend` | `agent`
- `AnomalyStatus`: `observed` | `pending_triage` | `promoted` | `linked` | `dismissed` | `recovered`

## Huella

`anomaly_fingerprint(severity, raw, context)`:

1. Normaliza `raw` con `map_friction_code`.
2. Identidad = token serde del código canónico, o el texto estable de `raw` si el código es `Unclassified`.
3. Contexto estable: se descartan tokens de marca de tiempo (`YYYY-MM-DD…`) y tokens de ruta absoluta.
4. Formato `{severity}|{identity}|{context}`. No recibe ventana temporal.

## Códigos aditivos

Literales exactos (tras `trim`) en `map_friction_code`:

| Literal | Variante | Cable |
| --- | --- | --- |
| `CONTRABANDO_SUSTRATO` | `ContrabandoSustrato` | `CONTRABANDO_SUSTRATO` |
| `ESPERA_SINCRONA_O_SONDEO` | `EsperaSincronaOSondeo` | `ESPERA_SINCRONA_O_SONDEO` |
| `PEGAMENTO_COGNITIVO` | `PegamentoCognitivo` | `PEGAMENTO_COGNITIVO` |

Un prefijo no exacto permanece `Unclassified`.

## Retrocompatibilidad

`PhaseTelemetryDto` y `FrictionCodeEntryDto` no ganan campos. Un JSON histórico con `QA_ATTESTATION_REQUIRED` sigue deserializando. Un campo ajeno en la entrada de fricción sigue siendo rechazado.

## Criterios

- AC-1: roundtrip `AnomalyRecord` y ausencia de opcionales vacíos en el cable.
- AC-2: la misma huella con dos marcas de tiempo distintas en el contexto.
- AC-3: los tres literales exactos y rechazo del prefijo.
- AC-4: ledger histórico intacto bajo `deny_unknown_fields`.
- AC-5: la huella no contiene la ruta absoluta inyectada en el `raw` no clasificado.
