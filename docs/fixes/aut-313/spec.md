---

feature_name: aut-313
created: "2026-12-21"
process: bug-fix
phase: design
branch_name: fix/aut-313
persist_ref: docs/fixes/aut-313
pbi_ref: AUT-313
tracker_ref: AUT-313
document_id: PBI-FIX-CHECK-OPEN-ACS-NON-BLOCKING-TOKEN
priority: high
effort_est: S
value_class: BLINDAJE
related:
  - AUT-274
  - AUT-241
execution_id: "7890f57e-c3aa-46b6-bae4-61506b4e44ce"
---
# Spec — AUT-313: emparejado estricto prefijo/token en `non_blocking_findings`

## Misión

Corregir `check_open_acs` para que, con `global: APTO`, un check no cerrado se exima cuando su ID aparece en una entrada de `non_blocking_findings` como token/prefijo acotado (incl. prosa PPR/Argos), no solo por igualdad exacta `id == finding`. El emparejado debe ser fail-closed ante subcadena (p. ej. `AC-1` no exime `AC-10`) para no reabrir el deadlock PPR↔DCC con falsos positivos.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión + persist_ref / rama / execution_id |
| Semilla orquestador | OK — igualdad exacta L36 vs prosa PPR; emparejado prefijo/token estricto |
| Código vivo | OK — `check_open_acs.rs` L29–L41; campo `non_blocking_findings` (AUT-274); tests actuales solo cubren IDs bare |
| AUT-274 / AUT-241 | OK — exención non_blocking + NA cerrado; este fix refina el predicado de membresía, no la política global-APTO |

## Diagnóstico (causa raíz)

Contraste verificado sobre el árbol piloto vía MCP:

| Pieza | Hecho |
|-------|--------|
| Predicado | `check_open_acs.rs` L36: `any(|id| id == &c.id)` — igualdad exacta. |
| Contrato AUT-274 | Eximir check no cerrado solo si `global` es APTO y el id está «en» `non_blocking_findings`. |
| Realidad PPR | Entradas de `non_blocking_findings` pueden ser prosa que menciona el check ID (p. ej. `AC-1: hallazgo menor…`), no el bare id. |
| Efecto | Exact match falla → el check sigue en `open` → `parental_close_gate` / DCC bloquean pese a `global: APTO` → deadlock PPR-DCC (ciclo no cierra / rework). |
| Cobertura | Tests AUT-274 (`foo` bare) no vacunan prosa ni `AC-1` vs `AC-10`. |

Cadena causal:

```text
PPR/Argos → validacion.md global: APTO
  + checks[AC-1]=NO_APTO
  + non_blocking_findings: ["AC-1: hallazgo menor…"]
  → check_open_acs: "AC-1" == "AC-1: …" → false
  → open contiene AC-1
  → parental_close / DCC → bloqueo / rework
  → PPR vuelve a marcar non_blocking → deadlock
```

## Diseño

Sin forja genómica ni blueprint de proceso. Parche local en `sw-cycle-persist` + vacunas `--lib`.

### D1 — Helper `finding_covers_check_id(finding, check_id) -> bool`

Función privada (o `pub(crate)`) en `check_open_acs.rs` (o módulo adyacente mínimo si hace falta testabilidad).

Reglas (orden):

1. `finding = trim(finding)`, `check_id = trim(check_id)`.
2. Si `check_id` vacío → `false` (fail-closed).
3. Si `finding == check_id` → `true` (conserva AUT-274 bare).
4. Buscar ocurrencias de `check_id` como substring en `finding` con **frontera de token** a ambos lados:
   - Continuación de ID = ASCII alfanumérico, `_` o `-`.
   - Frontera izquierda: inicio de string **o** el char previo **no** es continuación de ID.
   - Frontera derecha: fin de string **o** el char siguiente **no** es continuación de ID.
5. Cualquier ocurrencia con ambas fronteras → `true`; si no → `false`.

Case: comparación **sensible a mayúsculas** (IDs canónicos en YAML; no ampliar a ignore-case sin evidencia).

### D2 — Sustituir igualdad exacta en L36

```text
global_apto && non_blocking_findings.iter().any(|f| finding_covers_check_id(f, &c.id))
```

Sin cambiar:

- Requisito `global` APTO (trim + ignore ASCII case) para eximir.
- Tratamiento `Apto` / `Pass` / `NotApplicable` como cerrados (AUT-241).
- `objectives.md` open ids.
- `open_check_ids()` del manifest.
- Política Argos / `apto_coherence` sobre qué puede ir a non_blocking.

### D3 — Matriz de emparejado (contrato)

| finding | check_id | Esperado |
|---------|----------|----------|
| `AC-1` | `AC-1` | match (exact) |
| `AC-1: hallazgo menor` | `AC-1` | match (prefijo + frontera `:`) |
| `Hallazgo AC-1 (menor)` | `AC-1` | match (token mid-string) |
| `AC-10: prose` | `AC-1` | **no** match (`0` continúa ID) |
| `AC-1` | `AC-10` | **no** match |
| `foobar` | `foo` | **no** match |
| `foo` | `foo` | match |
| `  AC-1  ` / ` AC-1 ` | `AC-1` | match tras trim |
| `` (vacío) / solo espacios | cualquier | no match |
| cualquier | `` (vacío) | no match |

### D4 — Tests (oráculos)

| ID | Caso | Expectativa |
|----|------|-------------|
| T1 | `global: APTO`, check `AC-1: NO_APTO`, finding prosa `AC-1: hallazgo…` | `AC-1` **no** en open |
| T2 | Mismos checks `AC-1` y `AC-10` ambos `NO_APTO`; finding solo `AC-10: …` | `AC-10` exento; `AC-1` **sigue** en open |
| T3 | finding `AC-10: …` no exime check `AC-1` (y viceversa bare) | sin falso positivo subcadena |
| T4 | Regresión AUT-274: finding bare `foo` + `global: APTO` | `foo` no en open |
| T5 | Regresión: sin `global: APTO`, prosa con ID **no** exime | id en open |
| T6 | Unitario directo del helper con la matriz D3 (prefijo `aut313_` o `finding_covers_*`) | todos los casos D3 |

Oráculo Tiempo 2:

```text
sddia-qa run-cargo-test -- -p sw-cycle-persist --lib check_open_acs
# y/o filtro aut313_ / finding_covers
→ 0 fallos
```

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Con `global: APTO`, prosa en `non_blocking_findings` que contiene el check ID como token/prefijo acotado **exime** ese check de `open`. |
| AC-2 | No hay falso positivo por subcadena: `AC-1` no exime `AC-10` ni al revés; `foo` no exime `foobar`. |
| AC-3 | Igualdad exacta bare (AUT-274) y denegación sin `global: APTO` se conservan. |
| AC-4 | Cambios limitados a `check_open_acs` (+ helper/tests en el mismo crate); sin blueprint / `plan.md`. |
| AC-5 | `cargo test -p sw-cycle-persist --lib` (filtro anterior) 100 % verde vía `sddia-qa`. |

## Superficies de cambio

| Archivo | Cambio |
|---------|--------|
| `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/check_open_acs.rs` | Helper D1; predicado D2; tests T1–T6. |
| `docs/fixes/aut-313/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores. |

## Fuera de alcance

- Cambiar política Argos / `apto_coherence` sobre qué checks pueden degradarse a non_blocking.
- Ampliar `open_check_ids()` ni consumidores fuera de `check_open_acs` / parental gate.
- Ignore-case en IDs; normalización Unicode; regex lookahead (riesgo histórico kaizen-regex).
- Mutar genoma process/skill; semillas `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).
- Reescritura de `{persist}/_agent_handoff.md`.

## Blueprint

No aplica (parche local en un fichero del crate `sw-cycle-persist` + vacunas). Cascada: Tekton → `implementation.md` / `execution.md`; Argos → `validacion.md`. **No** se materializa `plan.md`.

## Riesgos / no-regresión

- Frontera con `-`/`_`: correcta para `AC-1` vs `AC-10`; no tratar `-` solo como separador de prosa al **interior** del ID.
- Prosa que cite el ID sin fronteras (p. ej. concatenado `XAC-1Y`) no exime — intencional fail-closed.
- No relajar el requisito `global: APTO` (AUT-274).
- Git solo vía `skill:git-manager`; evidencia nativa / PPR — sin bypass raw destructivo.
