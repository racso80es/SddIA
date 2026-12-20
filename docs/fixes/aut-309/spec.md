---
feature_name: aut-309
created: "2026-12-20"
process: bug-fix
phase: design
branch_name: fix/aut-309
persist_ref: docs/fixes/aut-309
pbi_ref: AUT-309
tracker_ref: AUT-309
execution_id: "94b53626-3aaf-47a1-9066-e834df13740c"
priority: high
effort_est: S
value_class: BLINDAJE
related:
  - AUT-140
  - AUT-175
  - AUT-285
  - AUT-306
---

# Spec — AUT-309: falso positivo EVIDENCE_EROSION por tracker_refs en frontmatter

## Misión

Eliminar el falso positivo `EVIDENCE_EROSION_DETECTED` en `refine-item` cuando el cuerpo refinado cita en `## Dependencias` (u otras secciones) referencias `AUT-*` / `MAN-*` que ya estaban **declaradas** en el frontmatter (`depends_on` y/o `tracker_ref` propio), sin debilitar la detección de erosión de evidencia técnica ni de refs **no** declaradas (p. ej. `AUT-999`).

## Diagnóstico estabilizado (HEAD en rama `fix/aut-309`)

Superficie locked (sin ampliar):

- `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs`
- `SddIA/engine/execute-process/src/engine/handlers/refine_item/dor.rs`
- Tests unitarios en esos módulos (y solo los call-sites de firma que el cambio obligue)

| Pieza | Hecho verificado |
|-------|------------------|
| `run.rs` L387 | `parse_properties(&canonical)` separa `(fm, body)` — el YAML queda fuera del cuerpo. |
| `run.rs` L425 | `dor::extract_locked_evidence(&body)` solo escanea el **body**; omite `depends_on` y `tracker_ref` del FM. |
| `run.rs` L622 | `dor::assert_evidence_preserved(&locked, &refined_body)` audita el cuerpo refinado (sin FM). |
| `dor.rs` L92–L116 | `assert_evidence_preserved`: (1) `missing` = tokens locked ausentes en `body`; (2) `injected_tracker_refs` = matches `\b(?:AUT\|MAN)-\d+\b` en `body` **no** presentes en `locked.tracker_refs`. |
| Caso AUT-306 | FM declara `depends_on: [AUT-303, AUT-304]` (+ `tracker_ref` propio). El refinado cita esas deps en `## Dependencias` → el gate las trata como **inyectadas** → fricción `EVIDENCE_EROSION_DETECTED` / bloqueo en Validación DoR. |

**Causa raíz:** asimetría de universo — el allowlist de tracker refs se construye solo desde el body origen, mientras el auditor de inyección barre todo el `refined_body` (incluidas secciones canónicas que materializan dependencias declaradas en FM).

**No es** erosión real de paths/líneas/SHAs/símbolos; es un falso positivo de la familia `injected_tracker_refs`.

## Diseño

### D1 — Allowlist explícita de refs declaradas en frontmatter

En `dor.rs`:

1. Introducir (nombre orientativo) `assert_evidence_preserved_allowing(locked, body, additional_allowed_tracker_refs: &[String])` **o** ampliar `assert_evidence_preserved` con un tercer parámetro `&[String]` (actualizar call-sites/tests existentes pasando `&[]`).
2. **Inyección:** una ref en el cuerpo refinado es `injected` solo si **no** está en `locked.tracker_refs ∪ additional_allowed_tracker_refs` (misma regex `\b(?:AUT|MAN)-\d+\b`).
3. **Missing:** seguir exigiendo únicamente los tokens de `locked.all_tokens()` (evidencia extraída del **body** origen). Las refs solo-FM **no** se añaden a `locked` de forma que disparen `missing` si el cuerpo refinado no las repite (el propio `tracker_ref` puede vivir solo en FM).
4. Conservar el contrato de erosión AUT-140/AUT-175/AUT-285: paths, line_refs, shas, symbols y tracker_refs **del body** siguen siendo obligatorios en el refinado.

Helper puro recomendado en `dor.rs` (sin acoplar YAML si se prefiere):

- `normalize_tracker_ref_tokens(iter) -> Vec<String>` — trim, filtrar vacío, aceptar solo forma `AUT|MAN-\d+`, dedupe ordenado (`BTreeSet`).
- `union` opcional solo para DTO/Mayeuta (D3), **no** para el conjunto `missing`.

### D2 — Extracción FM en `run.rs` y cableado al gate

Tras `let (fm, body) = parse_properties(&canonical)?` (L387) y la extracción body-locked (L425):

1. Resolver refs declaradas desde FM:
   - `tracker_ref`: escalar string no vacío.
   - `depends_on`: secuencia YAML de strings **o** escalar string; cada elemento puede contener una o varias refs (aplicar la misma regex / normalización).
2. **No** pasar el `canonical` completo a `extract_locked_evidence` como atajo: mezclaría el universo `missing` con metadatos FM y reintroduciría falsos `missing` (p. ej. `tracker_ref` propio ausente del body refinado).
3. En el gate L622, invocar la API con allowlist FM:
   - `assert_evidence_preserved(&locked, &refined_body, &fm_declared_refs)`.
4. Fuera de alcance de este fix: prompts Mayeuta, `prepare.rs`, adaptadores Linear, otros handlers.

### D3 — Visibilidad hacia Mayeuta / `locked_evidence` DTO (mínima)

Para que el refinador conozca deps ya declaradas sin marcarlas como invención:

- Construir un `LockedEvidence` de **salida** (DTO / `format_locked_evidence_section` / `materialize_refined_body`) = body-locked **más** unión de `fm_declared_refs` en `tracker_refs`.
- El gate de erosión usa body-locked para `missing` + allowlist FM para inyección (D1).
- Si el camino pasa por `materialize_refined_body`, las refs declaradas pueden reaparecer fenceadas en `## Evidencia técnica (locked)` — round-trip deseable, no obligatorio para cerrar el falso positivo.

### D4 — Tests unitarios (oráculos)

| ID | Oráculo | Módulo |
|----|---------|--------|
| O-1 | Body origen sin AUT-303/304; FM `depends_on: [AUT-303, AUT-304]` + `tracker_ref: AUT-306`; `refined_body` con `## Dependencias` citando AUT-303/304 → `assert_*` **Ok** (0 injected). | `dor` (+ cableado conceptual `run`) |
| O-2 | Mismo escenario + mención `AUT-999` no declarada en FM ni body origen → `Err` con `injected_tracker_refs` conteniendo `AUT-999`. | `dor` |
| O-3 | Erosión real: quitar un path/line_ref/sha/symbol locked del body → sigue `missing` no vacío (no-regresión AUT-140). | `dor` |
| O-4 | `depends_on` como escalar o lista mixta; `tracker_ref` propio solo en FM no fuerza `missing` si no aparece en el refinado. | `dor` / helper FM |
| O-5 | `cargo test -p execute-process` verde; tests `aut140_*` / `aut175_*` / `aut285_*` sin regresión. | paquete |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Citar en el cuerpo refinado refs presentes en FM `depends_on` **no** dispara `EVIDENCE_EROSION_DETECTED` / `injected_tracker_refs`. |
| AC-2 | El `tracker_ref` propio del FM está en el allowlist; no se exige su repetición en el body refinado para evitar `missing`. |
| AC-3 | Una ref `AUT-*`/`MAN-*` ausente del body origen **y** del FM (p. ej. `AUT-999`) sigue clasificándose como inyección y bloquea el sellado. |
| AC-4 | Erosión de evidencia no-tracker (paths, L-refs, SHAs, symbols) permanece fail-closed (AUT-140). |
| AC-5 | Cambios limitados a `run.rs`, `dor.rs` y tests unitarios asociados; sin blueprint de proceso ni `plan.md`. |
| AC-6 | Suite `cargo test -p execute-process` en verde tras el fix. |

## Superficies de cambio

| Archivo | Cambio |
|---------|--------|
| `refine_item/dor.rs` | Allowlist adicional en assert de erosión; normalización/dedupe de tokens tracker; tests O-1…O-4. |
| `refine_item/run.rs` | Extraer `depends_on` + `tracker_ref` del FM ya parseado; pasar allowlist al gate; opcional unión en DTO/materialize (D3). |
| Tests unitarios | Oráculos AUT-309; actualizar firmas `assert_evidence_preserved` existentes con `&[]` si aplica. |

## Fuera de alcance

- Modificar `prepare.rs`, `tracker_ref.rs`, adaptadores Linear u otros procesos.
- Relajar el regex de tracker refs ni aceptar prefijos distintos de `AUT`/`MAN`.
- Tratar como declaradas refs solo mencionadas en prosa del body origen sin pasar por extract (ya cubiertas por `extract_locked_evidence`).
- Remediación de issues Linear ya bloqueados; escritura bajo `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).
- Blueprint / genoma / `plan.md`.

## Blueprint

No aplica (parche local en dos ficheros del handler `refine_item` + tests). Cascada: Tekton → `implementation.md` / `execution.md`; Argos → `validacion.md`. **No** se materializa `plan.md`.

## Riesgos / no-regresión

- No meter el FM completo en `extract_locked_evidence` (contaminaría `missing`).
- No convertir el allowlist FM en perdón genérico: solo tokens normalizados `AUT|MAN-\d+` declarados en `depends_on` / `tracker_ref`.
- No revertir AUT-140 (erosión real), AUT-175 (`.SddIA` / canónica `bug`≡`fix`) ni AUT-285 (dedupe / fences).
- Git solo vía `skill:git-manager`; evidencia nativa / PPR — sin bypass raw destructivo.
