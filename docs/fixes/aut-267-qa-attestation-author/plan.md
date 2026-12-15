---
feature_name: aut-267-qa-attestation-author
created: "2026-12-15"
process: bug-fix
purpose: Blueprint — author no-null en qa-attestation/1.0 (AUT-267)
phases:
  - id: t1-emit-author-and-contract-tests
    status: pending
  - id: t2-verify-close
    status: pending
branch_name: fix/aut-267-qa-attestation-author
persist_ref: docs/fixes/aut-267-qa-attestation-author
tracker_ref: AUT-267
document_id: PBI-FIX-QA-ATTESTATION-AUTHOR
execution_id: "4f0c84a0-f7fe-4bbe-bd6b-6121e03f9d70"
agent: dedalo
phase: diseno-fix
status: blueprint-ready
effort_est: S
value_class: BLINDAJE
project_slug: core
norm_ref: features-documentation-pattern
---

# Plan — AUT-267 author en `qa-attestation/1.0`

Blueprint alineado a `spec.md`. Esfuerzo **S**. Sin genoma nuevo. Una ola ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md` / `implementation.md`.

## Fases declarativas

```yaml
phases:
  - id: t1-emit-author-and-contract-tests
    name: "T1 — cablear author + vacunas T1–T4"
    status: pending
    intent: >
      En try_write_from_ppr incluir author = resolve_accept_pr_author(inputs, state)
      en el json! junto a SCHEMA. Añadir tests de contrato (preferencia inputs,
      emitter_agent, default integration-operator) y no-regresión camino feliz
      AUT-182/KA-PPR. Preferible rojo-primero del assert author antes del cableado.
    delegates_to: ["agent:tekton"]
  - id: t2-verify-close
    name: "T2 — --lib verde + docs cierre"
    status: pending
    intent: >
      cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib verde
      (filtros qa_attestation / PPR attestation); cerrar implementation.md,
      execution.md (phases_closed = slugs del plan) y validacion.md; sin
      docs/todos/; 0 git push manual; sin endurecer validate_attestation_value.
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T1** | Emisión `author` + tests contrato/no-regresión | AC-1, AC-2, AC-3, AC-4 |
| **T2** | Oráculo `--lib` + cierre documental | AC-3, AC-4 |

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Post T1 | `cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib qa_attestation` (+ filtros PPR attestation si aplica) | verde; T1–T4 |
| T2 | mismo `--lib` razonable del crate | verde; evidencia en `validacion.md` |

## Orden y dependencias

```text
T1 → T2
```

- No mezclar endurecimiento del gate accept-pr por `author` ausente (fuera de alcance S).
- No reescribir atestaciones históricas.

## Fricciones conocidas (Tiempo 2)

| Fricción | Mitigación |
|----------|------------|
| Aduana shell sin `cargo` en Dedalo | Oráculos solo Tekton/Argos con Cerbero |
| Atestaciones in-flight sin `author` | D3: no fail-closed en validate; solo emisión nueva |
| KM `docs/todos/` | Tekton/Argos no escriben; Cumulo / evento Kaizen |

## Invariantes de ejecución

- Coherencia `plan.md:phases` ↔ `execution.md:phases_closed`: cerrar literalmente `t1-emit-author-and-contract-tests`, `t2-verify-close`.
- Artefactos del piloto **solo** MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (`0` `git push` manual).
- No inventar éxito de oráculos sin stdout/evidencia.
- Fase design **cerrada**: esta ola Dedalo no edita `.rs` ni ejecuta `cargo`.
