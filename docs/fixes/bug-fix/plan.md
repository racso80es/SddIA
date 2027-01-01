---
feature_name: bug-fix
created: "2027-01-01"
process: bug-fix
purpose: Blueprint — aislar tres tests --lib destructivos (AUT-376)
phases:
  - id: t0-baseline-red
    name: "T0 — baseline + oracle-red + porcelain/HEAD"
    status: pending
  - id: t1-kalma2-tempdir
    name: "T1 — kalma2 execute CID sobre TempDir + mock EDA"
    status: pending
  - id: t2-tracker-stamp-tempdir
    name: "T2 — tracker_stamp with_lab TempDir + enter(Some)"
    status: pending
  - id: t3-done-gate-both-tempdir
    name: "T3 — linear_done_gate_both_e2e TempDir aislado"
    status: pending
  - id: t4-verify-close
    name: "T4 — --lib paralelo + porcelain + P7 + docs cierre"
    status: pending
branch_name: fix/bug-fix
persist_ref: docs/fixes/bug-fix
pbi_ref: AUT-376
tracker_ref: AUT-376
execution_id: "0c3aeaae-c1c8-46d2-a1db-94ce9c8ff819"
agent: dedalo
phase: diseno-fix
status: blueprint-ready
effort_est: S
value_class: HIGIENE
norm_ref: features-documentation-pattern
---

# Plan — AUT-376 aislamiento de tres tests `--lib`

Blueprint alineado a `spec.md`. Esfuerzo **S**. Sin genoma nuevo. Una ola ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md` / `implementation.md`.

## Fases declarativas

```yaml
phases:
  - id: t0-baseline-red
    name: "T0 — baseline + oracle-red + porcelain/HEAD"
    intent: >
      Evidencia git nativa; materializar oracle-red.log con los filtros
      kalma2_execute_plumbs_top_level_correlation_id,
      stamp_ignores_missing_pbi_label,
      work_initiated_stamps_with_opaque_pbi_ref_only y
      linear_done_gate_both_e2e; anotar porcelain y HEAD/rama.
      No atribuir residuos ajenos.
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1-kalma2-tempdir
    name: "T1 — kalma2 execute CID sobre TempDir + mock EDA"
    intent: >
      Reescribir kalma2_execute_plumbs_top_level_correlation_id para
      TempDir + ParallelLabGuard + filesystem_eda; asserts CID intactos;
      prohibido find_repo_root en ese test (AC-1, AC-2).
    delegates_to: ["agent:tekton"]
  - id: t2-tracker-stamp-tempdir
    name: "T2 — tracker_stamp with_lab TempDir + enter(Some)"
    intent: >
      with_lab crea TempDir/isolated_repo; LabOutboundEnvGuard::enter(Some);
      tests nombrados y callers mutantes usan el root aislado (AC-3..AC-5).
    delegates_to: ["agent:tekton"]
  - id: t3-done-gate-both-tempdir
    name: "T3 — linear_done_gate_both_e2e TempDir aislado"
    intent: >
      with_lab sobre TempDir con indice, fixture both, docs/todos y
      tracker-outbound; SDDIA_REPO_ROOT al lab; restore RAII; PBI de
      fixture solo en TempDir (AC-6, AC-7).
    delegates_to: ["agent:tekton"]
  - id: t4-verify-close
    name: "T4 — --lib paralelo + porcelain + P7 + docs cierre"
    intent: >
      cargo test -p execute-process --lib en paralelo sin --test-threads=1
      y via sddia-qa; porcelain sin residuos de los tres focos; P7 <= 109000;
      implementation.md, execution.md (phases_closed = slugs de este plan)
      y validacion.md; 0 docs/todos/; 0 git push manual.
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` + porcelain/HEAD | vigilancia |
| **T1** | kalma2 test → TempDir + mock EDA | AC-1, AC-2 |
| **T2** | `tracker_stamp::with_lab` + tests nombrados | AC-3, AC-4, AC-5 |
| **T3** | `linear_done_gate_both_e2e::with_lab` | AC-6, AC-7 |
| **T4** | Suite `--lib` + porcelain + P7 + docs | AC-8 |

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| T0 | filtros de `spec.md` § Reproducción | evidencia → `oracle-red.log`; porcelain/HEAD |
| Post T1 | `--lib kalma2_execute_plumbs_top_level_correlation_id` | verde; HEAD real intacto |
| Post T2 | `--lib stamp_ignores_missing_pbi_label` + `work_initiated_stamps_with_opaque_pbi_ref_only` | verde; sin store/jsonl lab nuevos en worktree real |
| Post T3 | `--lib linear_done_gate_both_e2e` | verde; sin `PBI-TEST-AC21*` ni store en worktree real |
| T4 | `sddia-qa run-cargo-test -- -p execute-process --lib` + porcelain + `aut354_ac3_p7_line_budget` | verde; P7 ≤ 109000; `validacion.md` APTO solo con evidencia |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- T1–T3 son independientes en código; T0 primero (oráculo rojo).
- T2 puede reutilizar el helper TempDir introducido en T1 si reduce duplicación; preferir `isolated_repo_with_sddia_symlink`.
- No mezclar limpieza masiva de residuos históricos ajenos con el diff del fix.

## Fricciones conocidas (Tiempo 2)

| Fricción | Mitigación |
|----------|------------|
| TempDir rompe invoke de cápsula Linear | symlink `SddIA` + `.SddIA/` propio; laudo en `implementation.md` si falla |
| `with_lab` stamp compartido | D3: migrar callers mutantes, no solo los dos tests nombrados |
| `stamped == true` exige adapter nativo | no caer a WASM en lab (AUT-29); TempDir debe ver `SddIA/target` vía symlink |
| P7 sin margen | mover tests inline a `tests/`; no subir umbral; si no cabe → `blocked` |
| Shell/`cargo` crudo vs Cerbero | Solo `sddia-qa run-cargo-test` + build `-p` explícito |
| KM `docs/todos/` | Tekton/Argos no escriben; Cúmulo / evento Kaizen |
| Residuos preexistentes | Documentar en T0; no fingir que el fix los creó |

## Invariantes de ejecución

- Coherencia `plan.md:phases` ↔ `execution.md:phases_closed`: cerrar literalmente `t0-baseline-red`, `t1-kalma2-tempdir`, `t2-tracker-stamp-tempdir`, `t3-done-gate-both-tempdir`, `t4-verify-close`.
- Artefactos del piloto **solo** MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (`0` `git push` manual).
- No inventar éxito de oráculos sin stdout/evidencia.
- Fase design **cerrada**: esta ola Dedalo no edita `.rs` ni ejecuta `cargo`.
