---
feature_name: aut-280
created: "2026-12-17"
process: bug-fix
phase: design
branch_name: fix/aut-280
persist_ref: docs/fixes/aut-280
tracker_ref: AUT-280
execution_id: "37b84620-1d25-463b-b937-10fc3526c3de"
priority: high
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-176
friction:
  - DOC_COHERENCE
  - FRICTION_AC_PARTIAL
---

# Spec — AUT-280: restringir `scan_ac_matrix_body` a la columna de estado/veredicto

Entrada: `objectives.md` (misión truncada en «mantener fallback fail-closed y te») + semilla orquestador (criterio completo) + código vivo en `apto_coherence.rs`.
Fix quirúrgico en `SddIA/engine/execute-process/src/engine/apto_coherence.rs` + vacunas unitarias en el mismo módulo. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; `bug-fix` no exige plan; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — `persist_ref` / `execution_id` / `branch_name` / proceso alineados; misión cortada; completar con semilla |
| Semilla orquestador | OK — anclas L918–L935 / L927; falsos positivos cuando celdas descriptivas empiezan por `NO_APTO`/`FAIL`/`PARCIAL`/`ABIERTO`/`PENDIENTE` con Resultado `APTO`; fallback fail-closed + tests |
| Código vivo | OK — `scan_ac_matrix_body` itera `cells[1..]`; `forbidden_ac_status_token` mira primer token; `split_md_table_cells` / `is_ac_or_ca_id` / `check_c5_ac_matrix` estables |
| Precedentes | OK — AUT-176 (`aut176_c5_ac_matrix_ignores_escaped_pipe_no_apto_in_description`: pipe escapado en Criterio); tests `ka_ac_partial_1_*` con cabecera `\| AC \| Estado \|` |
| `plan.md` | **No emitido** — 1 touchpoint productivo + vacunas unittest |

Nota MCP 1×N: `fs_*` materializa bajo el `project_root` del piloto (cwd Core / cache workspace). `objectives.md` vive en instance-root `docs/fixes/aut-280/`; este `spec.md` se proyecta al mismo `persist_ref` relativo (PersistKind::Fix / AUT-278). No editar `_agent_handoff.md`.

## Problema

Con `global: APTO`, `check_c5_ac_matrix` llama a `scan_ac_matrix_body` sobre `execution.md` / `validacion.md`. El escáner actual, ante una fila de matriz AC/CA, hace:

```text
for cell in &cells[1..] {  // ← TODAS las celdas no-ID
    if forbidden_ac_status_token(cell) { reasons.push(...); break; }
}
```

`forbidden_ac_status_token` clasifica el **primer token** de la celda (`PARCIAL`/`FAIL`/`NO_APTO`/`ABIERTO`/`PENDIENTE`). En tablas multi-columna (`\| ID \| Criterio \| Resultado \| Evidencia \|`), una celda **descriptiva** (Criterio/Evidencia) cuyo texto empieza por uno de esos tokens dispara fricción `FRICTION_AC_PARTIAL` (`apto_coherence_ac_partial` → DOC_COHERENCE) aunque la columna de veredicto diga `APTO`/`PASS`.

Impacto: falsos positivos de coherencia documental; bloqueo de cierre APTO legítimo; ruido Kaizen/DOC_COHERENCE.

## Reproducción (locked)

```markdown
---
global: APTO
verdict: ok
---

| ID | Criterio | Resultado | Evidencia |
|---|---|---|---|
| AC-7 | FAIL closed si falta evidencia | **APTO** | gate verde |
| AC-8 | NO_APTO cuando trunk gate rojo | **APTO** | ok |
| AC-9 | PARCIAL hasta smoke e2e | **APTO** | smoke ok |
```

Pre-fix: `validate_apto_coherence` → `Err` con `FRICTION_AC_PARTIAL` y reasons `validacion_AC-7=FAIL` (o similar) aunque Resultado sea APTO.
Post-fix: coherente (`Ok`).

Contraste verdadero positivo (debe seguir bloqueando):

```markdown
| ID | Criterio | Resultado | Evidencia |
|---|---|---|---|
| AC-5 | suite workspace | **PARCIAL** | pendiente |
```

Anclas de código (Tekton ancla a símbolos, no a líneas fósiles):

| Símbolo | Rol |
|---------|-----|
| `scan_ac_matrix_body` | Escaneo tablas + listas; **hotspot** (hoy `cells[1..]`) |
| `forbidden_ac_status_token` | Clasificador de token de estado (sin cambio semántico de vocabulario) |
| `split_md_table_cells` | Split MD con `\|` escapado (AUT-176) |
| `is_ac_or_ca_id` | Detecta fila de dato AC/CA (cabecera `AC` sin dígitos → `None`) |
| `check_c5_ac_matrix` | Orquestador persist `execution.md`/`validacion.md` |
| `FRICTION_AC_PARTIAL` | Código de fricción emitido |

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Alcance del loop | Se escanean **todas** las celdas post-ID, no solo la de veredicto |
| Tokenización | Primer token de Criterio/Evidencia colisiona con vocabulario de estado |
| Cabeceras reales | Matrices canónicas usan `Resultado` / `Estado` / `Estado Tekton` / `Veredicto` / `Status` |
| Listas `- AC-n: …` | Ya restringen al tail post-`:`; **fuera del defecto** (mantener) |
| Fail-closed ausente al restringir | Si se restringe sin fallback cuando no hay cabecera reconocible, se podrían **perder** verdaderos positivos |

## Directrices (D1–D6)

| ID | Decisión |
|----|----------|
| **D1** | Introducir helper `is_ac_status_header_cell(cell) -> bool`: tras `strip_md_token` + uppercase, el **primer token** (split whitespace) ∈ `{RESULTADO, ESTADO, VEREDICTO, STATUS}`. Cubre `Estado Tekton`, `Resultado final`, etc. |
| **D2** | En `scan_ac_matrix_body`, mantener `status_col: Option<usize>` por contexto de tabla. Ante fila `\|…\|`: (a) separador `---` → skip; (b) si `is_ac_or_ca_id(cells[0]).is_none()` y alguna celda es status-header → fijar `status_col = índice de la primera match`; (c) si hay `ac_id` → escanear solo esa columna. |
| **D3** | **Fallback fail-closed:** si `status_col` es `None` **o** el índice cae fuera de `cells.len()`, escanear `cells[1..]` como hoy (preferir falso positivo a dejar pasar `PARCIAL` real). |
| **D4** | Reset de `status_col` al salir del bloque tabla (línea no-`\|` tras haber estado en tabla) para no contaminar tablas posteriores en el mismo body. |
| **D5** | Ítems de lista (`- **AC-5:** PARCIAL …`) **sin cambio**: siguen pasando el tail a `forbidden_ac_status_token`. |
| **D6** | Vocabulario de tokens prohibidos y `FRICTION_AC_PARTIAL` **inalterados**. Sin mutar genomas; KM/`docs/todos/` solo Cúmulo / `Kaizen_Alert_Required`. Git solo `skill:git-manager`. |

## Solución

### L1 — Resolver columna de estado (AC-1, AC-2)

En `apto_coherence.rs`:

1. Añadir `is_ac_status_header_cell` (D1).
2. Reescribir el branch de tablas de `scan_ac_matrix_body` según D2–D4:
   - Con columna resuelta: `if let Some(bad) = forbidden_ac_status_token(&cells[idx]) { reasons.push(format!("{source}_{ac_id}={bad}")); }`
   - Sin columna / índice inválido: loop `cells[1..]` (D3).
3. No tocar `forbidden_ac_status_token` ni `check_c5_ac_matrix` salvo necesidad de visibilidad `pub(crate)` para tests unitarios del helper (preferir tests de integración vía `validate_apto_coherence` como el resto del módulo).

### L2 — Vacunas unitarias (AC-3, AC-4, AC-5)

En el mismo `#[cfg(test)]` de `apto_coherence.rs`:

| Test | Expectativa |
|------|-------------|
| `aut280_descriptive_cell_fail_token_with_resultado_apto_passes` | Criterio empieza por `FAIL`/`NO_APTO`/`PARCIAL`/`ABIERTO`/`PENDIENTE` + Resultado `**APTO**` → `validate_apto_coherence` Ok |
| `aut280_resultado_parcial_still_blocks` | Resultado `**PARCIAL**` → Err `FRICTION_AC_PARTIAL` + reason `AC-*` |
| `aut280_estado_header_two_col_still_blocks` | Regresión `\| AC \| Estado \|` + `AC-5 \| **FAIL**` → bloquea (paridad `ka_ac_partial_1_matrix_rejects_apto`) |
| `aut280_no_status_header_fail_closed_scans_all` | Tabla sin cabecera reconocible (`\| AC \| Nota \|`) con celda `NO_APTO` → **sigue bloqueando** (D3) |
| Mantener | `aut176_c5_ac_matrix_ignores_escaped_pipe_no_apto_in_description`, `ka_ac_partial_1_passing_matrix_with_notes_passes`, `ka_close_4_man50_counterfactual` |

### L3 — Verificación (AC-6)

```text
cargo test -p execute-process apto_coherence -- --nocapture
# o filtro: aut280_ / ka_ac_partial_1_ / aut176_c5_ac_matrix
```

## Criterios de aceptación

| ID | Criterio | Verificación |
|----|----------|--------------|
| **AC-1** | Tablas con cabecera `Resultado`/`Estado`/`Veredicto`/`Status` (incl. sufijos tipo `Estado Tekton`) solo evalúan esa columna con `forbidden_ac_status_token` | Test `aut280_descriptive_*` + `aut280_resultado_parcial_*` |
| **AC-2** | Celdas Criterio/Evidencia que empiezan por tokens prohibidos **no** generan `FRICTION_AC_PARTIAL` si la columna de veredicto es APTO/PASS | Test descriptivo multi-token |
| **AC-3** | Verdaderos positivos en columna de estado siguen bloqueando (`PARCIAL`/`FAIL`/`NO_APTO`/`ABIERTO`/`PENDIENTE`) | Test `aut280_resultado_parcial_*` + regresión Estado 2-col |
| **AC-4** | Sin cabecera de estado reconocible → fallback fail-closed (escaneo `cells[1..]`) | Test `aut280_no_status_header_fail_closed_*` |
| **AC-5** | Listas `- AC-n: TOKEN …` sin regresión | Cubierto por tests existentes / smoke del módulo |
| **AC-6** | Suite unitaria del módulo en verde; AUT-176 pipe escapado intacto | `cargo test -p execute-process` filtros arriba |

## Fuera de alcance

- Cambiar vocabulario de tokens o el mapping DOC_COHERENCE.
- Reescribir matrices históricas en `docs/**`.
- Escanear prosa libre fuera de tablas/listas AC (otros checks del módulo).
- Mutación de genomas / proceso `bug-fix` / emisión `plan.md`.
- Escritura KM bajo `docs/todos/` (solo Cúmulo / evento Kaizen).

## Riesgos y mitigación

| Riesgo | Mitigación |
|--------|------------|
| Cabeceras no canónicas (`Check`, `Gate`) sin alias → menos sensibilidad | D3 fail-closed conserva bloqueo |
| Varias columnas `Estado` + `Resultado` | Tomar **primera** match (D2); documentar en test si aparece en fixtures |
| Falso negativo si Criterio se etiqueta mal como `Estado` | Convención documental; AC-1 lista blanca estrecha de aliases |

## Entrega Tekton

1. Branch `fix/aut-280` (ya tipada en objectives).
2. Implementar L1 + L2 en `apto_coherence.rs` únicamente (salvo imports de test).
3. Oracle: test rojo mínimo pre-parche opcional en sesión; post-parche verde con filtros AC-6.
4. Sin `plan.md`. Git solo vía `skill:git-manager`.
