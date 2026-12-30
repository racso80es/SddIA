---
feature_name: sddia-audit-kit
updated: "2026-12-30"
pbi_ref: AUT-356
execution_id: "b31627c0-ef28-4fff-bba8-040a58175b17"
phase: remediacion-bf1b
---

# Implementación — sddia-audit-kit

## Superficie

- Crate `SddIA/tools/sddia-audit-kit` (11 módulos `src/*`, lib + bin).
- Manifiesto `SddIA/tools/sddia-audit-kit.md` + fila en `SddIA/tools/index.md`.
- `SddIA/Cargo.toml` (`default-members`) y `SddIA/Cargo.lock` (solo paquete local `sddia-audit-kit`).
- Documentación de ciclo en `docs/features/sddia-audit-kit/`.

## Resumen T0–T15

| Tarea | Resultado |
|-------|-----------|
| T0 | F1 `safe_to_mutate: true`; F2 rama `feat/sddia-audit-kit`, `head` alineado con `main` |
| T1–T8 | Crate satélite: ops `snapshot`/`persist`, Canal 1, saneador, reloj, store local, 38 tests lib |
| T9 | Tool registrada (uuid `4d096238-fd42-430e-bd98-9d787ca67ed6`) |
| T10 | `cargo test --lib` verde, `RUSTFLAGS=-Dwarnings` |
| T11 | Build release/debug + testigos `.sha256` (kit + resellado de 42 cápsulas stale detectadas post-build) |
| T12 | KA-TOR-01 `43/43`, tools-index `21/21`, contratos `19/19`, manifest incluye `slug: sddia-audit-kit` |
| T13 | Smoke `#snapshot` + `#persist` vía `sddia-run --tool`; rechazo `DERIVED_MISMATCH`; limpieza smoke en `.SddIA/audits/` |
| T14 | Barrera P7: sin diff en `execute-process` / `sddia-core` / `sddia-io`; deps cerradas |
| T15 | Artefactos de cierre (este archivo, `execution.md`, `validacion.md`, `oracle-green.log`) |

## Dependencias del crate

5 entradas en `[dependencies]`, 0 `[dev-dependencies]` (ver `Cargo.toml`).

## Evidencia P7

- Único `Command::new` en `canal1.rs` (spawn `sddia-qa` sellado).
- Sin lecturas `.env` / `env::var` en fuentes productivas del kit.
- Marcadores host ensamblados en runtime (`sanitize` / tests).

## Remediación BF-1 / BF-2 (Argos NO_APTO)

### BF-1 — `sanitize.rs` (AC-2)

- `redact_bearer_basic`: escaneo sobre cadena completa; idempotencia si el token ya es `<redacted>`.
- `pre_redact_sensitive_pairs`: sin retorno temprano; salta `://`; consume literales `<redacted>`; `=` fuera de `DELIMS` para preservar pares `KEY=<redacted>`.
- `redact_url_creds`: cursor `scan` sobre todas las apariciones `://` con credenciales `user:pass@`.
- Tests: `bearer_basic_redacted`, `pre_redact_second_secret_after_redacted_marker`, `dual_url_creds_redacted`; `oracle_tests::snapshot_da2_and_secrets_zero` reforzado (Bearer/Basic, `=<redacted>`+secreto, 2× URL, `~/z`, `C:\w`).

### BF-2 — `store.rs` (AC-3)

- `reject_symlinks_in_chain`: recorrido incremental desde `self.base`; `symlink_metadata` por nivel (sin `exists()` previo); `NotFound` válido; symlink vivo o colgante ⇒ `PATH_REJECTED`.
- Tests `#[cfg(unix)]`: `store_rejects_dangling_symlink_in_chain`, `store_rejects_symlink_intermediate_directory`.

### `clock.rs` (opcional)

- `div_euclid` / fechas pre-1970 (`year_month_pre_1970_utc`); sin cambio de contrato RFC3339 positivo.

### Verificación post-fix

- T10–T15 re-ejecutados; `oracle-green.log` actualizado; `validacion.md` sin edición manual (re-verificación en `--resume-execution`).

### BF-1B — UTF-8 y delimitadores en `pre_redact_sensitive_pairs` (Argos r2)

- `is_delim_char`: solo ASCII; avance con `len_utf8()` en barridos `char_indices`.
- Separadores: copia literal `idx..sep_idx` + `sep` + espacios horizontales tras `:`/`=`; valores entre comillas redactados como `"<redacted>"`.
- `is_value_terminator`: `:`/`=` no cortan valores (`hora: 12:30` intacto).
- Tests: `bf1b_*` en `sanitize.rs` + `oracle_tests::sanitize_bf1b_utf8_and_legitimate_colons`.