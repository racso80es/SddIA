---

feature_name: aut-288
created: "2026-12-19"
process: bug-fix
phase: design
branch_name: fix/aut-288
persist_ref: docs/fixes/aut-288
pbi_ref: AUT-288
tracker_ref: AUT-288
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-257
  - AUT-272
  - AUT-279
friction:
  - PEGAMENTO_COGNITIVO
execution_id: "000154f2-5ba3-4878-adec-25bbcafba8f4"
---
# Spec — AUT-288: proyectar `provides[].contract` → `io_contracts` + meta-inputs `bug-fix`

Entrada: `objectives.md` + semilla Kaizen F5 + código vivo (`capabilities_manifest.rs`, `bug-fix.md`, `resolver.rs`).
Fix quirúrgico en proyección RO del manifiesto de capacidades y contrato de inputs de `bug-fix`. **No** se emite `plan.md`: sin blueprint genómico nuevo; `bug-fix` no exige plan; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / `persist_ref` / `execution_id` / `branch_name` / proceso alineados |
| Semilla orquestador (Kaizen F5) | OK — `fm_io_contracts` L143–172; meta-inputs `tracker_ref`, `project_slug`, `resume` en `bug-fix.md` L12–18; tests `sddia-qa`; **sin** `sddia-io` / `sddia-core` |
| Código vivo | OK — anclas abajo; tipado en HEAD de diseño |
| Precedentes | OK — AUT-257 (manifiesto v1); AUT-272 (`processes[]` + `cli_flags`); AUT-279 (`resume` + hidratar `persist_ref`); process-contract v1.5.0 (inputs universales opcionales) |
| `plan.md` | **No emitido** — 2–3 touchpoints + vacunas; sin proceso nuevo |

Nota MCP 1×N: `fs_*` materializa bajo el `project_root` del piloto. Este `spec.md` se proyecta a `docs/fixes/aut-288` (PersistKind::Fix). No editar `_agent_handoff.md`.

## Problema

### P1 — `io_contracts` ciego a Metadatos Activos (`provides`)

`capabilities-manifest --json` construye `compiled_capsules.items[].io_contracts` solo vía `fm_io_contracts`, que escanea la lista plana `io_contracts:` del frontmatter del genoma.

Estado tipado (pre-fix):

| Pieza | Hecho verificado |
|-------|------------------|
| `fm_io_contracts` ≈L143–172 | Solo activa al ver `io_contracts:`; recoge ítems `- token`; **ignora** `provides:` |
| Genomas con `provides[].contract` | p. ej. `linear-tracker-adapter.md`: `provides: [{ id: tracker:lifecycle, contract: tracker.lifecycle, version: 1.0.0 }]` **sin** lista `io_contracts:` |
| `collect_manifest` → `identity(..., io)` | Propaga el vector vacío → manifiesto **sin** el contrato semántico que el genoma ya declara |
| DI / PBI-042 | Aduana Temprana consume `provides` del genoma; el manifiesto RO queda desalineado (pegamento cognitivo) |

Cadena defectuosa:

```text
genoma.md
  provides:
    - id: tracker:lifecycle
      contract: tracker.lifecycle   ★ declarado
  # (sin io_contracts:)

fm_io_contracts(text)
  → on=false siempre (no hay io_contracts:)  ★
  → []

identity(..., io_contracts: [])
  → capabilities-manifest JSON sin tracker.lifecycle
```

### P2 — Meta-inputs de orquestación ausentes en `bug-fix`

`bug-fix.md` inputs (≈L12–18) declara semilla + topología + anclas de rama/persist, pero **no** documenta:

| Clave | Uso vivo |
|-------|----------|
| `tracker_ref` | Ancla Linear/file; slug defaults (`defaults.rs`); lifecycle / AUT-279 fixtures |
| `project_slug` | Transporte Workspace 1×N / Kalma2; paridad `refine-item` |
| `resume` | process-contract v1.5.0 universal; AUT-279 hydrate desde `active-executions` |

Efecto: `processes[]` del manifiesto (AUT-272) y operadores/IDE no ven estas claves como parte del contrato `bug-fix`, aunque el runtime ya las entiende.

**Trampa de validación:** `validate_process_inputs_ex` trata **toda** clave en `inputs` como obligatoria salvo `RUNTIME_INJECTED` / `DEFAULTABLE`. Declarar las tres sin ampliar `DEFAULTABLE` → `INPUT_VALIDATION` en invocaciones que hoy omiten esas claves (regresión dura).

## Reproducción (locked)

```text
# Oráculo unitario (crate sddia-qa / capabilities_manifest)
# 1) Fixture genoma con provides[].contract y SIN io_contracts:
#      provides:
#        - id: cap:demo
#          contract: demo.contract
#          version: 1.0.0
# 2) Pre-fix: fm_io_contracts / items[].io_contracts → [] (falso vacío)
# 3) Post-fix: io_contracts contiene "demo.contract" (orden estable, dedupe)
# 4) Unión: io_contracts: [a] + provides contract b → ["a","b"] sorted

# Oráculo proceso (manifiesto / fixture AUT-272 ampliado)
# Pre-fix: processes[name=bug-fix].inputs sin tracker_ref|project_slug|resume
# Post-fix: las tres claves aparecen en inputs[] del manifiesto

# CLI (regresión no-invasiva):
#   sddia-qa capabilities-manifest --json
#   # DA-2: 0 abs host; schema_version 1.0.0; items con provides proyectados
```

Anclas (Tekton ancla a símbolos; líneas = tipado al diseño):

| Zona | Rol |
|------|-----|
| `fm_io_contracts` L143–172 | ★ Proyectar también `provides[].contract` |
| `frontmatter_block` / `is_relative_token` | Reutilizar filtros DA-2 / token relativo |
| `collect_manifest` / `identity` | Sin cambio de firma; solo el vector `io` se enriquece |
| `bug-fix.md` inputs ≈L12–18 | ★ Declarar meta-inputs |
| `DEFAULTABLE` en `resolver.rs` | ★ Companion anti-regresión (opcionalidad) |
| tests `aut257_*` / `aut272_*` | No-regresión; nuevas `aut288_*` |

## Causa raíz

1. **Proyección incompleta:** `fm_io_contracts` modela solo la lista legacy `io_contracts:`, no la proyección natural de Metadatos Activos (`provides[].contract`) hacia el campo homogéneo del manifiesto.
2. **Contrato documental incompleto:** `bug-fix` omite meta-inputs de orquestación ya universales / usados en cadena resume·tracker·1×N.
3. **Acoplamiento validación↔declaración:** ampliar `inputs` sin `DEFAULTABLE` convierte opcionales en obligatorios.

## Solución (parche local; sin blueprint)

### L1 — `fm_io_contracts` proyecta `provides[].contract`

En `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` (`fm_io_contracts`):

1. Conservar el escaneo actual de `io_contracts:` (lista `- token`).
2. Añadir escaneo del bloque `provides:`:
   - Al ver línea `provides:` → entrar en modo provides.
   - Mientras el bloque continúe (líneas indentadas / ítems `- …` / claves anidadas), recoger valores de líneas `contract: <token>` (trim, quitar comillas).
   - Salir del bloque con la misma heurística de fin que `io_contracts` (clave top-level no indentada).
3. Empujar cada `contract` que pase `is_relative_token` (p. ej. `tracker.lifecycle`, `demo.contract`).
4. Al final: `sort` + `dedup` (ya existente) sobre la unión `io_contracts ∪ provides.contracts`.
5. **No** proyectar `requires_capability[].contract` de fases de proceso (fuera de semilla; genomas de cápsula usan `provides`).
6. **No** mutar `sddia-io` / `sddia-core`.
7. Preferir parser línea-a-línea alineado al estilo actual; si Tekton elige `serde_yaml` solo dentro de esta fn, debe preservar determinismo y DA-2.

### L2 — Meta-inputs en `bug-fix.md`

En `SddIA/library/codexes/codex-software-engineering/process/bug-fix.md`, sección `inputs` (≈L12–18), **añadir** (sin eliminar las existentes):

| Clave | Summary orientativo |
|-------|---------------------|
| `tracker_ref` | Referencia opaca del ítem tracker (Linear/file); opcional |
| `project_slug` | Slug de proyecto registrado (Workspace 1×N / transporte); opcional |
| `resume` | Reanudar ejecución desde registro activo (`true`/`false`); opcional |

Orden sugerido: tras las anclas de persist/rama **o** agrupadas al final del bloque `inputs` — estable y legible; Tekton fija un orden y lo refleja en vacunas de manifiesto.

Post-mutación FM:

1. Recalcular `hash_signature` con `sddia-qa recalc-process-hash-signatures --write --files bug-fix` (no inventar hash a mano).
2. Bump menor de `version` del proceso solo si la norma local lo exige ante cambio de contrato de inputs; si no, documentar en `implementation.md`.

### L3 — Opcionalidad (`DEFAULTABLE`) — companion obligatorio

En `SddIA/engine/execute-process/src/core/resolver.rs`, añadir a `DEFAULTABLE`:

- `tracker_ref`
- `project_slug`
- `resume`

Sin esto, L2 rompe `bug-fix` fresco sin esas claves. Fuera de alcance explícito de la semilla está **no** tocar `sddia-io`/`sddia-core`; `execute-process` **sí** es superficie legítima del companion.

Semántica:

- Ausencia → no falla validación.
- Valor explícito no-blank → no pisar (defaults existentes).
- `resume: true` sigue gobernado por AUT-279 (hydrate); este fix **no** reabre hydrate.

### L4 — Vacunas `sddia-qa`

| ID | Oráculo |
|----|---------|
| O-1 | Fixture genoma solo-`provides` → `io_contracts` contiene el `contract` |
| O-2 | Fixture con `io_contracts: [a]` + `provides` contract `b` → unión sorted/deduped `{a,b}` |
| O-3 | Fixture sin provides ni io_contracts → `[]` |
| O-4 | `collect_manifest` / proceso sembrado: `bug-fix.inputs` incluye `tracker_ref`, `project_slug`, `resume` (tras L2 en repo o fixture de test que espeje el FM) |
| O-5 | DA-2: JSON manifiesto sin abs host; `schema_version` permanece `1.0.0` |
| O-6 | `cargo test -p sddia-qa --lib` filtro `aut288` (y regresión `aut257`/`aut272`) verde |

Companion execute-process (si L3):

| ID | Oráculo |
|----|---------|
| O-7 | `validate_process_inputs` con def que declara las tres meta-keys + solo `bug_summary` (+ injected) → OK |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | `provides[].contract` de genomas de cápsula aparece en `compiled_capsules.items[].io_contracts`. |
| AC-2 | Unión con `io_contracts:` explícitos: sorted + dedupe; sin inventar tokens. |
| AC-3 | `bug-fix.md` declara `tracker_ref`, `project_slug`, `resume` en `inputs`. |
| AC-4 | Invocar `bug-fix` **sin** esas tres claves sigue pasando `INPUT_VALIDATION` (DEFAULTABLE). |
| AC-5 | Tests O-1…O-6 verdes; regresión AUT-257/272; cero tocados `sddia-io` / `sddia-core`. |
| AC-6 | Sin `plan.md` / sin proceso nuevo / sin semillas en `docs/todos/` desde Tekton/Argos. |

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/tools/sddia-qa/src/capabilities_manifest.rs` | L1 proyección; L4 tests `aut288_*` |
| `SddIA/library/codexes/codex-software-engineering/process/bug-fix.md` | L2 meta-inputs + hash |
| `SddIA/engine/execute-process/src/core/resolver.rs` | L3 `DEFAULTABLE` (+ test O-7 opcional en ese crate) |
| `sddia-io` / `sddia-core` | **Prohibido** |

## Fuera de alcance

- Proyectar `requires_capability[].contract` de fases de proceso al manifiesto.
- Bump `schema_version` / ruptura consumidores AUT-257.
- Reabrir AUT-279 (hydrate) o AUT-283 (pbi_ref body).
- Declarar las mismas meta-keys en `feature.md` / `refactorization.md` (solo `bug-fix` en esta semilla).
- Mutar `sddia-io` / `sddia-core`.
- Semillas Kaizen / `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).

## Blueprint

No aplica (fix localizado en proyección manifiesto + declaración FM + DEFAULTABLE). Cascada: Tekton → `implementation.md` / `execution.md`; Argos → `validacion.md`. **No** se materializa `plan.md`.

## Riesgos / no-regresión

| Riesgo | Mitigación |
|--------|------------|
| Declarar inputs sin DEFAULTABLE | L3 / AC-4 obligatorios en la misma PR |
| Duplicar contract ya listado en `io_contracts:` | `dedup` existente |
| Parse frágil de YAML anidado | Vacunas O-1/O-2; preferir solo líneas `contract:` bajo `provides` |
| Hash de proceso desalineado | `recalc-process-hash-signatures` |
| Falso positivo DA-2 | Tokens de contrato sin `/` abs; gate `run()` intacto |

## Orden de forja sugerido

1. Ola 0: capturar rojo unitario `aut288` / manifiesto sin proyección → `{persist_ref}/oracle-red.log` si procede.
2. L1 + tests O-1…O-3, O-5.
3. L3 DEFAULTABLE (+ O-7).
4. L2 `bug-fix.md` + recalc hash; O-4 / manifiesto real.
5. Suite `sddia-qa --lib aut288` + regresión `aut257`/`aut272`; `implementation.md` / `execution.md`.

## Veredicto de diseño

**design-ready** — contrato quirúrgico suficiente; `plan.md` no requerido.
