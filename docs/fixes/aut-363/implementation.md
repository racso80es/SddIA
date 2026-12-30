---
feature_name: aut-363
created: "2026-12-30"
process: bug-fix
branch_name: fix/aut-363
persist_ref: docs/fixes/aut-363
tracker_ref: AUT-363
execution_id: "cadad624-ecf8-4b28-a07f-25d22a16c3fd"
agent: tekton
status: executed
---

# Implementation — AUT-363

- `normalize_refine_verdict_literal`: acepta solo `refined` / `needs_clarification`; otros valores → needs + diagnóstico.
- Rama `!wants_refined`: `data.refine_gate` JSON + pregunta resumen en `open_questions`.
- Schema enum + `CONTRACT_ENUM` en validación RefineOutputDto.
- Prompt Kalma2: veredictos permitidos explícitos (sin `ok`).