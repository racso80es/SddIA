---
feature_name: aut-248-daily-rollup-sha256-idempotence
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-248-daily-rollup-sha256-idempotence
persist_ref: docs/fixes/aut-248-daily-rollup-sha256-idempotence
tracker_ref: AUT-248
execution_id: "f850acce-d858-4094-93cd-f1c70161b2dc"
---

# Implementation — AUT-248

## H1 — Idempotencia FS

- `envelopes_logically_equal` / `window_reports_logically_equal` ignoran `report.generated_at_utc`.
- `write_session` relee JSON existente; retorna sin escribir si hay paridad lógica.
- Fichero ilegible: cae en ruta de escritura atómica normal.

## H2 — Serialización

- `SessionRollupEnvelopeDto` y DTOs de `WindowRollupReportDto` con `Deserialize` para round-trip.

## H3 — Tests

- `aut248_first_write_creates_file`
- `aut248_double_write_no_logical_delta_preserves_sha256_and_generated_at`
- `aut248_logical_delta_updates_file_and_generated_at`
- `aut248_corrupt_existing_file_is_overwritten`