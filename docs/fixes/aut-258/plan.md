---
feature_name: aut-258
created: "2026-12-15"
process: bug-fix
purpose: Blueprint — aislamiento --lib aut234 persist + aut235 SDDIA_LAB_SKIP_GIT RAII (AUT-258)
phases:
  - id: t0-baseline-red
    status: closed
  - id: t1-aut234-tempdir
    status: closed
  - id: t2-aut235-env-raii
    status: closed
  - id: t3-verify-close
    status: closed
branch_name: fix/aut-258
persist_ref: docs/fixes/aut-258
tracker_ref: AUT-258
document_id: PBI-CORE-LIB-TEST-ISOLATION-AUT234-AUT235
execution_id: "f922bb23-bd02-4eb4-a765-c10c8bb31329"
agent: dedalo
phase: diseno-fix
status: blueprint-ready
effort_est: S
value_class: HIGIENE
norm_ref: features-documentation-pattern
---

# Plan — AUT-258 aislamiento `--lib` (aut234 + aut235)

Blueprint alineado a `spec.md`. Esfuerzo **S**. Sin genoma nuevo. Una ola ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md` / `implementation.md`.

## Fases declarativas

```yaml
phases:
  - id: t0-baseline-red
    name: "T0 — baseline + oracle-red + porcelain atribuible"
    status: closed
    intent: >
      Evidencia skill:git-manager (tip); materializar oracle-red.log con
      filtros aut234_kalma2_prosthesis_mock_agent_phase_ok y aut235; listar
      mutación de docs/features/aut-234-…/validacion.md u otros .md del
      persist real si el reconcile lab los tocó; no atribuir rojos ajenos.
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1-aut234-tempdir
    name: "T1 — hermetizar aut234 con TempDir + persist sintético"
    status: closed
    intent: >
      Reescribir solo el test aut234_* : TempDir (file_name <= 128 B) como
      repo; persist_ref sintético; script .py por path absoluto real;
      conservar mock + asserts executed/backend=mock; AC-1..AC-3.
    delegates_to: ["agent:tekton"]
  - id: t2-aut235-env-raii
    name: "T2 — LabSkipGitEnvGuard + ParallelLabGuard en aut235_*"
    status: closed
    intent: >
      Helper RAII en eda_port::test_lab; aplicar a aut235_* (y same-file
      hygiene opcional); eliminar restore manual; AC-4..AC-6.
    delegates_to: ["agent:tekton"]
  - id: t3-verify-close
    name: "T3 — --lib paralelo verde + porcelain limpio + docs cierre"
    status: closed
    intent: >
      sddia-qa run-cargo-test -- -p execute-process --lib (paralelo, sin
      --test-threads=1) 100 % verde en focos + regresión; git porcelain
      limpio (0 colaterales aut-234); cerrar implementation.md,
      execution.md (phases_closed = slugs de este plan) y validacion.md;
      sin docs/todos/; sin git push manual; purga pre-DCC de
      _agent_handoff.md a cargo del runtime.
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` + inventario porcelain AUT-234 | vigilancia |
| **T1** | TempDir + persist sintético en `aut234_*` | AC-1, AC-2, AC-3, AC-6 |
| **T2** | RAII `SDDIA_LAB_SKIP_GIT` + guard en `aut235_*` / test_lab | AC-4, AC-5, AC-6 |
| **T3** | Suite `--lib` + porcelain + docs | AC-7 |

## Oráculos por ola

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| T0 | `sddia-qa run-cargo-test -- -p execute-process --lib aut234_kalma2` + `… aut235` | evidencia → `oracle-red.log`; documentar porcelain |
| Post T1 | filtro `aut234_kalma2_prosthesis_mock_agent_phase_ok` | verde; persist real AUT-234 intacto |
| Post T2 | filtro `aut235` | verde; env restaurado tras panic-path review |
| T3 | `sddia-qa run-cargo-test -- -p execute-process --lib` + `git status --porcelain` | 100 % verde paralelo; `0` colaterales; `validacion.md` APTO |

## Orden y dependencias

```text
T0 → T1 → T2 → T3
```

- **T1** y **T2** son independientes en código; orden fijo T1→T2 para commits atómicos claros.
- **T2** puede aterrizar el helper antes si T1 lo necesita; no mezclar con limpieza masiva de residuos históricos.

## Fricciones conocidas (Tiempo 2)

| Fricción | Mitigación |
|----------|------------|
| TempDir rompe DI/mock (falta `SddIA/`) | `isolated_repo_with_sddia_symlink` o seed mínimo; laudo en `implementation.md` |
| Script `.py` ausente → early return | Conservar; no fingir verde del mock |
| Residuos preexistentes en `validacion.md` AUT-234 | Documentar en T0; el fix evita nuevas mutaciones |
| Shell/`cargo` crudo vs Cerbero | Solo `sddia-qa run-cargo-test` |
| KM `docs/todos/` | Tekton/Argos no escriben; Cumulo / evento Kaizen |

## Invariantes de ejecución

- Coherencia `plan.md:phases` ↔ `execution.md:phases_closed` (anti `apto_coherence_open_phases`): cerrar literalmente `t0-baseline-red`, `t1-aut234-tempdir`, `t2-aut235-env-raii`, `t3-verify-close`.
- Artefactos del piloto **solo** MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (`0` `git push` manual).
- No inventar éxito de oráculos sin stdout/evidencia.
- Fase design **cerrada**: esta ola Dedalo no edita `.rs` ni ejecuta `cargo`.
