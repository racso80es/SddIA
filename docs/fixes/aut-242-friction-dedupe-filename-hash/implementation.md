---
feature_name: aut-242-friction-dedupe-filename-hash
created: "2026-12-13"
process: bug-fix
branch_name: fix/aut-242-friction-dedupe-filename-hash
persist_ref: docs/fixes/aut-242-friction-dedupe-filename-hash
tracker_ref: AUT-242
execution_id: "c2a614f1-0494-45ca-bfba-75084cb4fa82"
---

# Implementation — AUT-242

## H1 — Nombre de fichero

- `stem_for_dedupe_key`: sanitizado legado para claves cortas; si excede 200 bytes con `.json.tmp`, `{prefix_truncado_utf8}_{sha256_hex}`.
- `mark_emitted`: comprueba longitud del temporal antes de `create`.

## H2 — Parseo de clave

- `parse_dedupe_key_segments`: `code` antes del primer `|`; `start`/`end` tras los dos últimos `|`; `raw` = interior.

## H3 — Tests

- Módulo `aut242_tests`: clave >300 bytes, determinismo, prefijos largos compartidos, frontera UTF-8, `raw` con `|`.

## H4 — Dependencias

- `sha2 = "0.10"`; `tempfile` dev-only.