---
feature_name: aut-197-dlt-router-valid-anchor-fail-closed
created: "2026-12-07"
process: bug-fix
phase: design
branch_name: fix/aut-197-dlt-router-valid-anchor-fail-closed
persist_ref: docs/fixes/aut-197-dlt-router-valid-anchor-fail-closed
document_id: PBI-CORE-DLT-ROUTER-VALID-ANCHOR-FAIL-CLOSED
tracker_ref: AUT-197
related:
  - AUT-151
  - MAN-59
execution_id: "b47e9759-db8d-44b5-bd6b-b8c3256de243"
priority: high
effort_est: S
value_class: FRICCION
baseline_main: a8262851
---

# Spec — AUT-197 DLT router: ancla válida fail-closed

## Misión

Cerrar el no-op silencioso del anclaje IOTA en el bus canónico: `cumulo.iota-immutable-publisher` sobre `PullRequest_Merged` (y pares de interés público) **no** puede acusar `success` sin digest real ni sello `EventManagerPort::seal_dlt`.

## Diagnóstico (causa raíz)

Contraste verificado sobre el árbol de trabajo (líneas actuales) alineado con el forense PBI @ `main` `a8262851` y el ECST de `sddia-eda-catalog`.

| Pieza | Hecho |
|-------|--------|
| Siembra ECST | `stamp_published_event` inserta cada `subscriber_id` → `"pending"` (`sddia-eda-catalog/src/lib.rs` L175–178), incluida `cumulo.iota-immutable-publisher`. |
| Predicado ancla | `is_valid_iota_anchor` (`route_domain_core.rs` L620–636) cae a `ds.contains_key("cumulo.iota-immutable-publisher") \|\| ds.contains_key("cumulo")` → `true` ante mera presencia de clave (aunque el valor sea `"pending"` / `"failed"` / sin digest). |
| Pre-sellado | `route_domain_batch` calcula `needs_anchor` y lo apaga si `is_valid_iota_anchor` (L4665–4669) → **no** llama `apply_batch_iota_preseal`. |
| Despacho batch | Con `batch_mode_iota` + ancla «válida»: `(true, "batched-preanchored", 0, d)` donde `d` puede ser `None` (L2055–2064). |
| Success sin sello | Si `ok` y `digest` filtrado es `None`, escribe `cumulo = "success"` (L2111–2113) y retorna `success` **sin** `persist_external_dlt_seal` / `seal_dlt`. |
| Merkle sin digest | `merkle_anchored: true` sin `transaction_digest` también retorna `true` hoy (L621–625) — viola AC-1. |

Cadena causal:

```text
PullRequest_Merged ECST
  → delivery_state[cumulo.iota-immutable-publisher] = "pending"
  → is_valid_iota_anchor == true   // contains_key
  → needs_anchor = false           // sin preseal Merkle
  → batch_mode: batched-preanchored + digest=None
  → cumulo = "success" / exit 0
  → 0 persist_external_dlt_seal / 0 dlt_seal:
```

Impacto: anclaje nulo desde siembra `pending` (`edbfd634`); silencio total (sin nack/DL/fracture); rompe el Laudo 1 (punto único de anclaje vía `PullRequest_Merged` / `System_Immunity_Certified`). Forense `DLT-IOTA-SILENT-FAIL` (2026-12-07): entregas IOTA de MAN-59/AUT-167/168/178 en `ack` con `0` claves `dlt_seal:`.

## Directrices (D1–D4)

| ID | Decisión |
|----|----------|
| **D1** | `is_valid_iota_anchor` = **solo** digest válido (`trim` no vacío y `!= "batched-digest"`), o `merkle_anchored == true` **con** ese digest. Nunca `contains_key` de `cumulo*` ni `true` ante `pending`/`failed`/ausencia. |
| **D2** | Camino `batched-preanchored` sin digest real → **fail-closed**: status `failed`, `error_trace` trazable (`batch-anchor-failed:…` / causa dedicada), `emit_dlt_batch_fracture`; **jamás** `success` ni `cumulo="success"` sin digest. Extirpar el else L2111–2113 para interés público / batch. |
| **D3** | Persistencia y lectura de sellos **exclusivamente** vía `EventManagerPort` (`seal_dlt` / `get_dlt_seal`) a través de `persist_external_dlt_seal` → `eda_port::seal_dlt`. Cero escrituras directas FS/redb de `dlt_seal:`. |
| **D4** | Vacunas `--lib` vía `sddia-qa run-cargo-test` (prohibido `--test` / bash crudo en MCP). Oráculos: KA-TOR-01 + `0` rutas `.SddIA/` en `origin/main...HEAD`. |

## Solución

### L1 — Predicado ancla estricta (AC-1)

Reescribir `is_valid_iota_anchor`:

```text
digest_ok := transaction_digest trim no vacío && != "batched-digest"
if merkle_anchored == true:
    return digest_ok
return digest_ok
// sin fallback contains_key
```

Efecto en `route_domain_batch`: ECST `pending` ⇒ `is_valid_iota_anchor=false` ⇒ `needs_anchor` permanece ⇒ `apply_batch_iota_preseal` corre.

### L2 — Fail-closed `batched-preanchored` sin digest (AC-2)

En el despacho `iota-immutable-publisher` con `batch_mode_iota`:

```text
if is_valid_iota_anchor(ds):
    d := digest válido extraído  // garantizado por D1
    (true, "batched-preanchored", 0, Some(d))
else:
    (false, batch_anchor_error_trace(event), 1, None)
```

Tras `ok`:

```text
digest := digest.filter(digest_is_valid)
if digest.is_none():
    // incluye legado/regresión batched-preanchored sin digest
    emit_dlt_batch_fracture(repo, causa)  // no transient
    return (sid, "failed", Some(causa), 1)
// con digest + external_public_interest:
apply_digest_to_delivery_state + persist_external_dlt_seal
// PROHIBIDO: else { ds.insert("cumulo", "success") } sin digest
```

Higiene preseal: si la cápsula responde `success` sin digest válido, **no** stamp `merkle_anchored`/`cumulo=success`; tratar como fallo de pre-sellado (`stamp_batch_anchor_error` + `emit_dlt_batch_fracture`), igual que `!success`.

### L3 — Sellos solo por puerto (AC-3)

- Mantener `persist_external_dlt_seal` → `eda_port::seal_dlt` (`dlt_telemetry_anchor.rs` L57–65).
- Vacuna: anclaje con digest recuperable vía `eda_port::get_dlt_seal` bajo adaptador `memory_mock` (sin asumir FS/redb).
- No tocar adapters salvo necesidad de test harness ya existente; no abrir DI `DltAnchorPort` (fuera de alcance).

### L4 — Vacunas e higiene (cierre)

| ID | Caso | Expectativa |
|----|------|-------------|
| T1 | `delivery_state` con clave cumulo=`pending` / `failed` / sin digest | `is_valid_iota_anchor=false` |
| T2 | digest válido; `merkle_anchored`+digest; `batched-digest` / vacío | true / true / false |
| T3 | ECST `pending` en lote → `needs_anchor=true` (preseal entra) | no skip silencioso |
| T4 | `batch_mode` + ancla inválida / preanchored sin digest | `failed` + fractura (no transient) |
| T5 | digest real + interés público | `persist_external_dlt_seal` OK; `get_dlt_seal` recupera en `memory_mock` |
| T6 | `SDDIA_LAB_SIMULATE_IOTA=1` | digest `lab-sim-*`, sello/estado coherente (compat `eda-iota-smoke-simulate`) |
| T7 | tests existentes de fracture transient / reanchor | sin regresión |

Oráculo de ejecución (fase Tekton/Argos; no inventar aquí):

- `sddia-qa run-cargo-test -- -p execute-process --lib` filtros `iota_anchor` / `dlt` / `batched` / `is_valid_iota` → 0 fallos.
- KA-TOR-01: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
- `0` rutas `.SddIA/` en diff `origin/main...HEAD`.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | `is_valid_iota_anchor` solo con digest válido o merkle+digest; nunca pending/failed/sin digest. | T1–T3 |
| **AC-2** | `batched-preanchored` sin digest → `failed` + `emit_dlt_batch_fracture`; jamás `success`. | T4 |
| **AC-3** | Sellos solo `seal_dlt`/`get_dlt_seal` vía puerto. | T5–T6 |
| **AC-4** | Vacunas `--lib` + KA-TOR-01 + DA-2 (0 `.SddIA/` en diff). | comando filtrado + evidencia verificación |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/route_domain_core.rs` | L1 predicado; L2 fail-closed despacho + higiene preseal; tests T1–T7. |
| `SddIA/engine/execute-process/src/engine/dlt_telemetry_anchor.rs` | Sin cambio semántico de escritura (solo reutilizar `digest_is_valid` / `persist_external_dlt_seal`). |
| `SddIA/engine/execute-process/src/engine/eda_port.rs` | Lectura `seal_dlt`/`get_dlt_seal` existentes en vacunas. |
| `SddIA/sddia-eda-catalog/src/lib.rs` | **Sin cambio** (siembra `pending` es el estímulo correcto). |
| `SddIA/sddia-core/src/ports/event_manager/{port,memory_mock}.rs` | **Sin cambio de contrato**; harness de T5. |

## Fuera de alcance

- Backfill histórico merges `#503`..`#522` (Laudo 2).
- `SddIA/sddia-daemon-runtime/src/github_bridge.rs` / retirada ancla legada (PBI-DLT-5B).
- Migración DI a `DltAnchorPort` (PBI-DLT-3+).
- Blindaje CI / alertas `event-bus-audit` (PBI-DLT-2).
- Semillas en `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`).
- Reescritura íntegra de `_agent_handoff.md`.

## Riesgos / no-regresión

- Tras D1, eventos con solo clave cumulo dejarán de skipear preseal → más invocaciones de cápsula/lote hasta digest real (comportamiento deseado; vigilar umbral/transient).
- `emit_dlt_batch_fracture` sigue suprimiendo transients (ENETUNREACH / gas version / object lock); AC-2 no debe clasificar «sin digest» como transient.
- Tests que asumen `is_valid_iota_anchor` true por presencia de clave deben actualizarse.
- Telemetría local (`local-…` digest) y `skipped-*` intactos.

## Dependencias

- AUT-151 — contexto dedupe / cese ancla en origen github-bridge.
- MAN-59 — corpus forense de entregas `ack` sin `dlt_seal:`.
- Feature `kaizen-aduana-dlt-relay-supervisado` — causa real + fracture en preseal (complementario; este fix cierra el falso positivo de ancla).

## Evidencia locked

`is_valid_iota_anchor` L620–636; `emit_dlt_batch_fracture` L774; `apply_batch_iota_preseal` L1124; despacho IOTA L2016+; `batched-preanchored` L2064; `persist_external_dlt_seal` L2106 / `dlt_telemetry_anchor.rs` L57–65; `cumulo="success"` sin digest L2111–2113; `needs_anchor` L4655–4670; catalog `pending` L175–178; `EventManagerPort::seal_dlt`/`get_dlt_seal` port.rs L94/L100; baseline PBI `a8262851`; document_id `PBI-CORE-DLT-ROUTER-VALID-ANCHOR-FAIL-CLOSED`.
