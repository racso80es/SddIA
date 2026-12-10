---
feature_name: aut-216-accept-pr-event-json-root-leak
created: "2026-12-10"
process: bug-fix
phase: design
branch_name: fix/aut-216-accept-pr-event-json-root-leak
persist_ref: docs/fixes/aut-216-accept-pr-event-json-root-leak
document_id: PBI-CORE-ACCEPT-PR-EVENT-JSON-ROOT-LEAK
tracker_ref: AUT-216
related:
  - AUT-204
  - AUT-197
  - AUT-114
execution_id: "6dd076e5-579b-4cda-bc81-4c9a45bc1f42"
refinement_execution_id: "4adb528e-0ef4-4a6e-b52b-701e7855ad75"
refined_by: mayeuta
priority: medium
effort_est: S
value_class: HIGIENE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
---

# Spec — AUT-216 accept-pr event JSON root leak

## Misión

Cuando el bus EDA opera en modo `EventManagerPort` (`bus.pending == ""`), el pre-sellado Merkle IOTA de `PullRequest_Merged` (y pares de interés público) **nunca** materializa `<repo_root>/<event_uuid>.json`. La atestación vive en el puerto/store y bajo `.SddIA/proofs/`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — `tracker_ref: AUT-216`, `document_id: PBI-CORE-ACCEPT-PR-EVENT-JSON-ROOT-LEAK` |
| Semilla orquestador (síntoma / repro / AC-1..AC-3 + anclas) | OK |
| Código vivo | OK — `eda_bus_topology`, `route_domain_core` (batch + preseal + merge), `accept_pr` emit-merged, `cumulo.paths.json` `eda_bus`, subscriptions `PullRequest_Merged` |
| Issue Linear AUT-216 | No re-fetch — diseño anclado a semilla refinada Mayeuta |
| `plan.md` | **No emitido** — fix de motor existente; sin blueprint de proceso nuevo |

## Diagnóstico (causa raíz)

### Cadena causal

| Pieza | Hecho |
|-------|--------|
| Topología productiva | `cumulo.paths.json` `eda_bus` declara tablas lógicas de puerto; **no** hay clave `pending` FS → `load_event_bus_topology` deja `bus.pending = ""` (`bus_defaults_empty`). |
| Emisión | `accept-emit-merged` → `emit-pr-merged-event` publica `PullRequest_Merged` al store; el enrutado batch ancla vía suscriptor `iota-immutable-publisher`. |
| Mapa de rutas | `route_domain_batch` inserta `PathBuf::from(&bus.pending).join("{uuid}.json")` → con pending vacío la ruta relativa es **`{uuid}.json`** (sin padre). |
| Pre-sellado | `stamp_batch_iota_preseal` resuelve `repo.join(&event_path)` → `<repo_root>/<uuid>.json`, carga ECST desde `eda_port::load_dispatched` si el fichero no existe, y **sí** ejecuta `write_json_atomic` → fuga en raíz. |
| Fusión post-preseal | `merge_batch_preseal_from_pending_file` hace `repo.join(&bus.pending).join(...)` → misma clase de path raíz (lectura no-op si el stamp falló; lectura del leak si el stamp escribió). |
| Proof canónico | El merkle proof ya se escribe en `resolve_eda_proofs_dir` → `.SddIA/proofs/<uuid>.json`; el defectuoso es el **ECST staging** en pending, no el proof. |

```text
accept-emit-merged → PullRequest_Merged (EventManagerPort)
  → route_domain_batch (bus.pending == "")
  → event_paths_by_uuid["…"] = PathBuf("{uuid}.json")
  → apply_batch_iota_preseal → stamp_batch_iota_preseal
  → write_json_atomic(repo_root/{uuid}.json)   // FUGA
  → .SddIA/proofs/{uuid}.json intacto
```

### Por qué existe el staging FS

`publish_ecst` / `record_ecst` son **idempotentes** (no actualizan ECST existente). El pre-sellado batch escribe `delivery_state` (digest / `merkle_anchored` / …) en un fichero pending para que `merge_batch_preseal_from_pending_file` lo fuse en el ECST en memoria **antes** del despacho. En modo puerto ese staging no puede ser la raíz del repo.

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1** | **Gate FS pending:** helper `bus_pending_fs_active(bus) := pending.trim() no vacío ∧ is_filesystem_rel(pending)`. Solo entonces se construyen/escriben rutas `{pending}/{uuid}.json`. |
| **D2** | **Modo puerto (pending vacío):** `stamp_batch_iota_preseal` **prohíbe** `write_json_atomic` hacia cualquier path cuyo componente relativo quede fuera de `.SddIA/`. Persiste la atestación de preseal en `.SddIA/proofs/<uuid>.json` (clave dedicada `batch_iota_preseal` con campos de `delivery_state` relevantes) y, si hay digest válido, en el puerto vía `persist_external_dlt_seal` / `eda_port::seal_dlt` (paridad AUT-197). |
| **D3** | **Merge sin raíz:** `merge_batch_preseal_from_pending_file` — si FS pending activo: comportamiento actual (leer pending). Si no: fusionar desde `.SddIA/proofs/<uuid>.json` (`batch_iota_preseal` o campos equivalentes); no-op seguro si ausente. **Nunca** abrir `<repo_root>/<uuid>.json`. |
| **D4** | **Mapa batch:** `route_domain_batch` solo inserta path FS en `event_paths_by_uuid` cuando `bus_pending_fs_active`; en modo puerto omitir entry o usar sentinel no-escribible fuera de `.SddIA/` (preferible omitir + fallback de stamp que no sintetice root path). Misma regla en `stamp_batch_anchor_error` (defensa en profundidad; misma clase de join). |
| **D5** | Alcance cerrado a `route_domain_core` (+ tests). Sin mutar genoma de proceso/suscripciones, sin `EVENT_BUS_PATH` obligatorio, sin semillas `docs/todos/`, sin reabrir AUT-114 salvo correlato de path sintético. |

## Solución

### L1 — Helper de topología FS (AC-1)

En `route_domain_core.rs` (o reexport desde `eda_bus_topology` si ya existe predicado análogo):

```text
fn bus_pending_fs_active(bus: &EventBusTopology) -> bool
fn resolve_batch_pending_event_path(bus, uuid) -> Option<PathBuf>
  // Some(pending/{uuid}.json) solo si bus_pending_fs_active
  // None en modo EventManagerPort
```

Sustituir todos los `PathBuf::from(&bus.pending).join(format!("{uuid}.json"))` del preseal/batch/error por el helper.

### L2 — `stamp_batch_iota_preseal` dual-mode (AC-1, AC-2)

Por cada uuid del lote:

1. Escribir merkle proof en `.SddIA/proofs/<uuid>.json` si `proofs` presente (inalterado en intención).
2. Cargar ECST: fichero pending si `Some(path)` y existe; si no → `eda_port::load_dispatched`.
3. Mutar `delivery_state` (cumulo/merkle/digest/root) como hoy.
4. **Persistencia:**
   - FS pending activo → `write_json_atomic` al path pending (crear padre).
   - Modo puerto → **no** escribir event JSON en raíz; upsert en proofs:
     - Si el proof ya es objeto JSON → insertar/actualizar clave `batch_iota_preseal` con el objeto `delivery_state` presealado (preservar cuerpo merkle).
     - Si no hay proof aún (p. ej. `SDDIA_LAB_SIMULATE_IOTA` sin array) → crear `.SddIA/proofs/<uuid>.json` con al menos `batch_iota_preseal`.
   - Si digest válido → `persist_external_dlt_seal(repo, uuid, digest)` (fail-soft log; no recrear leak FS).

### L3 — `merge_batch_preseal_from_pending_file` (AC-1, AC-2)

```text
si bus_pending_fs_active:
  leer pending/{uuid}.json  // actual
si no:
  leer proofs_dir/{uuid}.json → extraer batch_iota_preseal | delivery_state ancla
  si no hay atestación válida → return
fusionar claves transaction_digest, merkle_anchored, merkle_root, cumulo
  + remove last_batch_anchor_error  // paridad actual
```

Renombrar interno opcional (`merge_batch_preseal_attestation`) — no obligatorio si el símbolo actual queda documentado.

### L4 — `route_domain_batch` + `stamp_batch_anchor_error` (AC-1)

- Insertar en `event_paths_by_uuid` solo si `resolve_batch_pending_event_path` → `Some`.
- `stamp_batch_anchor_error`: mismo gate; en modo puerto registrar error en proofs/`batch_iota_preseal.last_batch_anchor_error` o solo `enqueue_dlt_reanchor` sin sintetizar root path.

### L5 — Vacuna / oráculo (AC-3 + Ola 0)

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T-ROOT-1** (AC-3) | temp repo; `bus.pending == ""`; ECST en port mock; `stamp_batch_iota_preseal` con digest/sim | `repo.join("{uuid}.json")` **no existe**; `.SddIA/proofs/{uuid}.json` existe y contiene atestación (`batch_iota_preseal` y/o proof) |
| **T-MERGE-1** | tras T-ROOT-1; `merge_batch_preseal_from_pending_file` con pending vacío | ECST en memoria recibe digest/`merkle_anchored`; `is_valid_iota_anchor` |
| **T-FS-1** | pending FS legacy no vacío bajo `.SddIA/` o temp bus | sigue escribiendo `{pending}/{uuid}.json`; sin fuga en raíz del repo |
| **T-BATCH-1** | `route_domain_batch` path insert con pending vacío | mapa sin path raíz; no crea `?? *.json` en porcelain de raíz |

Oráculo Ola 0 (rojo) / Ola 1 (verde):

```text
sddia-qa run-cargo-test -- -p execute-process --lib aut216
→ 0 fallos tras L1–L4
```

Capturar `oracle-red.log` en Ola 0 **antes** del cambio productivo si el harness de ejecución Tekton lo exige.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | Con `bus.pending == ""`, `route_domain_batch` / `stamp_batch_iota_preseal` / `merge_batch_preseal_from_pending_file` nunca resuelven ni escriben `<repo_root>/<event_uuid>.json` fuera de `.SddIA/`. | T-ROOT-1 + T-BATCH-1 + review helpers |
| **AC-2** | Pre-sellado IOTA persiste atestación en `EventManagerPort` (seal_dlt cuando hay digest) y `.SddIA/proofs/<event_uuid>.json`; legacy FS solo si `bus.pending` no vacío. | T-ROOT-1 + T-MERGE-1 + T-FS-1 |
| **AC-3** | Test unitario `route_domain_core` con pending vacío: stamp no crea `<uuid>.json` en raíz; proof bajo `.SddIA/proofs/` intacto/enriquecido. | T-ROOT-1 |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/route_domain_core.rs` | Helpers D1; stamp/merge/batch/error dual-mode; tests `aut216_*` |
| `SddIA/engine/execute-process/src/engine/eda_bus_topology.rs` | Opcional: exponer `bus_pending_fs_active` si se centraliza el predicado |
| `SddIA/engine/execute-process/src/engine/dlt_telemetry_anchor.rs` | Solo si hace falta ajustar firma/uso de `persist_external_dlt_seal` desde stamp (sin cambiar contrato seal) |
| `SddIA/engine/execute-process/src/engine/accept_pr.rs` | **Sin cambio** — emisor correcto; el leak es post-ruta batch |
| `SddIA/core/cumulo.paths.json` | **Sin cambio** — topología puerto ya correcta |
| `SddIA/core/event-domain-subscriptions.json` | **Sin cambio** |

## Fuera de alcance

- Forzar `EVENT_BUS_PATH` o reintroducir bus FS productivo.
- Ampliar `EventManagerPort` con `update_ecst` genérico (el puente es proofs + seal_dlt).
- Reabrir erradicación `store_backed` (AUT-114) más allá del correlato de path sintético.
- Semillas bajo `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`).
- Limpiar fugas históricas ya untracked en worktrees ajenos (higiene manual / ciclo posterior).

## Riesgos / no-regresión

- Envolver el proof merkle en objeto con `batch_iota_preseal` puede romper lectores que asumen el JSON de proof como payload crudo de la cápsula → preservar el cuerpo original bajo clave estable (`merkle_proof` / valor previo) o merge no destructivo si ya es objeto.
- `persist_external_dlt_seal` en preseal + de nuevo en despacho exitoso debe ser idempotente (paridad AUT-197).
- Tests AUT-197 que escriben pending FS + aplican preseal deben seguir verdes (T-FS-1 / no romper paths con pending no vacío).
- `stamp_batch_anchor_error` en `#[cfg(test)]` no debe sintetizar root path en fixtures de pending vacío.

## Dependencias

- AUT-197 — predicado ancla / seal_dlt / fail-closed batch.
- AUT-114 — erradicación store_backed; paths sintéticos `<uuid>.json` ya vetados en despacho; este fix cierra el **staging** residual del preseal.
- `paths.eda_fractal.proofs` / `resolve_eda_proofs_dir` → `.SddIA/proofs` (SSOT cumulo).

## Evidencia locked

`SddIA/core/cumulo.paths.json` `eda_bus` L92–L99; `SddIA/core/event-domain-subscriptions.json` `PullRequest_Merged` L19–L40 (`iota-immutable-publisher` L25–L29); `eda_bus_topology.rs` `bus_defaults_empty` L64–L75, `load_event_bus_topology` L91–L116; `accept_pr.rs` `accept-emit-merged` L380–L475; `route_domain_core.rs` `stamp_batch_anchor_error` L790–L829, `stamp_batch_iota_preseal` L1074–L1141 (`write_json_atomic` L1139), `merge_batch_preseal_from_pending_file` L1145–L1182, `apply_batch_iota_preseal` L1185–L1307, `route_domain_batch` insert paths L4999–L5002.

## plan.md

No emitido — fix quirúrgico S sin blueprint de proceso; este `spec.md` es contrato suficiente para Tekton.
