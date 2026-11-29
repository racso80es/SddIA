---
capabilities:
- telegram-long-poll
context: peripheral-sensing
contract: daemons-contract v1.0.0
execution:
  entrypoint: SddIA/daemons/telegram-watcher.sh
  heartbeat_interval_seconds: 30
  runtime: native-rust
hash_signature: sha256:abdf0b15a38dbb0c869ad508ba9d64f3360cfeae04b492abb443c6530b755d30
jurisdiction: Aislada — Ceguera Lógica. Solo inyecta eventos físicos en el bus
name: telegram-watcher
source_sha256: sha256:7b6e62c32a54027d4aad649270eee76ffbc4494973b4e41904b61078849fb955
telemetry_provided: true
telemetry_schema:
- uptime_seconds
- pid
- status
uuid: 89a10029-d4bd-4abc-bb08-ff59f6faf17f
version: 1.1.0
---

# telegram-watcher

## Propósito

Centinela Capa 0: long polling Telegram → `telegram-gateway` vía `execute-process`. Intercepta `message`/`edited_message` y `callback_query`; cierra spinner con `answerCallbackQuery`. No interpreta preferencias. Binario Rust en `SddIA/target/{release|debug}/telegram-watcher`; launcher `SddIA/daemons/telegram-watcher.sh`. Emite `Daemon_Heartbeat` cada 30s.

## Ciclo de ejecución

Latido/tick vía entrypoint en frontmatter; binario nativo en `SddIA/target/release/<daemon>`.
