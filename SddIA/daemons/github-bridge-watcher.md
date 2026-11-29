---
capabilities:
- github-pr-bridge
- dlt-oracle
context: source-control
contract: daemons-contract v1.0.0
execution:
  entrypoint: SddIA/daemons/github-bridge-watcher.sh
  heartbeat_interval_seconds: 60
  runtime: native-rust
hash_signature: sha256:30c7aa3357e63408ba45b1a6ea8ca8bf220376fd388ff12f8840b86082154f21
jurisdiction: Aislada — Ceguera Lógica. Solo inyecta eventos físicos en el bus
name: github-bridge-watcher
source_sha256: sha256:5afdfad21c2c4d102bffcd8c1abccb9c58305a753ff2596fbaf2a27f1e59864b
telemetry_provided: true
telemetry_schema:
- uptime_seconds
- pid
- status
uuid: 456a3d9b-70b6-4113-9283-16ba6d142793
version: 1.1.0
---

# github-bridge-watcher

## Propósito

Oráculo sensor DLT: detecta PRs remotos (GitHub API o fixture lab), delega anclaje IOTA en handler nativo `github_bridge::process_pr`, materializa `PullRequest_Presented`. Binario Rust en `SddIA/target/{release|debug}/github-bridge-watcher`; launcher `SddIA/daemons/github-bridge-watcher.sh`. Emite `Daemon_Heartbeat` cada 60s.

## Ciclo de ejecución

Latido/tick vía entrypoint en frontmatter; binario nativo en `SddIA/target/release/<daemon>`.
