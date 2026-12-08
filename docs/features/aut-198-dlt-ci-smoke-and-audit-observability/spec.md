---
feature_name: aut-198-dlt-ci-smoke-and-audit-observability
created: "2026-12-08"
process: feature
purpose: Blueprint mecanizable — fail-closed smoke/physical IOTA + regla audit sello DLT en PullRequest_Merged (AUT-198)
base: main
scope: iota_ci_smoke fail-closed + eda-iota-physical skipped + event-bus-audit get_dlt_seal
branch_name: feat/aut-198-dlt-ci-smoke-and-audit-observability
persist_ref: docs/features/aut-198-dlt-ci-smoke-and-audit-observability
tracker_ref: AUT-198
document_id: PBI-CORE-DLT-CI-SMOKE-AND-AUDIT-OBSERVABILITY
related:
  - AUT-197
  - e1-iota-ci
execution_id: "dab93da7-a60d-41cb-a89e-9c658cfb2c9a"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-198-dlt-ci-smoke-and-audit-observability (`AUT-198`)

Laudos bloqueados: `L-SMOKE-FAILCLOSED`…`L-SCOPE-OUT` (`clarify.md`). Esta spec fija wire, contratos observables y oráculos; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Simulate traga `success:false` | `SddIA/tools/sddia-qa/src/iota_ci_smoke.rs` — `route_event`: `if body.success == false { if simulate_lab { return Ok(body); } … }` |
| Digest solo en físico | Mismo archivo, post-route: `if require_physical { … transaction_digest … }`; modo simulate no exige digest |
| Sin `get_dlt_seal` en smoke | Ausencia de llamada en `iota_ci_smoke.rs` |
| Physical `exit 0` sin secreto | `.github/workflows/sddia-index-qa.yml` job `eda-iota-physical`: `if [ -z "${IOTA_WALLET_SECRET}" ]; then …; exit 0; fi` |
| Simulate job | Mismo workflow: `eda-iota-smoke-simulate` → `sddia-qa run-iota-ci-smoke --simulate --json` |
| Audit sin regla PR/sello | `SddIA/tools/event-bus-audit/src/main.rs` — Kaizen por circuit/stale/DLQ; test `github_bridge_dump_is_non_ecst_sink_not_structural` (`iota-relay-unreachable`); **sin** `get_dlt_seal` |
| Port sello | `EventManagerPort::get_dlt_seal` / `seal_dlt`; `GetDltSealRequest { event_id }`; `GetDltSealResult { event_id, tx_hash, digest, scope }` (`contract.rs`); `InMemoryEventManagerMock` implementa ambos |
| Fixture smoke | `docs/features/e1-iota-ci/_smoke-iota-ci-merged.json` — `PullRequest_Merged` sin `pr_url`/`pr_number` (OK para smoke; cutoff aplica al audit sobre eventos reales) |

## 1. Smoke IOTA fail-closed (`AC-1` / `L-SMOKE-FAILCLOSED` / `L-SMOKE-DIGEST-SEAL`)

### 1.1 `route_event` — eliminar bypass lab

En `iota_ci_smoke.rs`::`route_event`:

- **Eliminar** la rama `if simulate_lab { return Ok(body); }` ante `success == false`.
- Ante `success == false` (simulado o no): `Err(…)` con `error` + `delivery_status` (mismo shape que el camino no-lab actual).
- `simulate_lab` sigue inyectando `SDDIA_LAB_SIMULATE_IOTA` / outbound mocks al spawn del watcher; **no** legitima tragar fallo global del router.

### 1.2 Asserts post-route (simulate + físico)

Tras `cumulo.iota-immutable-publisher == success` (ya existente):

| Modo | `transaction_digest` | Sello DLT |
|------|----------------------|-----------|
| `--simulate` | No vacío **y** prefijo `lab-sim-` | Obligatorio vía port |
| `--require-physical` | No vacío **y** **no** prefijo `lab-sim-` (contrato actual) | Obligatorio vía port |
| default (sin flags) | Sin exigencia nueva de digest (fuera de AC-1) | Fuera de alcance de esta ola si no se usa en CI |

Consulta sello (ambos modos AC):

```text
sddia_event_manager_host::with_productive_port(repo, "iota_smoke_get_dlt_seal", |port| {
  port.get_dlt_seal(GetDltSealRequest { event_id })
})
```

Éxito del assert:

- `Result::Ok(GetDltSealResult)`
- `digest` no vacío (trim)
- En simulate: `digest` coherente con el digest de ruta **o** al menos no vacío y, si el publisher escribe el mismo digest, igualdad digest ruta ↔ seal (preferencia: igualdad si ambos presentes)
- En físico: `digest` del seal no vacío y no `lab-sim-*`; preferencia igualdad con `transaction_digest` de ruta
- `tx_hash` no vacío (trim) — si el adapter productivo deja `tx_hash` vacío hoy en lab, documentar en Ola 0 y exigir al menos `digest`; blueprint prefiere ambos no vacíos

`NotFound` / `InvalidRequest` / error de host → fallo del smoke (`success: false`, exit 1).

Incluir en el JSON de éxito del smoke (campos aditivos):

- `dlt_seal: { event_id, tx_hash, digest, scope }` (o subset)

### 1.3 Flujo

```mermaid
flowchart TD
  A[run-iota-ci-smoke] --> B[publish fixture PullRequest_Merged]
  B --> C[event-watcher route]
  C --> D{router success?}
  D -->|false| E[Err fail-closed\ntambién en --simulate]
  D -->|true| F{IOTA subscriber success?}
  F -->|no| E
  F -->|sí| G{modo}
  G -->|simulate| H[digest lab-sim-* no vacío]
  G -->|physical| I[digest real no lab-sim-*]
  H --> J[get_dlt_seal event_id]
  I --> J
  J -->|ausente/vacío| E
  J -->|ok| K[JSON success + cleanup]
```

## 2. Job físico CI (`AC-2` / `L-PHYSICAL-CI`)

Archivo: `.github/workflows/sddia-index-qa.yml` — job `eda-iota-physical`.

### 2.1 Preferencia de diseño — skipped nativo GHA

Mover la condición de secreto al **`if` del job** (además del filtro same-repo ya existente):

```yaml
eda-iota-physical:
  needs: native-build
  if: >-
    needs.native-build.result == 'success' &&
    (github.event_name == 'pull_request' || github.ref == 'refs/heads/main') &&
    (github.event_name != 'pull_request' ||
     github.event.pull_request.head.repo.full_name == github.repository) &&
    secrets.IOTA_WALLET_SECRET != ''
```

Efectos:

| Condición | Conclusion job |
|-----------|----------------|
| Secreto ausente / vacío | **`skipped`** (GHA no encola el job) — **nunca** `success` por `exit 0` |
| Secreto presente + same-repo / main | Job corre; smoke `--require-physical` **fail-closed** (exit ≠ 0 → job failed) |
| Fork PR | Ya excluido por `full_name` — skipped |

Eliminar el bloque bash `if [ -z "${IOTA_WALLET_SECRET}" ]; then … exit 0; fi`.

### 2.2 Fallback permitido

Si la política del repo prefiere no poner `secrets.*` en `if` de job: step dedicado que falle con mensaje canónico **o** use API de conclusion `skipped` documentada; **prohibido** `exit 0` como omisión. El contrato observable sigue siendo: ausencia de secreto ≠ verde.

### 2.3 Sin cambio de alcance de jobs

No añadir jobs nuevos. `eda-iota-smoke-simulate` permanece; tras AC-1 pasa a fallar si el router/sello fallan en lab.

## 3. Regla audit sello DLT (`AC-3` / `L-AUDIT-SEAL` / `L-CUTOFF` / `L-GRACE`)

Archivo: `SddIA/tools/event-bus-audit/src/main.rs` (+ tests en el mismo módulo).

### 3.1 Inputs nuevos (JSON stdin)

| Campo | Tipo | Default | Notas |
|-------|------|---------|-------|
| `dlt_seal_grace_hours` | number | `1` | Via `num_input`; en tests permitir fracción vía helper interno con **mínimo 1 minuto** (`L-GRACE`) — p. ej. `dlt_seal_grace_minutes` opcional que, si presente, tiene precedencia y `max(1, …)` |
| `dlt_seal_pr_cutoff_inclusive` | number | `522` | PRs `<= cutoff` fuera; regla solo si `pr_number > cutoff` |
| `dlt_seal_pr_cutoff_floor_inclusive` | number | `503` | Documental/tests: rango histórico AUT-197 `#503..=#522` excluido; la comparación operativa mínima es `pr_number > 522` |
| `emit_kaizen_alert` | bool | existente | También gobierna esta regla |

### 3.2 Extracción de identidad PR

Para filas `event_type == "PullRequest_Merged"` (censo store / domain_rows):

1. `payload.pr_number` / `pr_number` si número parseable.
2. Else regex sobre `payload.pr_url` (o `pr_url`): `/pull/(\d+)` (GitHub).
3. Sin número → **no** emitir anomalía de esta regla (`skipped_no_pr_number` interno; 0 Kaizen por cutoff indeterminado).

**No** mutar clase ECST `pull-request-merged.md` en esta ola (campos opcionales de facto en payload bastan).

### 3.3 Reloj de gracia

`t0` = `payload.merged_at` si parseable (`parse_timestamp`); else `ecst.timestamp`. Edad = `now - t0`. Si edad `< grace` → sin anomalía.

### 3.4 Consulta sello

Dentro del contexto productivo ya abierto (`audit_state_from_store` / `with_productive_port`):

```text
match port.get_dlt_seal(GetDltSealRequest { event_id }) {
  Ok(seal) if !seal.digest.trim().is_empty() => OK,
  Ok(_) | Err(NotFound) | Err(_) => anomalía
}
```

Anomalía canónica:

```text
Anomaly {
  kind: "pr_merged_missing_dlt_seal",
  path: event_id,
  detail: "pr_number=N; age=…; grace=…; seal=absent|empty"
}
```

### 3.5 Kaizen

- Incluir `pr_merged_missing_dlt_seal` en el predicado accionable (`needs_kaizen` **o** emisión dedicada en el mismo camino `write_pending_kaizen`).
- `implicated_files` / implicated: incluir `event_id` y `pr_number` en detail.
- `alert_kind` existente `event-bus-audit`; justification debe mencionar `pr_merged_missing_dlt_seal`.
- Semillas en `docs/todos/`: **solo** vía `agent:cumulo` / evento `Kaizen_Alert_Required` (esta herramienta ya emite el evento; Tekton/Argos no escriben TODOs).

### 3.6 Cutoff — matriz

| `pr_number` | Tras gracia | Sello | Resultado |
|-------------|-------------|-------|-----------|
| 503..522 incl. | cualquiera | cualquiera | **0** anomalía / **0** Kaizen por esta regla |
| > 522 | no | — | sin anomalía (gracia) |
| > 522 | sí | ausente/vacío | `pr_merged_missing_dlt_seal` + Kaizen si `emit_kaizen_alert` |
| > 522 | sí | presente | OK |
| desconocido | — | — | sin anomalía de esta regla |

Constante de test recomendada: `AUT197_PR_CUTOFF_INCLUSIVE: u64 = 522`.

## 4. Oráculos mecánicos (`L-ORACLE`)

Vacunas `--lib` vía `sddia-qa run-cargo-test` (**sin** bash crudo de cargo en MCP).

| ID | Superficie | Caso | Expectativa |
|----|------------|------|-------------|
| AC-1a | `sddia-qa` / helper puro extraído de asserts digest+seal | simulate: digest vacío / no `lab-sim-` → Err | fail-closed |
| AC-1b | helper / mock port | `get_dlt_seal` NotFound → Err | fail-closed |
| AC-1c | `route_event` o wrapper testable | body `success:false` + `simulate_lab` → Err (no Ok) | elimina bypass |
| AC-2 | documental + review workflow | job `if` con `secrets.IOTA_WALLET_SECRET != ''`; **0** `exit 0` de omisión | skipped ≠ success |
| AC-3a | `event-bus-audit` + `memory_mock` / port test | PR 523+, edad > gracia, sin seal → `pr_merged_missing_dlt_seal` | detección |
| AC-3b | idem | PR 503..522 sin seal → 0 anomalía de esta kind | cutoff |
| AC-3c | idem | PR 523+, edad < gracia, sin seal → 0 anomalía | gracia |
| AC-3d | idem + `emit_kaizen` | anomalía post-cutoff → `Kaizen_Alert_Required` en store | canal existente |
| M1 | suite | `--lib` sddia-qa + event-bus-audit verdes | métrica |
| M2 | `KA-TOR-01` | `binary_count == crate_count`, stale/missing 0 | paridad |
| M3 | diff | `origin/main...HEAD` **0** rutas `.SddIA/` | higiene |

Captura en rojo Ola 0: `docs/features/aut-198-dlt-ci-smoke-and-audit-observability/oracle-red.log` (Tekton).

## 5. Archivos locked (touch list)

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/iota_ci_smoke.rs` | Fail-closed simulate; asserts digest `lab-sim-*`; `get_dlt_seal`; JSON aditivo; vacunas si caben en crate |
| `.github/workflows/sddia-index-qa.yml` | `eda-iota-physical` skipped nativo; quitar `exit 0` sin secreto |
| `SddIA/tools/event-bus-audit/src/main.rs` | Regla `pr_merged_missing_dlt_seal` + inputs gracia/cutoff + tests `memory_mock`/port |
| `SddIA/sddia-core/src/ports/event_manager/port.rs` | **Solo lectura** — usar `get_dlt_seal` existente; no cambiar trait salvo bug de compilación de tests |

**Prohibido:** backfill histórico; tocar `DltAnchorPort`; mutar `route_domain_core` (AUT-197); ampliar a otros `event_type`; escribir `docs/todos/` desde Tekton/Argos; rutas `.SddIA/` en el PR.

## 6. Documentación de fase

Ya materializados: `objectives.md`, `clarify.md`. Esta `spec.md` + `plan.md` completan Diseño de Blueprint. Sin `*.json` paralelos de fase bajo `persist_ref`. **No** reescribir `_agent_handoff.md`.

## 7. Fuera de alcance (reafirmado)

- Backfill histórico de sellos DLT.
- `DltAnchorPort` (API / adapters de anclaje).
- `route_domain_core` y remediación propia de AUT-197.
- Reabrir PRs #503..#522.
- Otros `event_type` distintos de `PullRequest_Merged`.
- Reabrir laudos Mayeuta `L-SMOKE-FAILCLOSED`…`L-SCOPE-OUT`.
