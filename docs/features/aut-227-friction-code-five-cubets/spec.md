---
feature_name: aut-227-friction-code-five-cubets
created: "2026-12-13"
process: feature
branch_name: feat/aut-227-friction-code-five-cubets
persist_ref: docs/features/aut-227-friction-code-five-cubets
document_id: PBI-CORE-FRICTION-CODE-FIVE-CUBETS
tracker_ref: AUT-227
execution_id: "b6b0a915-e365-45a7-b408-0f9aefc7285f"
agent: dedalo
---

# Spec — AUT-227

## Mapeo cubeta → `FrictionCodeDto`

| Señal `raw_code` | DTO |
|------------------|-----|
| `validacion.md ausente` (exact) | `ValidacionMdAbsent` |
| `execution.md contiene literales bloqueantes de doc_closure` (exact) | `DocCoherence` |
| prefijo `global APTO incoherente con ` | `DocCoherence` |
| prefijo `CERBERO_RBAC_DENIED` | `CerberoRbacDenied` |
| prefijo `fases abiertas en plan/execution: ` | `AptoCoherenceOpenPhases` |

Schema `sddia.process.execution-telemetry.schema.json`: añadir `VALIDACION_MD_ABSENT`, `CERBERO_RBAC_DENIED`.

## Precedencia

Orden en `map_friction_code`: prefijos AUT-225 intactos; cubetas AUT-227 antes del ramal genérico `apto_coherence` / `FAIL_F2_DOC`; sin solapamiento con `global APTO con fases abiertas:`.

## Oráculos

- `sddia-qa run-cargo-test` — `sddia-io --lib` (`aut227_five_friction_cubets_and_precedence`)
- `sddia-qa run-cargo-test` — `execute-process --lib -- --test-threads=1`
- `verify-compiled-capsules` tras rebuild `-p` stale + `--seal-capsules`