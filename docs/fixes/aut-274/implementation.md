---
feature_name: aut-274
created: "2026-12-16"
process: bug-fix
phase: Ejecución
branch_name: fix/aut-274
persist_ref: docs/fixes/aut-274
tracker_ref: AUT-274
execution_id: "1ebcf3f7-99f8-4cf8-bb70-3cc071e18cf9"
agent: tekton
---

# Implementation — AUT-274

## Resumen

`check_open_acs` alinea con `apto_coherence`: con `global: APTO`, los checks listados en `non_blocking_findings` dejan de contarse como ACs abiertos.

## Cambios

### L1 — `ValidacionManifest`

Archivo: `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/validacion_manifest.rs`

- Campo `non_blocking_findings: Vec<String>` con `#[serde(default)]` (ausente → `[]`).
- Literales de tests actualizados; test `deserializes_non_blocking_findings`.
- Default en `reseal_validacion` cuando no hay manifest previo.

### L2 — Filtro `check_open_acs`

Archivo: `…/ops/check_open_acs.rs`

Semántica fail-closed:

```text
check no cerrado?
  ├─ global == APTO (trim, ignore ASCII case) AND id ∈ non_blocking_findings → omitir
  └─ en otro caso → incluir en open
```

### L3 — Tests

- `non_blocking_no_apto_with_global_apto_does_not_block`
- `no_apto_outside_non_blocking_still_blocks`
- `non_blocking_does_not_exempt_without_global_apto`

## Fuera de alcance (sin tocar)

- `open_check_ids()` del manifest
- Política Argos / apto_coherence
- Ampliar ops de la cápsula
