---
feature_name: aut-270
created: "2026-12-16"
process: bug-fix
branch_name: fix/aut-270
persist_ref: docs/fixes/aut-270
tracker_ref: AUT-270
execution_id: "1495d4cb-c987-4c7a-a3f5-e9f30d6693d7"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-270: rollup_path relativo (DA-2)

## Misión

Sanear la emisión de `rollup_path` para que el JSON de `telemetry-rollup` (modo diario) y `telemetry-session-close` no publique rutas absolutas de host. La ruta lógica es relativa al repositorio, vía `path_for_json`.

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/tools/sddia-qa/src/rollup_path.rs` | Helper `rollup_path_for_json` / `relativize_rollup_path_fields` |
| `SddIA/tools/sddia-qa/src/telemetry_rollup.rs` | Campo `rollup_path` relativo; el `PathBuf` absoluto queda solo para lectura de disco |
| `SddIA/tools/sddia-qa/src/telemetry_session_close.rs` | Campo `rollup_path` relativo y reescritura de claves anidadas del mismo nombre antes de stdout |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | `rollup_path` bajo el repo se serializa relativo (`path_for_json`), sin prefijo absoluto POSIX ni unidad Windows |
| AC-2 | Claves `rollup_path` anidadas en el sobre se relativizan; si el path queda fuera del repo, el campo se omite |
| AC-3 | Basename de ficheros de rollup/stdout de test `<= 128` bytes |
| AC-4 | Oráculos `--lib` de `sddia-qa` y `execute-process` en verde; KA-TOR-01 `stale_count: 0` tras sellar `sddia-qa` |
