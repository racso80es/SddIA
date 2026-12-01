---
feature_name: man-58-evolution-write-determinista
created: "2026-12-01"
process: feature
purpose: Blueprint de proceso — evolution-write determinista + intent tipado + orden DCC
phases:
  - id: ola0-red-oracles-and-baseline
    status: done
  - id: intent-schema-dto-parity
    status: done
  - id: evolution-write-host-orchestration
    status: done
  - id: relacionado-from-diff-and-gate
    status: done
  - id: dcc-order-evolution-before-digest
    status: done
  - id: prompts-entity-manager-and-close
    status: done
status: done
branch_name: feat/man-58-evolution-write-determinista
persist_ref: docs/features/man-58-evolution-write-determinista
tracker_ref: MAN-58
document_id: PBI-EVOLUTION-WRITE-DETERMINISTA
execution_id: "69300554-bc05-4bd7-afa9-ed1f71533489"
---
# Plan — man-58-evolution-write-determinista

## Fases declarativas (blueprint)

```yaml
phases:
  - id: ola0_red_oracles
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    status: done
    intent: "Registrar baseline limpio y capturar fallo esperado de AC-1..AC-5 en oracle-red.log antes de tocar genoma/productivo (KZ-PRM-01)."
    delegates_to: ["tool:sddia-qa", "skill:git-manager"]
  - id: intent_schema_dto
    name: "Schema sddia.evolution.intent + EvolutionIntentDto + paridad"
    status: done
    intent: "Alta schema/DTO solo-semántico, catálogo verify-contracts-parity y rechazo de campos mecánicos inyectados."
    delegates_to: ["skill:filesystem-manager", "tool:sddia-qa"]
  - id: evolution_write_host
    name: "Host sddia-qa evolution-write (orquestación atómica)"
    status: done
    intent: "Subcomando que valida intent, UUID v4, canonical_hash SSOT, detalle v1.1.2 + Evolution_log atómicos; sin fork de hash."
    delegates_to: ["skill:filesystem-manager", "tool:sddia-qa"]
  - id: relacionado_gate
    name: "Derivación relacionado desde diff + fixture gate"
    status: done
    intent: "Calcular relacionado exhaustivo (L-EXCL/L-SELF) en host; fixture multi-path → EVOL_OK a la primera."
    delegates_to: ["tool:sddia-qa", "skill:git-manager"]
  - id: dcc_order
    name: "Orden delivery-close-cycle: evolution antes de diff_digest"
    status: done
    intent: "Fase/handler + codex para materializar/commitear evolution antes del sello final de validacion.md."
    delegates_to: ["skill:filesystem-manager", "action:execute-process", "skill:git-manager"]
  - id: prompts_close
    name: "Prompts/norma/skill vía entity-manager + cierre"
    status: done
    intent: "Veto de redacción manual (D-E5); apuntar corpus a evolution-write; oráculos en verde; evolution-write del propio cierre; delivery-close-cycle."
    delegates_to: ["action:execute-process", "tool:sddia-qa", "skill:git-manager"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético (evidencia `skill:git-manager`); stubear/registrar oráculos `AC-1..AC-5`; capturar rojo en `oracle-red.log` **antes** de schema/DTO/`evolution-write` productivos. Dependencia: superficie MAN-57 disponible (no reabrir). | AC-1..AC-5 |
| **T1** | `SddIA/contracts/sddia.evolution.intent.schema.json` + `EvolutionIntentDto` en `sddia-io`; catálogo paridad; tests rechazo de `hash_integrity`/`relacionado`/`id_cambio` en intent; mapa D-E2 `change_type`→`tipo_operacion`. | AC-1 |
| **T2** | Brazo `sddia-qa evolution-write`; orquestar register/persist existentes; bump renderer a `contrato_version` **1.1.2** para altas nuevas; tests atomicidad / dry-run. | AC-2 |
| **T3** | Derivación host de `relacionado` desde `origin/main...HEAD` + L-EXCL/L-SELF; fixture ≥2 paths materiales; `gate-evolution --range` → `EVOL_OK`. | AC-3 |
| **T4** | Actualizar `delivery-close-cycle.md` + engine (`delivery_close.rs` / `phase_capsules.rs`): materialización/commit evolution **antes** de `diff_seal`; test de secuencia sin resello espurio. Genoma proceso vía `entity-manager` si indexado. | AC-4 |
| **T5** | Norma sync, skill register, instrucciones Cúmulo/planes: única vía `evolution-write`; mutaciones indexadas vía `entity-manager`; gate grep K-PROMPT; oráculos verdes; cierre con `evolution-write` + `delivery-close-cycle`; Git solo `skill:git-manager`. | AC-5 (+ cierre AC-1..AC-4) |

### Cierre de tareas

- [x] **T0** — Ola 0 y `oracle-red.log`
- [x] **T1** — Schema + DTO + paridad
- [x] **T2** — `evolution-write` host
- [x] **T3** — `relacionado` + gate
- [x] **T4** — Orden DCC
- [x] **T5** — Corpus y cierre

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 (rojo) | `verify-contracts-parity --json` (sin schema intent) + stubs `evolution_write` / orden DCC / grep corpus | fallo documentado → `oracle-red.log` |
| Post T1 | `verify-contracts-parity --json`; tests `evolution_intent::` | verde AC-1 |
| Post T2/T3 | `cargo test -p sddia-qa evolution_write::`; fixture + `gate-evolution --json --range` | verde AC-2/AC-3 |
| Post T4 | test/smoke `delivery_close_evolution_before_digest` | verde AC-4 |
| Cierre | grep corpus K-PROMPT + suite DCC | verde AC-5 + CI |

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas; Git solo `skill:git-manager`.
- Genoma indexado solo vía `entity-manager` / creators (DA-2); Kaizen TODOs solo `agent:cumulo` o `Kaizen_Alert_Required`.
- No fork de `canonical_hash` ni de reason-codes de `gate-evolution`.
- No migración histórica de `SddIA/evolution/`; no reabrir MAN-57.
- Tras merge: ningún prompt autoriza completar mecánicos a mano si falla la cápsula (D-E5/D-E8).