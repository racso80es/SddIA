---
capabilities:
- kalma2-http-bridge
- daemon-heartbeat
context: system-operations
contract: daemons-contract v1.0.0
execution:
  entrypoint: SddIA/scripts/daemons/kalma2-bridge.sh
  heartbeat_interval_seconds: 30
  runtime: native-rust
hash_signature: sha256:d4565acf92a4266c30c35f73bf4d8dded6ddf5a0fa72217263791618a47c2df1
jurisdiction: Órgano de interfaz HTTP. Circuito de vitalidad; no Ceguera Lógica plena.
name: kalma2-bridge
source_sha256: sha256:83711bb5c0c77637eedd01136e68ed845ddd52b6eba8f8a86551707d6f44bdcf
telemetry_provided: true
telemetry_schema:
- uptime_seconds
- pid
- status
uuid: abdafa2f-bfea-4b30-ab2b-4fbafbdcb903
version: 1.0.0
---

# kalma2-bridge

## Propósito

Órgano de interfaz HTTP Kalma2. Circuito de vitalidad (lock, side-channel, Daemon_Heartbeat). No es sensor periférico; excepción a Ceguera Lógica plena del daemons-contract §2.

## Ciclo de ejecución

Latido/tick vía entrypoint en frontmatter; binario nativo en `SddIA/target/release/<daemon>`.

Forja: `daemon-creator` (porte nativo `run_daemon_forge`). UUID vía `action:crypto-broker`.
