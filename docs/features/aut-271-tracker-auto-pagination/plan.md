---
feature_name: aut-271-tracker-auto-pagination
created: "2026-12-16"
updated: "2026-12-16"
process: feature
purpose: Blueprint de ejecución — list_issues auto-paginado + list_truncated fail-closed (AUT-271)
phases:
  - id: ola0_red_oracles_list_issues
    status: done
  - id: dto_sddia_io_contract
    status: done
  - id: linear_adapter_paginate_filters
    status: done
  - id: file_adapter_symmetry
    status: done
  - id: vaccines_seal_ka_tor_01
    status: done
  - id: doc_close_handoff_argos
    status: done
branch_name: feat/aut-271-tracker-auto-pagination
persist_ref: docs/features/aut-271-tracker-auto-pagination
pbi_ref: AUT-271
tracker_ref: AUT-271
document_id: AUT-271
depends_on: []
related:
  - AUT-265
  - DOMAIN_BLIND
  - KA-TOR-01
execution_id: "f8950a69-8a77-4f88-ba38-e9dc3552e793"
refinement_execution_id: "98ce8c5d-2aa4-4afa-8c09-57e742072364"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
effort: M
---

# Plan — aut-271-tracker-auto-pagination (`AUT-271`)

Blueprint alineado a `spec.md` y laudos `L-CONTRACT`…`L-NON-GOALS`. Esfuerzo **M**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md` / `implementation.md`. Git **solo** `skill:git-manager`. Sin semillas bajo `docs/todos/`.

## Fases declarativas (ejecutables por Tekton)

```yaml
phases:
  - id: ola0_red_oracles_list_issues
    name: "Ola 0 — oráculos en rojo + baseline hermético"
    status: done
    intent: >-
      Evidencia skill:git-manager (status porcelain); demostrar ausencia de
      metadatos list_truncated/pages_fetched y de tests aut271_; capturar
      oracle-red.log bajo persist_ref antes de tocar genoma productivo (KZ-PRM-01 / KZ-PRM-03).
    delegates_to: ["agent:tekton", "skill:git-manager", "tool:sddia-qa"]
    verification:
      - "git status --porcelain vacío (baseline) vía skill:git-manager"
      - "linear run_list_issues / file list_issues sin pages_fetched|list_truncated en árbol actual"
      - "cargo test -p sddia-io --lib aut271_ → ausente/rojo"
      - "cargo test -p linear-tracker-adapter --bin linear-tracker-adapter aut271_ → ausente/rojo"
      - "cargo test -p file-tracker-adapter --lib aut271_ → ausente/rojo"
      - "oracle-red.log materializado en persist_ref"

  - id: dto_sddia_io_contract
    name: "T1 — DTO/contrato común en sddia-io"
    status: done
    intent: >-
      Crear tracker_list_issues.rs: ListIssuesParams (defaults seguros),
      merge label+labels, builder de ListIssuesResult (items, pages_fetched,
      total_returned, list_truncated, page_info); pub mod en lib.rs; test
      aut271_list_issues_params_defaults (AC-1).
    delegates_to: ["agent:tekton"]
    verification:
      - "cargo test -p sddia-io --lib aut271_list_issues_params_defaults verde"
      - "Defaults: paginate_all=false, only_open=false, max_pages=50, max_items=1000"

  - id: linear_adapter_paginate_filters
    name: "T2 — linear-tracker-adapter paginación + filtros"
    status: done
    intent: >-
      Extender build_list_issues_query (state { name type } + filtros);
      issue_reduced aditivo state_type; run_list_issues con bucle paginate_all
      y fail-closed; alinear lab_inline_mock; tests mock HTTP multi-página
      aut271_paginate_all_multipage + aut271_paginate_false_truncation_flag
      + filtros (AC-2…AC-5, AC-7 linear).
    delegates_to: ["agent:tekton"]
    verification:
      - "cargo test -p linear-tracker-adapter --bin linear-tracker-adapter aut271_ verde"
      - "paginate_all=false ⇒ pages_fetched=1 y list_truncated=has_next_page"
      - "paginate_all=true + tope ⇒ list_truncated=true; sin red real"

  - id: file_adapter_symmetry
    name: "T3 — file-tracker-adapter simetría contractual"
    status: done
    intent: >-
      Dep sddia-io; list_issues en una pasada con mismos params/metadatos;
      filtros only_open/state_types/label|labels + max_items; pages_fetched=1;
      page_info.has_next_page=false; test TempDir aut271_file_list_meta_filters
      (AC-2, AC-6, AC-7 file). Passthrough puerto si tests de verbo lo exigen.
    delegates_to: ["agent:tekton"]
    verification:
      - "cargo test -p file-tracker-adapter --lib aut271_ verde"
      - "Misma forma JSON que linear (metadatos); 0 abs host en path"

  - id: vaccines_seal_ka_tor_01
    name: "T4 — compilación selectiva, sellado y KA-TOR-01"
    status: done
    intent: >-
      cargo build/test -p crates tocados y dependientes stale; sellado local
      --seal-capsules --inputs JSON literal; verificar paridad KA-TOR-01 por
      invariante (binary_count == crate_count, stale_count:0, missing_count:0,
      success:true) sin recuentos hardcodeados; sonda DA-2 stdout JSON /
      stderr CONFIG (AC-8).
    delegates_to: ["agent:tekton", "tool:sddia-qa", "skill:git-manager"]
    verification:
      - "Suite aut271_ verde en sddia-io + linear + file"
      - "KA-TOR-01 success:true por invariante"
      - "0 rutas absolutas de host en salidas de frontera"

  - id: doc_close_handoff_argos
    name: "T5 — cierre documental de forja + handoff Argos"
    status: done
    intent: >-
      Materializar implementation.md + execution.md; commits por tarea vía
      skill:git-manager; no escribir docs/todos/; handoff a Argos para
      validacion.md contra AC-1…AC-8 / objectives.md.
    delegates_to: ["agent:tekton", "agent:argos", "skill:git-manager"]
    verification:
      - "implementation.md y execution.md bajo persist_ref"
      - "Cada fase T1–T4 anotada forjada"
      - "Argos puede evaluar AC sin greps manuales ad-hoc"
```

## Mapa tarea → commit (orientativo)

| Fase | Mensaje orientativo |
|------|---------------------|
| T1 | `feat(aut-271): contrato list_issues en sddia-io` |
| T2 | `feat(aut-271): auto-paginación y filtros en linear-tracker-adapter` |
| T3 | `feat(aut-271): simetría list_issues en file-tracker-adapter` |
| T4 | `chore(aut-271): sellado y paridad KA-TOR-01` |
| T5 | `docs(aut-271): implementation/execution forja` |

## Adopción opcional de consumidores (`L-CALLERS`)

No es gate. Si Tekton incluye en el mismo PR `paginate_all: true` en handlers/daemon sin ampliar el *qué*, documentarlo en `execution.md` como bonus; si no, dejar explícito «contrato entregado; consumidores pendientes».

## Fuera de plan

- AUT-265, nuevo proveedor, mutaciones, `first`>20, seeds `docs/todos/`.

## Veredicto Dedalo

**ok / blueprint-ready** — fases con `delegates_to` canónicos (`agent:tekton`, `agent:argos`, `skill:git-manager`, `tool:sddia-qa`); Ola 0 obligatoria; oráculos AC-1…AC-8 mapeados.
## Complementos de auditoría Dedalo (infraestructura `--lib` y guarda `ecryptfs`)

- **Mock sin red en `linear-tracker-adapter`:** reutilizar `tiny_http = "0.12"` (ya declarado en `SddIA/tools/linear-tracker-adapter/Cargo.toml`).
- **Aislamiento en disco en `file-tracker-adapter`:** añadir `sddia-io = { path = "../../sddia-io" }` en `[dependencies]` y `tempfile = "3.10"` en `[dev-dependencies]` de `SddIA/tools/file-tracker-adapter/Cargo.toml`.
- **Verificación de puerto `tracker:lifecycle`:** añadir/ejecutar test `--lib` en `SddIA/engine/execute-process/src/engine/tracker_lifecycle_port.rs` (`cargo test -p execute-process --lib tracker_lifecycle_port`) verificando passthrough de parámetros aditivos y retorno de `list_truncated`.
- **Guarda `ecryptfs` (`<= 128` B):** cualquier artefacto de runtime/telemetría o fixture generado en tests debe afirmar `file_name.len() <= 128` bytes.
- **Checklist atómico para Tekton:** ver `tasks.md` en este mismo `persist_ref`.
