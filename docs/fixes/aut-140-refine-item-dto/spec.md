---
feature_name: aut-140-refine-item-dto
created: "2026-12-01"
process: bug-fix
phase: design
branch_name: fix/aut-140-refine-item-dto
persist_ref: docs/fixes/aut-140-refine-item-dto
pbi_ref: AUT-140
document_id: PBI-e2759c60
uuid: 5bcab29f-36bd-45c0-9b65-9faff5f42fe5
tracker_ref: AUT-140
historia_ref: AUT-131
execution_id: "e1630dfd-421d-4755-813c-601bf9570256"
depends_on:
  - MAN-57
complements:
  - AUT-139
---

# Spec — AUT-140 refine-item DTO (juicio vs serialización + evidencia locked)

## Misión

En `refine-item`, el juicio de Mayeuta debe viajar en JSON tipado (`RefineOutputDto`) sin reescribir el Markdown completo; la evidencia técnica del ítem original permanece en un bloque inmutable (`locked_evidence` dentro de `RefineInputDto`); el sellado solo acepta un cuerpo que conserve el 100 % de esos tokens. Así se elimina la poda silenciosa de rangos `L…`/`l.NNN`, SHAs, rutas `SddIA/…`, símbolos y referencias `AUT-*`/`MAN-*` observada en AUT-136, AUT-137 y AUT-146.

## Diagnóstico (causa raíz verificada)

Cadena defectuosa en HEAD (`main` / ancestro citado `3aaaa266…` y testigos posteriores):

| Eslabón | Defecto | Evidencia |
|---------|---------|-----------|
| Prompt kalma2 | `role_brief` + bloque «refine-item — handoff Mayeuta» ordenan escribir `item.refined.md` como «cuerpo DoR» sin regla de preservación ni prohibición de secciones/criterios extra. | `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` (detector ~L97–105; brief ~L376–382; handoff ~L1011–1018) |
| Contrato Mayeuta | §3.2 declara inyección de `backlog_item_md` + `dor_profile` y espera `item.refined.md` (+ `clarify.md`); empuja a reescribir Markdown. | `SddIA/agents/mayeuta.md` L54–56 |
| State handoff | `run.rs` solo pasa `execution_id`, `workspace_path`, `project_root`; **no** `item_type` ni `dor_profile` / `required_sections`. Mayeuta infiere perfil (p. ej. DoR `pbi` o `pbi+fix`). | `refine_item/run.rs` ~L390–403 |
| DoR | `dor_ok` solo comprueba presencia de secciones canónicas (`required_sections`); no tokens de evidencia. | `refine_item/dor.rs` L5–95 |
| Sellado | Si `verdict==refined && dor_ok && open_questions=[]`, `seal_with_refined_body` sustituye el cuerpo íntegro por `item.refined.md` sin comparar evidencia. | `run.rs` ~L509–629; `tracker_item_document.rs` |

**AUT-139** (complemento, no solape): ya resuelve `Bug`/`bug-fix` → tipo `fix` y `section_body` con H3 bajo H2. Fuera de su alcance: Mayeuta, sellado, erosión de evidencia. AUT-140 **conserva** D1–D2 de AUT-139 y añade la capa tipada/guarda.

**Testigos empíricos (no alterar sus worktrees):**

- AUT-136: rangos `L1074–L1080`… + SHAs `98fef9d3…` / `b5bfd99f…` perdidos; secciones `pbi` + criterio 4 inventado.
- AUT-137: 7× `l.NNN` + listas action/suite perdidas; `dor_profile: "pbi+fix"` inexistente en contrato.
- AUT-146 (`7e850dd2`): 5 rutas completas, 9/13 rangos, 9 símbolos/contratos podados; deriva `AUT-147` inyectada.

## Directriz arquitectónica (D1–D6)

| ID | Decisión |
|----|----------|
| D1 | **Separación juicio vs serialización:** Mayeuta emite solo `RefineOutputDto` JSON (secciones DoR + veredicto). **Prohibido** que el LLM reescriba el documento Markdown completo o use `fs_patch` sobre el cuerpo sellable. |
| D2 | **Consumir MAN-57:** registrar `RefineInputDto` / `RefineOutputDto` en `SddIA/contracts` + `sddia-io` (schemars Draft 2020-12, paridad `verify-contracts-parity`). No reimplementar la capa de contratos/Imprenta. |
| D3 | **Fase 1 tipada:** antes de invocar Mayeuta, el handler construye `RefineInputDto` con `item_type` resuelto (AUT-139), `dor_sections` = `dor::required_sections(item_type)`, y `locked_evidence` **inmutable** extraído del cuerpo original. |
| D4 | **Fase 3 gate erosión:** tras el juicio, ensamblar el cuerpo sellable de forma determinista e invocar `assert_evidence_preserved(locked_evidence, candidate_body)`. Fallo → `friction_id: EVIDENCE_EROSION_DETECTED`; **no** sellar como `refined` ni emitir `PBI_Refined`/`HU_Refined`. |
| D5 | **Handoff alineado a mayeuta.md §3.2:** el state/artefactos de workspace incluyen `item_type`, lista DoR exigida y el DTO de entrada (o paths a ellos). El brief kalma2 prohíbe secciones/criterios fuera del perfil resuelto y prohíbe inventar `AUT-*`/`MAN-*` ausentes del origen. |
| D6 | **Regresión reproducible** con fixtures derivadas de AUT-136 / AUT-137 (y token set estilo AUT-146): erosión debe fallar en rojo Ola 0 y quedar verde tras el gate. |

**Fuera de alcance:** reabrir resolución de tipo DoR (AUT-139); AUT-135 informes de fase; AUT-141 PPR/Imprenta de `validacion.md`; remediación masiva de issues Linear ya podados; escribir TODOs bajo `docs/todos/` desde Tekton/Argos.

## Diseño estabilizado

### Tubería tipada

```text
item.md (canónico)
    │
    ▼
Fase 1  extract_locked_evidence(body)
        + item_type (AUT-139) + required_sections
        → RefineInputDto  (JSON en workspace; locked_evidence inmutable)
    │
    ▼
Mayeuta (LLM)  lee RefineInputDto / backlog + dor_profile
        → RefineOutputDto JSON  (verdict + open_questions + secciones DoR)
        ✗ no escribe item.refined.md como cuerpo libre
        ✗ no fs_patch del Markdown sellable
    │
    ▼
Fase 3  materialize_refined_body(input, output)  // handler / Imprenta opcional
        → candidate_body
        → assert_evidence_preserved(locked_evidence, candidate_body)
              OK  → dor_ok + seal_with_refined_body + PBI_Refined
              KO  → EVIDENCE_EROSION_DETECTED / needs_clarification|blocked
                    (sin sellado refined)
```

### `locked_evidence` (extracción determinista)

Tokens normalizados (set ordenado, comparación case-sensitive salvo donde se documente) extraídos del **cuerpo original** pre-Mayeuta:

| Familia | Patrón / regla |
|---------|----------------|
| Rutas completas | `SddIA/…` (path-like con ≥1 `/`) |
| Rangos de línea | `L\d+(?:[-–—]\d+)?`, `l\.\d+(?:-\d+)?` |
| SHAs | hex 7–40 |
| Símbolos / ids en backticks | contenido `` `...` `` alfanumérico/`_`/`::` |
| Referencias tracker | `AUT-\d+`, `MAN-\d+` (y homologues `document_id` si aparecen como tokens técnicos en cuerpo) |

El bloque viaja en `RefineInputDto.locked_evidence` y **no** es campo editable del output del LLM. La materialización final debe **reinyectar** un bloque literal de evidencia (sección fija p. ej. `## Evidencia técnica (locked)` o preservación íntegra del párrafo origen) de modo que el gate vea el 100 % de tokens.

### Contratos (MAN-57)

| Contrato | `$id` sugerido | Rol |
|----------|----------------|-----|
| `RefineInputDto` | `sddia.agent.refine-input` SemVer `1.0.0` | Entrada tipada al juicio |
| `RefineOutputDto` | `sddia.agent.refine-output` SemVer `1.0.0` | Salida tipada del juicio |

Campos mínimos **Input**:

- `schema`, `version`
- `item_type`: string canónico DoR
- `dor_sections`: array de títulos exigidos (`required_sections`)
- `tracker_ref` / `item_ref` opcionales
- `source_body_sha256` (huella del cuerpo origen)
- `locked_evidence`: objeto con arrays `paths`, `line_refs`, `shas`, `symbols`, `tracker_refs` (todos `string[]`)
- `source_excerpt` opcional (texto origen o mapa sección→texto) **solo lectura**

Campos mínimos **Output**:

- `schema`, `version`
- `verdict`: `refined` \| `needs_clarification`
- `open_questions`: `string[]`
- `dor_profile`: debe igualar `item_type` del input (rechazar `pbi+fix` u otros mixtos no contractuales)
- `sections`: mapa `titulo_canonico → markdown_fragment` **solo** para títulos en `dor_sections`
- **prohibido** campo que reemplace el documento completo; **prohibido** mutar `locked_evidence`

Validación: `sddia-io` (`JsonSchema` + `validate_data_against_schema`) + paridad disco en `SddIA/contracts/*.schema.json`. El ensamblado Markdown puede ser Rust puro en el handler; uso de Imprenta/`sddia-artifacts` es **opcional** si aporta plantilla determinista (mismo ritual que AUT-141), no obligatorio para cerrar AC.

### Gate `EVIDENCE_EROSION_DETECTED`

Ubicación preferente: `refine_item/dor.rs` (función pura) consumida desde `run.rs` **antes** de `wants_refined` / `seal_with_refined_body`.

```text
assert_evidence_preserved(locked, body) -> Result<(), EvidenceErosion>
  missing = tokens in locked not found as substrings in body
  injected_tracker_refs = AUT-|MAN- in body \ locked.tracker_refs
  if missing ∥ injected_tracker_refs → Err(EVIDENCE_EROSION_DETECTED)
```

Reglas:

1. 100 % de tokens de `locked_evidence` deben aparecer intactos en el candidato a sellar.
2. Ninguna referencia `AUT-\d+`/`MAN-\d+` nueva respecto al origen.
3. `dor_ok` sigue siendo condición necesaria pero **no** suficiente.
4. Ante erosión: no `update_issue_description` con cuerpo refinado como `refined`; no promoción Todo/sellado refined; surfacing en envelope (`friction_id` / `data.status` acorde: `blocked` o `needs_clarification` con detalle de tokens faltantes).

### Handoff / prompt / contrato agente

1. **`run.rs`:** materializar `refine_input.json` (DTO) en workspace; ampliar `state` (o brief consumible por kalma2) con `item_type`, `dor_sections`, paths a input DTO.
2. **`kalma2-agent-runtime-cursor.py`:** brief Mayeuta refine-item → emitir `refine_output.json` (+ `verdict.json` compatible o unificar en el DTO); **dejar de exigir** reescritura libre de `item.refined.md` como cuerpo DoR; si se mantiene un markdown auxiliar, debe ser **ensamblado por el runtime/handler**, no por el LLM.
3. **`mayeuta.md` §3.2:** alinear: runtime inyecta `RefineInputDto` / `dor_profile`; espera `RefineOutputDto` (+ veredicto); preservación literal de evidencia; prohibido añadir secciones/criterios fuera de `dor_sections`; prohibido inventar tracker refs.

### Compatibilidad `item.refined.md`

Durante la transición, el handler puede **escribir** `item.refined.md` como artefacto derivado del ensamblado determinista (para trazabilidad y tools existentes). Esa escritura es post-juicio y post-validación de schema; nunca es la fuente de verdad del LLM.

## AC

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-1 | Handoff Mayeuta recibe `item_type` resuelto y `dor_sections` = `required_sections(item_type)`. | Test/fixture: state o `refine_input.json` contiene ambos; tipo `fix` para seed bug-fix |
| AC-2 | Contratos `RefineInputDto`/`RefineOutputDto` publicados en `directories.contracts` con paridad schemars; `locked_evidence` no es writable en Output. | `verify-contracts-parity` + unit `sddia-io`; schema Output sin propiedad `locked_evidence` |
| AC-3 | Mayeuta/contrato/prompt: juicio solo JSON DoR; prohibido añadir secciones/criterios fuera del perfil; brief kalma2 actualizado. | Grep/assert de brief + nota §3.2; test que Output con sección extra / `dor_profile` mixto falla validación o gate |
| AC-4 | Gate erosión: si falta ≥1 token de `locked_evidence` o se inyecta `AUT-*` nuevo → no sellado `refined` + `EVIDENCE_EROSION_DETECTED`. | Unit `dor`/`run` con body podado |
| AC-5 | Regresión testigos: fixture AUT-136 (rangos+SHAs) y AUT-137 (`l.NNN`+listas/símbolos); candidata estilo AUT-146 (rutas+símbolos+AUT inyectado) → gate rojo sin preservación, verde con reinyección locked. | `cargo test -p execute-process` filtros `aut140_*` |
| AC-6 | `dor_ok` + veredicto refined + evidencia OK → sellado como hoy; sin regresión AUT-139 (`aut139_*` verdes). | Suite `refine_item::dor` completa |

## Superficies

| Área | Cambio |
|------|--------|
| `SddIA/contracts/` + `sddia-io` | Schemas + DTOs refine-input/output; catálogo ola0 / validate match. |
| `refine_item/dor.rs` | `extract_locked_evidence`, `assert_evidence_preserved`, friction id. |
| `refine_item/run.rs` | Fase 1 DTO; handoff tipado; leer Output; materializar cuerpo; gate antes de seal. |
| `kalma2-agent-runtime-cursor.py` | Brief/handoff Mayeuta → JSON DTO; reglas de preservación. |
| `SddIA/agents/mayeuta.md` §3.2 | Contrato refine-item alineado a DTO (vía entity-manager si el genoma lo exige). |
| Tests | `aut140_*` en `dor.rs` (+ integración ligera en `run` si aplica). |
| Opcional Imprenta | Solo si se elige plantilla Markdown determinista; no bloquea AC si el ensamblado es Rust. |

## Dependencia

- **MAN-57:** cerrada en `main` (`directories.contracts` → `SddIA/contracts`, `sddia-io` schemars/serde_yaml, `sddia-artifacts`, `verify_contracts_parity`). H0 del plan = verificación de presencia, no reimplementación.
- Precedente de patrón: AUT-141 (`ReviewVerdictDto`).
- Complemento: AUT-139 (`resolve_item_type`, `section_body`).

## Riesgos / no-regresión

- No bajar semántica DoR de secciones ni revertir AUT-139.
- No sellar refined tras erosión «para no bloquear» el tracker.
- No tocar worktrees AUT-136/137/146; solo fixtures locales bajo el crate/tests.
- No inventar perfil DoR mixto (`pbi+fix`).
- Git solo vía `skill:git-manager`; KM/TODOs solo vía Cúmulo / Kaizen_Alert_Required.
- Paridad contratos: nuevos schemas entran en verify-contracts-parity.
