---
capabilities:
- linear-tracker-poll
- eda-bus-inject
context: tracker-operations
contract: daemons-contract v1.0.0
execution:
  entrypoint: SddIA/daemons/linear-bridge-watcher.sh
  heartbeat_interval_seconds: 60
  runtime: native-rust
hash_signature: sha256:ce80a2052b7dfc19c47b9e08f9009d39b671c81f686022906f4db29eeb1b95b1
jurisdiction: Aislada — Ceguera Lógica. Solo inyecta eventos físicos en el bus
name: linear-bridge-watcher
source_sha256: sha256:a5db1a28b222c4f9ef90fbf14ad9b2dd7d6ef1ac695ddbe66179be31919ce5c9
telemetry_provided: true
telemetry_schema:
- uptime_seconds
- pid
- status
uuid: 5171f316-d417-4e4d-99ee-884b8008bb01
version: 1.0.0
---

# linear-bridge-watcher

## Propósito

Sensor Linear: polling list_issues y POST webhook lab (bind local, firma HMAC); materializa Tracker_Issue_Changed (`source`: poll | webhook); anti-eco vía tracker-outbound; sin apply markdown.

## Ciclo de ejecución

Latido/tick vía entrypoint en frontmatter; binario nativo en `SddIA/target/release/<daemon>`.

Variables lab (no en manifiesto): `SDDIA_LINEAR_WEBHOOK_PORT`, `SDDIA_LINEAR_WEBHOOK_BIND` (default `127.0.0.1`), `LINEAR_WEBHOOK_SECRET`.

Forja: `daemon-creator` (porte nativo `run_daemon_forge`). UUID vía `action:crypto-broker`.
