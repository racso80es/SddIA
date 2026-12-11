---

feature_name: aut-220
created: "2026-12-11"
updated: "2026-12-11"
process: refactorization
purpose: Estabilización de alcance — open Redb sin escrituras redundantes; poda eda_sweep + unidad event-sweeper; único invocador periódico en event-watcher (sweep_expired + maintain) con backoff fail-soft ante lock redb 2.x
branch_name: refactor/aut-220
persist_ref: docs/refactors/aut-220
tracker_ref: AUT-220
document_id: PBI-CORE-REDB-OPEN-LOCK-AND-WATCHER-SWEEP
phase: mayeuta-stabilization
agents: mayeuta
mayeuta_verdict: ok
norm_ref: features-documentation-pattern
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
related_refs: ["AUT-218", "AUT-219", "MAN-38", "MAN-42", "eda-redb-07-cutover"]
project_slug: core
execution_id: "56c855e5-9e47-4b9e-b669-f3cab8574109"
---
# Clarificación — aut-220

Transcript Mayeuta (2026-12-11). Fase **Estabilización de alcance** del proceso `refactorization`.
Semilla de orquestación (sin cuerpo Linear materializado en `pbi_ref` vacío): eliminar escrituras redundantes en cada apertura de `RedbEventAdapter`; podar código muerto de `eda_sweep.rs` y la unidad rota `sddia-event-sweeper@.service`; cablear un único invocador productivo periódico en `event-watcher` para `sweep_expired` y `maintain` con backoff fail-soft ante contención de lock `redb 2.x`.

## D0 — Evidencia viva (baseline de estabilización)

| Hecho | Evidencia |
|-------|-----------|
| Open con 2 escrituras incondicionales | `SddIA/infrastructure/adapters/redb_event_adapter/src/lib.rs` — `open_with_clock` → `ensure_schema()` (write+commit de tablas) + `seal_manifest()` (write+commit de `META/manifest`) en **cada** open |
| Amplificación por host scoped | `SddIA/sddia-event-manager-host/src/lib.rs` — `with_productive_port` abre→op→drop; el watcher reclama pending ~cada 2 s → reabre + reescribe schema/manifest |
| `eda_sweep::sweep_once` huérfano | Definido en `SddIA/sddia-daemon-runtime/src/eda_sweep.rs`; **cero** call sites Rust fuera del propio módulo; `event-watcher` no lo importa |
| Barrido post-route vivo | `try_sweep_event` / `archive_event_after_sweep` productivos en `eda_bus_topology` (no en el módulo daemon) |
| Unidad sweeper rota | `.SddIA/systemd/sddia-event-sweeper@.service` → `ExecStart` apunta a `SddIA/scripts/daemons/event-sweeper.sh` **inexistente**; no hay crate `event-sweeper`; `start-sddia.sh` ya exige solo `event-watcher` |
| Generación residual | `instance_creator` / `SYSTEMD_FACTORY_DAEMONS` aún incluye `"event-sweeper"`; installer/ecosystem-health aún lo listan |
| Gap invocador 2.1.0 | Contrato AUT-219 añade `sweep_expired`/`maintain`; `event-watcher` hoy solo `claim_pending` + sondas Argos/vitalidad — **cero** llamadas productivas a esas ops |
| Lock / fail-soft precedente | MAN-38 (scoped open + `open_contention`); MAN-42 (`F-EDA-STORE-LOCK-CONTENTION` suppress, delivery pending, sin subir open budget) |

## D1 — Matriz semilla × laudo

| Afirmación (semilla) | Laudo |
|----------------------|-------|
| Eliminar escrituras redundantes en cada open de `RedbEventAdapter` | **L-OPEN-IDEMPOTENT** |
| Podar código muerto de `eda_sweep.rs` | **L-PODA-SWEEP** |
| Podar unidad rota `sddia-event-sweeper@.service` | **L-BAJA-SWEEPER** |
| Un único invocador productivo periódico en `event-watcher` | **L-ONE-INVOKER** |
| Invocar `sweep_expired` y `maintain` | **L-OPS-PAIR** |
| Backoff fail-soft ante contención lock `redb 2.x` | **L-FAILSOFT-LOCK** |

## D2 — Laudos de estabilización (cerrados)

| ID | Decisión |
|----|----------|
| **L-OPEN-IDEMPOTENT** | En `open`/`open_with_clock`, `ensure_schema` y `seal_manifest` **no** deben emitir transacciones de escritura cuando el esquema/manifest ya están presentes y coherentes. Primera apertura (o migración real) sí puede escribir; reopens calientes del host scoped = lecturas / no-op. |
| **L-OPEN-SURFACE** | Alcance de open = **solo** `RedbEventAdapter` (`ensure_schema` + `seal_manifest`). No reabrir lifetime MAN-38 ni rediseñar `with_productive_port`. |
| **L-PODA-SWEEP** | El módulo `SddIA/sddia-daemon-runtime/src/eda_sweep.rs` (y export/`POLL_SECONDS`/helpers solo-test asociados) es **código muerto operativo** respecto al barrido post-route. Se poda o se reduce a lo mínimo que tests/docs vivos exijan; la ruta productiva de consenso por evento permanece en `eda_bus_topology`. |
| **L-BAJA-SWEEPER** | Retirar la unidad `sddia-event-sweeper@.service` y **dejar de generarla** (`instance_creator` / plantillas systemd / residuos installer y `ecosystem-health`). No reintroducir binario ni script `event-sweeper`. |
| **L-ONE-INVOKER** | El **único** invocador productivo periódico de higiene efímera (`sweep_expired` + `maintain`) es el daemon **`event-watcher`**. Prohibido resucitar un daemon/unidad `event-sweeper` paralelo. |
| **L-OPS-PAIR** | Cada tick de higiene (cadencia propia, distinta del poll de claim) invoca, vía `with_productive_port` / puerto productivo: (1) `sweep_expired(SweepPolicy)` con política canónica 2.1.0; (2) `maintain`. Orden: sweep → maintain en el mismo tick salvo que Dedalo documente split por contención. |
| **L-POLICY** | `SweepPolicy` usa defaults de contrato 2.1.0; `processed_grace_ttl_s` lo fija el caller del watcher (valor concreto = detalle de forja/spec, no reabre el contrato). `has_more: true` → el siguiente tick continúa (no bucle bloqueante infinito en un solo tick). |
| **L-FAILSOFT-LOCK** | Ante `StoreError::Locked` / `Database already open` / `Cannot acquire lock` / síntoma equivalente en el tick de higiene: **no** panic, **no** `System_Fracture_Detected`, **no** DL por lock; log estructurado + **backoff** y reintento en tick posterior (fail-soft). Alineado con MAN-42 (`F-EDA-STORE-LOCK-CONTENTION` suppress) y sin subir defaults de open budget (AUT-67 / **L-NO-BUDGET**). |
| **L-NO-BUDGET** | Prohibido «arreglar» contención inflando `SDDIA_EVENT_STORE_OPEN_BUDGET_MS` / `SDDIA_EVENT_MANAGER_OPEN_BUDGET_MS`. |
| **L-NO-REOPEN-38** | MAN-38 scoped ownership se preserva: open→op→drop por operación; el tick de higiene es otra op scoped, no un `Database` longevo en el watcher. |
| **L-MAINTAIN-SEMANTICS** | Invocar `maintain` es **obligatorio** en el tick. Si el adaptador Redb, bajo `&self`, reporta `supported: true` / `compacted: false` (limitación actual), eso **no** bloquea el laudo del invocador; mejorar compact exclusivo queda fuera salvo que Dedalo lo necesite para un AC explícito. |
| **L-DEPENDS-219** | Prerrequisito de API: contrato `eda.event_manager` **2.1.0** (`sweep_expired`/`maintain`/`Clock`) de AUT-219. Este refactor **no** reabre el trait/schema. |
| **L-NON-GOALS** | Fuera: nuevo daemon sweeper; reabrir AUT-219/MAN-43 topología; lectores tardíos AUT-218; cambiar semántica de `archive_event_after_sweep` post-route; semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos. |
| **L-GIT** | Git solo vía `skill:git-manager` / evidencia nativa PPR. |
| **L-TRACKER** | Provider Linear **AUT-220** (`pbi_ref` vacío en inyección): sin ficheros nuevos bajo `docs/todos/`; KM/TODOs solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| **L-DOC-NORM** | Artefactos de fase con frontmatter `features-documentation-pattern`; un `.md` por acción. |

## D3 — Tajos canónicos (qué, no cómo)

| Tajo | Contenido estabilizado |
|------|------------------------|
| **T1** | Open idempotente: `ensure_schema`/`seal_manifest` sin write txn redundante en reopen. |
| **T2** | Poda `eda_sweep.rs` (módulo muerto) + alineación docs/contrato que aún lo citen como paso vivo. |
| **T3** | Baja unidad/generación/residuos `event-sweeper` (systemd, factory, installer, health). |
| **T4** | Cablear en `event-watcher` tick periódico → `sweep_expired` + `maintain` + backoff fail-soft ante lock. |
| **T-close** | Oráculos `--lib` / `sddia-qa` + `validacion.md` APTO. |

## D4 — Preguntas abiertas → cerradas

| # | Pregunta | Resolución |
|---|----------|------------|
| 1 | ¿Quién invoca higiene 2.1.0? | Solo `event-watcher` (**L-ONE-INVOKER**). |
| 2 | ¿Se repara o se elimina el sweeper? | **Eliminar** unidad/generación; no reparar script ausente (**L-BAJA-SWEEPER**). |
| 3 | ¿`eda_sweep` vs topología? | Poda del módulo daemon; topología intacta (**L-PODA-SWEEP**). |
| 4 | ¿Lock = fractura? | No; fail-soft + suppress (**L-FAILSOFT-LOCK** / MAN-42). |
| 5 | ¿Subir open budget? | No (**L-NO-BUDGET**). |
| 6 | ¿`maintain` debe compactar siempre? | Invocación sí; compact exclusivo no es gate de este laudo (**L-MAINTAIN-SEMANTICS**). |
| 7 | ¿Cuerpo Linear / `pbi_ref`? | Ausente en inyección — no bloquea (**L-TRACKER**); semilla + evidencia de código bastan. |
| 8 | ¿Reabrir contrato 2.1.0? | No (**L-DEPENDS-219**). |

## D5 — Bloqueadores

- Ninguno documental. Riesgo operativo: contención lock si el tick de higiene solapa claim — mitigado por **L-FAILSOFT-LOCK** + MAN-38 scoped, no por presupuesto inflado.
- Dependencia de entrega: APIs 2.1.0 de AUT-219 presentes en el árbol (ya materializadas en adaptador Redb en estabilización).

## D6 — Veredicto

**ok** — Alcance estabilizado. El *qué* queda cerrado: open Redb idempotente; poda `eda_sweep` + baja `event-sweeper`; único invocador `event-watcher` para `sweep_expired`+`maintain` con backoff fail-soft ante lock redb 2.x; sin reabrir MAN-38/AUT-219 ni subir open budgets. Cero preguntas bloqueantes. Handoff a Dedalo/Tekton.
