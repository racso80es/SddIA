---
feature_name: aut-358
created: "2026-12-30"
process: bug-fix
phase: design
branch_name: fix/aut-358
persist_ref: docs/fixes/aut-358
pbi_ref: AUT-358
tracker_ref: AUT-358
execution_id: "fa04abf6-ca22-4d3e-93b7-5591f337f2be"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-305
  - AUT-303
  - AUT-298
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-358: `upsert_atom` deja de enmascarar fallos reales de `atoms.upsert`

Entrada: `objectives.md` (misión inyectada, cuerpo completo) + semilla de runtime **AUT-358** + canal tracker `.SddIA/state/tracker-outbound/AUT-358.jsonl`. PersistKind::Fix → `docs/fixes/aut-358` (`sw_cycle_persist` `resolve_persist_ref` kind `bug-fix` slug `aut-358` → `canonical: docs/fixes/aut-358`, `legacy_alias: false`).
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo cubre el mapeo de errores del puerto cápsula en cierre de proyección, vacunas `--lib` y rebuild KA-TOR-01 de `execute-process`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — rama `fix/aut-358`, `persist_ref`, `execution_id`, misión completa. |
| Semilla runtime AUT-358 | OK — `upsert_atom` en `memory_atom_project.rs:149-155` enmascara fallos reales de `atoms.upsert` devolviendo `CognitiveMemoryError::InjectedFault` en lugar de `CognitiveMemoryError::Storage` con contexto sanitizado DA-2 a partir de `Err(e)`, `cap.exit_code` y `tool_invoke_error_message(&cap.body)`. |
| Canal Linear AUT-358 | `.SddIA/state/tracker-outbound/AUT-358.jsonl` registra refine (2026-12-30T05:51Z) y lifecycle `bug-fix` (05:59Z). Cuerpo del issue **no** materializado como fichero local `AUT-358`. |
| MCP `sw_cycle_persist` | `persist_ref: docs/fixes/aut-358`, `legacy_alias: false`. |
| MCP `git_status` | `?? docs/fixes/aut-358/` |
| `SddIA/core/cumulo.paths.json` | OK — `fixPath=docs/fixes`. |
| `.SddIA/project.md` | OK — `tracker.provider: linear`. |
| `memory_atom_project.rs` L149-155 | OK — `invoke_tool_capsule_json(...).map_err(CognitiveMemoryError::InjectedFault)`; `exit_code != 0` → `InjectedFault("atoms.upsert capsule failed")`. Cero `Storage`. Cero `tool_invoke_error_message`. |
| `CapsuleCognitiveMemoryPort::handshake_version` L107-113 | OK — mismo patrón `InjectedFault`. Cierre de proyección **no** llama handshake. Fuera de este PBI. |
| `InMemoryMemoryMock::upsert_atom` | OK — `fail_write` → `InjectedFault("fail_write enabled")`. Uso legítimo de la variante de inyección. |
| `LanceDbAtomsAdapter::upsert_atom` | OK — fallos de store/embed → `CognitiveMemoryError::Storage`. |
| `lancedb-memory-adapter` `atoms_upsert` | OK — `upsert_atom` / apertura Lance → `Err(e.to_string())`; `main` emite `success: false`, `error`/`feedback` = mensaje, `exitCode: 1`. |
| `capsules.rs` `tool_invoke_error_message` | OK — extrae `error` string u objeto `{code,message}`; fallback `message`; último recurso `tool failed`. |
| `capsules.rs` `invoke_tool_capsule_json` | OK — `Result<CapsuleInvokeResult, String>`; cápsula ausente / spawn → `Err(e)`. |
| `project_recovered_anomalies` / `project_passive_coactivation` | OK — `port.upsert_atom(...).map_err(|e| e.to_string())`; el Display de `InjectedFault` es `injected fault: ...`. |
| `run_projection_steps` | OK — errores de upsert entran en `CloseProjectionReport.errors` (fail-soft; no voltean el veredicto terminal). |
| `CognitiveMemoryError` | OK — `Storage(String)` Display `storage error: {0}`; `InjectedFault(String)` Display `injected fault: {0}`. |
| Intento previo `993d8041-…` | OK — `workspace_init` falló `dirty-worktree` citando `memory_atom_project.rs`. Este ciclo `fa04abf6-…` inicializó; porcelain actual solo persist. |
| Oráculos de Diseño | `aut358_` → 0 tests (1399 filtrados). `episodic_` → 2 passed. `relative_store` → 2 passed. `coactivation` → 2 passed. `verify-compiled-capsules --json` → `success: false`, `stale_count: 2` (`execute-process:source_drift`, `sddia-qa:source_drift`), `missing_count: 0`. |

Carga Dedalo: `cumulo.paths.json` leído (SSOT topológico); `features-documentation-pattern` v1.3.0 + proceso `bug-fix` v1.4.4 como pack activo; RBAC Tekton (`ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`) cubre `skill:filesystem-manager`, `skill:git-manager` y `skill:shell-executor`. Requisitos mecanizables: no escala a Mayeuta.

## Problema

El cierre de ejecución proyecta anomalías recovered y co-activación escribiendo átomos vía `CognitiveMemoryPort::upsert_atom`. En productivo el puerto es `CapsuleCognitiveMemoryPort`, que invoca `atoms.upsert` sobre la cápsula de memoria.

Hoy ese `upsert_atom` hace:

```text
invoke_tool_capsule_json → Err(e)
  → CognitiveMemoryError::InjectedFault(e)

Ok(cap) con cap.exit_code != 0
  → CognitiveMemoryError::InjectedFault("atoms.upsert capsule failed")
```

`InjectedFault` es la variante del **mock** cuando `FaultInjection.fail_write` está activo. Un fallo real de store, embedding, cápsula ausente o `atoms.upsert` con exit ≠ 0 queda etiquetado como inyección de laboratorio. El segundo brazo además **tira** el cuerpo de la cápsula: no usa `cap.exit_code` ni `tool_invoke_error_message(&cap.body)`, así que `CloseProjectionReport.errors` recibe el literal fijo `injected fault: atoms.upsert capsule failed`.

El adaptador Lance ya mapea I/O a `Storage`. El satélite serializa ese Display en `error`/`feedback` y sale con `exitCode: 1`. El enmascaramiento ocurre **solo** en el puerto cápsula de `memory_atom_project.rs`.

DA-2: el contexto que sí se conserve (`Err(e)` o mensaje de cápsula) puede arrastrar rutas absolutas de host. El mensaje `Storage` que llega a `report.errors` (y de ahí a reportes de fase) no debe emitir esas rutas.

## Reproducción (locked)

1. `fs_read` de `memory_atom_project.rs` L141-155: `upsert_atom` mapea invoke `Err` y `exit_code != 0` a `InjectedFault`; mensaje fijo `atoms.upsert capsule failed`.
2. `fs_read` de `memory_mock.rs` `fail_write` → `InjectedFault` (contraste: inyección de test).
3. `fs_read` de `lancedb_atoms_repo` `map_store` → `Storage`; `atoms_upsert` propaga `e.to_string()`.
4. `fs_read` de `capsules.rs` `tool_invoke_error_message` (hoy no usado en `upsert_atom`).
5. `fs_read` de `project_recovered_anomalies`: `map_err(|e| e.to_string())` sobre el error del puerto.
6. TempDir sin cápsula `lancedb-memory-adapter`: `CapsuleCognitiveMemoryPort::upsert_atom` hoy → `InjectedFault` (vacuna roja de Ola 0).
7. Helper con `exit_code=1` y body `{error: "storage error: dim mismatch"}` hoy no existe; el brazo productivo devolvería el literal fijo.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Variante | `InjectedFault` está reservada a `FaultInjection` del mock; el puerto cápsula la reutiliza para fallos productivos |
| Invoke | `map_err(InjectedFault)` reenvía el `String` de spawn/resolución sin cambiar de variante ni sanitizar |
| Exit | `exit_code != 0` ignora `cap.body` y fija `atoms.upsert capsule failed` |
| Extractor | `tool_invoke_error_message` ya existe en `capsules.rs` y no se importa |
| Store real | Lance → `Storage`; el satélite no reclasifica; el puerto cápsula sí |
| Consumidor | `e.to_string()` copia el Display falso a `CloseProjectionReport.errors` |
| Handshake | mismo olor en L107-113; el hook de cierre no lo invoca |

## Directrices (D1–D10)

| ID | Decisión |
|----|----------|
| **D1** | En `CapsuleCognitiveMemoryPort::upsert_atom`, `invoke_tool_capsule_json` `Err(e)` → `CognitiveMemoryError::Storage(sanitize_da2_capsule_context(&e))`. Prohibido `InjectedFault` en este brazo. |
| **D2** | Si `cap.exit_code != 0` → `Storage` cuyo contexto es `sanitize_da2_capsule_context` de un string que **incluye** `cap.exit_code` y `tool_invoke_error_message(&cap.body)`. Forma locked: `atoms.upsert exit_code={code} {msg}`. Prohibido el literal único `atoms.upsert capsule failed` como único contexto cuando el extractor devolvió otra cosa. |
| **D3** | Importar `tool_invoke_error_message` desde `super::capsules` (junto a `invoke_tool_capsule_json`). No reimplementar el extractor. No volcar `cap.body` crudo ni `serde_json::to_string(&cap.body)` al error. |
| **D4** | `sanitize_da2_capsule_context(raw)` vive en `memory_atom_project.rs`. Parte por whitespace; todo token que `store_key_is_absolute_host` (ya en el módulo: `/`, `~/`, drive Windows) se sustituye por `[path]`; recorta a 512 chars; si queda vacío → `atoms.upsert capsule failed`. El `Storage` resultante no contiene `/home/`, prefijo `/` de token, ni `~/`. |
| **D5** | Extraer helpers testeables en el mismo módulo (p. ej. `map_upsert_invoke_err` / `map_upsert_capsule_exit`) usados por `upsert_atom`. El `?` de serde del átomo sigue `InvalidRequest`. Éxito (`exit_code == 0`) no cambia: lee `result.id` / `atom_id` / `previous_id`. |
| **D6** | `handshake_version` del mismo puerto **no** se toca (fuera de semilla; el hook de cierre no lo llama). `get_atom` / `query_atoms` / `delete_atom` siguen `InvalidRequest` «not used in close projections». `bounded_agent_memory` `query_atoms` sigue su mapeo actual. |
| **D7** | Mock `fail_write` sigue `InjectedFault`. Tests AUT-305 de proyección (`episodic_*`, `coactivation_*`, `relative_store_*`) intactos. Fail-soft de `run_close_projections` intacto: el error sigue yendo a `report.errors` vía `e.to_string()`; solo cambian variante y texto. |
| **D8** | Vacunas `--lib` prefijo `aut358_`, TempDir, 0 red, 0 LanceDB, 0 mutación del store vivo. Nombres ≤ 128 B. Conservar regresión D7. |
| **D9** | Rebuild KA-TOR-01 de `execute-process` (debug + release). El drift `sddia-qa:source_drift` observado en Diseño es preexistente: el rebuild de workspace debe dejar `stale_count: 0` y `success: true`. KZ-PRM-05: crate de binario residente → `cargo build --workspace` y `--release`. Cero genoma de proceso. Cero `docs/todos/`. `impacts_doc: false`. Git sólo `skill:git-manager`. |
| **D10** | Sin cambiar el adaptador Lance ni `lancedb-memory-adapter`. Sin ampliar el gate a `success: false` si `finalize_capsule_body` ya fuerza `exit_code != 0`. Sin backfill de reportes de proyección históricos. |

Mapa locked post-fix:

| Entrada | Resultado |
|---------|-----------|
| invoke `Err(e)` (cápsula ausente / spawn) | `Storage` con contexto DA-2 de `e`; **no** `InjectedFault` |
| `exit_code != 0` + body con `error` | `Storage` con `exit_code` y `tool_invoke_error_message`; **no** literal fijo solo |
| mensaje/invoke con token `/abs/...` o `~/...` | `Storage` contiene `[path]`; no filtra ruta de host |
| serde del átomo | sigue `InvalidRequest` |
| mock `fail_write` | sigue `InjectedFault` |
| upsert OK | `UpsertAtomResult` igual que hoy |
| handshake / query bounded | sin cambio |
| proyección fail-soft | `report.errors` lleva `storage error: ...` con contexto real |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` L149-155: `InjectedFault` en invoke y en `exit_code != 0`; literal `atoms.upsert capsule failed`.
2. `fs_read` mock `fail_write`; Lance `map_store`; `tool_invoke_error_message`.
3. `aut358_` 0 tests; regresión D7 verde.
4. Vacuna roja añadida **primero**: `aut358_upsert_missing_capsule_maps_storage` (TempDir, tool_id de memoria, átomo mínimo válido) falla hoy: obtiene `InjectedFault`, espera `Storage`.

Queda prohibido mutar el cuerpo productivo de `upsert_atom` hasta capturar ese rojo. Añadir el test en rojo forma parte de Ola 0.

### L1 — Mapeo `Storage` + DA-2 (AC-1, AC-2, AC-3)

1. Import `tool_invoke_error_message`.
2. Helpers D1–D5.
3. `upsert_atom` usa esos helpers en los dos brazos de fallo de cápsula.

### L2 — Vacunas y rebuild (AC-4, AC-5)

| Vacuna | Oráculo |
|--------|---------|
| `aut358_upsert_missing_capsule_maps_storage` | TempDir sin cápsula → `matches!(Storage(_))`; Display **no** empieza por `injected fault` |
| `aut358_upsert_exit_maps_storage_with_tool_message` | helper: `exit_code=7`, body `error: "lance lock"` → `Storage` contiene `7` y `lance lock` |
| `aut358_upsert_storage_sanitizes_absolute_host_path` | helper invoke/exit con token `/tmp/da2-host` o `~/da2-host` → `Storage` contiene `[path]`; no contiene el token absoluto |
| `aut358_mock_fail_write_stays_injected_fault` | `InMemoryMemoryMock::with_fault(fail_write: true)` → `InjectedFault` |
| regresión | `episodic_` (2), `relative_store` (2), `coactivation` (2) |

Comandos (host autorizado; Cerbero MCP permite `SddIA/target/release/sddia-qa`):

```text
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut358_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib episodic_
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib relative_store
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib coactivation
```

Rebuild KA-TOR-01:

```text
cargo build --manifest-path SddIA/Cargo.toml --workspace
cargo build --release --manifest-path SddIA/Cargo.toml --workspace
SddIA/target/release/sddia-qa verify-compiled-capsules --json
```

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `upsert_atom` ante `invoke_tool_capsule_json` `Err(e)` devuelve `CognitiveMemoryError::Storage`, no `InjectedFault`. | Vacuna `aut358_upsert_missing_capsule_maps_storage`. Ola 0: hoy `InjectedFault`. |
| **AC-2** | `upsert_atom` ante `cap.exit_code != 0` devuelve `Storage` con contexto que incluye `cap.exit_code` y `tool_invoke_error_message(&cap.body)`. | Vacuna `aut358_upsert_exit_maps_storage_with_tool_message`. |
| **AC-3** | El contexto `Storage` de D1/D2 está sanitizado DA-2: tokens de ruta absoluta de host sustituidos; el mensaje no filtra path de host. | Vacuna `aut358_upsert_storage_sanitizes_absolute_host_path`. |
| **AC-4** | Mock `fail_write` sigue `InjectedFault`. Handshake, query bounded y fail-soft de cierre no cambian de contrato. Regresión AUT-305 verde. | Vacuna `aut358_mock_fail_write_stays_injected_fault`; filtros D7. |
| **AC-5** | Vacunas `aut358_` verdes; rebuild `execute-process`; KA-TOR-01 `success: true` / `stale_count: 0`; cero `docs/todos/`. | filtros D8; porcelain git-manager; `verify-compiled-capsules --json`. |

## Fuera de alcance

- Remap de `handshake_version` del mismo puerto cápsula.
- Remap de `bounded_agent_memory` `query_atoms` (`InjectedFault` actual).
- Cambiar `lancedb-memory-adapter` / `LanceDbAtomsAdapter` / contrato 1.1.0.
- Dejar de ser fail-soft el hook `run_close_projections_fail_soft`.
- Relajar o endurecer `success: false` más allá del gate `exit_code != 0` vigente.
- Reescribir genoma `bug-fix`.
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_PPR_ATTESTATION_ACCEPT`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/memory_atom_project.rs` | D1–D5 + vacunas `aut358_*` |
| `docs/fixes/aut-358/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** mock `InjectedFault`; mapeo Lance `Storage`; extractor `tool_invoke_error_message`; fail-soft de proyección; tests AUT-305 del módulo; `InvalidRequest` de serde y de ops no usadas en cierre.

## Impacto en Documentación

- `impacts_doc: false`. El contrato vivo es el puerto cápsula de cierre + esta spec.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-358** |
| Proyectores de cierre | **AUT-305** |
| Contrato átomo 1.1.0 | **AUT-303** |
| Puerto cognitivo | **AUT-298** |
| Aislamiento / paths | **DA-2** / L-PATH |
| Tormenta binaria | `KA-TOR-01` |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` |

## Nota canal Linear

Cuerpo del issue **AUT-358** no materializado como fichero local (ni `AUT-358` ni `item.refined.md` de este ciclo en persist). El canal único leído es `.SddIA/state/tracker-outbound/AUT-358.jsonl`. Diseño anclado en semilla inyectada + `objectives.md` + evidencia de árbol + tests de regresión corridos en Diseño.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla S); handoff a Tekton vía `plan.md`.
