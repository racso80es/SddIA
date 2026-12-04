---
uuid: "cfe0aa32-6d4a-4ba6-a8f6-90f05bac17d8"
name: "materialize-telemetry-item-card"
version: "1.0.0"
contract: "actions-contract v1.2.0"
context: "ecosystem-evolution"
capabilities:
  - "materialize_telemetry_item_card"
hash_signature: "sha256:d40d60cc03edd2c3bf84292d0e5aa180fe7515475e398bed298f5ac1b764c69c"
---

# Acción: materialize-telemetry-item-card

## 1. Propósito

Suscriptor `PullRequest_Merged` (AUT-165): ficha termodinámica en `.SddIA/telemetry/cards/<ITEM>.json`.

## 2. Orquestación

Parsear `tracker_ref` del payload ECST. Invocar rollup `ByTrackerRef` vía crate `sddia-telemetry-rollup` y adapter `card_fs`. Skip fail-soft si `tracker_ref` vacío. Prohibido escribir `docs/audits/`.

## 3. Límites

Sin git push/commit; fire-and-forget DA-5.
