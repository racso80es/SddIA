---
capabilities:
- event_bus_audit
context: quality-assurance
contract: tools-contract v1.2.0
domain_origin: SddIA
hash_signature: sha256:1403075c9258460171d5059ca9551fce4796f91c2e2fedea7f7c9f222085f457
implementation_path_ref: SddIA/tools/event-bus-audit
name: event-bus-audit
outputs:
- success: boolean
- exitCode: integer
- error: string; diagnóstico si aplica
provides:
- contract: qa.probe
  id: qa:probe
  version: 1.0.0
source_sha256: sha256:078e676e7d0d1b89d7dcfa00e395e735584262381ea08604cc074f4629e8cfb7
uuid: 31fce110-1622-489c-a816-112849e22adb
version: 1.2.1
---

# event-bus-audit

## Propósito

Cápsula QA de auditoría EDA (store vía `EventManagerPort`). Emite Kaizen solo si `circuit_alert` o pending stale accionable.

## Operación

Binario bajo `SddIA/tools/event-bus-audit`; fase de proceso homónimo delega aquí con `qa:probe`.

`needs_kaizen = circuit_alert || actionable_stale_pending_count > 0`. No dispara por volumen histórico de dead-letter, dumps no-ECST (`github-bridge` / `FALLBACK_LOCAL_SIGNATURE`), testigos huérfanos ni pending `System_Fracture_Detected` (ya materializados). Flag `emit_kaizen_alert` (default `true`) no se duplica.

Emisión `Kaizen_Alert_Required`: `stamp_published_event` + `record_ecst` cuando `writes_store`; publicación exclusiva vía `EventManagerPort` (`eda://domain/<event_id>`), sin ficheros residuales en disco.

Cubre además el cruce catálogo `SddIA/events/{family}/` ↔ registros Cúmulo (`EMPTY_SUBSCRIBERS`, `FAMILY_MISMATCH`, `ORPHAN_REGISTRY_KEY`, `PURGE_BLACKHOLE`). Umbral orchestration/blackhole → `Kaizen_Alert_Required` sin fallar el audit (`success` se mantiene).

Proveedor canónico de capacidad `qa:probe` en bindings (PBI-043 H9).
