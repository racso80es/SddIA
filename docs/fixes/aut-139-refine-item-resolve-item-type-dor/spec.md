---
feature_name: aut-139-refine-item-resolve-item-type-dor
created: "2026-11-29"
process: bug-fix
phase: design
branch_name: fix/aut-139-refine-item-resolve-item-type-dor
persist_ref: docs/fixes/aut-139-refine-item-resolve-item-type-dor
pbi_ref: AUT-139
tracker_ref: AUT-139
document_id: PBI-930a2731
uuid: 7b7451a9-baa5-47fe-82c3-6a80a9cc8a3f
execution_id: "c91a79ef-50c9-4fe5-ac67-e6ca340150a0"
---

# Spec — AUT-139 resolve_item_type + DoR section_body

## Misión

`refine-item` debe clasificar ítems Bug/`bug-fix` como tipo DoR `fix` y evaluar secciones DoR sin truncar el cuerpo en subcabeceras `###`.

## Diagnóstico estabilizado

Superficie única: `SddIA/engine/execute-process/src/engine/handlers/refine_item/dor.rs` (consumido vía `prepare::item_type_from_fm` / `ensure_canonical_markdown` y `run.rs` DoR).

| Defecto | Causa en HEAD |
|---------|---------------|
| Etiqueta Linear `Bug` → tipo `pbi` | `resolve_item_type` hace `to_lowercase` de labels y busca clave exacta `fix`; `bug` no está en `order` ni hay alias → cae a default `pbi`. |
| Frontmatter `process: bug-fix` ignorado | Solo se consulta `type` (`item_type_from_fm` → `fm_str(..., "type")`). Ni `process` ni `tipo` alimentan la resolución cuando `type` ausente. |
| DoR falso negativo / cuerpo corto | `section_body` corta en **cualquier** línea `#…` tras entrar en sección, incluidas `###` anidadas bajo `## Síntoma` / `## Reproducción` / etc. |

Caso testigo típico: issue con label `Bug` (o FM `process: bug-fix` sin `type`) y cuerpo DoR `fix` con subsecciones `###` bajo las cabeceras canónicas → `dor_gaps` reporta huecos espurios o exige plantilla `pbi`.

**Nota de entrada:** el canal PBI Linear AUT-139 no está materializado como fichero local legible vía MCP (`AUT-139` / fetch tracker); la semilla del orquestador + lectura de `dor.rs` / call sites bastan para este diseño. No se inventa contenido Linear no leído.

## Diseño

### D1 — Alias y señales de tipo (`resolve_item_type`)

Centralizar normalización a tipo canónico DoR (`hu` \| `fix` \| `kaizen` \| `deuda` \| `spike` \| `pbi`):

1. **Alias de etiqueta / literal:** `bug` → `fix` (case-insensitive; cubre Linear `Bug`).
2. **Alias de proceso:** `bug-fix` → `fix` (case-insensitive).
3. **Alias de campo tipo:** si `type` o `tipo` es `bug` / `Bug`, normalizar a `fix` antes de devolver.
4. **Orden de precedencia** (cuando hay señal usable):
   - `type` (FM) normalizado, si presente y no vacío;
   - si no, `tipo` (FM) normalizado;
   - si no, primera etiqueta reconocida (tras alias) en el orden actual `hu, fix, kaizen, deuda, spike, pbi`;
   - si no, `process` (FM) vía alias (`bug-fix` → `fix`); otros `process` no inventan tipo;
   - default `pbi`.
5. Ampliar firma solo lo necesario: o bien `resolve_item_type(fm_type, labels, fm_process, fm_tipo)` o helper que lea esos campos desde `item_type_from_fm` / `ensure_canonical_markdown` sin duplicar reglas.

**No-regresión:** `resolve_item_type(Some("spike"), &["pbi"])` sigue siendo `spike`; label `fix` sigue siendo `fix`; label `Bug` pasa a `fix`.

### D2 — `section_body` por nivel de cabecera

1. Al emparejar el título canónico, recordar el **nivel** Markdown (`#` count) de esa cabecera.
2. Mientras `in_section`, **incluir** líneas de cabecera con nivel **estrictamente mayor** (p. ej. `###` bajo `##`).
3. **Cerrar** la sección solo ante cabecera con nivel **≤** al de la sección abierta (o EOF).
4. Comparación de título: seguir case-insensitive sobre el texto sin `#`; sin cambiar la lista `required_sections` por tipo.

### D3 — Call sites

| Call site | Cambio |
|----------|--------|
| `prepare::item_type_from_fm` | Pasar `tipo` y `process` además de `type`. |
| `prepare::ensure_canonical_markdown` | Si crea FM nuevo, `resolve_item_type` con labels + proceso implícito solo desde labels (sin process remoto); tras D1, label `Bug` → `type: fix` en el canónico. |
| `run.rs` | Sin cambio de orquestación; hereda tipo/DoR corregidos. |

### D4 — Oráculos (Ola 0 rojo → Ola 1 verde)

Tests unitarios en `dor.rs` (módulo `tests` existente):

| ID | Oráculo |
|----|---------|
| O-1 | `resolve_item_type(None, &["Bug".into()], …) == "fix"` |
| O-2 | Sin `type`/`tipo`, `process: bug-fix` → `"fix"` |
| O-3 | Cuerpo `## Síntoma` + `### Paso` + texto + `## Reproducción` + … → `dor_ok("fix", body)` true si las cuatro secciones tienen cuerpo no vacío |
| O-4 | `## Síntoma` vacío / solo whitespace → gap `Síntoma` |
| O-5 | Regresión: `type_from_labels` / `dor_pbi_requires_four_sections` siguen verdes |

Ola 0: capturar fallo de O-1..O-3 en HEAD (`oracle-red` en bitácora de ejecución Tekton). Ola 1: implementar D1–D3 y volver verdes. Gate: `cargo test -p execute-process` (módulo `refine_item::dor` como mínimo; paquete completo preferente).

## AC → verificación

| ID | Criterio | Verificación |
|----|----------|--------------|
| AC-1 | Label `Bug`/`bug` resuelve a `fix` | Test O-1 |
| AC-2 | `process: bug-fix` (sin type/tipo) resuelve a `fix` | Test O-2 + `item_type_from_fm` |
| AC-3 | Subcabeceras `###` no truncan el cuerpo DoR de secciones `##` | Test O-3 |
| AC-4 | Secciones vacías siguen reportando gap | Test O-4 |
| AC-5 | Sin regresión tipos/DoR previos | Test O-5 + `cargo test -p execute-process` |

## Fuera de alcance

- Cambiar plantillas DoR (`required_sections`) o textos canónicos.
- Remediación masiva de issues Linear ya mal tipados (solo canal `refine-item`/`dor`).
- Nuevos procesos, contratos de fase o blueprint `plan.md`.
- Mayeuta / sellado Argos / informes AUT-135.

## Blueprint

No aplica (fix localizado; sin proceso nuevo ni cambio de `process-contract`). Cascada: Tekton → `implementation.md` / `execution.md`; Argos → `validacion.md`.
