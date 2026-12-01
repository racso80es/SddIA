---
feature_name: aut-140-refine-item-dto
created: "2026-12-01"
process: bug-fix
phase: design
branch_name: fix/aut-140-refine-item-dto
persist_ref: docs/fixes/aut-140-refine-item-dto
tracker_ref: AUT-140
document_id: PBI-e2759c60
uuid: 5bcab29f-36bd-45c0-9b65-9faff5f42fe5
execution_id: "e1630dfd-421d-4755-813c-601bf9570256"
depends_on:
  - MAN-57
phases:
  - id: H0
    name: Gate dependencia MAN-57
    status: done
  - id: H1
    name: Contratos RefineInputDto / RefineOutputDto
    status: done
  - id: H2
    name: locked_evidence + gate erosión en dor.rs
    status: done
  - id: H3
    name: Tubería run.rs (Fase 1 → Mayeuta → Fase 3)
    status: done
  - id: H4
    name: Brief kalma2 + mayeuta.md §3.2
    status: done
  - id: H5
    name: Tests regresión AUT-136/137/146-token
    status: done
---
# Plan — AUT-140

Blueprint de ejecución para Tekton (sin proceso de proceso nuevo). Cascada: Dedalo (este diseño) → Tekton `implementation.md`/`execution.md` → Argos `validacion.md`.

## Checklist

- [x] H0 — Gate dependencia MAN-57
- [x] H1 — Contratos RefineInputDto / RefineOutputDto
- [x] H2 — locked_evidence + gate erosión en dor.rs
- [x] H3 — Tubería run.rs (Fase 1 → Mayeuta → Fase 3)
- [x] H4 — Brief kalma2 + mayeuta.md §3.2
- [x] H5 — Tests regresión y verificación

## H0 — Gate dependencia MAN-57

- Confirmar en la rama `fix/aut-140-refine-item-dto`: `SddIA/contracts/`, `directories.contracts` en `cumulo.paths.json`, `sddia-io` con schemars, `verify_contracts_parity`.
- Si falta capa: integrar MAN-57 desde `main` (**no** reimplementar).
- Oráculo: `cargo test -p sddia-io` (o subset contratos) + presencia de schemas existentes (`sddia.agent.review-verdict`).

## H1 — Contratos tipados

- Añadir `SddIA/contracts/sddia.agent.refine-input.schema.json` y `sddia.agent.refine-output.schema.json` (Draft 2020-12).
- DTOs Rust + `JsonSchema` en `sddia-io`; registrar en catálogo/`validate_data_against_schema` y `contracts-contract.md`.
- `locked_evidence` solo en Input; Output con `sections` acotadas a títulos DoR.
- Oráculo: `sddia-qa`/verify-contracts-parity verde; unit round-trip JSON.

## H2 — Extracción + gate (Ola 0 rojo → Ola 1 verde)

- Implementar `extract_locked_evidence(body) -> LockedEvidence` y `assert_evidence_preserved` en `refine_item/dor.rs`.
- Friction id estable: `EVIDENCE_EROSION_DETECTED` (detalle: tokens missing / injected refs).
- Ola 0: tests `aut140_*` en rojo sobre HEAD sin gate.
- Oráculo: unit tests con body AUT-136/137 podado fallan preservación; body con reinyección completa Ok; inyección `AUT-147` falla.

## H3 — Tubería `run.rs`

1. Tras canónico/`item_type`: construir y persistir `refine_input.json`.
2. Ampliar `state` de `invoke_agent_phase` con `item_type`, `dor_sections`, path al input (además de `execution_id`/`workspace_path`/`project_root`).
3. Post-Mayeuta: leer/validar `RefineOutputDto` (y `verdict.json` si se mantiene compat).
4. Materializar `candidate_body` (ensamblado determinista: secciones DoR del Output + bloque locked); escribir `item.refined.md` solo como derivado del handler.
5. Exigir `assert_evidence_preserved` **antes** de `wants_refined` / `seal_with_refined_body`.
6. Ante erosión: no sellar refined; envelope con friction/status no-refined.

Oráculo: test de integración ligera o unit del ensamblado+gate; camino feliz sin erosión sigue emitiendo refined.

## H4 — Prompt y contrato agente

- Actualizar `role_brief` + bloque handoff Mayeuta en `kalma2-agent-runtime-cursor.py`: emitir DTO JSON; prohibir reescritura libre del Markdown sellable; prohibir secciones/criterios fuera de `dor_sections`; prohibir tracker refs nuevas.
- Actualizar `SddIA/agents/mayeuta.md` §3.2 (entity-manager si aplica) alineado a D3/D5 de la spec.
- Oráculo: assert textual en tests de runtime si existen; revisión Argos de coherencia contrato↔brief.

## H5 — Regresión y cierre

- Fixtures mínimas embebidas (no clonar worktrees ajenos):
  - **T-136:** rangos `L…` + 2 SHAs.
  - **T-137:** `l.NNN` + símbolos de listas action/suite.
  - **T-146-token:** rutas `SddIA/…` + símbolos + intento de `AUT-147` inyectado.
- `cargo test -p execute-process --lib` (dor + aut140 + aut139).
- `cargo test -p sddia-io` si H1 tocó el crate.
- Documentar en `implementation.md`/`execution.md`; Argos `validacion.md`; evolution + delivery-close en la rama del fix.

## Orden estricto

`H0 → H1 → H2 → H3` (H4 puede paralelizarse tras H1; H5 al final tras H2–H4).

## Delegates (cápsulas canónicas)

| Fase Tekton | delegates_to |
|-------------|--------------|
| Implementación contratos/código | `skill:filesystem-manager` (vía MCP workspace), edición Rust en crates citados |
| Verificación | tests `cargo` vía cápsula/allowlist `run_check` / QA del genoma |
| Genoma agente | `skill:entity-manager` si mutación de `mayeuta.md` lo exige |
| Git | `skill:git-manager` exclusivamente |

RBAC esperado del ejecutor bug-fix: `ecosystem-evolution`, `filesystem-ops`, `knowledge-management`, `quality-assurance`, `source-control` según matriz vigente — no introducir cápsulas fuera de índice.

## No hacer

- Pedir al LLM «conserva la evidencia» sin gate determinista.
- Perfiles DoR mixtos (`pbi+fix`).
- Reimplementar MAN-57 / Imprenta.
- Tocar worktrees AUT-136/137/146.
- Escribir `docs/todos/` desde Tekton/Argos.
- Bypass git raw destructivo.
