---
feature_name: aut-198-dlt-ci-smoke-and-audit-observability
created: "2026-12-08"
purpose: Estabilización de requisitos — fail-closed smoke/physical IOTA + regla audit sello DLT en PullRequest_Merged (AUT-198)
process: feature
branch_name: feat/aut-198-dlt-ci-smoke-and-audit-observability
persist_ref: docs/features/aut-198-dlt-ci-smoke-and-audit-observability
document_id: PBI-CORE-DLT-CI-SMOKE-AND-AUDIT-OBSERVABILITY
tracker_ref: AUT-198
related:
  - AUT-197
  - e1-iota-ci
execution_id: "dab93da7-a60d-41cb-a89e-9c658cfb2c9a"
phase: mayeuta-stabilization
agents: mayeuta
---

# Clarificación — aut-198-dlt-ci-smoke-and-audit-observability

Semilla `PBI-CORE-DLT-CI-SMOKE-AND-AUDIT-OBSERVABILITY` (type: `kaizen`, value_class: `BLINDAJE`, effort_est: `S`). Este artefacto fija laudos de requisitos; no es blueprint de implementación.

## D0 — Problema

El defecto corregido en **AUT-197** (ruta productiva de anclaje) puede seguir en verde en CI y en observabilidad del bus porque tres superficies tragan o omiten el sello DLT:

1. **`run-iota-ci-smoke` simulado** — si el router responde `success: false`, el modo lab lo acepta como `Ok` y el job CI termina 0 aunque el pipeline falle.
2. **Asserts del smoke** — solo exige `delivery_status[cumulo.iota-immutable-publisher] == success`; el `transaction_digest` se valida solo en `--require-physical`; no hay consulta de sello vía `EventManagerPort::get_dlt_seal`.
3. **Job `eda-iota-physical`** — sin `IOTA_WALLET_SECRET` hace `exit 0` (falso verde).
4. **`event-bus-audit`** — cubre `iota-relay-unreachable` / sinks no-ECST; **no** hay regla determinista sobre `PullRequest_Merged` sin sello DLT.

Estado verificado del código (2026-12-08):

- `SddIA/tools/sddia-qa/src/iota_ci_smoke.rs` — `route_event`: con `simulate_lab` y `body.success == false` → `return Ok(body)` (traga el fallo del router).
- Mismo archivo, post-route: chequeo único de `IOTA_SUBSCRIBER` (`cumulo.iota-immutable-publisher`); rama `require_physical` valida digest no vacío y no `lab-sim-*`; modo `simulate` **no** exige digest ni `get_dlt_seal`.
- `.github/workflows/sddia-index-qa.yml` — job `eda-iota-physical`: si `IOTA_WALLET_SECRET` vacío → mensaje + `exit 0`; job `eda-iota-smoke-simulate` invoca `run-iota-ci-smoke --simulate --json`.
- `SddIA/tools/event-bus-audit/src/main.rs` — test `github_bridge_dump_is_non_ecst_sink_not_structural` con `iota-relay-unreachable`; emisión Kaizen por circuit/stale/DLQ; **ausente** regla `get_dlt_seal` sobre `PullRequest_Merged`.
- `SddIA/sddia-core/src/ports/event_manager/port.rs` — `get_dlt_seal` / `seal_dlt` ya existen en el trait (adapters pueden implementarlos).

## D1 — Laudos

| Ref | Pregunta | Laudo |
|-----|----------|-------|
| **L-SMOKE-FAILCLOSED** | ¿Qué hace el smoke en `--simulate` si el router falla? | Fail-closed: `success: false` del event-watcher **siempre** es error del smoke (exit ≠ 0 / `success: false` en JSON), también en lab simulado. Se elimina el bypass `if simulate_lab { return Ok(body) }`. Otros suscriptores que fallen en lab **no** legitiman tragar el fallo global del router; si se necesita tolerancia parcial, debe ser explícita y **posterior** a asserts IOTA/sello, nunca convirtiendo `success:false` en Ok. |
| **L-SMOKE-DIGEST-SEAL** | ¿Qué exige el modo simulado además del delivery IOTA? | Tras `cumulo.iota-immutable-publisher == success`: (1) `transaction_digest` no vacío y con prefijo `lab-sim-`; (2) sello DLT presente vía `EventManagerPort::get_dlt_seal` para el `event_id` del fixture (resultado Ok con sello no vacío / contrato del port). Modo `--require-physical` conserva digest real (no `lab-sim-*`) y también exige `get_dlt_seal` con sello coherente al digest físico. |
| **L-PHYSICAL-CI** | ¿Cómo evita falso verde `eda-iota-physical`? | Sin secreto usable: el job debe terminar como **skipped explícito** (conclusion `skipped` de GitHub Actions o step/job con salida canónica `skipped: true` / `conclusion=skipped` documentada), **nunca** `success` por `exit 0` silencioso. Con `IOTA_WALLET_SECRET` presente (o en push a rama protegida `main` cuando el secreto esté disponible en el entorno): fail-closed — fallo del smoke físico = fallo del job. Forks: se mantiene el `if` de same-repo; ausencia de secreto en same-repo → skipped, no verde. |
| **L-AUDIT-SEAL** | ¿Qué regla añade `event-bus-audit`? | Regla determinista: para eventos `PullRequest_Merged` **posteriores al cutoff**, tras **ventana de gracia**, si `get_dlt_seal(event_id)` indica ausencia de sello → anomalía tipada (p. ej. `pr_merged_missing_dlt_seal`) y, con `emit_kaizen_alert`, emisión de `Kaizen_Alert_Required` (mismo canal existente `write_pending_kaizen`). No reabre merges históricos ni hace backfill. |
| **L-CUTOFF** | ¿Qué merges quedan fuera de alerta? | Cutoff **posterior a AUT-197**: merges asociados a PRs **#503..#522 inclusive quedan fuera** (0 alertas). La regla solo actúa sobre merges con evidencia temporal/identificadora **estrictamente posterior** a ese rango (p. ej. `merged_at` / número de PR > 522, o marca canónica documentada en código/test). Vacunas `memory_mock` fijan el cutoff. |
| **L-GRACE** | ¿Ventana de gracia? | Default **1 hora** desde `timestamp` (o `payload.merged_at` si existe y es parseable) del `PullRequest_Merged`. Configurable por input JSON del audit (p. ej. `dlt_seal_grace_hours`, default 1, mínimo 1 minuto en tests). Antes de la gracia: sin anomalía ni Kaizen por esta regla. |
| **L-ORACLE** | ¿Oráculo? | Vacunas `--lib` vía `sddia-qa run-cargo-test` (crates `sddia-qa` / `event-bus-audit` según superficie), incluyendo `memory_mock` con cutoff; paridad `KA-TOR-01` limpia; diff `origin/main...HEAD` con **0** rutas `.SddIA/`. |
| **L-SCOPE-OUT** | ¿Fuera? | Backfill histórico de sellos; cambios en `DltAnchorPort`; cambios en `route_domain_core` (propiedad de AUT-197); reabrir PRs #503..#522; ampliar alcance a otros `event_type` distintos de `PullRequest_Merged` en esta ola. |

## D2 — Criterios observables

| ID | Criterio |
|----|----------|
| AC-1 | `iota_ci_smoke` en `--simulate`: no traga `success:false`; exige digest `lab-sim-*` no vacío + sello DLT vía `EventManagerPort::get_dlt_seal`. |
| AC-2 | `eda-iota-physical`: sin secreto → skipped explícito (no success); con secreto (o main protegida con secreto) → fail-closed del smoke físico. |
| AC-3 | `event-bus-audit`: regla `get_dlt_seal` + `Kaizen_Alert_Required` en `PullRequest_Merged` sin sello tras gracia; cutoff excluye #503..#522 (post AUT-197). |

## D3 — Fuera de alcance

- Backfill histórico de sellos DLT.
- `DltAnchorPort` (API / adapters de anclaje).
- `route_domain_core` y remediación propia de AUT-197.
- Nuevos jobs CI fuera de `eda-iota-smoke-simulate` / `eda-iota-physical` salvo lo mínimo para skipped explícito.

## D4 — Dependencias

- **AUT-197** — related (anclaje productivo ya corregido; este PBI cierra observabilidad/CI fail-closed).
- **e1-iota-ci** — origen del smoke y jobs IOTA en `sddia-index-qa`.
- Puerto locked: `EventManagerPort::get_dlt_seal` / `GetDltSealRequest`.

## D5 — Evidencia verificada (Estabilización)

| Hecho | Evidencia |
|-------|-----------|
| Simulate traga `success:false` | `iota_ci_smoke.rs` `route_event`: rama `if simulate_lab { return Ok(body); }` |
| Digest solo en físico | `iota_ci_smoke.rs` bloque `if require_physical` sobre `transaction_digest` |
| Sin `get_dlt_seal` en smoke | Ausencia de llamada en `iota_ci_smoke.rs` |
| Physical exit 0 sin secreto | `sddia-index-qa.yml` job `eda-iota-physical` `exit 0` |
| Audit sin regla PR merged/sello | `event-bus-audit` main + tests: `iota-relay-unreachable` / Kaizen circuit; sin `get_dlt_seal` en flujo audit |
| Port sello disponible | `port.rs` métodos `get_dlt_seal` / `seal_dlt` |
