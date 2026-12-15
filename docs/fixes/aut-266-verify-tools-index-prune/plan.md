---
feature_name: aut-266-verify-tools-index-prune
created: "2026-12-15"
process: bug-fix
purpose: Blueprint — poda walk verify-tools-index (AUT-266)
phases:
  - id: t0-baseline-duration
    status: pending
  - id: t1-prune-and-unit-tests
    status: pending
  - id: t2-verify-close
    status: pending
branch_name: fix/aut-266-verify-tools-index-prune
persist_ref: docs/fixes/aut-266-verify-tools-index-prune
tracker_ref: AUT-266
document_id: PBI-FIX-VERIFY-TOOLS-INDEX-PRUNE
execution_id: "55553109-cb4a-47aa-b365-341d2d35ad12"
agent: dedalo
phase: diseno-fix
status: blueprint-ready
effort_est: S
value_class: HIGIENE
norm_ref: features-documentation-pattern
---

# Plan — AUT-266 poda `audit_legacy_tools_dirs`

Blueprint alineado a `spec.md`. Esfuerzo **S**. Sin genoma nuevo. Una ola ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md` / `implementation.md`.

## Fases declarativas

```yaml
phases:
  - id: t0-baseline-duration
    name: "T0 — baseline duración + oracle-red"
    status: pending
    intent: >
      Evidencia skill:git-manager; medir verify-tools-index --json (wall-clock
      duration_ms) y capturar salida → oracle-red.log. Anclar vs semilla 70141 ms
      sin editar el walk aún.
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1-prune-and-unit-tests
    name: "T1 — should_prune_walk_dir + aut266 TempDir"
    status: pending
    intent: >
      Implementar poda (target, .git, node_modules, .SddIA/workspaces) en
      audit_legacy_tools_dirs; vacunas aut266_* en TempDir; 0 literales store
      real en #[cfg(test)]; conservar AUT-257.
    delegates_to: ["agent:tekton"]
  - id: t2-verify-close
    name: "T2 — --lib verde + duración < 70141 + docs cierre"
    status: pending
    intent: >
      cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa --lib verde;
      verify-tools-index --json con duration_ms < 70141 y 0 regresiones;
      build/sellado selectivo del crate tocado si el perfil DCC lo exige;
      cerrar implementation.md, execution.md (phases_closed = slugs del plan)
      y validacion.md; sin docs/todos/; 0 git push manual.
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline timing + `oracle-red.log` | vigilancia |
| **T1** | Predicado poda + tests TempDir | AC-1..AC-4, AC-7 |
| **T2** | Oráculo `--lib` + CLI duración + cierre docs | AC-5, AC-6 |

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| T0 | `verify-tools-index --json` (+ timing) | evidencia → `oracle-red.log`; ≥ o ~ baseline 70141 ms |
| Post T1 | `cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa --lib verify_tools_index` | verde; aut266 + aut257 |
| T2 | mismo `--lib` completo del crate + `verify-tools-index --json` | verde; `duration_ms` &lt; **70141**; 0 regresiones findings |

## Orden y dependencias

```text
T0 → T1 → T2
```

- T1 no arranca sin T0 documentado (anti “inventé la mejora”).
- No mezclar pods de stems fuera de semilla sin laudo en `implementation.md`.

## Fricciones conocidas (Tiempo 2)

| Fricción | Mitigación |
|----------|------------|
| Aduana shell sin `cargo` en Dedalo | T0/T2 solo Tekton con `sddia-qa` / Cerbero |
| False negative Tools bajo `target` | Aceptado (D1/D2); no es superficie legítima |
| Duración variable por carga | Comparar vs 70141 con margen; reportar ambos números en `validacion.md` |
| KM `docs/todos/` | Tekton/Argos no escriben; Cumulo / evento Kaizen |

## Invariantes de ejecución

- Coherencia `plan.md:phases` ↔ `execution.md:phases_closed`: cerrar literalmente `t0-baseline-duration`, `t1-prune-and-unit-tests`, `t2-verify-close`.
- Artefactos del piloto **solo** MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (`0` `git push` manual).
- No inventar éxito de oráculos sin stdout/evidencia.
- Fase design **cerrada**: esta ola Dedalo no edita `.rs` ni ejecuta `cargo`.
