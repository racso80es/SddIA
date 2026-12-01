---
feature_name: aut-141-ppr-yaml-raii
created: "2026-12-01"
process: bug-fix
phase: design
branch_name: fix/aut-141-ppr-yaml-raii
persist_ref: docs/fixes/aut-141-ppr-yaml-raii
tracker_ref: AUT-141
document_id: PBI-909e0ee1
uuid: 08a66334-d86e-4550-a207-6ab68f42f846
execution_id: "82333982-3627-4939-9298-b96b574266cd"
depends_on:
  - MAN-57
phases:
  - id: H0
    name: Gate dependencia MAN-57
    status: done
  - id: H1
    name: Contrato ReviewVerdictDto
    status: done
  - id: H2
    name: Imprenta validacion.md post-F5
    status: done
  - id: H3
    name: Cierre RAII restore + estado local
    status: done
  - id: H4
    name: execution_report status_code final
    status: done
  - id: H5
    name: Brief Argos + norma agente
    status: done
  - id: H6
    name: Tests regresión y verificación
    status: done
---
# Plan — AUT-141

## Cierre de fases (coherencia APTO)

- [x] H0 — Gate dependencia MAN-57
- [x] H1 — Contrato ReviewVerdictDto
- [x] H2 — Imprenta validacion.md post-F5
- [x] H3 — Cierre RAII restore + estado local
- [x] H4 — execution_report status_code final
- [x] H5 — Brief Argos + norma agente
- [x] H6 — Tests regresión y verificación

## H0 — Gate dependencia MAN-57

- Verificar en la rama de trabajo que existen `SddIA/contracts/`, `sddia-io::{ImprentaArtifactV1, materialize_*}` y (si aplica) `tool:sddia-artifacts`.
- Si falta en `main`: integrar MAN-57 antes de H1–H2 (merge/rebase; **no** reimplementar Imprenta).
- Oráculo: `cargo test -p sddia-io` verde; `directories.contracts` presente.

## H1 — Contrato `ReviewVerdictDto`

- Añadir `SddIA/contracts/sddia.agent.review-verdict.schema.json` + DTO Rust en `sddia-io` (o módulo contracts) con paridad JsonSchema.
- Registrar en catálogo / `contracts-contract.md` y pasar `sddia-qa verify-contracts-parity`.
- Campos según spec §1 (incl. `formal_evidence_detail` string libre).

## H2 — Materialización post-F5

- En `pull_request_review` / residual: tras «Veredicto y bloqueo», leer `verdict.json` (workspace) o payload tipado; validar schema; mapear a `ImprentaArtifactV1` (`target_path` = `{persist_ref}/validacion.md`, `template_id` autorizado).
- Escribir vía `materialize_artifact_markdown` (+ I/O filesystem autorizado) **antes** de F7 / gate `apto_coherence`.
- DTO inválido o ausente → `status=blocked` de fase con `friction_id` de contrato (fase nombrada).

## H3 — Cierre RAII (AC-2 / AC-3)

- En `residual_runner.rs`: ejecutar `restore_persist_ref_worktree` en bloque incondicional de cierre PPR (éxito **y** aborto), reportando `persist_worktree_restore` / `_error`.
- Añadir `restore_ppr_ephemeral_state`: `git restore` allowlist `.SddIA/state/dlq-kaizen-alerts.json` (tracked).
- No promover veredicto ni atestación en caminos de aborto.

## H4 — `execution_report` final (AC-4)

- Reordenar: gates → restore RAII → `try_persist_execution_report` con `status_code` ya final.
- Evitar doble escritura con código stale.

## H5 — Brief / doctrina Argos

- Actualizar `role_brief` Argos en `kalma2-agent-runtime-cursor.py`: emitir `ReviewVerdictDto` JSON; prohibido YAML frontmatter libre de `validacion.md`.
- Nota breve en `SddIA/agents/argos.md` (separación juicio/serialización) vía `entity-manager` si el genoma lo exige.
- Opcional: mención en contrato PPR v2.4+ (fase Veredicto) sin cambiar IDs de fase.

## H6 — Regresión y cierre

- Tests AC-5 en `execute-process` (+ round-trip Imprenta si el DTO vive en `sddia-io`).
- `cargo test -p execute-process --lib` filtros PPR/apto/restore/report.
- `cargo test -p sddia-io` si H1 toca el crate.
- Evolution entry + `delivery-close-cycle` en `fix/aut-141-ppr-yaml-raii`.

## Orden estricto

`H0 → H1 → H2 → H3 → H4` (H5 puede paralelizarse tras H1; H6 al final).

## No hacer

- Endurecer solo el prompt «usa comillas».
- Tocar worktrees/ramas AUT-137 / AUT-139.
- Ampliar restore a todo `.SddIA/`.
- Escribir TODOs bajo `docs/todos/` desde Tekton/Argos.
