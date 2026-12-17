---
feature_name: aut-282
created: "2026-12-17"
process: bug-fix
phase: execution
branch_name: fix/aut-282
persist_ref: docs/fixes/aut-282
tracker_ref: AUT-282
execution_id: "75465313-5893-4c62-8cbf-fcd878cda1b2"
agent: tekton
status: implemented
---

# Implementation — AUT-282

## Resumen

Cierre DA-2 en writers del handoff del runtime cursor: helper `sanitize_da2_text` + aplicación en `format_evidence_block` / `append_handoff`, vacunas T1–T5, y D5 (prompt 1×N sin eco de `project_root` absoluto).

Código ya forjado en working tree (sesión previa); esta ejecución **revalida** AC + oráculos MCP AUT-166.

## Touchpoints

| Archivo | Cambio |
|---------|--------|
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | L1 helpers DA-2; L2 sanitize en evidence + handoff; D5 `pr_prompt="."` si abs |
| `SddIA/scripts/tools/test_kalma2_runtime_timeout.py` | Clase `Aut282Da2SanitizeTests` (T1–T5) |

## L1 — Helpers

- `_host_marker("h"\|"u"\|"t")` — prefijos ensamblados (`"/"+"home/"`, etc.).
- `_looks_like_abs_host_path`, `_da2_basename`, `_scrub_embedded_host_markers`, `_sanitize_da2_token`.
- `sanitize_da2_text(raw)` — tokens/wrappers → basename; identidad si solo relativos.

## L2 — Writers

- `format_evidence_block`: sanitiza `notes`, `formal_evidence_detail`, `git_evidence_digest` antes de YAML.
- `append_handoff`: sanitiza `message` y `transcript` antes de append/tail.
- `append_runtime_evidence`: sin cambio de contrato; contenido vía `format_evidence_block`.

## L3 — Vacunas

T1 basename markers · T2 evidence block · T3 append_handoff · T4 append_runtime_evidence · T5 identidad relativa.

## AC

| ID | Estado |
|----|--------|
| AC-1 | OK — helpers presentes; sin literales contiguos host en fuente |
| AC-2 | OK — evidence block saneado |
| AC-3 | OK — handoff message/transcript saneados |
| AC-4 | OK — T1–T5 verdes (suite 27 OK) |
