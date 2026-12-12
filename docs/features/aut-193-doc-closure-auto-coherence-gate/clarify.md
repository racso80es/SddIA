---
feature_name: aut-193-doc-closure-auto-coherence-gate
created: "2026-12-12"
purpose: Estabilización de requisitos — gate fail-closed de coherencia documental en doc_closure (AUT-193)
process: feature
branch_name: feat/aut-193-doc-closure-auto-coherence-gate
persist_ref: docs/features/aut-193-doc-closure-auto-coherence-gate
document_id: PBI-CORE-DOC-CLOSURE-AUTO-COHERENCE-GATE
tracker_ref: AUT-193
related:
  - MAN-44
  - MAN-53
  - AUT-166
  - AUT-184
  - AUT-185
execution_id: "783213a2-a7f9-4655-bd84-4e39f04b5e20"
phase: mayeuta-stabilization
mayeuta_verdict: ok
norm_ref: features-documentation-pattern
agents: mayeuta
type: kaizen
value_class: BLINDAJE
effort_est: S
---

# Clarificación — aut-193-doc-closure-auto-coherence-gate

Semilla KAIZEN **AUT-193** (type: `kaizen`, value_class: `BLINDAJE`, effort_est: `S`). Este artefacto fija laudos de requisitos; no es blueprint de implementación.

## D0 — Problema

La fase **Cierre documental en rama** (`id: doc_closure`, capability `doc:closure`) en `feature` y `bug-fix` ejecuta hoy `capsule_feature_pbi_archive`: comprueba `validacion.md` + `global: APTO`, resuelve done-gate Linear/Git y mueve el PBI file-provider. **No** aplica un gate determinista fail-closed de coherencia/honestidad documental antes de consolidar el cierre ni antes de entrar en `delivery-close-cycle` (DCC).

Estado verificado del código (2026-12-12):

- `feature.md` / `bug-fix.md` — fase `doc_closure` con `requires_capability: doc:closure`.
- `phase_capsules.rs` — `"Cierre documental en rama" => capsule_feature_pbi_archive`; el capsule no invoca `validate_apto_coherence` ni checks estructurales de YAML/literales/fases.
- `apto_coherence.rs` — contraste `validacion`↔`execution`↔`plan` **solo si** `global: APTO` (noop en otro caso); fricciones `apto_coherence_*`; ya se usa en DCC (`delivery_close.rs`) y sello/diff (`diff_seal.rs`) / PPR.
- `lifecycle_phase_action.rs` — `execution_body_oracles_incomplete` detecta `no ejecutado` / `shell rejected` / `oráculos pendientes` (AUT-166) para **forge_closed / reentry**, no para `doc_closure`; **no** incluye el literal libre `PARCIAL`.
- `forge_pbi/preflight.rs` — `reject_duplicate_frontmatter_keys` (código `YAML_DUPLICATE_KEY`) existe para forja de PBI (AUT-184), **no** reutilizado en `doc_closure` ni en `apto_coherence`.

## D1 — Laudos

| Ref | Pregunta | Laudo |
|-----|----------|-------|
| **L-HOOK** | ¿Dónde corta el gate? | En la fase `doc_closure` de **`feature` y `bug-fix`**, **antes** de consolidar/archivar hacia Done y **antes** de permitir el avance a `delivery_close` / DCC. El handler de archivo PBI no sustituye el gate; el gate es prerequisito fail-closed. |
| **L-FAILCLOSED** | ¿Modo de fallo? | Determinista **fail-closed**: incoherencia → fase `blocked`/`failed` (fricción accionable); **prohibido** soft-skip hacia DCC con literales/YAML/fases sucias. Lab skip existente de archivo (`SDDIA_LAB_SKIP_PBI_ARCHIVE`) **no** exime el gate de coherencia en runtime productivo; si se admite skip lab del gate, debe ser env **distinta** y explícita (no reutilizar el skip de archive). |
| **L-REUSE** | ¿Nuevo módulo? | **Reutilizar y ampliar** `apto_coherence` (mismo módulo / fricciones emparentadas). No inventar una aduana paralela con semántica distinta. Los checks APTO existentes (C2–C5, trunk) se conservan. |
| **L-ALWAYS** | ¿Solo con `global: APTO`? | En `doc_closure` los checks **estructurales** (YAML sin duplicados, fases plan↔execution, literales prohibidos en `execution.md`) corren **siempre** que existan los artefactos contrastables — **no** dependen de que `validacion.md` ya declare `APTO`. El contraste APTO clásico (C2–C5) sigue aplicándose cuando `global: APTO` (también en DCC/sello/PPR). |
| **L-YAML** | ¿Qué YAML? | Frontmatter top-level de `plan.md` y `execution.md` del mismo `persist_ref` **sin claves duplicadas**. Reutilizar la semántica de `reject_duplicate_frontmatter_keys` (AUT-184); fricción canónica emparentada (p. ej. `apto_coherence_yaml_duplicate` o código estable acordado en blueprint). Ausencia de `plan.md` no inventa fallo YAML; ausencia de `execution.md` cuando el ciclo ya debió forjarlo **sí** bloquea el cierre (coherente con C2). |
| **L-PHASES** | ¿Alineación de fases? | Las fases/hijos declarados en `plan.md` deben estar **cerrados** con evidencia en `execution.md` (misma semántica que C3 de `apto_coherence`: `items_applied` / `phases_closed` / `phases.<id>.status` / tokens de cierre en cuerpo). Plan abierto o desalineado → fail-closed en `doc_closure`. |
| **L-LITERALS** | ¿Literales prohibidos? | En el **cuerpo** de `execution.md` (tras frontmatter) están prohibidos, case-insensitive, al menos: `NO EJECUTADO`, `PARCIAL`, `Shell Rejected` (y la familia ya cubierta por AUT-166: `shell rejected`, `oráculos pendientes`). Aparición → fail-closed. Amplía AUT-166 añadiendo **`PARCIAL`** al conjunto del gate de cierre. |
| **L-FRICTION** | ¿Fractura? | Rechazo = **fricción accionable** (`friction_id`); **sin** `System_Fracture_Detected` por esta causa (paridad MAN-44 / DCC suppressions de `apto_coherence_*`). |
| **L-TESTS** | ¿Oráculo? | Vacunas unitarias Rust `--lib` vía `sddia-qa run-cargo-test` (sin bash crudo): (1) YAML duplicado en plan/execution → block; (2) fase plan sin cierre en execution → block; (3) literales prohibidos → block; (4) persist coherente → allow hacia archive/DCC; (5) regresión APTO C2–C5. Paridad **KA-TOR-01** limpia en ciclo de validación. |
| **L-SCOPE-OUT** | ¿Fuera? | Rediseñar done-gate Linear; cambiar contrato JSON Schema `doc.closure` más allá de evidencia de fallo; relajar apto_coherence existente; semillas Kaizen bajo `docs/todos/` desde Mayeuta/Tekton/Argos; reordenar fases del proceso. |

## D2 — Criterios observables

| ID | Criterio |
|----|----------|
| AC-1 | En `doc_closure` (`feature` y `bug-fix`), claves YAML top-level duplicadas en `plan.md` o `execution.md` → fase blocked/failed con fricción; no avanza a DCC. |
| AC-2 | Fases de `plan.md` sin evidencia de cierre en `execution.md` → blocked/failed en `doc_closure`. |
| AC-3 | Cuerpo de `execution.md` con `NO EJECUTADO`, `PARCIAL` o `Shell Rejected` (ci) → blocked/failed en `doc_closure`. |
| AC-4 | Persist coherente (YAML limpio, fases cerradas, sin literales prohibidos; y si `global: APTO`, C2–C5 OK) permite completar `doc_closure` y pasar a DCC sin skips indebidos del gate. |
| AC-5 | Checks estructurales de AC-1…AC-3 **no** requieren `global: APTO` para disparar. |
| AC-6 | Tests `--lib` vía `sddia-qa run-cargo-test` cubren AC-1…AC-5; `KA-TOR-01` en verde (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |

## D3 — Fuera de alcance

- Cambiar semántica de archivado Linear vs file más allá de anteponer el gate.
- Nuevos eventos EDA o cambios en `PullRequest_Presented`.
- Debilitar puertas DCC/diff_seal/PPR existentes de `apto_coherence`.
- Ampliar el gate a artefactos distintos de `plan.md` / `execution.md` / `validacion.md` del mismo `persist_ref`.

## D4 — Dependencias

- **MAN-44 / MAN-53** — linaje `apto_coherence` (reutilizar).
- **AUT-166** — predicado de oráculos incompletos en `execution.md` (ampliar con `PARCIAL` en el gate de cierre).
- **AUT-184** — detector de claves YAML duplicadas (reutilizar semántica).
- **AUT-185** — patrón fail-closed de control de flujo (referencia de estilo, no touchpoint obligatorio).
- Rutas locked: `phase_capsules.rs` (`capsule_feature_pbi_archive` / dispatch `doc_closure`), `apto_coherence.rs`, `lifecycle_phase_action.rs` (oráculos), `forge_pbi/preflight.rs` (YAML dup), procesos `feature.md` / `bug-fix.md`.

## D5 — Evidencia verificada (Estabilización)

| Hecho | Evidencia |
|-------|-----------|
| `doc_closure` = archive capsule | `phase_capsules.rs`: map `Cierre documental en rama` → `capsule_feature_pbi_archive` |
| Archive sin coherencia | Cuerpo de `capsule_feature_pbi_archive`: APTO + done-gate + move; sin `validate_apto_coherence` |
| apto solo si APTO | `validate_apto_coherence` early-return si `!global_apto` |
| Literales AUT-166 parciales | `execution_body_oracles_incomplete`: no ejecutado / shell rejected / oráculos pendientes; sin `PARCIAL` |
| YAML dup en forja | `reject_duplicate_frontmatter_keys` en `forge_pbi/preflight.rs` |
| apto en DCC/sello | `delivery_close.rs`, `diff_seal.rs`, `pull_request_review.rs` |

## D6 — Handoff Dedalo / Tekton

1. Consumir `clarify.md` + `objectives.md` en solo lectura; **no** reabrir L-HOOK…L-LITERALS.
2. Blueprint acota touchpoints: ampliar `apto_coherence` + invocar desde `doc_closure` (feature/bug-fix) antes de archive/DCC.
3. Mayeuta **no** diseña implementación ni emite `delegates_to` de código.

## D7 — Veredicto

**ok** — Requisitos estabilizados. Gate fail-closed en `doc_closure` (feature + bug-fix) reutilizando/ampliando `apto_coherence`: YAML sin duplicados, fases alineadas/cerradas, literales prohibidos (incl. `PARCIAL`), estructural siempre, APTO C2–C5 cuando aplique; ACs 1…6; fuera de alcance L-SCOPE-OUT. Tracker **AUT-193** / `execution_id` **783213a2-a7f9-4655-bd84-4e39f04b5e20**.
