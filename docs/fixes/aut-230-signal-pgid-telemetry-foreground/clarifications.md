---
feature_name: aut-230-signal-pgid-telemetry-foreground
created: "2026-12-12"
process: bug-fix
purpose: Laudos de diseño — AUT-230 señales / PGID / telemetría foreground
branch_name: fix/aut-230-signal-pgid-telemetry-foreground
persist_ref: docs/fixes/aut-230-signal-pgid-telemetry-foreground
tracker_ref: AUT-230
document_id: PBI-FIX-SIGNAL-PGID-TELEMETRY-FOREGROUND
execution_id: "376083b3-72e6-4548-b26a-6aa9e76fdf83"
agent: dedalo
phase: design
status: laudos-closed
---

# Clarifications — AUT-230

Laudos cerrados en fase **Diseño del fix**. Tekton no reabre sin actualizar este fichero.

## L-SIGSAFE — Handler async-signal-safe

**Laudo:** el manejador instalado con `libc::sigaction` para `SIGINT` y `SIGTERM` únicamente:

- hace `INTERRUPTED.store(true, Ordering::SeqCst)` (o `Release`);
- opcionalmente `LAST_SIGNUM.store(signum, …)`;
- retorna.

**Prohibido** en el handler: `eprintln!`, locks (`Mutex`), alloc (`String`/`Vec`), FS, `redb`, canales, `thermodynamic::run`, `kill_process_group`, cualquier E/S.

Toda la limpieza ocurre en el **hilo principal** / waiter que sondea la bandera.

## L-INSTALL — Cuándo instalar

**Laudo:** instalar en el camino Unix de `run_main` **antes** de `run_process` (después de la rama `--forge`). Cubre `--foreground` (síntoma empírico) y cualquier orquestación de proceso con hijos `setpgid`.

Fuera: binarios auxiliares / forge-only / hosts non-Unix (no-op).

## L-POLL — Intervalo de sondeo

**Laudo:** intervalo canónico **50 ms** (`Duration::from_millis(50)`) en `wait_child` y bucles I/O MCP/stdin. Acumular hasta el presupuesto total de timeout sin resetear el deadline.

## L-OUTCOME — Interrupted ≠ Timeout

**Laudo:** API de espera expone variantes explícitas. Códigos de producto:

| Caso | status (agente/fase) | error_code |
|------|----------------------|------------|
| Señal cooperativa | `interrupted` | `PROCESS_INTERRUPTED` |
| Deadline fase/I/O | `failed` | `PROVIDER_TIMEOUT` (CLI) / mensaje tipado MCP |
| Éxito | (sin cambio) | — |

Prohibido mapear Interrupted → timeout o éxito.

## L-STATUS — `interrupted` first-class

**Laudo:** preferir `status: "interrupted"` (no solo `failed` con código). `phase_terminal` debe tratar `interrupted` como causal hard-fail. `error_code: "PROCESS_INTERRUPTED"` obligatorio en la fase causal para telemetría/diagnóstico.

`flush_active` acepta `"interrupted"` o `"failed"`; **nunca** dejar `"running"` tras corte por señal.

## L-SKIP-TAIL — Fases restantes

**Laudo:** fases posteriores a la causal se marcan `skipped` con `reason: "process_interrupted"` (o equivalente estable), **sin** ejecutar delegates. No inventar `executed`.

## L-MCP-BUDGET — Timeout smoke MCP

**Laudo:** presupuesto default **5_000 ms** para el ciclo initialize de `smoke_mcp_stdio_server`. Override opcional vía env `SDDIA_MCP_SMOKE_TIMEOUT_MS` (u64 parseable); valores `0`/vacío → default. Documentar en `implementation.md`.

## L-STDIN-BUDGET — Timeout escritura stdin CLI

**Laudo:** presupuesto = `min(30_000 ms, timeout_secs_de_fase * 1000)` para drenar/escribir el JSON de invocación. Si la fase tiene timeout menor, gana el menor. Ante excedente/señal → `kill_process_group` antes de retornar.

## L-KILL-REAP — Cero nietos

**Laudo:** tras señal o timeout I/O, reutilizar `kill_process_group` (`SIGTERM` → `KILL_GRACE_MS` → `SIGKILL`). El waiter debe intentar reap acotado del `Child` (no dejar zombi del hijo directo). Vacuna T-SIG-3 verifica ausencia de supervivientes en el PGID del hijo (best-effort portable en Linux).

## L-TEST-HARNESS — No suicidar el test

**Laudo:** las vacunas `aut230_*` **no** envían `SIGINT`/`SIGTERM` al proceso que ejecuta `cargo test`. Inyectar la bandera atómica o usar hijo `sleep`/FIFO dedicado. Prohibido `--test` integration crates y bash crudo; solo `--lib` vía `sddia-qa`.

## L-AUT193-VIGILANCE — Dos vacunas rojas conocidas

**Laudo:** la semilla AUT-230 exige vigilancia explícita sobre **2 tests vacuna rojos conocidos** de linaje **AUT-193** en `execute-process` (`--lib`).

- En **T0**, Tekton debe **materializar los nombres exactos** desde el baseline del árbol (`d53ed59b` / rama de fix) en `execution.md` (tabla «rojos preexistentes»).
- Esos 2 fallos **no** bloquean el veredicto de AUT-230 ni deben “arreglarse” en este PR.
- Los fallos nuevos de `aut230_*` / regresiones en módulos tocados **sí** bloquean.
- Si en T0 el baseline ya no muestra exactamente 2 rojos de ese linaje, documentar el delta honestamente (0/1/N) sin inventar nombres.

## L-BUILD-SEAL — Compilación y resello

**Laudo:** Tiempo 2 compila únicamente:

```text
cargo build --release -p execute-process -p sddia-qa
```

PROHIBIDO `cargo build --workspace`. Tras build: `KA-TOR-01` con `write_genome: false`, `write_witness: true`. Crates adicionales solo si el linker lo exige de forma estricta y se justifica en `execution.md`.

## L-SCOPE-OUT — Fuera de alcance

Confirmado: sin genoma nuevo; sin crates `signal-hook`/`ctrlc`; sin fix de vacunas AUT-193; sin reescritura de `_agent_handoff.md`; sin semillas `docs/todos/` desde Tekton/Argos; sin re-run E2E live de AUT-193 como oráculo de cierre.

## Estado

**ok** — Laudos cerrados para forja Tekton. Tracker **AUT-230** / `execution_id` **376083b3-72e6-4548-b26a-6aa9e76fdf83** / `document_id` **PBI-FIX-SIGNAL-PGID-TELEMETRY-FOREGROUND**.
