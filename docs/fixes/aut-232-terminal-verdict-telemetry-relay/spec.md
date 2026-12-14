---
feature_name: aut-232-terminal-verdict-telemetry-relay
created: "2026-12-14"
process: bug-fix
phase: design
branch_name: fix/aut-232-terminal-verdict-telemetry-relay
persist_ref: docs/fixes/aut-232-terminal-verdict-telemetry-relay
tracker_ref: AUT-232
document_id: PBI-FIX-TERMINAL-VERDICT-TELEMETRY-RELAY
execution_id: "40d05fd6-d6cf-43e7-bdf8-05e9e85d444c"
priority: high
effort_est: M
value_class: BLINDAJE
baseline_sha: 7717948c
depends_on:
  - AUT-229
related:
  - AUT-224
  - AUT-225
norm_ref: features-documentation-pattern
---

# Spec — AUT-232 AwaitingAgents honesto + exitCode pre-DCC

## Misión

Corregir el falso positivo de entrega completa cuando una ejecución `feature` / `bug-fix` se detiene en la **barrera de relay** (`simulated` / `awaiting_agents` + fases posteriores `skipped` con `reason: "prior_agent_phase_not_executed"`):

1. Proyectar estado **`awaiting_agents`** (DTO `AwaitingAgents`) en telemetría `sddia-io` y en `.SddIA/state/active-executions.json` — nunca `"completed"`.
2. Preservar el contrato de **pausa voluntaria** (`stop_after` / `SDDIA_AGENT_RELAY_IDE=1`) con `exitCode == 0` / `success: true` en `phase_terminal`.
3. Garantizar `exitCode != 0` ante fallos **unattended/headless** y ante cierre sin `validacion.md`, de modo que no se encadene DCC como éxito.

Sin forja genómica. Dependencia **AUT-229** (relay IDE + `unattended_policy=fail_fast`) se reutiliza; no se reabre.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / rama / `execution_id` |
| Semilla Linear AUT-232 (síntoma / repro / impacto / cierre) | OK |
| Código vivo @ tip rama `fix/aut-232-…` (baseline main `7717948c`) | OK — anclas abajo |
| AUT-229 (`agent_runtime` relay + fail_fast) | OK — superficie lista; no reabrir |
| Evidencia Ciclo `2026-12-B`: AUT-224 (`9a341cec`), AUT-225 (`083b95e8`), DCC `2793d6cc` | OK — semilla |

## Diagnóstico (causa raíz)

| Pieza | Hecho verificado |
|-------|------------------|
| Contrato schema | `SddIA/contracts/sddia.process.execution-telemetry.schema.json` `#/definitions/ProcessExecutionStatusDto` = `["completed","stopped_after","blocked","failed"]` — **sin** `awaiting_agents`. |
| DTO Rust | `execution_telemetry_contracts.rs` L7–14: `Completed \| StoppedAfter \| Blocked \| Failed`. |
| Mapa fase | `execution_telemetry_build.rs` L57–67 (`map_phase_status`): solo `stop_after` → `StoppedAfter`; `blocked`/`failed` explícitos; **resto → `Completed`** (incluye `simulated`, `awaiting_agents`, `skipped`). |
| Status global | L121–146 (`derive_process_execution_status`): Failed → Blocked → `stop_after`→StoppedAfter → **Completed**. No rama AwaitingAgents. |
| Barrera | `executor.rs` `barrier_from_phase_entry` L319–359: `agent_phase_blocks_downstream` → `prior_agent_phase_not_executed`; `stop_after` voluntario; `simulated_relay_blocks_close` → misma reason. |
| active-executions | L1324–1353: `idx_status` / `final_status` escriben `"awaiting_agents"` **solo** si `reason == "stop_after"`; si no → `"completed"` (incluye `prior_agent_phase_not_executed`). |
| Veredicto terminal | `phase_terminal.rs` L99–135: `simulated` / `awaiting*` / `skipped` = neutrales (`success: true`, `status_code: 0`). Test `t2_skipped_simulated_awaiting_are_not_failure` sella ese contrato. |
| DCC | `delivery_close` → `diff_seal::validacion_ready_for_seal` L613–620: error `"validacion.md ausente"` (AUT-225 DCC `2793d6cc`). El daño es invocar DCC tras `exitCode: 0` + ledger `"completed"`. |
| Rollup | `item.rs` L60 solo cuenta `Blocked`; `rework.rs` L25–34 solo `Failed\|Blocked` como fail-block. Suites construyen fixtures con `Completed` — hay que cubrir `AwaitingAgents` sin regresiones. |

Cadena causal:

```text
fase agent simulated / awaiting_agents
  → barrier prior_agent_phase_not_executed → skipped posteriores
  → flush_active(final_status="completed")          # bug
  → map/derive → Completed en ledger diario         # bug
  → aggregate_execution_terminal → exitCode 0         # OK para pausa IDE; peligroso si consumidor solo mira exit
  → operador/automatismo lanza DCC → "validacion.md ausente"
```

## Directrices (D1–D7)

| ID | Decisión |
|----|----------|
| **D1** | Añadir `ProcessExecutionStatusDto::AwaitingAgents` con serde/`schemars` `awaiting_agents`. Actualizar **en el mismo commit** el schema SSOT `sddia.process.execution-telemetry.schema.json` (enum). |
| **D2** | `map_phase_status`: `status ∈ {awaiting_agents, awaiting, simulated}` → `AwaitingAgents`; `skipped` + `reason == "prior_agent_phase_not_executed"` → `AwaitingAgents`; `skipped` + `reason == "stop_after"` → `StoppedAfter` (sin regresión). Otros `skipped` neutrales → `Completed` solo si no hay reason de barrera (p. ej. `forge_already_present`). |
| **D3** | `derive_process_execution_status` precedencia cerrada: **Failed > Blocked > AwaitingAgents > StoppedAfter > Completed**. `AwaitingAgents` si alguna fase (no `fail_soft`) mapea a ese estado o si el global detecta barrera `prior_agent_phase_not_executed` / status `simulated`/`awaiting_agents`. `stop_after` no debe aplanarse a `Completed` ni a `AwaitingAgents`. |
| **D4** | `executor` `idx_status` / `final_status`: escribir `"awaiting_agents"` cuando `barrier_reason == "prior_agent_phase_not_executed"` **o** `== "stop_after"` (nunca `"completed"` ante esas barreras). `interrupted` / fallos duros preservan su camino. |
| **D5 — L-EXIT** | `aggregate_execution_terminal`: **no** convertir `awaiting_agents`/`simulated`/`skipped` en fallo global (preservar `t2_*` y pausa IDE / `stop_after` → `exitCode 0`). Fallos **unattended/headless** siguen llegando como `status: failed` (AUT-229) → `status_code != 0`. Camino de cierre: si el envelope de DCC / fase de entrega materializa ausencia de `validacion.md` (`validacion_ready_for_seal`), la fase debe reportarse `failed`/`blocked` con código accionable → `exitCode != 0` (verificar y cubrir; no degradar a éxito). |
| **D6** | Rollup: `AwaitingAgents` **no** cuenta como `Blocked` ni como fail-block de rework; re-ejecuciones del mismo `process_name` siguen en rework. Actualizar matches exhaustivos / fixtures en `friction_cluster`, `llm_coverage`, `pareto`, `window`, `lib`, `rework`, `item` según compile. |
| **D7** | Tras cambios en `sddia-io`: build release acotado de crates tocados + órganos `LIVE_ORGANS` dependientes; `--seal-capsules` con `write_genome: false, write_witness: true`; `KA-TOR-01` exige `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (sin hardcodear N). **Prohibido** `cargo build --workspace`. |

## Solución

### L1 — Contrato + proyección telemetría (`sddia-io` + schema)

```text
ProcessExecutionStatusDto += AwaitingAgents  // "awaiting_agents"
schema enum += "awaiting_agents"
map_phase_status / derive_process_execution_status  // D2–D3
```

Vacunas nuevas bajo `execution_telemetry_build::tests` (prefijo `aut232_` opcional):

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T-MAP-1** | fase `simulated` | `AwaitingAgents` |
| **T-MAP-2** | fase `awaiting_agents` | `AwaitingAgents` |
| **T-MAP-3** | `skipped` + `prior_agent_phase_not_executed` | `AwaitingAgents` |
| **T-MAP-4** | `skipped` + `stop_after` | `StoppedAfter` (regresión) |
| **T-DER-1** | mix executed + simulated + skipped barrera | global `AwaitingAgents` (no `Completed`) |
| **T-DER-2** | solo `stop_after` | `StoppedAfter` |
| **T-DER-3** | failed + simulated | `Failed` (precedencia) |

### L2 — `active-executions.json` honesto (`executor.rs`)

Sustituir la condición estrecha:

```text
# hoy
barrier_reason == "stop_after"  → awaiting_agents
else                            → completed / running

# AUT-232
barrier_reason ∈ {stop_after, prior_agent_phase_not_executed} → awaiting_agents
```

Igual para `final_status` cuando exista reason de barrera en `phase_reports` (no solo `stop_after`).

Vacuna:

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T-ACT-1** | secuencia barrera `prior_agent_phase_not_executed` (fixture unitario del flush / helper de status) | status persistido `"awaiting_agents"`, nunca `"completed"` |

### L3 — Exit / veredicto (`phase_terminal` + cierre)

- Mantener neutralidad de `awaiting*` / `simulated` / `skipped` en `aggregate_execution_terminal` (D5).
- Asegurar que caminos unattended/headless ya marcados `failed` por AUT-229 siguen fallando el agregado (`status_code != 0`).
- Verificar que el fallo `"validacion.md ausente"` en DCC no se proyecta como éxito del proceso padre; si hoy el phase report de entrega queda neutral, corregir el report a `failed` con `error`/`error_code` coherente (`VALIDACION_MD_ABSENT` ya existe en `FrictionCodeDto`).

Vacunas:

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T-EXIT-1** | `t2_*` / mix awaiting+simulated+skipped | `success: true`, `status_code: 0` |
| **T-EXIT-2** | fase `failed` unattended (`ERR_PROVIDER_UNATTENDED_UNSUPPORTED` o equivalente) | `success: false`, `status_code != 0` |
| **T-EXIT-3** | (si aplica en unit) report DCC sin validacion | no éxito global |

### L4 — Consumidores rollup + sellado

- Compilar `sddia-telemetry-rollup` con la nueva variante; añadir al menos un fixture `AwaitingAgents` en `rework` / `lib` que demuestre: no fail-block, no blocked_phases.
- Build: `RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=SddIA/target cargo build --release -p sddia-io -p sddia-telemetry-rollup -p execute-process -p sddia-qa` (+ órganos `LIVE_ORGANS` que queden stale tras el link de `sddia-io`).
- Sellado: `execute-process --seal-capsules --inputs '{"write_genome": false, "write_witness": true}'` (nombres según diff / LIVE_ORGANS tocados).
- `sddia-qa verify-compiled-capsules --json` → KA-TOR-01.

Oráculos Tiempo 2 (vía `sddia-qa` / `cumulo.paths.json`):

```text
sddia-qa run-cargo-test -- -p sddia-io --lib execution_telemetry_build::
sddia-qa run-cargo-test -- -p execute-process --lib phase_terminal::
sddia-qa run-cargo-test -- -p execute-process --lib executor::
sddia-qa run-cargo-test -- -p sddia-telemetry-rollup --lib
# + build release acotado + seal + verify-compiled-capsules --json
```

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | `ProcessExecutionStatusDto` + schema incluyen `awaiting_agents`; ninguna fase `simulated` / `awaiting_agents` / `skipped`+`prior_agent_phase_not_executed` se proyecta como `Completed`. | T-MAP-* / T-DER-1 + review schema |
| **AC-2** | `active-executions.json` registra `"awaiting_agents"` (nunca `"completed"`) ante barrera `prior_agent_phase_not_executed`. | T-ACT-1 + review L1324–1353 |
| **AC-3** | Rollup maneja `AwaitingAgents` sin regresiones (`rework` / `blocked_phases` / suites). | `cargo test -p sddia-telemetry-rollup --lib` |
| **AC-4** | Pausas voluntarias (`stop_after` / IDE relay neutrales) conservan `exitCode == 0`; unattended/headless y cierre sin `validacion.md` → `exitCode != 0`. | T-EXIT-* + `phase_terminal::` / camino DCC |
| **AC-5** | Suites listadas en semilla verdes vía `sddia-qa run-cargo-test`. | execution.md |
| **AC-6** | KA-TOR-01 verde: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. | `verify-compiled-capsules --json` |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/sddia-io/src/execution_telemetry_contracts.rs` | Variante `AwaitingAgents`. |
| `SddIA/sddia-io/src/execution_telemetry_build.rs` | `map_phase_status` / `derive_process_execution_status` + tests. |
| `SddIA/contracts/sddia.process.execution-telemetry.schema.json` | Enum + `awaiting_agents`. |
| `SddIA/engine/execute-process/src/engine/executor.rs` | `idx_status` / `final_status` ante `prior_agent_phase_not_executed` + vacuna. |
| `SddIA/engine/execute-process/src/engine/phase_terminal.rs` | Solo si hace falta T-EXIT-2/3; no romper `t2_*`. |
| `SddIA/engine/execute-process/src/engine/delivery_close.rs` (si gap) | Asegurar report de fase fallido cuando `validacion_ready_for_seal` falla. |
| `SddIA/engine/sddia-telemetry-rollup/src/engine/{item,rework}.rs` + tests | Cobertura `AwaitingAgents`. |
| Testigos / bins `LIVE_ORGANS` | Recompile + seal (`write_genome: false`). |
| `docs/fixes/aut-232-…/{implementation,execution,validacion}.md` | Fases posteriores. |

## Fuera de alcance

- Reabrir laudos AUT-229 (routing relay / fail_fast adapters).
- Convertir toda pausa IDE en `failed` (rompería suites y el modelo de relevo).
- Forja genómica / entity-manager / normas nuevas.
- Semillas Kaizen bajo `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`).
- `cargo build --workspace`.
- Mutar consumidores UI externos fuera del workspace SddIA.

## Riesgos / no-regresión

- Lectores externos del schema JSON que asumen enum cerrado de 4 valores: ampliar enum es breaking-for-strict; documentar en evolution si el proceso lo exige post-merge.
- Precedencia `AwaitingAgents` vs `StoppedAfter`: un report con ambas reasons no debe ocurrir; si aparece, Failed/Blocked ganan; entre Awaiting y Stopped, preferir la reason explícita de la fase (`stop_after` gana en esa fase).
- `t2_skipped_simulated_awaiting_are_not_failure` y tests `stop_after` del executor deben seguir verdes.
- Sellado: tocar `sddia-io` stalea transitivamente los 9 `LIVE_ORGANS`; no sellar con `write_genome: true`.

## Dependencias

- **AUT-229** — relay IDE + unattended fail_fast (obligatoria; merged / disponible en baseline).
- Contrato telemetría AUT-163/169 — extensión aditiva del enum.

## Evidencia locked

`execution_telemetry_contracts.rs` L7–14; `execution_telemetry_build.rs` L57–67, L121–146; `executor.rs` L319–359, L1324–1353, L1392–1441; `phase_terminal.rs` L64–135 + `t2_*`; `diff_seal.rs` L613–620; `item.rs` L60; `rework.rs` L25–34; schema `ProcessExecutionStatusDto`; ciclos AUT-224/`9a341cec`, AUT-225/`083b95e8`, DCC/`2793d6cc`; baseline `7717948c`.

## Artefactos de diseño

Emitidos en esta fase: `spec.md` (este), `plan.md`.
