---
feature_name: aut-274
created: "2026-12-16"
process: bug-fix
phase: design
branch_name: fix/aut-274
persist_ref: docs/fixes/aut-274
document_id: PBI-FIX-CHECK-OPEN-ACS-NON-BLOCKING
tracker_ref: AUT-274
execution_id: "1ebcf3f7-99f8-4cf8-bb70-3cc071e18cf9"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-274: `check_open_acs` respeta `non_blocking_findings`

## Misión

Alinear `check_open_acs` (`sw-cycle-persist`) con la semántica ya admitida por `apto_coherence` / Argos: cuando `validacion.md` declara `global: APTO` y lista hallazgos en `non_blocking_findings`, esos checks **no** deben figurar como ACs abiertos. Hoy cualquier resultado distinto de `APTO`/`PASS`/`N/A` entra en `open`, dispara `PARENTAL_CLOSE_GATE_BLOCKED` en `delivery-close-cycle` y fuerza rework (patrón documentado tras `AUT-271`).

## Diagnóstico (estado actual)

| Superficie | Defecto |
|------------|---------|
| `ValidacionManifest` (`validacion_manifest.rs`) | No declara `non_blocking_findings`; serde lo descarta / no tipa |
| `check_open_acs` (L25–L36) | Marca `open` todo check cuyo `CheckResult` no sea `Apto`/`Pass`/`NotApplicable`; ignora exenciones |
| Oráculo de coherencia | Fixture `apto_coherence.rs` L1259: `global: APTO` + `foo: NO_APTO` + `non_blocking_findings: [foo]` es coherente; DCC lo rechaza vía parental gate |

## Touchpoints (locked)

| Superficie | Cambio |
|------------|--------|
| `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/validacion_manifest.rs` | Campo `non_blocking_findings: Vec<String>` con `#[serde(default)]` (opcional → vacío); actualizar literales de tests/`reseal_validacion` que construyen el struct |
| `…/ops/check_open_acs.rs` | Tras detectar check no cerrado: si `global` es `APTO` (trim + ignore ASCII case) **y** `c.id` ∈ `non_blocking_findings`, **no** empujar a `open`; resto de `NO_APTO`/`OPEN`/`Other` no eximidos siguen bloqueando |
| Tests unitarios en `check_open_acs` (o módulo adyacente con `FakeArtifactFs`) | (1) `NO_APTO` listado + `global: APTO` → `open` vacío de ese id; (2) `NO_APTO` fuera de la lista → id en `open` |

### Semántica del filtro (fail-closed)

```text
check no cerrado?
  ├─ global == APTO (case-insensitive) AND id ∈ non_blocking_findings → omitir
  └─ en otro caso → incluir en open
```

- Sin `global: APTO` (ausente / `NO_APTO` / otro): `non_blocking_findings` **no** exime.
- `objectives.md` open ids: sin cambio.
- `open_check_ids()` del manifest: sin cambio en este fix (sigue siendo “por resultado”); el gate parental usa `check_open_acs`.
- No ampliar ops de la cápsula (`D-P7`).

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | `ValidacionManifest` deserializa `non_blocking_findings` (YAML/JSON); ausente → `[]` |
| AC-2 | `check_open_acs`: con `global: APTO`, check `NO_APTO` listado en `non_blocking_findings` **no** aparece en el `Vec` abierto |
| AC-3 | `check_open_acs`: `NO_APTO` (u otro no cerrado) **fuera** de `non_blocking_findings` sí aparece; sin `global: APTO` la lista no exime |
| AC-4 | `cargo test -p sw-cycle-persist --lib` 100 % verde |

## Fuera de alcance

- Cambiar política de Argos / qué checks pueden degradarse a `non_blocking_findings` (troncales `F2`/`F3`/`F4`/`DOC_HONESTY_*` siguen fall-closed en `apto_coherence`).
- Ampliar `open_check_ids` ni consumidores fuera de `check_open_acs` / parental gate.
- Semillas bajo `docs/todos/` (Cumulo / `Kaizen_Alert_Required`).
