---
capabilities:
- imap-mailbox-poll
- email-stimulus-injection
context: peripheral-sensing
contract: daemons-contract v1.0.0
execution:
  entrypoint: SddIA/daemons/email-watcher.sh
  heartbeat_interval_seconds: 30
  runtime: native-rust
hash_signature: sha256:bd8fb3631ebe947c5952dec16c8022f10a2f38db2821063f72b057dff731485b
jurisdiction: Aislada — Ceguera Lógica. Solo inyecta eventos físicos en el bus
name: email-watcher
source_sha256: sha256:385a15a8479d3eac6b28ca163a68292b90d3e14fdb4284513e0590f94ea1b221
telemetry_provided: true
telemetry_schema:
- uptime_seconds
- pid
- status
uuid: 773a11e7-3a42-4eba-a383-79dd6ef8c263
version: 1.0.0
---

# email-watcher

## Propósito

Centinela Capa 0: sondeo IMAP **read-only** (`EXAMINE` + `BODY.PEEK`) → instancia `Email_Received` en `eda_fractal.domain`. No invoca orquestador. No interpreta veredicto. Watermark UID en estado de instancia (`.SddIA/daemons/state/email-watcher.json`) con `imap_identity_sha256` sobre `{host}|{port}|{mailbox}|{user}`. Ante cambio de cuenta IMAP o watermark por encima del techo del buzón, bootstrap automático (F-07, lote ≤50). Emite `Daemon_Heartbeat` cada 30s.

## Ciclo de ejecución

Latido/tick vía entrypoint en frontmatter; binario nativo en `SddIA/target/release/<daemon>`.

Forja de definición: in-ciclo (F-01: `entity-manager` no declara clase `daemon`; `daemon-creator` sin porte nativo). UUID vía `action:crypto-broker`.
