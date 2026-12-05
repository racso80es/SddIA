---
feature_name: aut-175-refine-item-dor-extractor-fix
created: "2026-12-05"
process: bug-fix
phase: design
branch_name: fix/aut-175-refine-item-dor-extractor-fix
persist_ref: docs/fixes/aut-175-refine-item-dor-extractor-fix
pbi_ref: AUT-175
tracker_ref: AUT-175
document_id: PBI-CORE-REFINE-ITEM-DOR-EXTRACTOR-FIX
execution_id: "1eedb021-eea7-41c8-9dc8-2dee0e3a8d02"
related:
  - AUT-168
  - AUT-139
  - AUT-140
---

# Spec — AUT-175 refine-item DoR / extractor / inmutabilidad tracker

## Misión

Corregir tres defectos de contrato y serialización del motor `refine-item` observados al refinar AUT-168 (`exec: db08b576`, `04fe4f6c`): (1) colisión nominal `item_type: "fix"` vs `dor_profile: "bug"`; (2) mutación parcial del tracker cuando DoR no alcanza `verdict: refined`; (3) erosión del punto inicial en rutas `.SddIA/...` dentro de `extract_locked_evidence` (y tipado implícito de fechas YAML al serializar).

## Diagnóstico estabilizado (HEAD `a7fe0f36`)

Superficie locked (sin ampliar):

- `SddIA/engine/execute-process/src/engine/handlers/refine_item/dor.rs`
- `SddIA/engine/execute-process/src/engine/handlers/refine_item/prepare.rs`
- `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs`
- `SddIA/engine/execute-process/src/engine/item_lifecycle_frontmatter.rs`

| Defecto | Causa en HEAD | Testigo |
|---------|---------------|---------|
| DoR rechaza paridad `bug`/`fix` | `resolve_item_type` (dor.rs L237-248) devuelve `type` tal cual y mapea `process: bug-fix` → `"fix"`; `required_sections` (L150-155) solo ramifica `"fix"` — `"bug"` cae al perfil default PBI (L159-164). En `run.rs` L585-594 la igualdad estricta `dto.dor_profile != item_type` fuerza `needs_clarification` con mensaje `dor_profile 'bug' no coincide con item_type 'fix'` (L589). | AUT-168 `exec: db08b576` |
| Tracker mutado en clarificación | Rama `!wants_refined` (`run.rs` L654-657 / L687-708) ejecuta `update_issue_description` (sellado con `refinement: pending` + cuerpo origen) **y** `create_comment` **antes** de devolver `needs_clarification` (L710-727). | AUT-168 `exec: db08b576` |
| Erosión `.SddIA/` → `SddIA/` | `extract_locked_evidence` (dor.rs L48-49): `Regex::new(r"SddIA(?:/[\w.\-]+)+")` sin ancla del punto inicial; `.SddIA/lab-linear-store.json` se captura como `SddIA/lab-linear-store.json`. Propagación a `locked_evidence.paths` y `spec.md` (DA-2). | AUT-168 `exec: 04fe4f6c` (7 paths truncados; 3 en `spec.md`) |
| Fechas YAML tipadas | Campos fecha (`refined` / homologues `created`) deben permanecer cadena entrecomillada en el patch de refinamiento (`item_lifecycle_frontmatter.rs` L28-31 `yaml_patch_refinement_refined`) para que `yaml.safe_load` no materialice `datetime.date`. | Contrato de serialización; regresión explícita |

**Nota:** `prepare.rs` L103-114 solo delega `item_type_from_fm` → `dor::resolve_item_type`; el extractor vive en `dor.rs` (invocado desde `run.rs` L420 / L435). No se inventa contenido Linear no leído; la semilla + lectura MCP de la superficie locked bastan.

## Diseño

### D1 — Equivalencia canónica `fix` / `bug`

Introducir normalización única a tipo DoR canónico de defecto: **`fix`**.

1. **Helper** `canonicalize_defect_type` / ampliar `resolve_item_type`:
   - Literales case-insensitive `bug` y `fix` → `"fix"`.
   - `process: bug-fix` → `"fix"` (ya existe; conservar).
   - Etiqueta Linear `Bug` vía manifiesto `tracker_type_labels["fix"]` → `"fix"` (AUT-139; no-regresión).
   - Si FM `type: bug`, **no** devolver `"bug"` crudo: normalizar a `"fix"` antes del return.
2. **`required_sections`:** tratar `"bug"` igual que `"fix"` (mismas secciones: `Síntoma`, `Reproducción`, `Impacto`, `Criterio de cierre`) **o** garantizar que tras D1 nunca llega `"bug"` al match — preferible normalizar en el borde (`resolve_item_type` / call sites) y mantener una sola rama `"fix"`.
3. **`ITEM_TYPE_ORDER`:** no añadir `bug` como tipo canónico paralelo; el alias se resuelve antes de ordenar/buscar.
4. **Comparación DoR en `run.rs` (L585-594):** comparar perfiles **canónicos** (`canonicalize(dto.dor_profile) == canonicalize(item_type)`), de modo que `dor_profile: "bug"` + `item_type: "fix"` (o viceversa) **no** dispare `needs_clarification` ni el mensaje de colisión.
5. **Call sites:** `prepare::item_type_from_fm` / `ensure_canonical_markdown` heredan la normalización vía `dor::resolve_item_type` sin duplicar reglas.

**No-regresión AUT-139:** `process: bug-fix` → `fix`; label `Bug` → `fix`; `type: spike` sigue ganando a labels; tests `aut139_*` verdes.

### D2 — Inmutabilidad del tracker ante `needs_clarification`

En `run.rs`, rama `!wants_refined` (hoy L660-727):

1. **Prohibido** invocar `update_issue_description` y `update_issue_state` cuando el terminal será `needs_clarification` (o cualquier estado ≠ `refined`).
2. **Prohibido** el «resellado» parcial con patch `refinement: pending` sobre la descripción remota en esa rama.
3. `create_comment` de clarificación: **fuera del resellado de descripción**. Diseño mínimo que cumple AC-2: cero escrituras de descripción/estado. El comentario informativo de clarificación puede omitirse en la misma rama para maximizar inmutabilidad (recomendado: no mutar tracker en absoluto hasta `verdict: refined`); si se conserva comentario, documentarlo como no-bloqueante respecto a AC-2 y **nunca** acompañarlo de `update_issue_description`.
4. El camino feliz `wants_refined` (L730+) conserva `update_issue_description` + sellado Todo como hoy.
5. La rama de erosión de evidencia (`blocked`, create_comment de fricción) **no** es objeto de este fix; no ampliar su semántica.

### D3 — Preservación de prefijos ocultos `.SddIA/...`

En `extract_locked_evidence` (`dor.rs` L48-49):

1. Sustituir el patrón actual por uno que capture el punto inicial opcional **como parte del match**, p. ej. alternancia ordenada:
   - `\.SddIA(?:/[\w.\-]+)+` **o** `SddIA(?:/[\w.\-]+)+`
   - Preferir la alternativa con `.` cuando el texto fuente la tiene (leftmost / first-alt).
2. `trim_path_punct` no debe eliminar el `.` **inicial** del token (hoy solo recorta puntuación final; verificar no-regresión).
3. Oráculo: cuerpo con `.SddIA/lab-linear-store.json` y `.SddIA/projects/linear-e2e-ac7.md` → `locked_evidence.paths` contiene exactamente esas cadenas; **0** ocurrencias `SddIA/lab-linear-store.json` / `SddIA/projects/linear-e2e-ac7.md` sin punto.
4. No-regresión: rutas ya canónicas `SddIA/engine/...` siguen extrayéndose igual (tests `aut140_*` de paths).

### D4 — Serialización segura de fechas YAML

En `yaml_patch_refinement_refined` (`item_lifecycle_frontmatter.rs` L28-31):

1. Mantener / reforzar que `refined` (FM_REFINED_DATE) se emite como **cadena entrecomillada** (`refined: "YYYY-MM-DD"`), nunca como escalar timestamp YAML 1.1.
2. Si el sellado reescribe u homologa `created`, aplicar la misma política de comillas.
3. Oráculo: tras `seal_markdown` / patch, el texto resultante contiene `refined: "…"` con comillas; un consumidor estilo `yaml.safe_load` no materializa `datetime.date` para ese campo (assert en Rust sobre el string emitido basta; no añadir dependencia Python en el crate).

## Oráculos (Ola 0 → Ola 1)

| ID | Oráculo | Módulo |
|----|---------|--------|
| O-1 | `type: bug` / `dor_profile: "bug"` vs `item_type: "fix"` canónico → sin mensaje de colisión; `required_sections`/`dor_ok` usan perfil bug | `dor` + comparación canónica en `run` |
| O-2 | Forzar `!wants_refined` / `needs_clarification` → **0** llamadas `update_issue_description` / `update_issue_state` | test integración/unit con puerto tracker mockeable o contador |
| O-3 | Extractor: `.SddIA/lab-linear-store.json` + `.SddIA/projects/linear-e2e-ac7.md` → paths exactos con `.` | `dor::extract_locked_evidence` |
| O-4 | `yaml_patch_refinement_refined` + seal → `refined: "YYYY-MM-DD"` entrecomillado | `item_lifecycle_frontmatter` |
| O-5 | `cargo test -p execute-process` verde; `aut139_*` / `aut140_*` sin regresión | paquete |

## AC → verificación

| ID | Criterio | Verificación |
|----|----------|--------------|
| AC-1 | Ítem `process: bug-fix` (porte `type: fix`, `type: bug` o etiqueta `Bug`) valida DoR contra perfil bug **sin** error `dor_profile 'bug' no coincide con item_type 'fix'` | O-1 + camino `run.rs` comparación canónica |
| AC-2 | Ante `needs_clarification`, **0** escrituras `update_issue_description` / `update_issue_state` al tracker | O-2 |
| AC-3 | `locked_evidence.paths` conserva el `.` inicial de rutas `.SddIA/...` (0 truncadas) | O-3 |
| AC-4 | Regresión: `cargo test -p execute-process` en verde (0 fallos); DA-2: `KA-TOR-01` `stale_count: 0` y **0** ficheros bajo `.SddIA/` en `origin/main...HEAD` | O-5 + gates Argos/delivery |

## Superficies de cambio

| Archivo | Cambio |
|---------|--------|
| `refine_item/dor.rs` | Canonicalización `bug`↔`fix`; `required_sections`/resolve; regex paths `.SddIA`; tests O-1/O-3 |
| `refine_item/prepare.rs` | Solo si hace falta tipar/pasar campos; preferir herencia vía `dor::resolve_item_type` |
| `refine_item/run.rs` | Comparación canónica `dor_profile`/`item_type`; rama `!wants_refined` sin mutar descripción/estado; test O-2 |
| `item_lifecycle_frontmatter.rs` | Garantía comillas en fechas del patch refined; test O-4 |

## Fuera de alcance

- Prompts LLM de Mayeuta ajenos al contrato `refine-item`.
- Cambios en `linear-tracker-adapter` fuera del flujo `refine-item`.
- Remediación masiva de issues Linear ya mutados/erosionados (solo canal motor).
- Nuevo proceso / cambio de `process-contract`.
- Escritura de TODOs bajo `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).

## Blueprint

No aplica (fix localizado en cuatro ficheros del crate `execute-process`; sin proceso nuevo). Cascada: Tekton → `implementation.md` / `execution.md`; Argos → `validacion.md`. **No** se materializa `plan.md`.

## Riesgos / no-regresión

- No revertir AUT-139 (`resolve_item_type`, `section_body` H3) ni AUT-140 (DTO / gate erosión).
- No sellar `refined` ni mutar tracker en clarificación «para no perder el comentario».
- No emitir paths `SddIA/...` cuando el origen tenía `.SddIA/...` (DA-2).
- Git solo vía `skill:git-manager`; evidencia nativa / PPR — sin bypass raw destructivo.
