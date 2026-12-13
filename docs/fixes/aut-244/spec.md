---

feature_name: aut-244
created: "2026-12-13"
process: bug-fix
branch_name: fix/aut-244
persist_ref: docs/fixes/aut-244
tracker_ref: AUT-244
execution_id: "38f9de05-b7f3-400b-a73f-b36a22b1d8f0"
---
# Spec — AUT-244: idempotencia evolution-write en reintentos DCC

Reintento de `delivery-close-cycle` tras fallo post-`Materializar evolution` no debe duplicar registros/commits en `SddIA/evolution/`. Cobertura determinista del diff `origin/main...HEAD` (solo registros `in_diff`) antes de `alta`; fail-closed si hay material nuevo sin cubrir.

AC-1 idempotencia (`wrote: false`, `idempotent: true`). AC-2 fail-closed gate-evolution. AC-3 oráculos `--lib` + KA-TOR-01.