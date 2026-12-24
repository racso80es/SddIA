---

feature_name: aut-342
created: "2026-12-23"
process: bug-fix
tracker_ref: AUT-342
branch_name: fix/aut-342
persist_ref: docs/fixes/aut-342
execution_id: "807066a3-3245-4fd4-9851-7918415d2f36"
---
# spec — AUT-342

## Alcance

(a) Fixtures `cumulo.paths.json` en tests `aiua_stimulus::tests` con `capability_di.bindings` y copia de `capability-bindings.md`.

(b) Tests `evolution_write_before_digest_auto_seal_tests`: no mutar `.git/config` local del repo; identidad aislada con `git -c` en commits.
