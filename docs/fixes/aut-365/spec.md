---
feature_name: aut-365
created: "2026-12-31"
process: bug-fix
phase: design
branch_name: fix/aut-365
persist_ref: docs/fixes/aut-365
pbi_ref: AUT-365
tracker_ref: AUT-365
execution_id: "12ef72dc-f4d3-4b0a-8a1f-000a4bec55c7"
priority: high
effort_est: M
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-163
  - AUT-225
  - AUT-245
  - AUT-253
  - AUT-261
  - AUT-333
  - MAN-63
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-365: normalizar `raw_code` de bloqueos Argos/PPR y tipificar las prosas `UNCLASSIFIED`

Entrada: `objectives.md` + semilla del runtime AUT-365. PersistKind::Fix → `docs/fixes/aut-365`.
`spec.md` + `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo combina Ola 0, una variante aditiva de enum, sync de schema, normalizador nuevo en el builder, reglas nuevas en el mapper, vacunas `--lib` y rebuild de consumidores de `sddia-io`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión completa, rama `fix/aut-365`, `persist_ref`, `execution_id`. |
| Cuerpo Linear AUT-365 | Canal `.SddIA/state/tracker-outbound/AUT-365.jsonl`: solo eventos refine/lifecycle (`update_issue_description`, `update_issue_state`, `create_comment`). Texto del issue **no materializado** vía MCP. ACs anclados a la semilla + árbol. |
| `SddIA/sddia-io/src/execution_telemetry_build.rs` | OK — `extract_raw_codes` empuja `message.trim()` íntegro como `raw_code` cuando `status == blocked`. Sin normalización ni extracción de token. |
| `SddIA/sddia-io/src/execution_telemetry_contracts.rs` | OK — `map_friction_code` solo reconoce literales exactos y prefijos; prosa → `_ => Unclassified`. `normalize_stable_text` (privada) ya filtra rutas absolutas de host y timestamps para `anomaly_fingerprint`. `SCHEMA_VERSION = "1.1.0"`. |
| `SddIA/contracts/sddia.process.execution-telemetry.schema.json` | OK — enum `FrictionCodeDto` sincronizado con Rust hasta `CAPABILITY_PROVIDER_MISMATCH` + `UNCLASSIFIED`; `x-sddia.version` `1.1.0`. |
| Rollup `.SddIA/telemetry/rollups/2026-12-30.json` | OK — 5 entradas `UNCLASSIFIED` (ver corpus). |
| Rollup `.SddIA/telemetry/rollups/2026-12-31.json` | OK — 1 entrada `UNCLASSIFIED` (ver corpus). |
| `sddia-telemetry-rollup` (re-map de `Unclassified` vía `map_friction_code` al agrupar) | Por precedente AUT-333 (no re-leído en esta fase). Tekton lo confirma en T0; si no re-mapea, el histórico queda como está (cero rewrite de rollups). |
| MCP `git_status` | `?? docs/fixes/aut-365/` |
| `rg`/`grep` vía `run_check` | Denegado por Cerbero (`CERBERO_DENY: executable not in whitelist`). Oráculos de compilación y test quedan a Tekton en host autorizado. |

## Corpus Pareto `UNCLASSIFIED` (locked)

| # | Día | `raw_code` (literal del rollup) | Bytes | Origen |
|---|-----|---------------------------------|-------|--------|
| P1 | 12-30 | `Veredicto: **blocked**.` | 23 | `message` de fase blocked (Argos/PPR), freq 2 |
| P2 | 12-30 | `Veredicto: **blocked** (requiere rebuild release de \`execute-process\` y \`sddia-qa\` fuera de la aduana MCP para cerrar \`stale_count: 0\`).` | 136 | `message` fase blocked |
| P3 | 12-30 | `- **Bloqueos (\`NO_APTO\`, BF-1…BF-7):** (1) las 3 acciones omiten …` (cortado en 500 caracteres / 504 bytes, contiene `…` multibyte) | 504 | Argos Verificación (feature AUT-357) |
| P4 | 12-30 | `gate-entity-no-anemia failed` | 28 | gate de entidad (delivery-close / forja) |
| P5 | 12-30 | `SNAPSHOT_DIRTY_SKIPPED` | 22 | `Deterministic snapshot` |
| P6 | 12-31 | `` - `BF-3R` (`AC-4`) y `BF-4R` (`AC-5`): `cerbero_di_rbac.rs` duplica … `` | 308 | Argos Verificación (feature AUT-357) |

## Problema

```text
phase.status = blocked + message = <prosa markdown del agente>
  → extract_raw_codes: raw_code = message.trim()   (sin normalizar, hasta 500 chars)
  → map_friction_code: ninguna regla → Unclassified
  → friction_pareto: una fila UNCLASSIFIED por cada variante tipográfica de la misma causa
```

Efectos:

1. Bloqueos de veredicto Argos/PPR (P1, P2, P3, P6) son invisibles en la taxonomía y fragmentan el Pareto por decoración markdown (`**`, backticks, viñetas).
2. Dos literales de motor (P4, P5) caen en `Unclassified` aunque su cubeta canónica existe (`ENTITY_ANEMIA_VIOLATION`, `DIRTY_WORKTREE_UNCLOSED`).
3. El `raw_code` de prosa puede arrastrar rutas absolutas de host o rutas efímeras de instancia (DA-2) al ledger y al rollup; hoy solo `anomaly_fingerprint` las filtra.
4. El `message` llega cortado a 500 caracteres por un emisor; cualquier recorte posterior por bytes rompería en mitad de un carácter multibyte (`…`).

## Reproducción (locked)

1. `fs_read` `execution_telemetry_build.rs` → `extract_raw_codes` hace `out.push(t.to_string())` para `message` blocked.
2. `fs_read` `execution_telemetry_contracts.rs` → ningún matcher para `Veredicto:`, `NO_APTO`, `BF-<n>`, `stale_count`, `gate-entity-no-anemia failed`, `SNAPSHOT_DIRTY_SKIPPED`.
3. `fs_read` rollups `2026-12-30.json` / `2026-12-31.json` → P1–P6 como `UNCLASSIFIED`.
4. En host autorizado: `map_friction_code(Pk).code == Unclassified` para k = 1..6.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Builder | `extract_raw_codes` trata el `message` de una fase blocked como si fuera un código: lo copia tal cual. |
| Mapper | Solo literales/prefijos de motor. No existe clasificación de prosa de veredicto ni cubeta para «agente bloqueó». |
| Enum | Ninguna variante representa un bloqueo de veredicto de agente (Argos/PPR). |
| DA-2 | El filtro de rutas (`normalize_stable_text`) existe pero no se aplica al `raw_code` del ledger. |

## Decisión ABI 1.1.0

- Se añade **una** variante aditiva `AgentVerdictBlocked` (cable `AGENT_VERDICT_BLOCKED`) justo antes de `Unclassified`. Doctrina AUT-245 / AUT-261 / AUT-333: variante aditiva de enum = compatible; `SCHEMA_VERSION` y `x-sddia.version` permanecen `1.1.0`.
- Cero campos nuevos. `FrictionCodeEntryDto`, `PhaseTelemetryDto`, `ProcessExecutionTelemetryDto` y `AnomalyRecord` conservan forma y `deny_unknown_fields`.
- Cero renombres ni reordenaciones de variantes existentes (incluido el cable `KA_TOR01_DRIFT`).
- El ledger histórico (JSON ya escrito) sigue deserializando sin cambios.

## Directrices (D1–D9)

| ID | Decisión |
|----|----------|
| **D1** | Variante `AgentVerdictBlocked` antes de `Unclassified` en `FrictionCodeDto`; añadir `"AGENT_VERDICT_BLOCKED"` antes de `"UNCLASSIFIED"` en el enum del schema. Resto del schema intacto. |
| **D2** | Nueva `pub fn normalize_friction_prose(raw: &str) -> String` en `execution_telemetry_contracts.rs`. Pasos en orden: (a) quitar decoración markdown `**`, `__`, backticks; (b) quitar marcador de viñeta inicial (`- `, `* `, `> `); (c) descartar tokens que sean ruta absoluta de host (`token_is_absolute_host_path`), timestamp (`token_is_timestamp`) o ruta efímera de instancia DA-2 (prefijo, tras recortar puntuación, `.SddIA/workspaces/`, `.SddIA/telemetry/`, `.SddIA/state/`); (d) colapsar espacios; (e) acotar a **200 caracteres** cortando en frontera de `char` (nunca por bytes). Determinista e idempotente: `normalize(normalize(x)) == normalize(x)`. |
| **D3** | Builder: en `extract_raw_codes`, **solo** la rama `message` de fase blocked pasa por `normalize_friction_raw_message`: `n = normalize_friction_prose(t)`; si `map_friction_code(&n).code != Unclassified` → `raw = n`; si no, se escanean los tokens de `n` (recortando puntuación) y el **primer** token cuyo `map_friction_code` sea distinto de `Unclassified` se usa como `raw` (token canónico extraído); si ninguno → `raw = n`. Si `n` queda vacío, no se empuja nada. Las claves de `CODE_KEYS` no cambian (solo `trim`). |
| **D4** | Mapper: reglas nuevas de prosa **solo** en el brazo fallback `_ =>` del `match trimmed` (función privada `classify_agent_prose(trimmed)`), así ninguna regla existente pierde precedencia. Se evalúan sobre una vista `plain` = `trimmed` sin `**`/`__`/backticks ni viñeta inicial. Orden: (1) `plain` contiene `stale_count` o `rebuild release` → `KaTor01Drift`; (2) `plain` en minúsculas empieza por `veredicto: blocked`, `veredicto: no_apto`, `veredicto: no apto` o `verdict: blocked` → `AgentVerdictBlocked`; (3) algún token de `plain` (split por caracteres no `[A-Za-z0-9_]`) es exactamente `NO_APTO` → `AgentVerdictBlocked`; (4) `plain` empieza por `BF-` seguido de dígito → `AgentVerdictBlocked`; (5) si no → `Unclassified`. |
| **D5** | Literales exactos nuevos en el `match trimmed`: `gate-entity-no-anemia failed` → `EntityAnemiaViolation`; `SNAPSHOT_DIRTY_SKIPPED` → `DirtyWorktreeUnclosed`. Mismo trato que AUT-261/AUT-333: con afijos → `Unclassified`. |
| **D6** | `map_friction_code` sigue devolviendo `raw_code = raw` (input original, sin trim). La normalización del ledger ocurre en el builder (D3), no en el mapper. Así la reclasificación de rollups históricos funciona sobre el texto markdown original y las vacunas de `raw_code` existentes siguen verdes. |
| **D7** | Invariantes de regresión: `prefix CONTRABANDO_SUSTRATO`, `prefix PROCESS_INTERRUPTED`, `CAPABILITY_PROVIDER_MISMATCH extra`, `execution.md frontmatter YAML ilegible` y `custom_noise` siguen en `Unclassified` (la extracción de token de D3 vive en el builder, no en el mapper). |
| **D8** | Conservar emisores (`execute-process`, gates, Argos/PPR), el corte de 500 caracteres aguas arriba, `derive_process_execution_status`, `map_phase_status`, `anomaly_fingerprint` (puede reutilizar helpers, sin cambiar su salida para entradas existentes) y `SCHEMA_VERSION`. Cero rewrite de `.SddIA/telemetry/`. Cero `docs/todos/`. |
| **D9** | Vacunas `--lib` con prefijo `aut365_` (nombres ≤ 128 B) en `execution_telemetry_contracts.rs` (mapper, normalizador, serde, schema version) y en `execution_telemetry_build.rs` (builder end-to-end con `project_phase_telemetry` / `collect_friction_codes`). Rebuild KA-TOR-01 de consumidores de `sddia-io` (`execute-process`, `sddia-qa`, `sddia-telemetry-rollup`; debug + release). |

## Mapa locked post-fix

| Entrada | `map_friction_code(entrada).code` | `raw_code` en ledger (vía builder, fase blocked) |
|---------|-----------------------------------|--------------------------------------------------|
| P1 `Veredicto: **blocked**.` | `AgentVerdictBlocked` | `Veredicto: blocked.` |
| P2 `Veredicto: **blocked** (requiere rebuild release … \`stale_count: 0\`).` | `KaTor01Drift` (regla 1 precede a la 2) | normalizado sin backticks ni `**`, ≤ 200 chars |
| P3 `- **Bloqueos (\`NO_APTO\`, BF-1…BF-7):** …` (504 B) | `AgentVerdictBlocked` | normalizado, ≤ 200 chars, sin panic por `…` |
| P4 `gate-entity-no-anemia failed` | `EntityAnemiaViolation` | `gate-entity-no-anemia failed` |
| P5 `SNAPSHOT_DIRTY_SKIPPED` | `DirtyWorktreeUnclosed` | `SNAPSHOT_DIRTY_SKIPPED` |
| P6 `` - `BF-3R` (`AC-4`) y … `` | `AgentVerdictBlocked` | normalizado, ≤ 200 chars |
| message blocked `Fase bloqueada por HEADLESS_SHELL_DENIED tras reintento` | (mapper directo: `Unclassified`) | builder extrae `HEADLESS_SHELL_DENIED` → `HeadlessShellDenied` |
| `custom_noise` / literales con afijos (D7) | `Unclassified` | sin cambio |

## Solución

### Ola 0 — oráculo en rojo

Tekton materializa `docs/fixes/aut-365/oracle-red.log` con: `fs_read` del builder y del mapper (puntos 1–2 de Reproducción), las filas P1–P6 de los rollups y, si el host lo permite, la vacuna `aut365_` en rojo antes de mutar producto.

### Producto

1. `execution_telemetry_contracts.rs`: variante D1; helpers de markdown/viñeta y DA-2; `normalize_friction_prose` (D2); `classify_agent_prose` + literales D5 en `map_friction_code` (D4/D5).
2. `execution_telemetry_build.rs`: `normalize_friction_raw_message` + uso en la rama `message` de `extract_raw_codes` (D3).
3. `SddIA/contracts/sddia.process.execution-telemetry.schema.json`: token `AGENT_VERDICT_BLOCKED` (D1).

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | P1, P3 y P6 → `AgentVerdictBlocked`; P2 → `KaTor01Drift`; P4 → `EntityAnemiaViolation`; P5 → `DirtyWorktreeUnclosed` vía `map_friction_code` sobre el literal **original** del rollup. | `sddia-qa run-cargo-test --json -- -p sddia-io --lib aut365_` |
| **AC-2** | Builder: una fase `{status: blocked, message: Pk}` produce `friction_code.code` según AC-1 y `raw_code` normalizado (sin `**`, backticks ni viñeta; ≤ 200 chars; frontera de `char` válida para P3). Fase no blocked con `message` → sin `friction_code` (comportamiento actual). `collect_friction_codes` deduplica P1 y su variante tipográfica `Veredicto: blocked.` en una sola entrada. | idem |
| **AC-3** | DA-2: `normalize_friction_prose` y el `raw_code` del builder no contienen rutas absolutas de host (`/…`, `~/…`, `C:\\…`/`C:/…`), timestamps ISO ni rutas `.SddIA/workspaces/` `.SddIA/telemetry/` `.SddIA/state/`. Idempotencia verificada. Las vacunas construyen las rutas por concatenación (sin literales de host en el fuente). | idem |
| **AC-4** | Extracción de token canónico desde prosa blocked (D3) y preservación de literales estrictos en el mapper (D7). | idem |
| **AC-5** | ABI 1.1.0: `SCHEMA_VERSION == "1.1.0"`; serde de `AgentVerdictBlocked` == `"AGENT_VERDICT_BLOCKED"`; el schema en disco lista ese token antes de `UNCLASSIFIED` y conserva `x-sddia.version` `1.1.0`; ledger histórico deserializa y `FrictionCodeEntryDto` sigue rechazando campos extra. | vacunas `aut365_` + `fs_read` schema + `sddia-qa verify-contracts-parity --json` |
| **AC-6** | Regresión verde de `aut209_`, `aut225_`, `aut227_`, `aut232_`, `aut245_`, `aut253_`, `aut261_`, `aut263_`, `aut264_`, `aut333_`, `friction_*`, `build_includes_friction_dedup`. | `sddia-qa run-cargo-test --json -- -p sddia-io --lib` |
| **AC-7** | Rebuild KA-TOR-01 de consumidores debug + release; diff de entrega limitado a los 3 ficheros de producto + `docs/fixes/aut-365/`; 0 paths bajo `.SddIA/telemetry/` y `docs/todos/`. | `sddia-qa verify-compiled-capsules --json` + porcelain vía `skill:git-manager` |

## Fuera de alcance

- Cambiar emisores de `message` (Argos, PPR, `execute-process`) o el corte de 500 caracteres.
- Reescribir rollups o ledger histórico bajo `.SddIA/telemetry/`.
- Bump de `SCHEMA_VERSION` o campos nuevos en DTOs.
- Clasificación semántica por LLM o regex genéricas sobre prosa libre más allá de D4.
- Semillas Kaizen en `docs/todos/` (solo `agent:cumulo` / `Kaizen_Alert_Required`).

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/sddia-io/src/execution_telemetry_contracts.rs` | D1, D2, D4, D5 + vacunas `aut365_` |
| `SddIA/sddia-io/src/execution_telemetry_build.rs` | D3 + vacunas `aut365_` del builder |
| `SddIA/contracts/sddia.process.execution-telemetry.schema.json` | token `AGENT_VERDICT_BLOCKED` |
| `docs/fixes/aut-365/` | `oracle-red.log`, `oracle-green.log`, `implementation.md`, `execution.md` |

## Riesgos

| Riesgo | Mitigación |
|--------|------------|
| Regla `contains stale_count` captura prosa no relacionada | Solo se evalúa en el fallback de prosa (tras todas las reglas existentes); vacuna de precedencia P2. |
| Consumidor sin recompilar no conoce `AGENT_VERDICT_BLOCKED` | D9 rebuild KA-TOR-01 debug + release; AC-7. |
| Corte por bytes en multibyte | D2(e) por `char`; vacuna con P3 (504 B con `…`). |
| Pérdida de detalle en `raw_code` | Detalle completo sigue en `validacion.md` / handoff del agente; el ledger guarda la forma estable. |
