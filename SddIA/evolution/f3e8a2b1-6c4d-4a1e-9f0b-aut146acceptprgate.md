---
uuid: f3e8a2b1-6c4d-4a1e-9f0b-a9146accee01
version: 1.0.0
type: evolution
status: CANONICO
tracker_ref: AUT-146
created: 2026-11-29
---

# AUT-146: accept-pr anti-reentrada post-merge y gate CI remoto

Corrige reentrada `post-merge` durante Fusión Soberana (`SDDIA_SKIP_HOOKS` en merge), idempotencia `PullRequest_Merged`, consulta `statusCheckRollup` fail-closed, y `ReviewCiGreen` acoplado a checks reales. Procesos `accept-pr` 2.1.0, `pull-request-review` 2.4.0.