---
feature_name: aut-315
created: "2026-12-21"
process: bug-fix
purpose: Blueprint — is_valid qa-attestation ancla head_sha/tree_sha a --commit/--branch (AUT-315)
phases:
  - id: t1-bind-is-valid-and-contract-tests
    status: pending
  - id: t2-verify-close
    status: pending
branch_name: fix/aut-315
persist_ref: docs/fixes/aut-315
tracker_ref: AUT-315
document_id: PBI-FIX-RUNTIME-PROOFS-QA-IS-VALID-SHA
execution_id: "9bca3a27-d090-4ee8-8448-4fa3cd999492"
agent: dedalo
phase: diseno-fix
status: blueprint-ready
effort_est: S
value_class: BLINDAJE
project_slug: core
norm_ref: features-documentation-pattern
---

# Plan — AUT-315 `is_valid` anclado a `--commit`/`--branch`

Blueprint alineado a `spec.md`. Esfuerzo **S**. Sin genoma nuevo. Una ola ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md` / `implementation.md`.

## Fases declarativas

```yaml
phases:
  - id: t1-bind-is-valid-and-contract-tests
    name: "T1 — binding is_valid + vacunas T1–T6"
    status: pending
    intent: >
      Ola 0: capturar rojo (T2) en oracle-red.log. Luego en
      runtime_proofs_status.rs thread filters.commit/branch hasta
      attestation_item; aplicar D2–D5 (head_sha exacto, branch exacto,
      tree_sha no vacío si --commit). Añadir tests T1–T6 y ajustar
      fixtures AUT-256 si el slug diverge del campo branch.
    delegates_to: ["agent:tekton"]
  - id: t2-verify-close
    name: "T2 — --lib verde + docs cierre"
    status: pending
    intent: >
      sddia-qa run-cargo-test -- -p sddia-qa --lib runtime_proofs_status
      verde (T1–T6 + AUT-256); cerrar implementation.md, execution.md
      (phases_closed = slugs del plan) y validacion.md; sin docs/todos/;
      0 git push manual; DOMAIN_BLIND intacto.
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T1** | Binding evaluador + tests contrato/no-regresión + oracle-red | AC-1..AC-5 |
| **T2** | Oráculo `--lib` + cierre documental | AC-4, AC-5, AC-6 |

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 (pre-T1) | filtro que demuestre `is_valid=true` con `head_sha` ≠ `--commit` | rojo → `oracle-red.log` |
| Post T1 | `sddia-qa run-cargo-test -- -p sddia-qa --lib runtime_proofs_status` | verde; T1–T6 |
| T2 | mismo filtro `--lib` razonable del crate | verde; evidencia en `validacion.md` |

## Orden y dependencias

```text
Ola0 → T1 → T2
```

- No resolver `commit^{tree}` vía git en este comando.
- No filtrar ítems fuera del listado por `--commit` (solo `is_valid`).
- No mutar accept-pr / `validate_attestation_value`.

## Fricciones conocidas (Tiempo 2)

| Fricción | Mitigación |
|----------|------------|
| Aduana shell Dedalo sin `cargo`/`sddia-qa` | Oráculos solo Tekton/Argos con Cerbero |
| SHA corto vs `head_sha` completo en JSON | igualdad exacta del string filtrado (D3); documentar en validacion |
| Test AUT-256 con slug ≠ campo branch | alinear fixture o expect `is_valid=false` bajo D4 |
| KM `docs/todos/` | Tekton/Argos no escriben; Cúmulo / evento Kaizen |

## Invariantes de ejecución

- Coherencia `plan.md:phases` ↔ `execution.md:phases_closed`: cerrar literalmente `t1-bind-is-valid-and-contract-tests`, `t2-verify-close`.
- Artefactos del piloto **solo** MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (`0` `git push` manual).
- No inventar éxito de oráculos sin stdout/evidencia.
- Fase design **cerrada**: esta ola Dedalo no edita `.rs` ni ejecuta `cargo`.
