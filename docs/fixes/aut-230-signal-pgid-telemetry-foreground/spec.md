---
feature_name: aut-230-signal-pgid-telemetry-foreground
created: "2026-12-12"
process: bug-fix
phase: design
branch_name: fix/aut-230-signal-pgid-telemetry-foreground
persist_ref: docs/fixes/aut-230-signal-pgid-telemetry-foreground
document_id: PBI-FIX-SIGNAL-PGID-TELEMETRY-FOREGROUND
tracker_ref: AUT-230
execution_id: "376083b3-72e6-4548-b26a-6aa9e76fdf83"
priority: high
effort_est: M
value_class: BLINDAJE
baseline_sha: d53ed59b
depends_on: []
related:
  - AUT-193
  - AUT-154
  - EV-AUD-005
norm_ref: features-documentation-pattern
---

# Spec — AUT-230 signal / PGID / telemetría foreground

## Misión

Cuando `execute-process` corre `feature` / `bug-fix` en `--foreground` y recibe cancelación externa (`SIGINT`/`SIGTERM`), debe:

1. Matar el grupo de procesos hijo aislado con `setpgid(0,0)` (cero nietos vivos mutando el worktree).
2. Persistir telemetría y reportes terminales (`execution_report.json`, `Raw_Execution_Finished`, ledger diario, `phase_reports.json`, `active-executions.json` ≠ `running`).
3. Acotar I/O bloqueante de `smoke_mcp_stdio_server` y `stdin.write_all` con timeout + kill `-pgid` + chequeo de bandera atómica.

Sin forja genómica ni crates nuevos: `libc = "0.2"` ya está en `execute-process/Cargo.toml` (L35).

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión AUT-230 / `document_id` / rama / `execution_id` |
| Semilla orquestador (síntoma + repro AUT-193 `783213a2-…`) | OK |
| Código vivo @ `d53ed59b` | OK — anclas abajo |
| `clarifications.md` | OK — laudos L-* de esta fase |
| Issue Linear AUT-230 | No re-fetch — diseño anclado a semilla |

## Diagnóstico (causa raíz)

| Pieza | Hecho verificado |
|-------|------------------|
| CLI foreground | `main.rs` L96–98: `--foreground` → `SDDIA_CLI_FOREGROUND=1`; `run_main` L270–291 llama `run_process` **sin** `sigaction` SIGINT/SIGTERM. |
| PGID hijo | `agent_runtime.rs` `build_agent_command` L1025–1061: `pre_exec` → `libc::setpgid(0, 0)` (L1052). |
| Kill existente | `kill_process_group` L1064–1073: `kill(-pgid, SIGTERM)` → `KILL_GRACE_MS=500` → `SIGKILL`. Solo se usa en **timeout** de `wait_child_with_timeout`, no ante señal del padre. |
| Espera ciega | `wait_child_with_timeout` L1082–1100: un solo `recv_timeout(timeout)`; no sondea bandera; no distingue `Interrupted`. |
| stdin bloqueante | `execute_cli_subcommand` L1197–1216: `stdin.write_all` síncrono **antes** del wait; sin kill `-pgid` si bloquea. |
| MCP smoke | `smoke_mcp_stdio_server` L933–974: sin `setpgid`, `write_all` + `wait_with_output()` sin timeout. |
| Terminal | `executor::run_generic` L1180–1215: agrega vía `phase_terminal`, peaje `thermodynamic::run`, `try_persist_execution_report` — **inalcanzable** si el proceso muere por señal default. |
| Agregador | `phase_terminal::first_causal_failure` L64–86: solo `failed`/`blocked`; **no** contempla `interrupted`. |

Cadena causal empírica (AUT-193, 2026-12-12):

```text
SIGINT/SIGTERM → execute-process muere (handler default)
  → sin kill(-pgid) → cursor-agent + sddia-workspace-server siguen
  → mutan worktree durante DCC (capsule fs_write execution.md blocked)
  → cero ledger .SddIA/telemetry/executions/<day>/<id>.json
  → active-executions.json congelado en "running"
```

## Directrices (D1–D7)

| ID | Decisión |
|----|----------|
| **D1** | Manejador POSIX `sigaction` solo async-signal-safe: levantar `AtomicBool` (+ opcional `AtomicI32` signo) con `SeqCst`/`Release`. Prohibido I/O, locks, alloc, `redb`, `thermodynamic::run` en el handler. |
| **D2** | Instalar handlers en el camino Unix de orquestación de proceso (`run_main` → `run_process`, no forge-only). El síntoma empírico es `--foreground`; el contrato cubre toda ejecución de proceso con hijos `setpgid`. |
| **D3** | `wait_child_with_timeout` sondea la bandera en intervalos cortos (canónico **50 ms**) acumulando el presupuesto `timeout`; ante señal → `kill_process_group` + reap acotado → estado **`Interrupted`** distinto de timeout/éxito. |
| **D4** | Ante `Interrupted` (durante o entre fases): cortar fases restantes; marcar fase activa `status: "interrupted"` + `error_code: "PROCESS_INTERRUPTED"`; `flush_reports` / `flush_active` (nunca `running`); `thermodynamic::run` + `try_persist_execution_report`; `exitCode != 0`. |
| **D5** | `phase_terminal::first_causal_failure` trata `interrupted` como causal hard-fail (`success:false`, `status_code != 0`). |
| **D6** | `smoke_mcp_stdio_server` y escritura stdin de `execute_cli_subcommand`: aislamiento `-pgid` (Unix), timeout acotado, sondeo de bandera, `kill_process_group` ante timeout/interrupción/fallo. |
| **D7** | Verificación Tiempo 2 solo `--lib` vía `sddia-qa run-cargo-test`. Prohibido `--test` / bash crudo. Compilar `cargo build --release -p execute-process -p sddia-qa` (no `--workspace`). Resello `KA-TOR-01` (`write_genome: false`, `write_witness: true`). Vigilancia explícita de 2 vacunas rojas conocidas de linaje AUT-193 (ver `clarifications.md` L-AUT193-VIGILANCE). |

## Solución

### L1 — Módulo de señales (`process_signals`)

Nuevo módulo en el crate `execute-process` (p. ej. `engine/process_signals.rs` + `pub mod` en `engine/mod.rs`):

```text
static INTERRUPTED: AtomicBool
static LAST_SIGNUM: AtomicI32   // opcional; 0 = ninguno

fn install_process_signal_handlers() -> Result<(), String>  // Unix: sigaction SIGINT+SIGTERM
fn process_interrupted() -> bool
fn take_interrupt_signum() -> Option<i32>  // opcional diagnóstico
```

- Handler C/`extern "C"`: únicamente `store(true, SeqCst/Release)` (+ store signo).
- Idempotente / best-effort si ya instalado.
- `#[cfg(not(unix))]`: no-op (Windows fuera del repro; kill group ya es stub).
- Cableado: invocar desde `run_main` **antes** de `run_process` (tras rama forge).

### L2 — Espera cooperativa + kill PGID (`agent_runtime.rs`)

Reemplazar el contrato de `wait_child_with_timeout`:

```text
enum WaitChildOutcome {
  Completed(Output),
  Timeout,
  Interrupted,
  WaitError,
}
```

Algoritmo:

1. Spawn hilo que hace `wait_with_output` → canal.
2. Bucle: `recv_timeout(min(50ms, remaining))` mientras `remaining > 0`.
3. Si `process_interrupted()` → `kill_process_group(pid)` → esperar reap acotado (grace + poll corto; no bloquear sin tope) → `Interrupted`.
4. Si timeout total → kill group (comportamiento actual) → `Timeout`.
5. Si Output → `Completed`.

`execute_cli_subcommand`:

- Mapear `Interrupted` → `AgentExecutionResult` con `status: "interrupted"`, `error_code: Some("PROCESS_INTERRUPTED")` (const nueva junto a `ERR_PROVIDER_*`).
- Mapear `Timeout` → `PROVIDER_TIMEOUT` (sin cambio semántico).
- Ante fallo/timeout/interrupción en **stdin** (L3): mismo kill `-pgid` antes de retornar.

### L3 — Timeouts I/O acotados

#### L3a — `smoke_mcp_stdio_server`

- Unix: `pre_exec` `setpgid(0,0)` como `build_agent_command`.
- Escritura stdin + espera stdout con presupuesto acotado (laudo **L-MCP-BUDGET**: default **5 s**, override env opcional `SDDIA_MCP_SMOKE_TIMEOUT_MS` documentado en implementation).
- Sondear `process_interrupted` en el mismo bucle.
- Timeout/interrupción → `kill_process_group` + error tipado; **eliminar** `wait_with_output()` bloqueante.

#### L3b — stdin de `execute_cli_subcommand`

- No `write_all` ciego en el hilo orquestador sin tope.
- Escritura con timeout acotado (laudo **L-STDIN-BUDGET**: **min(30s, timeout_secs de fase)** o escritura en hilo + `recv_timeout`) y chequeo de bandera.
- Si excede / señal / error: `kill_process_group(child.id())`, cerrar pipes, retornar failed/interrupted con código coherente.

### L4 — Volcado terminal en hilo principal (`executor.rs` + `phase_terminal.rs`)

En `run_generic`:

1. **Entre fases** y tras retorno de fase agente: si `process_interrupted()` o status de entrada `interrupted` → no lanzar fases restantes (skeleton → `interrupted` o `skipped` con reason `process_interrupted` según laudo L-SKIP-TAIL).
2. Fase activa causal: `status: "interrupted"`, `error_code: "PROCESS_INTERRUPTED"`, mensaje con signo si disponible.
3. `flush_reports` + `flush_active(..., "interrupted" | "failed")` — **nunca** dejar `running`.
4. `state["phase_reports"] = phase_reports`.
5. `aggregate_execution_terminal` → `success:false`, `status_code != 0`.
6. `thermodynamic::run(...)` (emite `Raw_Execution_Finished` + ledger `.SddIA/telemetry/executions/<day>/<id>.json`).
7. `try_persist_execution_report(...)`.
8. Envelope `exit_code != 0`.

`phase_terminal::first_causal_failure`: ampliar predicado a

```text
status ∈ { "failed", "blocked", "interrupted" }
```

(sin `fail_soft`). Actualizar doc-comment del módulo y vacunas existentes que asumen solo failed/blocked (añadir caso interrupted; no romper EV-AUD-005).

### L5 — Vacunas (`--lib`)

| ID | Módulo | Estímulo | Expectativa |
|----|--------|----------|-------------|
| **T-SIG-1** | `process_signals` / `agent_runtime` | Simular bandera atómica (set directo en test; no kill del proceso de test) durante wait | `WaitChildOutcome::Interrupted` + kill path invocado (mock/contador o hijo `sleep` en PGID propio) |
| **T-SIG-2** | `agent_runtime` | Timeout sin bandera | sigue `Timeout` (no confundir con Interrupted) |
| **T-SIG-3** | `agent_runtime` | Hijo en PGID + interrupt | tras Interrupted, 0 procesos vivos en `-pgid` (best-effort `kill(0)` / reap) |
| **T-STDIN-1** | `agent_runtime` | stdin que no drena / timeout | kill `-pgid`; no cuelga el test |
| **T-MCP-1** | `agent_runtime` | smoke MCP con binario que bloquea | timeout + kill; no `wait_with_output` infinito |
| **T-PT-1** | `phase_terminal` | report `interrupted` + `PROCESS_INTERRUPTED` | `success:false`, `status_code=1`, causal fase |
| **T-EX-1** | `executor` (helper puro / flush path testeable) | bandera levantada entre fases (inyección) | fase marcada interrupted; active status ≠ running; veredicto fail |

Prefijo de nombres: `aut230_*`.

Oráculos Tiempo 2 (Tekton/Argos; no inventar éxito en design):

```text
sddia-qa run-cargo-test -- -p execute-process --lib agent_runtime::
sddia-qa run-cargo-test -- -p execute-process --lib executor::
sddia-qa run-cargo-test -- -p execute-process --lib phase_terminal::
sddia-qa run-cargo-test -- -p execute-process --lib process_signals::
# y/o filtro aut230_
cargo build --release -p execute-process -p sddia-qa   # PROHIBIDO --workspace
# KA-TOR-01: write_genome=false, write_witness=true
```

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | SIGINT/SIGTERM en camino proceso Unix solo levantan átomos; sin I/O en handler. | Review + T-SIG-* |
| **AC-2** | Ante interrupción: `kill_process_group` + 0 nietos supervivientes del PGID del hijo. | T-SIG-3 |
| **AC-3** | `Interrupted` ≠ timeout ≠ éxito en wait/CLI result. | T-SIG-1/2 |
| **AC-4** | Fase activa `interrupted` + `PROCESS_INTERRUPTED`; `active-executions` ≠ `running`; `execution_report` + peaje/ledger emitidos; `exitCode != 0`. | T-EX-1 + T-PT-1 + review cableado |
| **AC-5** | `phase_terminal` hard-fail ante `interrupted`. | T-PT-1 |
| **AC-6** | Smoke MCP y stdin CLI acotados; kill `-pgid` en timeout/señal. | T-MCP-1, T-STDIN-1 |
| **AC-7** | Suite vacunas `aut230_*` verdes vía `sddia-qa` `--lib`; baseline AUT-193 roja conocida **no** atribuida a AUT-230. | execution.md + L-AUT193-VIGILANCE |
| **AC-8** | Build release `-p execute-process -p sddia-qa` + KA-TOR-01 witness OK. | Tekton evidence |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/process_signals.rs` | **Nuevo** — átomos + `sigaction` + API de sondeo. |
| `SddIA/engine/execute-process/src/engine/mod.rs` | `pub mod process_signals`. |
| `SddIA/engine/execute-process/src/main.rs` | Instalar handlers antes de `run_process`. |
| `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | Wait cooperativo; stdin timeout; smoke MCP acotado; const `PROCESS_INTERRUPTED`; vacunas. |
| `SddIA/engine/execute-process/src/engine/executor.rs` | Corte por interrupción; flush interrupted; cableado terminal. |
| `SddIA/engine/execute-process/src/engine/phase_terminal.rs` | Causal `interrupted` + vacuna T-PT-1. |
| `docs/fixes/aut-230-…/{implementation,execution,validacion}.md` | Fases posteriores (no esta). |

## Fuera de alcance

- Mutar genoma de proceso / forja entity-manager.
- Semillas Kaizen bajo `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`).
- Reescritura íntegra de `_agent_handoff.md`.
- Crates externos nuevos; `ctrlc` / `signal-hook` / tokio signal.
- Re-ejecutar feature AUT-193 end-to-end en vivo como oráculo (basta vacunas del patrón).
- Arreglar las 2 vacunas rojas preexistentes de linaje AUT-193 (solo vigilancia / no confundir).
- Unificar PGID en todos los `Command::spawn` del monorepo fuera de `agent_runtime` smoke/CLI.

## Riesgos / no-regresión

- Tests que asumen `wait_child` solo timeout/string error: actualizar match a enum.
- Doble `SIGTERM` a hijos ya finalizados: `kill` puede fallar — ignorar errno en best-effort (ya implícito).
- Handler instalado en `cargo test` del mismo binario: vacunas **no** deben enviar señales al proceso de test; inyectar átomo o hijo dedicado.
- `residual_runner` / otros runners: paridad mínima si comparten wait; si no usan `setpgid`, documentar deuda no bloqueante.

## Dependencias

- EV-AUD-005 / `phase_terminal` — extender, no bifurcar agregador.
- AUT-154 — timeout floor 2400; no romper propagación `timeout_secs`.
- AUT-193 — incidente empírico + vigilancia de vacunas rojas conocidas en suite `--lib`.

## Evidencia locked

`agent_runtime.rs` L31, L933–974, L1025–1073, L1082–1100, L1129–1218; `executor.rs` L829–1228 (flush + peaje L1188–1215); `phase_terminal.rs` L64–86; `main.rs` L96–98, L270–291; `Cargo.toml` libc L35; baseline `main == origin/main @ d53ed59b`.

## Artefactos de diseño

Emitidos en esta fase: `spec.md` (este), `plan.md`, `tasks.md`, `clarifications.md`.
