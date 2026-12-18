---
feature_name: aut-285
created: "2026-12-18"
process: bug-fix
phase: design
branch_name: fix/aut-285
persist_ref: docs/fixes/aut-285
pbi_ref: AUT-285
tracker_ref: AUT-285
execution_id: "acb0e7cb-6ba9-41e5-b28a-36c07f6aba03"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-140
  - AUT-175
friction:
  - EVIDENCE_EROSION_DETECTED
---

# Spec — AUT-285: evidencia locked atómica + `item.refined.md` con frontmatter

Entrada: `objectives.md` (misión truncada en «sin frontmatter YA») + semilla orquestador (anclas completas) + código vivo en `dor.rs` / `run.rs` / `tracker_item_document.rs`.
Fix quirúrgico en el motor `refine-item`. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; `bug-fix` no exige plan; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — `persist_ref` / `execution_id` / `branch_name` / proceso alineados; misión cortada; completar con semilla |
| Semilla orquestador | OK — `LockedEvidence::all_tokens` (dor.rs:25-36); `format_locked_evidence_section` / `materialize_refined_body` (dor.rs:111-142) + `symbol_re` (dor.rs:53-54); `run.rs:612-613` + `seal_with_refined_body` (run.rs:729-735); dialéctica FileMarkdown (`tracker_item_document.rs:12-13`) |
| Código vivo | OK — anclas verificadas en HEAD de diseño |
| Precedentes | OK — AUT-140 (locked evidence / gate erosión); AUT-175 (canonicalización + inmutabilidad clarificación; no reabrir) |
| `plan.md` | **No emitido** — 2–3 touchpoints del crate `execute-process`; sin proceso nuevo |

Nota MCP 1×N: `fs_*` materializa bajo el `project_root` del piloto (cwd Core / cache workspace). `objectives.md` vive en instance-root `docs/fixes/aut-285/`; este `spec.md` se proyecta al mismo `persist_ref` relativo (PersistKind::Fix). No editar `_agent_handoff.md`.

## Problema

En `refine-item`, la serialización de evidencia locked y la persistencia de `item.refined.md` rompen el contrato atómico de AUT-140 y el dialéctico FileMarkdown.

| Pieza | Hecho verificado |
|-------|------------------|
| `LockedEvidence::all_tokens` (dor.rs ≈L25–36) | Concatena `paths` → `line_refs` → `shas` → `symbols` → `tracker_refs` **sin** deduplicación global: el mismo string en dos familias (o repetición) se emite N veces. |
| `format_locked_evidence_section` (dor.rs ≈L111–118) | Escribe `## Evidencia técnica (locked)` y **una línea cruda por token**, **sin** backticks. |
| `materialize_refined_body` (dor.rs ≈L121–142) | Reinyecta esa sección aplanada al cuerpo sellable. |
| `symbol_re` (dor.rs ≈L53–54) | Solo captura `` `([A-Za-z_][A-Za-z0-9_:/.\-]*)` `` — el round-trip extract→format→extract **pierde símbolos** al aplanar sin fences. |
| Efectos del aplanado | Rangos `L102-106` / `L1074–L1080` quedan como prosa partible; tokens duplicados; consumidores / re-extractores tratan segmentos de path e identificadores sueltos como «palabras genéricas» de evidencia. |
| `run.rs` ≈L612–613 | Tras `materialize_refined_body`, `fs::write(item.refined.md, refined_body)` persiste **solo cuerpo**, sin frontmatter YAML. |
| `seal_with_refined_body` (run.rs ≈L729–735) | Sella FM+cuerpo hacia tracker (`LinearDescription` o `FileMarkdown`); **no** reescribe `item.refined.md` con el documento sellado. |
| Contrato FileMarkdown (`tracker_item_document.rs` ≈L12–13) | Documento canónico = frontmatter `---` + (H1) + cuerpo. El artefacto de workspace viola el dialéctico. |

Cadena defectuosa:

```text
extract_locked_evidence(origen)
  → LockedEvidence (tokens sin backticks; familias internas sí deduplicadas)
  → all_tokens()  ★ sin dedup global
  → format_locked_evidence_section()  ★ líneas crudas
  → materialize_refined_body()
  → fs::write(item.refined.md)  ★ sin YAML FM
  → assert_evidence_preserved (contains substring; tolera el aplanado pero no repara round-trip)
  → seal_with_refined_body → tracker
  ✗ item.refined.md permanece body-only
```

## Reproducción (locked)

```text
# Oráculo unitario (crate execute-process)
# 1) Fixture con símbolos backticked + rango L102-106 + path SddIA/... + AUT-285
# 2) extract → materialize_refined_body → extract de nuevo
#    Pre-fix: symbols vacíos o incompletos; posibles duplicados en all_tokens;
#    sección locked sin `...`; item.refined.md sin ---
# 3) Tras fix: sección con `token` por línea; all_tokens sin dupes;
#    item.refined.md post-seal parsea split_frontmatter OK (FileMarkdown)
```

Anclas (Tekton ancla a símbolos; líneas = tipado al diseño):

| Zona | Rol |
|------|-----|
| `LockedEvidence::all_tokens` L25–36 | ★ Dedup global estable |
| `symbol_re` L53–54 | Contrato de captura; formato debe ser round-trip compatible |
| `format_locked_evidence_section` L111–118 | ★ Emitir cada token como span `` `…` `` |
| `materialize_refined_body` L121–142 | Hereda formato; sin cambiar orden de secciones DoR |
| `run.rs` L612–613 | Persistencia prematura body-only |
| `seal_with_refined_body` L729–735 + `tracker_item_document` L12–13 / L210–235 | ★ Reescribir workspace con FM FileMarkdown |

## Causa raíz

1. **Serialización no atómica:** `format_locked_evidence_section` trata tokens locked como prosa, no como literales fenceados; incompatible con `symbol_re` y frágil ante partición de rangos / ruido genérico.
2. **Multiset en `all_tokens`:** falta dedup global → duplicados en sección y en reportes de erosión.
3. **Workspace ≠ dialéctico:** se materializa el cuerpo DoR a `item.refined.md` antes del seal y nunca se proyecta el markdown con frontmatter al artefacto de workspace.

## Solución (parche local; sin blueprint)

### L1 — `all_tokens` con deduplicación global

En `LockedEvidence::all_tokens`:

1. Recorrer familias en el **mismo orden** actual (paths → line_refs → shas → symbols → tracker_refs).
2. Emitir cada string **una sola vez** (primera aparición gana); estructura auxiliar `HashSet`/`BTreeSet` de vistos.
3. No reordenar dentro de una familia más allá del orden ya estable de los `Vec`.

### L2 — Sección locked con backticks atómicos

En `format_locked_evidence_section`:

1. Conservar encabezado `## Evidencia técnica (locked)` + línea en blanco.
2. Por cada token de `all_tokens()` emitir exactamente: `` ` `` + token + `` ` `` + `\n`.
3. **No** escapar ni transformar el interior del token (paths, `L102-106`, SHAs, símbolos, `AUT-N`).
4. `assert_evidence_preserved` sigue usando `body.contains(token)` **sin** exigir backticks en el locked set (el fence envuelve el literal; el substring permanece).
5. Oráculo de round-trip: `extract(materialize(extract(origen)))` conserva `symbols` (y no inventa tokens genéricos ausentes del origen).

### L3 — `item.refined.md` FileMarkdown tras seal

En `run.rs` camino `verdict: refined`:

1. La escritura temprana L612–613 puede permanecer como borrador de cuerpo **solo** para el gate de erosión / depuración, **o** eliminarse si Tekton prefiere una sola escritura — contrato mínimo: tras `seal_with_refined_body` exitoso, **debe** existir `item.refined.md` con frontmatter YAML válido.
2. Tras obtener `sealed`, persistir en workspace un documento **FileMarkdown**:
   - Opción preferida: llamar `seal_with_refined_body(..., TrackerDescriptionDialect::FileMarkdown)` (o re-render) y `fs::write(refined_md_path, &sealed_file)`.
   - Si el tracker remoto usa `LinearDescription`, el payload remoto puede seguir en ese dialéctico; el artefacto de workspace **no** hereda la omisión de H1/FM.
3. `split_frontmatter(item.refined.md)` debe OK en postcondiciones del camino refined.
4. Caminos `blocked` / `needs_clarification`: no exigir FM sellado refined; no ampliar semántica AUT-175.

### L4 — Vacunas unitarias

| ID | Oráculo |
|----|---------|
| O-1 | `all_tokens` con el mismo string en dos familias → longitud 1 para ese string |
| O-2 | `format_locked_evidence_section` contiene `` `L102-106` `` y `` `action_context` ``; cero líneas locked sin fence |
| O-3 | Round-trip extract→materialize→extract: `symbols` / `line_refs` / `paths` / `tracker_refs` ⊇ locked original (sin genéricos nuevos en symbols) |
| O-4 | Tras seal simulado / helper: `item.refined.md` (o string FileMarkdown) tiene `---` FM cerrado; `materialize` body sigue pasando `assert_evidence_preserved` |
| O-5 | `cargo test -p execute-process` verde; no-regresión `aut140_*` / `aut175_*` |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | `all_tokens()` no repite el mismo string entre familias. |
| AC-2 | Cada token en `## Evidencia técnica (locked)` va entre backticks en su propia línea. |
| AC-3 | Round-trip de extracción conserva símbolos y rangos de línea; no aparecen symbols genéricos ausentes del origen. |
| AC-4 | En camino `refined`, `item.refined.md` tiene frontmatter YAML FileMarkdown legible por `split_frontmatter` / `parse_item_description`. |
| AC-5 | `assert_evidence_preserved` sigue en verde con la sección fenceada (no-regresión AUT-140). |
| AC-6 | Tests O-1…O-5 verdes; sin `plan.md` / sin proceso nuevo. |

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `refine_item/dor.rs` | Dedup `all_tokens`; format con backticks; tests O-1…O-3 |
| `refine_item/run.rs` | Persistir FileMarkdown en `item.refined.md` post-seal; test O-4 si hay harness de fs |
| `tracker_item_document.rs` | Solo si hace falta helper de render FileMarkdown reutilizable; **no** cambiar dialécticos remotos |

## Fuera de alcance

- Reabrir AUT-175 (clarificación inmutable / canonicalización `bug`≡`fix`) salvo colisión de test.
- Cambiar `symbol_re` a capturar sin backticks (el fence es la corrección; no relajar el extractor).
- Remediación masiva de issues Linear ya aplanados.
- Blueprint de proceso / semillas Kaizen / `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).

## Blueprint

No aplica (fix localizado en `dor.rs` + `run.rs`; opcional tocado menor en `tracker_item_document.rs`). Cascada: Tekton → `implementation.md` / `execution.md`; Argos → `validacion.md`. **No** se materializa `plan.md`.

## Riesgos / no-regresión

- No romper `assert_evidence_preserved` (contains del token desnudo debe seguir siendo verdadero dentro de `` `token` ``).
- No duplicar backticks si un token ya viniera fenceado (hoy los Vec no guardan fences; no añadir doble wrap).
- No escribir FM «refined» en `needs_clarification` / `blocked`.
- Git solo vía `skill:git-manager`; evidencia nativa / PPR — sin bypass raw destructivo.
