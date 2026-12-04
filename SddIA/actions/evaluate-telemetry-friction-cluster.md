---
uuid: "3ebfc670-6aad-4731-9a63-048ca9ccd30e"
name: "evaluate-telemetry-friction-cluster"
version: "1.0.0"
contract: "actions-contract v1.2.0"
context: "ecosystem-evolution"
capabilities:
  - "evaluate_telemetry_friction_clus"
hash_signature: "sha256:770c2f5139878f9175165a26417fa8d9e683648e6031bcf36544a76b703fd7a0"
---

# Acción: evaluate-telemetry-friction-cluster

## 1. Propósito

Suscriptor `Raw_Execution_Finished`: alarma reactiva `Kaizen_Friction_Cluster_Detected` sin Linear.

## 2. Orquestación

Anclar `finished_at_utc` del telemetría ingerida; `evaluate_friction_clusters` + dedupe FS; publicar dominio vía sink inyectado.

## 3. Límites

Prohibido `linear-tracker-adapter` y `Kaizen_Alert_Required`; sin agregación en execute-process.
