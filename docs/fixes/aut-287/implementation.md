---
feature_name: aut-287
created: "2026-12-19"
process: bug-fix
branch_name: fix/aut-287
persist_ref: docs/fixes/aut-287
pbi_ref: AUT-287
tracker_ref: AUT-287
execution_id: "804d3cbd-5c9a-4025-af34-9c3e5b6186d7"
---

# Implementación — AUT-287

## L1 — Hazard whitespace en valores no citados

- `SHELL_META` ahora incluye `' '` y `'\t'` junto a metacaracteres previos.
- `value_has_shell_hazard`: si `quoted == true` → sin hazard; si no, detecta whitespace vía `SHELL_META` + `$()` existente.
- Kind reutilizado: `dotenv-unquoted-metachar`.
- Hint actualizado: menciona espacios/tabs explícitamente.
- Sin `source`/ejecución shell del contenido dotenv.

## L3 — Vacunas unitarias

| ID | Test | Oráculo |
|----|------|---------|
| O-1 | `detects_unquoted_space` | `BAD=hello world` → violación key `BAD` |
| O-2 | `detects_unquoted_tab` | tab literal → violación key `TAB` |
| O-3 | `ignores_quoted_whitespace` | `"..."` / `'...'` con espacio/tab → OK |
| O-4 | `detects_unquoted_pipe` / `ignores_quoted_metachar` | regresión metachar |

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/tools/sddia-qa/src/gate_env_dotenv_shell_hazard.rs` | L1 + L3 |
| CLI / `main.rs` | Inalterado (comando ya registrado) |
| `.dev/.env.example` | Sin cambio (valores activos sin whitespace no citado) |
