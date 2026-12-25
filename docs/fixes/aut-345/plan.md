---
feature_name: aut-345
created: "2026-12-25"
process: bug-fix
branch_name: fix/aut-345
persist_ref: docs/fixes/aut-345
tracker_ref: AUT-345
pbi_ref: AUT-345
agent: dedalo
phase: design
status: blueprint-ready
effort_est: M
value_class: BLINDAJE
norm_ref: features-documentation-pattern
purpose: Blueprint — reclasificar qa_profile en eda-bus-watcher, cinturones PPR/atestacion/hook, cli-detach B1/B2 y death_reason en execution-status (AUT-345)
phases:
  - id: t0_ola0_red
    name: Ola 0 oraculos en rojo
    status: done
  - id: t1_watcher_reclassify
    name: Clasificador SSOT y override en despacho PPR
    status: done
  - id: t2_ppr_attest_hook
    name: Cinturones PPR, atestacion y hook pre-push
    status: done
  - id: t3_detach_b1_b2
    name: Propagacion correlation_id y failed pre-fase
    status: done
  - id: t4_death_reason_status
    name: death_reason sanitizado en execution-status
    status: done
  - id: t5_verify_close
    name: Vacunas, rebuild y oraculos verdes
    status: done
execution_id: "5fb312ce-c3c4-475f-9c58-6113efe01e46"
---
# Plan — AUT-345

Blueprint alineado a `spec.md`. Un commit por tarea vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: t0_ola0_red
    name: "Ola 0 — oráculos en rojo"
    intent: "Capturar oracle-red.log: watcher copia qa_profile; hook PR OPEN incremental passive en AUT-341; PPR 19234e8d docs-only; detach sin correlation env; main.rs sin failed pre-fase; execution-status 727f8de1 running muerto sin death_reason."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: t1_watcher_reclassify
    name: "Clasificador SSOT y override watcher"
    intent: "delta_class_for_branch vs origin/main; vacio/irresoluble → active; despacho PPR inyecta full si activo aunque payload sea docs-only."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t2_ppr_attest_hook
    name: "Cinturones PPR, atestacion y hook"
    intent: "PPR eleva docs-only si rama activa; try_write no sella docs-only sobre activo; pre-push clasifica origin/main...local_sha; vacio → active."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t3_detach_b1_b2
    name: "cli-detach B1/B2"
    intent: "SDDIA_DETACHED_CORRELATION_ID + rewrite inputs; bootstrap hidrata correlacion; main.rs marca failed pre-fase con death_reason."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t4_death_reason_status
    name: "death_reason en execution-status"
    intent: "Si running && !process_alive, death_reason sanitizado; si no, null; no leer detached.log; conservar centinelas AUT-336 y DA-2."
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
  - id: t5_verify_close
    name: "Vacunas, rebuild y oraculos verdes"
    intent: "aut345_ verdes; regresion aut335/aut336/aut178; rebuild execute-process y sddia-qa; KA-TOR-01; implementation.md y execution.md."
    delegates_to: ["agent:tekton", "skill:shell-executor", "tool:sddia-qa", "action:execute-process"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0** | Baseline + `oracle-red.log` **antes** de editar `.rs` / hooks. Evidencia: despacho PPR sin clasificar; hook incremental; timing AUT-341 `passive`; PPR `19234e8d` docs-only; `cli_detach`/`workspace`/`main.rs`/`execution_status`; F1 `727f8de1-…`; vacunas `aut335_`/`aut336_`/`aut178_` verdes y 0 `aut345_`. | AC-1, AC-5, AC-6, AC-7 |
| **T1** | D1–D4: clasificador Rust + override en `route_domain_core.rs`. Vacunas watcher active/passive/fail-closed. | AC-1, AC-2 |
| **T2** | D5–D7: cinturón PPR, write de atestación, alineación hook. Vacunas PPR upgrade + refuse attest. | AC-3, AC-4 |
| **T3** | D8–D11: B1 correlación y B2 `failed` pre-fase en hijo/`main.rs`. | AC-5, AC-6 |
| **T4** | D12–D13: `death_reason` aditivo; no `detached.log`; DA-2. | AC-7 |
| **T5** | Vacunas `aut345_` completas; regresión citada; rebuild `execute-process` + `sddia-qa` debug+release; KA-TOR-01; `implementation.md` / `execution.md`. Git sólo git-manager. Cero `docs/todos/`. Cero mutación de genoma. | AC-1..AC-8 |

## Orden

```text
T0 → T1 → T2 → T3 → T4 → T5
```

T1 es el SSOT de perfil; T2 asume el clasificador de T1. T3 y T4 son independientes del perfil, pero T4 lee `death_reason` que T3 puede persistir. T5 exige T1–T4.

## Oráculos

| Momento | Comando | Expectativa |
|---------|---------|-------------|
| Ola 0 | `fs_read` fuentes + timings + PPR `19234e8d` + F1 `727f8de1-…` + `sddia-qa run-cargo-test --lib aut335_` / `aut336_` / `aut178_` | rojo documentado; regresión actual verde; 0 `aut345_` |
| Post T1 | `SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut345_watcher` | override active; passive intacto; fail-closed full |
| Post T2 | filtro `aut345_ppr` + `aut345_attestation` + path-assert hook D7 | PPR no docs-only sobre activo; hook vs origin/main |
| Post T3 | filtro `aut345_detach` | correlación estable; aborto pre-fase → `failed` |
| Post T4 | `-p sddia-qa --lib aut345_execution_status` + `aut336_` | `death_reason` solo en running muerto; detached.log sigue ignorado |
| Post T5 | `aut345_` completo + regresión; rebuild; `verify-compiled-capsules --json` | AC-8 / KA-TOR-01 |
| Post T5 | porcelain entrega vía git-manager | alcance motor + hooks + sddia-qa + docs persist |

## Invariantes

- Artefactos del piloto sólo vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager`.
- KM / `docs/todos/`: sólo `agent:cumulo` o `Kaizen_Alert_Required`.
- Peaje accept-pr `docs-only`+`active` intacto.
- AUT-178 / AUT-182 / AUT-335 / AUT-336 intactos.
- `execution-status` no lee `detached.log`.
- `death_reason` y ledger sin paths absolutos de host (DA-2).
- `execution.md` cierra literalmente los slugs `t0_ola0_red`, `t1_watcher_reclassify`, `t2_ppr_attest_hook`, `t3_detach_b1_b2`, `t4_death_reason_status`, `t5_verify_close`.
