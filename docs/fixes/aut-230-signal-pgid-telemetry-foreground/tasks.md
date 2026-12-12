---
feature_name: aut-230-signal-pgid-telemetry-foreground
created: "2026-12-12"
process: bug-fix
purpose: Checklist ejecutable Tekton — AUT-230
branch_name: fix/aut-230-signal-pgid-telemetry-foreground
persist_ref: docs/fixes/aut-230-signal-pgid-telemetry-foreground
tracker_ref: AUT-230
document_id: PBI-FIX-SIGNAL-PGID-TELEMETRY-FOREGROUND
execution_id: "376083b3-72e6-4548-b26a-6aa9e76fdf83"
agent: dedalo
status: ready-for-tekton
---

# Tasks — AUT-230

Contrato operativo derivado de `spec.md` + `plan.md`. Marcar `[x]` solo con evidencia en `execution.md`.

## T0 — Baseline y vigilancia

- [ ] Evidencia git vía `skill:git-manager` (rama `fix/aut-230-signal-pgid-telemetry-foreground`).
- [x] Capturar baseline / **nombrar las 2 vacunas rojas AUT-193** (L-AUT193-VIGILANCE) — desde terminal `67874` en `execution.md`.
- [x] Sección oracle-red en `execution.md`.
- [x] Código productivo forjado en T1–T3 (T0 no aislado en esta resume).

## T1 — Señales + wait cooperativo

- [x] Crear `engine/process_signals.rs` (átomos + sigaction + API sondeo).
- [x] `pub mod process_signals` en `engine/mod.rs`.
- [x] Install desde `main.rs::run_main` antes de `run_process` (Unix).
- [x] `WaitChildOutcome` + sondeo 50 ms + `kill_process_group`.
- [x] Propagar `Interrupted` → `interrupted` / `PROCESS_INTERRUPTED`.
- [x] Vacunas T-SIG-1..3 en fuente.
- [ ] Oráculo `sddia-qa` — **blocked** (Shell rejected).

## T2 — Timeouts MCP / stdin

- [x] `smoke_mcp_stdio_server`: setpgid + presupuesto compartido + kill.
- [x] stdin CLI acotado + kill.
- [x] Vacunas T-MCP-1, T-STDIN-1 en fuente.
- [ ] Oráculo `sddia-qa` — **blocked**.

## T3 — Volcado terminal

- [x] `executor::run_generic` corte interrupt + cola skipped.
- [x] `flush_active` ≠ `running` tras corte.
- [x] Orden peaje / execution_report / exit_code.
- [x] `phase_terminal` + T-PT-1.
- [x] T-EX-1 en fuente.
- [ ] Oráculo — **blocked**.

## T4 — Verificación y cierre documental

- [ ] `sddia-qa` filtros módulos / `aut230_` — **blocked**.
- [ ] Build release `-p execute-process -p sddia-qa` — **blocked**.
- [ ] KA-TOR-01 — **blocked**.
- [x] `implementation.md` + `execution.md` (veredicto blocked; sin stdout inventado).
- [ ] Argos `validacion.md`.
- [ ] Git vía `skill:git-manager`.
- [x] Cero writes Tekton bajo `docs/todos/`.
- [x] Sin reescritura íntegra de `_agent_handoff.md`.

## Definition of Done

| Check | Hecho |
|-------|-------|
| AC-1…AC-8 de `spec.md` | con evidencia |
| Laudos L-* respetados | `clarifications.md` |
| 0 nietos PGID tras Interrupted (vacuna) | T-SIG-3 |
| Telemetría/reportes en camino interrupted | T-EX-1 + review |
| Sin crates nuevos; sin `--workspace` | diff |
