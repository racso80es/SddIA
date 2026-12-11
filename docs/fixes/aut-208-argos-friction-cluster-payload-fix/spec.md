---
feature_name: aut-208-argos-friction-cluster-payload-fix
created: "2026-12-11"
process: bug-fix
phase: design
branch_name: fix/aut-208-argos-friction-cluster-payload-fix
persist_ref: docs/fixes/aut-208-argos-friction-cluster-payload-fix
document_id: PBI-CORE-ARGOS-FRICTION-CLUSTER-PAYLOAD-FIX
tracker_ref: AUT-208
related:
  - AUT-170
  - AUT-188
execution_id: "a4c12394-8e63-4810-b344-845fe1c7f012"
refinement_execution_id: "fc017849-a836-4458-beeb-1f7c02e7a312"
refined_by: mayeuta
priority: high
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
---

# Spec — AUT-208: payload plano → `argos.observe-kaizen-friction-cluster`

Entrada: `objectives.md` + semilla refinada `PBI-CORE-ARGOS-FRICTION-CLUSTER-PAYLOAD-FIX` / tracker **AUT-208**.
Fix quirúrgico de contrato de despacho EDA → acción nativa. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — `feature_name` / `persist_ref` / `execution_id` alineados |
| Semilla orquestador (síntoma / repro / AC-1..AC-3 + anclas) | OK |
| Código vivo | OK — `telemetry_reactive.rs`, `route_domain_core.rs` L2379–2382, `actions.rs` L491–492, `event-domain-subscriptions.json` L48–54 |
| Issue Linear AUT-208 | No re-fetch — diseño anclado a semilla refinada Mayeuta |
| `plan.md` | **No emitido** — fix de handler existente; sin blueprint de proceso nuevo |

## Problema

Tras `sddia-qa telemetry-session-close --date YYYY-MM-DD --json`, `evaluate_telemetry_friction_cluster` emite `Kaizen_Friction_Cluster_Detected` con el objeto del clúster bajo `event.payload`. El suscriptor `argos.observe-kaizen-friction-cluster` (`event-domain-subscriptions.json` L48–54) es despachado por `route_domain_core`, que **aplana** ese objeto como `inputs` de la acción. El handler `observe_kaizen_friction_cluster` exige `inputs.payload` anidado vía `payload_obj`, rechaza el objeto plano con `error_trace: "payload debe ser objeto"` y deriva el evento a DLQ (`ProdDlqAlertSink` → `.SddIA/state/dlq-kaizen-alerts.json`), contaminando el worktree mientras el fichero siga indexado (**AUT-188**, fuera de alcance).

Evidencia empírica locked: evento `efbdb3ba-1671-405f-a91b-0878d3ab07aa` @ `2026-12-07T20:34:00.171288490+00:00` → DLQ para `argos.observe-kaizen-friction-cluster`.

## Reproducción (locked)

1. `main` @ `8ac2a31b` con `event-watcher` activo y ≥3 ocurrencias de la misma fricción en ventana 24h bajo `.SddIA/telemetry/executions/`.
2. `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa telemetry-session-close --date 2026-12-07 --json`.
3. `evaluate_telemetry_friction_cluster` (`telemetry_reactive.rs` L241–266) → `PendingDomainKaizenSink::emit_signal` (L104–121) → `publish_domain_event` (L69–96) guarda el clúster en `event["payload"]`.
4. `route_domain_core` (L2379–2382): `inputs = Value::Object(payload_obj.clone())` → objeto plano (`friction_code`, `dedupe_key`, …).
5. `actions::try_run_native` → `observe_kaizen_friction_cluster` (L282–298) llama `payload_obj(inputs)` (L33–35) → `None` → `Err("payload debe ser objeto")` → DLQ.

## Causa raíz

| Pieza | Hecho verificado en árbol |
|-------|---------------------------|
| Emisión | `publish_domain_event` anida el clúster en `event.payload` (L69–96). |
| Contrato router | `route_domain_core` L2379–2382 extrae `event.payload` y pasa **el objeto interno** como `inputs` plano a la acción nativa/invoke. |
| Suscripción | `Kaizen_Friction_Cluster_Detected` → `agent: argos`, `action: observe-kaizen-friction-cluster` (subscriptions L48–54). |
| Handler | `observe_kaizen_friction_cluster` usa solo `payload_obj(inputs)` = `inputs.get("payload").and_then(as_object)` (L33–35, L283–285). |
| Desajuste | Router entrega forma **plana**; handler espera forma **envuelta** `{ "payload": {…} }`. Fail-closed correcto ante no-objeto; falso negativo ante el contrato real del router. |

```text
evaluate_telemetry_friction_cluster
  → publish_domain_event(payload = cluster_obj)
  → event.payload = { friction_code, dedupe_key, … }
  → route_domain_core: inputs = cluster_obj   // PLANO
  → observe_kaizen_friction_cluster: payload_obj(inputs) // busca inputs.payload
  → Err("payload debe ser objeto") → DLQ
```

Contraste: `field_from_inputs` (L37–46) ya resuelve dual (plano ∪ anidado) para campos escalares; `observe_kaizen_friction_cluster` **no** reutiliza esa doctrina para el mapa completo.

**Decisión de ancla de líneas:** la semilla citó L2256–2260; en el árbol actual el despacho plano vive en **L2379–2382**. Tekton/Argos deben anclarse a esas líneas (o al patrón `Value::Object(payload_obj.clone())` junto al `try_run_native` del suscriptor action).

## Directrices (D1–D4)

| ID | Decisión |
|----|----------|
| **D1** | Corregir en el **consumidor** (`observe_kaizen_friction_cluster` / helper local en `telemetry_reactive.rs`). No reescribir el contrato general de `route_domain_core` para otras acciones. |
| **D2** | Resolver payload tipado con precedencia fail-closed: (1) si existe clave `payload` y **no** es objeto → `Err("payload debe ser objeto")`; (2) si `payload` es objeto → usarlo; (3) si no hay clave `payload` y `inputs` es objeto → usarlo como payload plano (forma router); (4) si no → mismo error. Tras resolver: exigir presencia de `friction_code` (valor presente; no exigir tipo string aquí salvo que el código actual ya lo haga implícitamente vía uso posterior — mantener chequeo `is_none()` actual). |
| **D3** | `write_cluster_attestation` y rutas Cúmulo (`telemetryClustersRel` → `.SddIA/telemetry/clusters/`) **inalteradas**. Éxito = `success: true` + fichero bajo clusters; **0** escrituras nuevas en DLQ / fuera de `.SddIA/telemetry/`. |
| **D4** | Vacunas `#[cfg(test)]` en `telemetry_reactive` (+ harness de despacho plano si cabe sin mutar arquitectura del router). Oráculos vía `sddia-qa run-cargo-test -- -p execute-process --lib`; `KA-TOR-01` limpio; `0` violaciones DA-2. |

## Solución

### L1 — Resolver dual de payload (AC-1)

En `telemetry_reactive.rs`, introducir helper privado (nombre sugerido `resolve_cluster_payload` / `observe_payload_map`) usado **solo** por `observe_kaizen_friction_cluster`:

```text
fn resolve_cluster_payload(inputs: &Value) -> Result<&Map<String, Value>, String> {
  match inputs.get("payload") {
    Some(Value::Object(m)) => Ok(m),
    Some(_) => Err("payload debe ser objeto".into()),
    None => inputs
      .as_object()
      .ok_or_else(|| "payload debe ser objeto".into()),
  }
}
```

Sustituir el bloque L283–285:

```text
let payload = resolve_cluster_payload(inputs)?.clone(); // o trabajar por referencia hasta write
```

**No** cambiar la semántica global de `payload_obj` (sigue siendo “clave anidada opcional” para cards/rollups/`field_from_inputs`). Evitar regresión en `materialize_telemetry_*` / `execution_finished_at_utc`.

### L2 — Fail-closed `friction_code` (AC-1)

Tras resolver el mapa:

- Si `payload.get("friction_code").is_none()` → `Err("friction_code requerido en payload")` (mensaje actual).
- `dedupe_key` opcional con default `"observe"` (inalterado).
- Llamar `write_cluster_attestation(repo, dedupe_key, &payload)` sin cambiar path/schema.

### L3 — Vacunas unitarias (AC-3 + Ola 0)

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T-FLAT-1** (AC-1/AC-2) | `observe_kaizen_friction_cluster(repo, &json!({ "friction_code": "…", "dedupe_key": "aut208-flat" }))` — forma router | `Ok` con `success: true`; fichero bajo `.SddIA/telemetry/clusters/` (preferible temp repo / cleanup del dedupe_key de test) |
| **T-WRAP-1** (AC-1) | `inputs = { "payload": { "friction_code": "…", "dedupe_key": "aut208-wrap" } }` | mismo éxito |
| **T-FAIL-1** (AC-1) | `inputs` no objeto / `payload: "x"` / array | `Err` contiene `payload debe ser objeto` |
| **T-FAIL-2** (AC-1) | objeto plano u envuelto **sin** `friction_code` | `Err` contiene `friction_code requerido` |
| **T-E2E-1** (AC-2/AC-3) | temp repo: seed ≥3 fricciones → `evaluate_telemetry_friction_cluster` → tomar `event.payload` (o clonar el mapa emitido) → invocar observe con forma **plana** (simulando L2382) | `success`; attestation bajo `telemetry/clusters/`; **0** mutaciones a `.SddIA/state/dlq-kaizen-alerts.json` (o ausencia de escritura DLQ en el harness) |

Opcional endurecido: test en `route_domain_core` que monte un evento `Kaizen_Friction_Cluster_Detected` mínimo y ejerza el brazo action→`try_run_native` si el harness de tests del router lo permite sin flaky I/O; **no** obligatorio si T-FLAT-1 + T-E2E-1 cubren el contrato de despacho plano.

**Ola 0 (KZ-PRM-01):** capturar `oracle-red.log` bajo `persist_ref` **antes** del cambio productivo, ejecutando el filtro de tests nuevos (esperado: fallo T-FLAT-1 / compile-fail del test rojo, o assert rojo si el test ya existe apuntando al bug). Oráculo mecánico:

```text
sddia-qa run-cargo-test -- -p execute-process --lib aut208
```

(filtrar por prefijo de nombre de test `aut208_` / `observe_kaizen_friction`).

### L4 — Higiene de entrega (AC-2, AC-3)

| Gate | Criterio |
|------|----------|
| Tests | `0` fallos en filtro `execute-process --lib` de las vacunas |
| `KA-TOR-01` | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` tras rebuild del crate tocado |
| DA-2 | Diff de entrega: **0** paths versionados nuevos bajo `.SddIA/` (atestaciones/clusters son runtime; no commitear) |
| DLQ | Flujo observe post-fix: **0** entradas nuevas atribuibles a este handler; **no** desindexar `dlq-kaizen-alerts.json` aquí (**AUT-188**) |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `observe_kaizen_friction_cluster` resuelve objeto válido desde `inputs` plano (forma `route_domain_core` L2382) y desde `inputs.payload`; rechaza no-objeto; exige `friction_code`. | T-FLAT-1, T-WRAP-1, T-FAIL-1, T-FAIL-2 |
| **AC-2** | Cadena evaluate → evento → despacho plano → observe → `status/success`; attestation solo bajo `.SddIA/telemetry/clusters/`; `0` alertas DLQ nuevas; `0` suciedad fuera de `.SddIA/telemetry/`. | T-E2E-1 (+ smoke manual `telemetry-session-close` si lab dispone de fixture; no gate único) |
| **AC-3** | Tests `#[cfg(test)]` vía `sddia-qa run-cargo-test -- -p execute-process --lib`; `0` fallos; `KA-TOR-01` limpio; `0` violaciones DA-2. | comando QA + paridad binaria + name-only diff |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/telemetry_reactive.rs` | Helper `resolve_cluster_payload`; adaptar `observe_kaizen_friction_cluster`; tests `aut208_*` |
| `SddIA/engine/execute-process/src/engine/route_domain_core.rs` | **Sin cambio productivo** (contrato plano intacto). Test de integración router opcional. |
| `SddIA/engine/execute-process/src/engine/actions.rs` | **Sin cambio** — dispatch name ya correcto |
| `SddIA/core/event-domain-subscriptions.json` | **Sin cambio** |
| `SddIA/tools/sddia-qa/src/telemetry_session_close.rs` | **Sin cambio** |
| `docs/fixes/aut-208-argos-friction-cluster-payload-fix/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores; `oracle-red.log` en Ola 0 |

## Fuera de alcance

- Desindexar `.SddIA/state/dlq-kaizen-alerts.json` o mutar `.gitignore` (**AUT-188**).
- Refactor general de `route_domain_core` / envoltorio `{payload:…}` para todas las acciones.
- Emitir `Kaizen_Alert_Required` o crear issues Linear desde `observe-kaizen-friction-cluster` (contrato AUT-165: atestación efímera sin Linear).
- Semillas bajo `docs/todos/` (solo `agent:cumulo` / evento Kaizen).
- Mutación Forja de genoma (`process/`, `agents/`, `norms/`, …) salvo evidencia de regeneración binaria vía build.

## Riesgos / no-regresión

- Precedencia: si un invocador envía **ambos** plano + `payload` anidado, gana el anidado; documentado — forma router no incluye clave `payload`.
- Si `payload` existe y es `null`/escalar → error (no caer al plano silencioso).
- Tests AUT-165 existentes (`ac_no_linear_cluster_emits_domain_not_alert`, cards/rollups) no deben romper: no mutar `payload_obj` global.
- Escritura de attestation en repo real de tests: usar `dedupe_key` único + cleanup o temp repo para no dejar basura trackeable (DA-2).

## Dependencias

| Ítem | Relación |
|------|----------|
| **AUT-170** | related — linaje telemetría/fricción (contexto) |
| **AUT-188** | related — higiene DLQ Git; **no** bloquear ni implementar aquí |
| AUT-165 | origen del observador / sink dominio sin Linear |

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | `PBI-CORE-ARGOS-FRICTION-CLUSTER-PAYLOAD-FIX` / **AUT-208** |
| Handler | `observe_kaizen_friction_cluster` L282–298 |
| Resolver defectuoso | `payload_obj` L33–35 |
| Router | `route_domain_core.rs` L2379–2382 |
| Emisión | `publish_domain_event` L69–96; `PendingDomainKaizenSink` L104–121 |
| Suscripción | `event-domain-subscriptions.json` L48–54 |
| Evidencia DLQ | `efbdb3ba-1671-405f-a91b-0878d3ab07aa` |
| Tormenta | `KA-TOR-01` |

## Nota blueprint

No se emite `plan.md`: cambio acotado a un helper + handler + vacunas en `telemetry_reactive.rs`. Contrato completo (Ola 0/1, L1–L4, ACs) en este `spec.md`.

## Nota canal Linear

Cuerpo del issue **AUT-208** no re-fetch en esta sesión. Diseño anclado en semilla inyectada + `objectives.md` + evidencia de código vivo; sin inventar campos tracker adicionales.
