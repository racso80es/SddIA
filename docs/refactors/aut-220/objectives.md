---


feature_name: aut-220
created: "2026-12-11"
updated: "2026-12-11"
process: refactorization
purpose: Objetivos estabilizados — open Redb idempotente; poda eda_sweep + baja event-sweeper; invocador único event-watcher (sweep_expired + maintain) con backoff fail-soft ante lock redb 2.x
branch_name: refactor/aut-220
persist_ref: docs/refactors/aut-220
tracker_ref: AUT-220
document_id: PBI-CORE-REDB-OPEN-LOCK-AND-WATCHER-SWEEP
status: requisitos-estabilizados
mayeuta_verdict: ok
phase: mayeuta-stabilization
norm_ref: features-documentation-pattern
capability_id: "eda:event-manager"
contract: "eda.event_manager"
contract_version: "2.1.0"
related_refs: ["AUT-218", "AUT-219", "MAN-38", "MAN-42", "eda-redb-07-cutover"]
project_slug: core
execution_id: "56c855e5-9e47-4b9e-b669-f3cab8574109"
---
# Objetivos — aut-220

## Misión

Estabilizar la higiene efímera del bus Redb en productivo: (1) eliminar las **escrituras redundantes** de `ensure_schema`/`seal_manifest` en cada apertura de `RedbEventAdapter`; (2) **podar** el código muerto de `eda_sweep.rs` y la unidad rota `sddia-event-sweeper@.service` (más generación/residuos); (3) cablear un **único invocador** periódico en `event-watcher` que llame a `sweep_expired` y `maintain` (contrato `eda.event_manager` **2.1.0**) con **backoff fail-soft** ante contención de lock `redb 2.x`.

**Por qué:** el host scoped (MAN-38) reabre el adapter en cada op; el open actual fuerza dos write-commits siempre, amplificando I/O y contención. El sweeper systemd apunta a un script inexistente. La higiene 2.1.0 de AUT-219 no tiene invocador productivo; `eda_sweep::sweep_once` está huérfano mientras el barrido post-route vive en `eda_bus_topology`.

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-220** (`pbi_ref` vacío en inyección — no bloquea) |
| Semilla | Open writes + poda `eda_sweep`/sweeper + invocador watcher + fail-soft lock |
| Predecesores | **AUT-219** (ops 2.1.0); **MAN-38** (scoped open); **MAN-42** (firma lock suppress); cutover **eda-redb-07** (baja sweeper parcial) |
| Evidencia open | `redb_event_adapter` `open_with_clock` → `ensure_schema` + `seal_manifest` write txn cada vez |
| Evidencia gap | `event-watcher` sin llamadas a `sweep_expired`/`maintain`; unidad sweeper → script ausente |
| Clarificaciones | `clarify.md` (laudos L-* cerrados; veredicto **ok**) |
| `execution_id` | `cdc77f1f-c039-4568-b027-09c5562e834f` |

## Alcance (tajos T1–T4)

| Tajo | Objetivo |
|------|----------|
| **T1** | Open idempotente: sin write txn redundante de schema/manifest en reopen caliente. |
| **T2** | Poda `SddIA/sddia-daemon-runtime/src/eda_sweep.rs` (módulo muerto / residuos) sin tocar el barrido post-route de `eda_bus_topology`. |
| **T3** | Baja `sddia-event-sweeper@.service` + dejar de generarla (factory/plantillas) + residuos installer/health. |
| **T4** | En `event-watcher`: tick periódico → `sweep_expired(SweepPolicy)` + `maintain` vía puerto productivo; backoff fail-soft ante lock. |
| **T-close** | Oráculos Rust `--lib` / `sddia-qa` + `validacion.md` APTO. |

### Incluido

- `SddIA/infrastructure/adapters/redb_event_adapter` — caminos `open` / `ensure_schema` / `seal_manifest`.
- `SddIA/daemons/event-watcher` — único invocador periódico de higiene.
- Retirada de unidad/generación `event-sweeper` y poda operativa de `eda_sweep.rs`.
- Política fail-soft alineada con MAN-42 (sin fractura/DL por lock; sin subir open budgets).

### Fuera de alcance

- Reabrir contrato AUT-219 / trait 2.1.0 / schema.
- Reabrir lifetime MAN-38 (`with_productive_port`) o presupuesto AUT-67.
- Resucitar daemon/binario `event-sweeper`.
- Lectores tardíos AUT-218 / desacople MAN-43 topología.
- Cambiar semántica de `archive_event_after_sweep` post-route.
- Compact exclusivo Redb bajo `&mut self` como gate (invocar `maintain` sí; ver **L-MAINTAIN-SEMANTICS**).
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Objetivos medibles

| ID | Objetivo | Criterio de cierre |
|----|----------|-------------------|
| **O1** | Open sin writes redundantes | Reopen sobre DB ya inicializada no emite write txn de schema/manifest |
| **O2** | Poda `eda_sweep` | Módulo muerto eliminado o reducido; cero dependencia productiva del watcher |
| **O3** | Baja sweeper | Unidad/generación/residuos `event-sweeper` fuera del camino de arranque |
| **O4** | Invocador único | Solo `event-watcher` llama periódicamente `sweep_expired` + `maintain` en productivo |
| **O5** | Fail-soft lock | Contención en tick → backoff + log; 0 fractura/DL por lock; budgets sin incremento |
| **O6** | Cierre | `validacion.md` APTO; oráculos verdes |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1 (`K-OPEN-IDEMPOTENT`)** | Tras la primera inicialización, `RedbEventAdapter::open` / `open_with_clock` **no** realiza commits de escritura solo para reasegurar tablas o reescribir el mismo manifest. |
|  | **Oráculo:** test `--lib` del adapter que abre dos veces la misma ruta y aserta ausencia de write redundante (o equivalente determinista acordado en `spec.md`). |
| **AC-2 (`K-PODA-SWEEP`)** | `eda_sweep::sweep_once` / módulo muerto no permanece como superficie productiva; el watcher no depende de él. |
|  | **Oráculo:** búsqueda/compilación sin call sites productivos al módulo podado; `--lib` del crate afectado en verde. |
| **AC-3 (`K-BAJA-SWEEPER`)** | No existe unidad/generación activa `sddia-event-sweeper` en factory/plantillas/installer del camino canónico; no se exige script `event-sweeper.sh`. |
|  | **Oráculo:** inspección determinista de factory/plantillas + arranque canónico sin unidad sweeper. |
| **AC-4 (`K-WATCHER-HYGIENE`)** | `event-watcher` invoca periódicamente `sweep_expired` y `maintain` vía puerto productivo (único invocador). |
|  | **Oráculo:** test `--lib` / harness del daemon que cubre el tick de higiene (mock/port). |
| **AC-5 (`K-FAILSOFT-LOCK`)** | Ante contención de lock en el tick: no panic; no `System_Fracture_Detected`; no DL por lock; backoff y continuidad del loop; defaults de open budget sin incremento. |
|  | **Oráculo:** test/lab que inyecta Locked/already-open y verifica fail-soft + continuidad. |
| **AC-6 (`K-LIB-GREEN`)** | Pruebas unitarias Rust `--lib` en verde vía `sddia-qa run-cargo-test` en crates tocados. |
|  | **Oráculo:** exit 0 del comando QA canónico. |

## Invariantes

- Contrato `eda.event_manager` **2.1.0** inalterado (solo consumo).
- MAN-38: open→op→drop por operación; sin `Database` longevo en el watcher.
- MAN-42: contención = ruido operativo suppressible, no fractura.
- Un solo invocador de higiene periódica: `event-watcher`.
- Barrido post-route (`eda_bus_topology`) no se sustituye por el tick de higiene TTL.
- Git solo vía `skill:git-manager`.

## Dependencias

- **AUT-219** — APIs `sweep_expired` / `maintain` / `Clock` (2.1.0).
- **MAN-38** — scoped productive port (precondición, no reabrir).
- **MAN-42** / AUT-67 — política lock + budgets (compatibilidad).
- Cutover **eda-redb-07** — baja histórica del sweeper (completar residuos).
- Clarificaciones canónicas: `clarify.md` (laudos L-*).

## Ley aplicada

- Norma `features-documentation-pattern` — un `.md` por fase con frontmatter YAML mínimo.
- Proceso `refactorization`; Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
