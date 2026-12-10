---
feature_name: aut-218-eda-decouple-late-readers
created: "2026-12-10"
process: refactorization
purpose: "Spec técnica — desacople de 6 lectores tardíos EventManagerPort sobre processed (AUT-218; supersede AUT-217)"
base: main
branch_name: refactor/aut-218-eda-decouple-late-readers
persist_ref: docs/refactors/aut-218-eda-decouple-late-readers
tracker_ref: AUT-218
document_id: PBI-CORE-EDA-DECOUPLE-LATE-READERS
execution_id: "7b27c71f-d807-4bc0-8ff8-dffc0a8215b9"
refinement_execution_id: "b8146b9e-4d40-469b-a25a-c465b290205f"
supersedes:
  - AUT-217
related:
  - AUT-216
agent: dedalo
phase: diseno-refactor
status: design-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-218-eda-decouple-late-readers (`AUT-218`)

Decisiones bloqueadas: `D1`..`D8` (`clarify.md`). Esta spec fija contratos JSON, mapa call-site→fuente soberana, escritores mínimos y oráculos. **No** reabre D1–D8. **No** retiene `PullRequest_Presented` en `processed`. Baseline auditoría: `RECON-EVENT-MANAGER-V1.1` @ `main` `6c8276814662b6fc88a4cd888a18fbef411cf9ce`.

## 0. Inventario de evidencia (HEAD diseño)

| Hecho | Evidencia |
|-------|-----------|
| Purga síncrona post-route | `eda_bus_topology::archive_event_after_sweep` `L898-L920` — borra pending + `purge_event` + headers `processing`/`processed`/`dead_letter` |
| Falso `orphan_merge` | `accept_pr` `scan_presented_for_branch` → `tracker_pbi_meta::presented_in_store` → `load_domain_ecsts(5000)` |
| Superficie `tracker_pbi_meta` | Tres lecturas: `merged_in_store` `L108`, `visit_presented_in_store` `L148`, `presented_ids_in_store` `L205` |
| Kalma2 historial | `eda_productive::pec_for_correlation` usa `list_events` (sin filtro de estado vivo); `list_telemetry_ecsts` idem; fallback PEC ya en `main.rs` `L1079` → `find_pec_proof` |
| Daemon GitHub | `get_event` en `materialize_to_bus` `L440-L462`; `bus_has_pr_lifecycle` `L537-L565` via `load_domain_ecsts(5_000)` |
| Dedup dominio | `eda_bus::find_existing_domain_event` `L117-L145` → caller `domain_mutation.rs` |
| Dedup fractura | `route_domain_core::find_fracture_stored_event_id` `L223-L251` |
| Tracker Done reconcile | `pending_tracker_sync_failed_for_ref` `L976-L997` (único `load_domain_ecsts` de la unidad) → `tracker_stamp_done_reconciled` |
| Precedente sanitización proof | `done_gate::proof_filename` (alphanumeric/`-`/`_` → resto `_`) |
| Paths Cúmulo ya declarados | `eda_instance.proofs`, `paths.workspacesRoot`, `paths.telemetryRoot` + `telemetry{Cards,Rollups,Clusters}Rel`, `fractureSignatures` |
| Path nuevo | `.SddIA/state/fracture-dedup.json` — declarar en `cumulo.paths.json` (ver §2.5) |

## 1. Principio rector

```text
Hecho de ciclo durable  →  artefacto soberano en disco (proof/ledger/index)
Hecho aún en tránsito   →  list_pending / list_dlq (solo vivos)
Prohibido               →  load_domain_ecsts / list_events / get_event como reconstrucción de processed
```

`EventManagerPort` permanece como transporte; en el corpus D1 deja de ser SSOT histórico.

## 2. Contratos de artefactos soberanos

### 2.1 Prueba `pr-presented` (módulo 1 + escritor DCC)

- **Ruta:** `{eda_instance.proofs}/pr-presented/{safe_tracker_ref}.json`
- **Clave:** `safe_tracker_ref` = misma sanitización que `done_gate::proof_filename`.
- **Escritor:** `action:emit-pr-presented-event` / `emit_pr_presented` (invocado por `delivery-close-cycle` / `delivery-emit-pr-presented`), **atómico** (tmp + rename), en el mismo éxito que el publish a `pending`.
- **Schema mínimo:**

```json
{
  "kind": "pr-presented-proof",
  "schema_version": "1.0.0",
  "tracker_ref": "AUT-218",
  "branch": "refactor/aut-218-eda-decouple-late-readers",
  "pr_url": "https://github.com/org/repo/pull/N",
  "event_id": "<uuid PullRequest_Presented>",
  "diff_digest": "sha256:…",
  "presented_at": "2026-12-10T18:00:00Z",
  "persist_ref": "docs/refactors/aut-218-eda-decouple-late-readers",
  "signer_identity_rbac": "Vertice_Biologico_Relay"
}
```

- **Lectura `accept-pr` / `tracker_pbi_meta` (orden):**
  1. Proof `pr-presented` por `tracker_ref` (inputs / frontmatter `validacion.md` / resolución PBI).
  2. Si falta `tracker_ref`: escanear namespace `pr-presented/` filtrando `branch` (único match o el de `presented_at` más reciente).
  3. Cruzar `validacion.md` (`pr_url`, `diff_digest` / reseal fields vía `cycle_persist`).
  4. Estado GitHub del PR (open/merged) cuando el proceso ya dispone de cliente/`gh` en esa fase; no inventar “presented” solo por store vacío.
- **`orphan_merge`:** `true` **solo** si fallan (1)–(3) de forma conjunta (sin proof + sin anclas en `validacion.md`). La ausencia del ECST en el bus tras `archive_event_after_sweep` **no** implica huérfano.

### 2.2 Prueba `pr-merged` (D6 — superficie merge del módulo 1)

- **Ruta:** `{eda_instance.proofs}/pr-merged/{safe_tracker_ref}.json`
- **Escritor:** `emit_pr_merged` (mismo patrón atómico).
- **Schema mínimo:** `{ "kind":"pr-merged-proof", "tracker_ref", "source_branch", "merge_commit_hash", "event_id", "merged_at", "pr_url?" }`
- **`merged_in_store`:** renombrar semántica a `merged_already_sealed` — proof `pr-merged` **o** (branch + hash) ya sellados en GitHub/`validacion`; **cero** `load_domain_ecsts`.

### 2.3 Ledger GitHub bridge (módulo 3)

- **Ruta existente:** `.SddIA/.dev/github_bridge_state.json` (`STATE_REL`).
- **Extensión no destructiva de `BridgeState`:**

```json
{
  "processed_pr_urls": ["…"],
  "processed_check_run_ids": [],
  "pr_lifecycle": [
    {
      "pr_url": "…",
      "branch": "…",
      "tracker_ref": "AUT-218",
      "kind": "presented",
      "event_id": "…",
      "at": "2026-12-10T18:00:00Z"
    }
  ]
}
```

- **Escritores:** (a) daemon tras materializar; (b) `emit_pr_presented` / proof compartida (upsert por `pr_url`).
- **`bus_has_pr_lifecycle`:** ledger `pr_lifecycle` ∪ proof `pr-presented` ∪ API GitHub; **no** `load_domain_ecsts`.
- **`materialize_to_bus` idempotencia:** si `pr_url`/`event_id` ya en ledger o proof → `Ok(None)`; **no** `get_event` como gate de existencia histórica.

### 2.4 Kalma2 — PEC / workspaces / telemetría (módulo 2)

| Uso actual | Fuente soberana | Bus permitido |
|------------|-----------------|---------------|
| `pec_for_correlation` / status `L1075-L1079` | `{proofs}/pec-correlation/{correlation_id}.json` (`kind: pec-correlation-proof`; escritor ya: `persist-pec-correlation-proof`) | Solo `list_pending` / `list_dlq` si aún no hay proof |
| `domain_event` / `find_domain_event_with_proofs` | Namespaces bajo `{proofs}/` (precedente `email-triaged`, `ppr-presented-dedupe`, …) | `list_pending`+`list_dlq` por `event_id`; **prohibido** `get_event`/`list_events` como reconstrucción `processed` |
| Estado de ejecución WUI | `{paths.workspacesRoot}{process}/{execution_id}/` (`heartbeat.json`, phase reports) | ninguno |
| `list_telemetry_ecsts` | `{telemetryRoot}{cards\|rollups\|clusters}/` vía keys Cúmulo | ninguno |

Orden canónico status (generalizar `L1079`): **proof → vivos pending/dlq → 404**. No `list_events(state=None)`.

### 2.5 Dedup fractura (módulo 5)

- **Ruta:** `.SddIA/state/fracture-dedup.json`
- **Cúmulo:** añadir p. ej. `paths.fractureDedup: ".SddIA/state/fracture-dedup.json"` (o `eda_instance.fractureDedup`); resolución solo vía topología.
- **Schema:**

```json
{
  "schema_version": "1.0.0",
  "retention_max": 512,
  "entries": [
    {
      "content_hash": "<12 hex fracture_event_content_hash>",
      "event_id": "<uuid>",
      "event_type": "System_Fracture_Detected",
      "recorded_at": "2026-12-10T18:00:00Z"
    }
  ]
}
```

- **Retención:** FIFO por `recorded_at` al exceder `retention_max` (default 512).
- **Escritor:** al emitir/publicar `System_Fracture_Detected` en `route_domain_core` (junto a `write_pending_domain_event_file`).
- **Lector:** `find_fracture_stored_event_id` lee el índice; `SddIA/core/fracture-signatures.json` (`paths.fractureSignatures`) sigue gobernando política/suppress — **no** se usa el store histórico para dedup.
- **Migración:** índice vacío al debut; sin backfill desde Redb.

### 2.6 Dedup dominio (módulo 4)

`find_existing_domain_event(repo, entity_uuid, lifecycle_operation, event_type)` deja de paginar ECST.

**Algoritmo soberano:**

1. Resolver entidad en SSOT: `SddIA/{class}/index.md` + fichero `{name}.md` / `{name}.schema.json` con `uuid` / `x-sddia.uuid`.
2. Idempotencia:
   - `create` / restore: uuid ya indexado → hit idempotente.
   - `update` / degrade: `hash_signature` (o `x-sddia.hash_signature`) coincide con input `hash_signature_new` → hit.
   - `delete` / deprecate: entidad ausente del índice o marcada deprecated según frontmatter → hit.
3. Respuesta: `{ event_id, event_uri, event_type }` con `event_id` sintético estable `idempotent:{uuid}:{lifecycle_operation}` **o** el `event_id` de una proof de mutación si existiera bajo proofs; **nunca** escaneo `processed`.
4. Caller `domain_mutation.rs` conserva rama `idempotent: true` + coverage upsert.

### 2.7 Tracker Done reconcile (módulo 6)

`pending_tracker_sync_failed_for_ref`:

1. `list_pending` + `list_dlq` (límites acotados, p. ej. 5_000) filtrando `Tracker_Sync_Failed` + `tracker_ref`/`issue_ref`/`pbi_ref`.
2. Si no hay vivo: `false` (no bloquea reconcile por fantasma histórico).
3. Conservar checks ya soberanos en `tracker_stamp_done_reconciled`: DLQ del subscriber stamp + `done_gate::read_tracker_done_proof`.

**Prohibido** `load_domain_ecsts` en `eda_bus_topology` para esta unidad.

## 3. Mapa call-site → remediación (corpus cerrado D1)

| # | Módulo / paths | APIs a erradicar | Remediación |
|---|----------------|------------------|-------------|
| 1 | `accept_pr.rs`, `tracker_pbi_meta.rs` | `load_domain_ecsts` en L108/L148/L205 y wrappers `presented_*` / `merged_in_store` | §2.1 + §2.2 + `validacion.md` + GitHub |
| 2 | `kalma2-bridge` `eda_productive.rs`, `main.rs` | `list_events` histórico, `get_event` como SSOT, `list_telemetry_ecsts` desde store | §2.4 |
| 3 | `github_bridge.rs` | `get_event` idempotencia; `load_domain_ecsts` en `bus_has_pr_lifecycle` | §2.3 + API GitHub |
| 4 | `eda_bus.rs` `find_existing_domain_event` | `load_domain_ecsts(2_000)` | §2.6 |
| 5 | `route_domain_core.rs` `find_fracture_stored_event_id` | `load_domain_ecsts(5_000)` | §2.5 |
| 6 | `eda_bus_topology.rs` `pending_tracker_sync_failed_for_ref` | `load_domain_ecsts(5_000)` | §2.7 |

**Escritores in-scope (D5):** `emit_pr_presented`, `emit_pr_merged`, upsert `BridgeState.pr_lifecycle`, upsert `fracture-dedup.json`, entrada Cúmulo del path. Telemetría/PEC writers existentes se **consumen**, no se redesenan.

## 4. Coordinación `AUT-216` (D8)

`eda_bus_topology.rs` y `route_domain_core.rs` son territorio compartido. Ejecución Tekton:

- Serializar con la línea `AUT-216` **o** rebasear esta rama sobre el merge de `AUT-216` antes de tocar esos ficheros.
- No abrir PR paralelo que rebasee a ciegas los mismos hunks.
- El diseño documental **no** está bloqueado.

## 5. Fuera de alcance

- Otros `load_domain_ecsts` / `get_event` (tests e2e, `capability_di_reactor`, `domain_authority`, `daemon_heartbeat`, …).
- Rediseño Redb / contrato `EventManagerPort`.
- Retener eventos en `processed` para “arreglar” lectores.
- Semillas `docs/todos/` desde Tekton/Argos/Dedalo.

## 6. Oráculos mecánicos (Ola 0 obligatoria)

| ID | Criterio | Oráculo mecánico | Rojo esperado (Ola 0) |
| :--- | :--- | :--- | :--- |
| AC-1 `K-NO-PROCESSED-READ` | Cero `load_domain_ecsts` / reconstrucción `processed` en corpus 6 módulos | Test `--lib` (p. ej. `aut218_no_processed_reads`) que fija la semántica de los 6 reemplazos **y** gate ripgrep acotado a los 6 paths productivos (no tests e2e externos) sin `load_domain_ecsts(` | Hits actuales en `tracker_pbi_meta`, `eda_bus`, `route_domain_core`, `eda_bus_topology`, `github_bridge`, y usos historial en `eda_productive` |
| AC-2 `K-ACCEPT-PR-PROOF` | `accept-pr` sin falso `orphan_merge` tras purga | `sddia-qa run-cargo-test -- -p execute-process --lib` filtros `accept_pr` / `tracker_pbi_meta` / `aut218` / `orphan` — fixture: proof presente + store vacío → `orphan_merge == false` | Tests actuales dependen de store o fallan sin ECST retenido |
| AC-3 `K-LIB-GREEN` | Suites `--lib` tocadas en verde | `sddia-qa run-cargo-test --json -- -p execute-process --lib` + `-p kalma2-bridge --lib` + `-p sddia-daemon-runtime --lib` (filtros `aut218` donde aplique) | N/A baseline; rojo si se introduce regresión |
| AC-4 `K-KA-TOR-01` | Paridad cápsulas | Gate `runtime_binary_parity` / KA-TOR-01 → JSON con `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` | Drift si se compila sin reseal |

Captura Ola 0: `docs/refactors/aut-218-eda-decouple-late-readers/oracle-red.log` **antes** de mutar código productivo (`KZ-PRM-01`).

## 7. Viabilidad RBAC (ejecutor Tekton)

`target_executor_rbac.allowed_policies` alineado a `agent:tekton`: `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`, `chaos-engineering`, `tracker-operations`.

| Cápsula en blueprint | Context | Cruce |
|----------------------|---------|-------|
| `agent:tekton` | policies propias | OK |
| `skill:git-manager` | `source-control` | OK |
| `agent:argos` | verificación (fase posterior) | fuera de forja Dedalo; OK en proceso padre |
| Invocaciones QA vía Tekton/`sddia-qa` | ejecución local del obrero | permitidas como en refactors hermanos; sin abrir git/cargo crudos fuera de Cerbero |

Sin cápsulas fuera de catálogo. Sin mutación manual de genoma (`tools/`, `skills/`, …) salvo lo que el plan ejecute vía procesos/acciones ya indexadas (`emit-pr-presented-event`, etc.).

## 8. Criterios de Done de diseño

- [x] `clarify.md` D1–D8 consumidos sin reabrir.
- [x] Contratos §2.1–§2.7 cerrados.
- [x] Oráculos AC-1..AC-4 con comando ejecutable.
- [x] `plan.md` con Ola 0 + tareas atomizables (1 commit / tarea).
