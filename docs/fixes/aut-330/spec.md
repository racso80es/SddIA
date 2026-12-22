---
feature_name: aut-330
created: "2026-12-22"
process: bug-fix
phase: design
branch_name: fix/aut-330
persist_ref: docs/fixes/aut-330
pbi_ref: AUT-330
tracker_ref: AUT-330
execution_id: "44115f41-caee-4dc3-b1f1-9602f41550ca"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-290
  - AUT-321
  - AUT-268
  - AUT-312
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-330: `execution-status` alinea `blocked` con `--resume-execution`

Entrada: `objectives.md` (misión inyectada) + semilla de runtime **AUT-330**. PersistKind::Fix → `docs/fixes/aut-330`.
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo tiene Ola 0, mutación de flags, vacunas `--lib` y rebuild KA-TOR-01 de `sddia-qa`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — rama `fix/aut-330`, `persist_ref`, `execution_id`, misión completa. |
| Semilla runtime AUT-330 | OK — `sddia-qa execution-status --execution-id <id> --json` emite `lifecycle.is_terminal: true` y `lifecycle.resumable: false` con ledger `blocked`; el motor `--resume-execution` sí reanuda desde `blocked`. |
| Cuerpo Linear AUT-330 | No materializado en esta sesión (MCP sin adaptador Linear). ACs anclados a semilla + árbol. |
| `SddIA/tools/sddia-qa/src/execution_status.rs` | OK — `lifecycle_flags`: `terminal` incluye `blocked`; `resumable` solo `awaiting_agents` \| `interrupted`; `cancellable` = `running` \| `awaiting_agents` \| `interrupted`. |
| `SddIA/engine/execute-process/src/engine/cli_async.rs` `run_resume` | OK — allowlist reanudable: `awaiting_agents` \| `interrupted` \| `blocked`. Cualquier otro estado → `ILLEGAL_STATE_TRANSITION`. |
| `cli_async.rs` `run_cancel` | OK — `completed` \| `failed` \| `blocked` → `ILLEGAL_STATE_TRANSITION` «estado terminal». `cancellable` de QA ya refleja este gate. |
| Test `aut321_resume_blocked_gate_allows` | OK — vacuna de puerta resume: ledger `blocked` no es `ILLEGAL_STATE_TRANSITION`. |
| Test `aut290_execution_status_lifecycle_flags` | OK — cubre `awaiting_agents` y `completed`; **no** afirma `blocked`. |
| Spec AUT-290 §2.0 | Histórico: listaba `blocked` como terminal **y** excluía `blocked` del gate resume. AUT-321 reabrió resume; QA no se actualizó. |
| Spec AUT-321 | OK — resume acepta `blocked`; `run_cancel` sigue tratando `blocked` como no cancelable. |
| MCP `git_status` | `?? docs/fixes/aut-330/` |
| `sddia-qa` / `cargo` / `rg` / `git` en Diseño | `sddia-qa` está en whitelist MCP pero ausente de PATH; Cerbero deniega `rg`. ELF `SddIA/target/release/sddia-qa` existe. Oráculos de compilación y CLI quedan a Tekton en host autorizado. |

Carga Dedalo: `cumulo.paths.json` leído (SSOT topológico); `features-documentation-pattern` v1.3.0 + proceso `bug-fix` como pack activo de esta fase; RBAC Tekton (`ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`) cubre `skill:filesystem-manager`, `skill:git-manager` y `skill:shell-executor`. Requisitos no ambiguos: no escala a Mayeuta.

## Problema

Tras AUT-321, `--resume-execution` reentra un ledger `blocked`. La superficie de lectura Canal 1 (`sddia-qa execution-status`) sigue el contrato AUT-290 original:

```text
lifecycle_flags("blocked"):
  is_terminal = true
  resumable   = false
  cancellable = false
```

Un operador, IDE o automatización que consulte `execution-status` concluye que la ejecución está cerrada y no se puede reanudar, mientras `execute-process --resume-execution --execution-id <id>` sí la reanuda.

Impacto: falso terminal en `blocked`; resume oculto; desalineación entre lectura QA y motor CLI.

## Reproducción (locked)

1. `fs_read` `SddIA/tools/sddia-qa/src/execution_status.rs` → `let terminal = matches!(status, "completed" | "cancelled" | "failed" | "blocked");` y `let resumable = matches!(status, "awaiting_agents" | "interrupted");`.
2. `fs_read` `SddIA/engine/execute-process/src/engine/cli_async.rs` `run_resume` → `matches!(status, "awaiting_agents" | "interrupted" | "blocked")`.
3. `fs_read` `cli_async.rs` `run_cancel` → `matches!(status, "completed" | "failed" | "blocked")` fail-closed.
4. En host autorizado, sembrar TempDir o ledger con `status: blocked` e invocar `sddia-qa execution-status --json --execution-id <id>` → `lifecycle.is_terminal == true`, `lifecycle.resumable == false`.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| SSOT resume | `cli_async::run_resume` allowlist `{awaiting_agents, interrupted, blocked}` (AUT-321) |
| SSOT cancel | `cli_async::run_cancel` rechaza `{completed, failed, blocked}` |
| Proyección QA | `lifecycle_flags` en `execution_status.rs` (AUT-290) |
| Drift | AUT-321 amplió resume y **no** tocó `sddia-qa`; `blocked` quedó como terminal de lectura y no reanudable |
| Vacuna ausente | `aut290_execution_status_lifecycle_flags` no cubre `blocked` |
| Semántica `is_terminal` | En QA, terminal = la ejecución no continúa. Si `--resume-execution` continúa, `is_terminal` debe ser `false`. |
| Semántica `cancellable` | Sigue el gate de `--cancel-execution`. `blocked` permanece no cancelable. |

Cadena causal:

```text
AUT-290: blocked = terminal; resume no admite blocked; QA copia ese mapa
  → AUT-321: run_resume admite blocked
  → lifecycle_flags intacto
  → execution-status: is_terminal true, resumable false
  → contradice --resume-execution
```

## Directrices (D1–D6)

| ID | Decisión |
|----|----------|
| **D1** | Un solo mapa de reanudabilidad: el de `run_resume`. `lifecycle.resumable` es `true` si y solo si `status ∈ {awaiting_agents, interrupted, blocked}`. |
| **D2** | `lifecycle.is_terminal` proyecta «no puede continuar». Conjunto terminal de lectura: `{completed, cancelled, failed}`. `blocked` deja de ser terminal en `execution-status`. |
| **D3** | `lifecycle.cancellable` no cambia: `{running, awaiting_agents, interrupted}`. `blocked` sigue `cancellable: false`, alineado a `run_cancel`. |
| **D4** | `lifecycle.process_alive` no cambia (sonda `pgid`/`pid`). Schema `sddia.qa.execution-status.output/1.0.0` intacto. |
| **D5** | No mutar `cli_async.rs`, `executor.rs` ni el ledger. El motor ya es el SSOT; este fix corrige la proyección QA. |
| **D6** | Vacunas `--lib` prefijo `aut330_` en `execution_status.rs`. Conservar `aut290_*` y `aut321_*` verdes. Rebuild KA-TOR-01 de `sddia-qa` (debug + release). Cero cambios en `sddia-core`, `sddia-io`, `lancedb-memory-adapter`. |

Mapa locked post-fix:

| `status` | `is_terminal` | `resumable` | `cancellable` |
|----------|---------------|-------------|---------------|
| `running` | false | false | true |
| `awaiting_agents` | false | true | true |
| `interrupted` | false | true | true |
| `blocked` | **false** | **true** | false |
| `completed` | true | false | false |
| `cancelled` | true | false | false |
| `failed` | true | false | false |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` de `lifecycle_flags` mostrando `blocked` dentro de `terminal` y fuera de `resumable`.
2. `fs_read` de `run_resume` mostrando `blocked` en el allowlist.
3. `fs_read` de `run_cancel` mostrando `blocked` como no cancelable.
4. Si el host autorizado lo permite: vacuna `aut330_lifecycle_flags_blocked_matches_resume_gate` en rojo **o** CLI `execution-status` sobre ledger `blocked` con los flags actuales.

No mutar `lifecycle_flags` hasta capturar ese rojo. Añadir primero la vacuna (falla en HEAD) es válido como evidencia Ola 0; el parche de flags va después.

### L1 — Flags alineados (AC-1, AC-2, AC-3)

En `execution_status.rs`, sustituir:

```rust
let terminal = matches!(status, "completed" | "cancelled" | "failed" | "blocked");
let resumable = matches!(status, "awaiting_agents" | "interrupted");
```

por:

```rust
let terminal = matches!(status, "completed" | "cancelled" | "failed");
let resumable = matches!(status, "awaiting_agents" | "interrupted" | "blocked");
```

`cancellable` y `process_alive` permanecen.

### L2 — Vacunas (AC-4)

Vacunas `--lib` (TempDir, nombres ≤ 128 B), prefijo `aut330_`:

| Vacuna | Crate | Oráculo |
|--------|-------|---------|
| `aut330_lifecycle_flags_blocked_matches_resume_gate` | `sddia-qa` | `lifecycle_flags("blocked", 0, 0)`: `resumable == true`, `is_terminal == false`, `cancellable == false`. |
| `aut330_lifecycle_flags_terminal_set_excludes_blocked` | `sddia-qa` | `completed` / `cancelled` / `failed` siguen `is_terminal == true` y `resumable == false`. `running` sigue `resumable == false`. `awaiting_agents` e `interrupted` siguen `resumable == true`. |
| `aut330_execution_status_blocked_tempdir` | `sddia-qa` | Sembrar ledger `status: blocked`; invocar `run(...)` o `lifecycle_flags` vía lookup; JSON `success: true`, `entry.status == "blocked"`, flags D1–D3; 0 rutas absolutas de host. |

`aut290_execution_status_lifecycle_flags` sigue verde.

Comandos (host autorizado; Cerbero MCP deniega `cargo`):

```text
sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut330_
sddia-qa run-cargo-test --json -- -p sddia-qa --lib aut290_execution_status
sddia-qa run-cargo-test --json -- -p execute-process --lib aut321_
```

Rebuild KA-TOR-01:

```text
cargo build --manifest-path SddIA/Cargo.toml -p sddia-qa
cargo build --release --manifest-path SddIA/Cargo.toml -p sddia-qa
sddia-qa verify-compiled-capsules --json
```

Tras rebuild, oráculo CLI (host autorizado): sembrar o localizar un `execution_id` con `status: blocked` y afirmar `lifecycle.resumable == true` y `lifecycle.is_terminal == false`. Si no hay ledger `blocked` vivo, la vacuna TempDir cierra el AC; no inventar éxito de CLI.

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Con ledger `blocked`, `execution-status --json` emite `lifecycle.resumable: true`. | Vacuna `aut330_lifecycle_flags_blocked_matches_resume_gate` + `aut330_execution_status_blocked_tempdir`. Ola 0: `resumable` sin `blocked`. |
| **AC-2** | Con ledger `blocked`, `execution-status --json` emite `lifecycle.is_terminal: false`. | Misma vacuna blocked. Ola 0: `blocked` dentro de `terminal`. |
| **AC-3** | `cancellable` de `blocked` permanece `false`; `run_cancel` no se modifica. | Vacuna blocked afirma `cancellable == false`. Porcelain/`fs_read`: `cli_async.rs` sin diff de este fix. |
| **AC-4** | El resto del mapa locked se conserva; `aut290_*` de status sigue verde; `aut321_resume_blocked_gate_allows` sigue verde. | `aut330_lifecycle_flags_terminal_set_excludes_blocked` + `run-cargo-test` `aut290_execution_status` + `aut321_`. |
| **AC-5** | Alcance cerrado: solo `execution_status.rs` (+ docs de ciclo); cero `docs/todos/`; rebuild `sddia-qa`; KA-TOR-01 si el ELF residente cambia. | Diff de entrega vía git-manager; `fs_read` de crates prohibidos sin cambios; `sddia-qa verify-compiled-capsules --json`. |

## Fuera de alcance

- Cambiar el allowlist de `run_resume` o el gate de `run_cancel`.
- Hacer `blocked` cancelable.
- Unificar `is_terminal` de QA con el mensaje «estado terminal» de cancel (contratos distintos: continuar vs cancelar).
- Reescribir la spec histórica AUT-290 (queda como auditoría; este fix documenta el drift post AUT-321).
- `runtime-concurrency-status` (no proyecta estos flags).
- `sddia-core`, `sddia-io`, `lancedb-memory-adapter`, `execute-process` salvo regresión `aut321_`.
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_DIFF_SEAL*`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/tools/sddia-qa/src/execution_status.rs` | D1–D3 en `lifecycle_flags` + vacunas `aut330_` |
| `docs/fixes/aut-330/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** schema de salida, sanitización DA-2, `run_resume` / `run_cancel`, `aut290_*`, `aut321_*`.

## Impacto en Documentación

- (ninguno) — `impacts_doc: false`. El contrato vivo es el allowlist de `run_resume` más esta spec. No se reescribe `docs/features/aut-290-canal-1-async-lifecycle/spec.md`.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-330** |
| Canal 1 status/resume/cancel | **AUT-290** |
| Resume desde `blocked` | **AUT-321** |
| Persistencia ledger `blocked` | **AUT-268** |
| Resume `interrupted` | **AUT-312** |
| Tormenta binaria | `KA-TOR-01` |

## Nota canal Linear

Cuerpo del issue **AUT-330** no materializado vía adaptador Linear/MCP. Diseño anclado en semilla inyectada + `objectives.md` + evidencia de árbol; sin inventar campos tracker adicionales.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla S); handoff a Tekton vía `plan.md`.
