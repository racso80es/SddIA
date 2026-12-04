---
uuid: "9313e6cf-1cbe-423d-9c86-f1b2e0e62589"
name: "observe-kaizen-friction-cluster"
version: "1.0.0"
contract: "actions-contract v1.2.0"
context: "ecosystem-evolution"
capabilities:
  - "observe_kaizen_friction_cluster"
hash_signature: "sha256:cb7f5050a37ac94c0b6c35ea3ca25cd2508b7e8d37f3d299ee0d4f0586043bb3"
---

# Acción: observe-kaizen-friction-cluster

## 1. Propósito

Observador dominio de clúster de fricción: atestación efímera bajo `telemetry/clusters/`.

## 2. Orquestación

Persistir JSON de atestación por `dedupe_key`; Telegram fail-soft opcional; registrar métricas locales.

## 3. Límites

Cero issues Linear; cero `materialize-kaizen-alert-doc`.
