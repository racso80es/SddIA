---
feature_name: man-59-capsule-json-io-v2-defaults
created: "2026-12-01"
process: refactorization
branch_name: refactor/man-59-capsule-json-io-v2-defaults
persist_ref: docs/refactor/man-59-capsule-json-io-v2-defaults
tracker_ref: MAN-59
execution_id: "90309f92-8b45-42f4-bcbf-f5bc046d0275"
norm_ref: features-documentation-pattern
phases:
  - id: T0
    name: "Ola 0 — oráculos en rojo (AC-1..AC-4) + oracle-red.log"
    status: done
  - id: T1
    name: "K-PAGE — clamp list_issues.first ≤ 20 + test GraphQL"
    status: done
  - id: T2
    name: "K-DEF — apply_deterministic_process_defaults pre-validate + tests"
    status: done
  - id: T3
    name: "K-IO — homologar CLI execute-process a sddia-io v2"
    status: done
  - id: T4
    name: "K-SEAL — seal-capsules desde diff activo (git-manager) + fixtures"
    status: done
  - id: T5
    name: "Cierre — execution/implementation, gates, evolution, validacion.md"
    status: done
---

# Plan — man-59-capsule-json-io-v2-defaults (`MAN-59`)

Blueprint alineado a `spec.md`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## T0 — Oráculos en rojo (Ola 0)

- **delegates_to:** `agent:tekton` (lab/tests) · lectura `spec.md` §6.
- **intent:** Escribir tests/oráculos de AC-1..AC-4 **antes** de cambios productivos; capturar fallo en `docs/refactor/man-59-capsule-json-io-v2-defaults/oracle-red.log`. Worktree productivo sin mutar crates hasta rojo documentado.
- **gate:** `oracle-red.log` presente; baseline hermético registrado luego en `execution.md` (porcelain limpio / sin basura de raíz / tests baseline).

## T1 — `K-PAGE` Linear clamp

- **delegates_to:** `agent:tekton`
- **intent:** En `SddIA/tools/linear-tracker-adapter/src/main.rs` sustituir `.min(100)` → `.min(20)` en `run_list_issues`; añadir test que fije variable GraphQL `first==20` con request `100` y default sin `first`. Sin tocar auth/rate-limit/`LINEAR_TRANSPORT` genuino.
- **verify:** `cargo test -p linear-tracker-adapter` (filtro list_issues / first).

## T2 — `K-DEF` defaults deterministas

- **delegates_to:** `agent:tekton`
- **intent:** Implementar `apply_deterministic_process_defaults` (§2 `spec.md`) e invocarla **antes** de `validate_process_inputs` en call sites productivos (`executor`, `delivery_close`, `residual_runner`, `entity_manager`, smoke si aplica). Tests: omitir `persist_ref`/`branch_name`/`base_branch` → validación OK con valores materializados; semilla irrecuperable → `INPUT_VALIDATION`.
- **verify:** `cargo test -p execute-process` (módulos resolver/defaults).

## T3 — `K-IO` homologación CLI

- **delegates_to:** `agent:tekton`
- **intent:** Sustituir `parse_inputs_arg` ad hoc en `execute-process/src/main.rs` por consumo de `sddia_io::read_capsule_json_from_args` cuando no hay `--inputs`/`--inputs-file`; documentar precedencia; cubrir TTY fail-fast &lt; 50 ms y pipe/`--request-file`. No migrar cápsulas fuera de tabla §1.2.
- **verify:** tests `sddia-io` + prueba CLI execute-process del oráculo AC-1.

## T4 — `K-SEAL` seal por diff

- **delegates_to:** `agent:tekton`
- **intent:** En `capsule_seal.rs`, si `names` no explícito: derivar conjunto vía `invoke_git_manager` (`diff_name_only` `origin/{base}...HEAD` ∪ porcelain `status`) + `paths_to_capsule_names`; sellar solo intersección con inventario; vacío → `count_ok=0`. Escape hatch `names`. Fixtures AC-4.
- **verify:** `cargo test -p execute-process` (capsule_seal / paths_to_capsule_names).

## T5 — Cierre documental y gates

- **delegates_to:** `agent:tekton` → `agent:argos`
- **intent:** Completar `implementation.md` / `execution.md` con frontmatter; registrar evolution si muta entidades indexadas; gates `sddia-qa` pertinentes; Argos emite `validacion.md` con oráculos AC-1..AC-5. Sin escribir `docs/todos/`.
- **verify:** `validacion.md` con checks AC + `global` coherente; ausencia de `*.json` de fase bajo `persist_ref`.

## Orden y dependencias

```text
T0 → T1 ∥ T2 → T3 → T4 → T5
```

`T1` y `T2` pueden paralelizarse tras T0. `T3` conviene tras/con T2 (misma crate `execute-process`). `T4` depende de I/O CLI (T3) para la rama `--seal-capsules`.
