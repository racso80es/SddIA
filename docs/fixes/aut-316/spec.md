---
feature_name: aut-316
created: "2026-12-21"
process: bug-fix
phase: design
branch_name: fix/aut-316
persist_ref: docs/fixes/aut-316
pbi_ref: AUT-316
tracker_ref: AUT-316
execution_id: "f8ec2d27-141d-4eb0-b896-bf1f2cc2d1e3"
priority: medium
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-294
  - AUT-50
  - AUT-29
  - AUT-236
---

# Spec — AUT-316: fixtures forge_pbi/forge_hu + LINEAR_PROJECT_ID_REQUIRED

Entrada: `objectives.md` + semilla orquestador (6 tests unitarios rojos tras AUT-294).
Fix **solo de fixtures/tests** desalineados con la aduana `project_id` del adaptador Linear. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / rama / `execution_id` / alcance 6 tests forge |
| Semilla orquestador | OK — `LINEAR_PROJECT_ID_REQUIRED` post AUT-294; sin ampliar a producto |
| Código vivo (`forge_pbi/mod.rs`, `forge_hu.rs`, `tracker_lifecycle_port.rs`, `linear-tracker-adapter`) | OK — anclas abajo |
| AUT-294 (`spec.md` / `implementation.md` / contrato tool v1.1.2) | OK — introdujo `reject_project_slug_without_id` → `LINEAR_PROJECT_ID_REQUIRED` |
| Corrida `--lib` en esta sesión Dedalo | **No materializada** — aduana shell MCP no expone `cargo`/`sddia-qa` aquí; Ola 0 obligatoria en Ejecución (Tekton) |

## Problema

Seis tests unitarios de `execute-process` que ejercitan alta Linear lab (`create_issue`) fallan porque el manifiesto de fixture declara `tracker.provider: linear` **sin** `tracker.project_id`. Tras AUT-294 el adaptador rechaza `project_slug` sin `project_id` con `LINEAR_PROJECT_ID_REQUIRED`.

| # | Test | Módulo |
|---|------|--------|
| 1 | `ac_0b_creates_tracker_ref_with_parent` | `handlers::forge_pbi::tests` |
| 2 | `aut50_ca2_historia_ref_issue_used_as_parent` | `handlers::forge_pbi::tests` |
| 3 | `lock_after_create_returns_ids_and_retry_same_issue` | `handlers::forge_pbi::tests` |
| 4 | `retry_without_ledger_reuses_child_by_forge_key` | `handlers::forge_pbi::tests` |
| 5 | `ac3c_dry_run_false_preserves_normal_create` | `handlers::forge_pbi::tests` |
| 6 | `aut50_ca5_forge_hu_returns_tracker_ref` | `handlers::forge_hu::tests` |

Impacto: `cargo test -p execute-process --lib` rojo en filtros forge; contaminan baseline/oráculos ajenos.

## Reproducción (locked)

```text
sddia-qa run-cargo-test -- -p execute-process --lib \
  handlers::forge_pbi::tests::ac_0b_creates_tracker_ref_with_parent

sddia-qa run-cargo-test -- -p execute-process --lib \
  handlers::forge_pbi::tests::aut50_ca2_historia_ref_issue_used_as_parent

sddia-qa run-cargo-test -- -p execute-process --lib \
  handlers::forge_pbi::tests::lock_after_create_returns_ids_and_retry_same_issue

sddia-qa run-cargo-test -- -p execute-process --lib \
  handlers::forge_pbi::tests::retry_without_ledger_reuses_child_by_forge_key

sddia-qa run-cargo-test -- -p execute-process --lib \
  handlers::forge_pbi::tests::ac3c_dry_run_false_preserves_normal_create

sddia-qa run-cargo-test -- -p execute-process --lib \
  handlers::forge_hu::tests::aut50_ca5_forge_hu_returns_tracker_ref
```

Ola 0: capturar salida → `{persist_ref}/oracle-red.log` **antes** de editar fixtures.

## Causa raíz

### V1 — Fixture lab sin `project_id` (desalineación post AUT-294)

| Pieza | Hecho verificado |
|-------|------------------|
| AUT-294 L3 | `linear-tracker-adapter`: `reject_project_slug_without_id` → error `LINEAR_PROJECT_ID_REQUIRED` en `create_issue` / lab create. |
| Contrato tool | `SddIA/tools/linear-tracker-adapter.md` v1.1.2: `project_slug` sin `project_id` → `LINEAR_PROJECT_ID_REQUIRED`. |
| `forge_pbi` productivo | `tracker_registration_phase`: solo añade `request["project_id"]` si `tc.project_id` es `Some` (manifiesto). Invoca `invoke_tool_for_process` **directo** (no pasa por `tracker_lifecycle_port::invoke`). |
| `forge_hu` productivo | Misma lógica: `if let Some(pid) = &tc.project_id { request["project_id"] = … }`. |
| Fixture `forge_pbi` | `manifest_md(…, tracker: true)` arma bloque `tracker:` con `provider`/`team_key`/`state_map`/`labels` y **omite** `project_id`. |
| Fixture `forge_hu` | `register_lab_project(…, tracker: true)` — mismo hueco. |
| Contraste verde | `tracker_lifecycle_port::same_verb_input_on_file_and_linear` ya declara `project_id: lab-project-uuid` tras AUT-294. |

Cadena:

```text
fixture manifiesto linear sin project_id
  → TrackerConfig.project_id = None
  → forge create_issue request sin project_id (solo project_slug)
  → adaptador reject_project_slug_without_id
  → LINEAR_PROJECT_ID_REQUIRED
  → assert success / tracker_ref falla
```

**No es** regresión de la inyección L1 del puerto: forge no usa `inject_tracker_scope`. El rojo es **fixture desfasada**, no fuga productiva nueva en forge.

### Tests que NO entran en el sexteto (control)

| Test | Por qué no falla por este código |
|------|----------------------------------|
| `ac_0b2_without_tracker_no_capsule` | `tracker: false` → no create remoto |
| `aut50_ca1_tracker_without_usable_parent_fails` | corta en `PARENT_REF_REQUIRED` |
| `ac3a_*` / `ac3b_*` dry_run | no invocan create |
| `ac1_write_mode_preflight_blocks_create_issue` | preflight bloquea antes de create |
| distill/tipo/forge_key/store_lock puros | sin cápsula Linear |

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1** | **Solo fixtures/tests** (`#[cfg(test)]`). Prohibido debilitar `reject_project_slug_without_id`, quitar la aduana, o `#[ignore]`. |
| **D2** | Añadir `project_id` canónico de lab al bloque tracker de ambos helpers (`forge_pbi::manifest_md` / `forge_hu::register_lab_project`) cuando `tracker: true`. Valor alineado con AUT-294: `lab-project-uuid` (string opaco; suficiente para lab mock). |
| **D3** | No reescribir handlers productivos salvo que un review demuestre que el manifiesto real del Core también carece de `project_id` (fuera de alcance semilla; sería PBI distinto). |
| **D4** | No ampliar a otros módulos (stamp, refine, materialize_fracture) ni tocar genoma. |
| **D5** | Ola 0 (`oracle-red.log`) antes del parche; Ola 1 = los 6 filtros verdes + `--lib` sin nuevos fallos atribuibles a estos fixtures. |

## Solución

### F1 — `forge_pbi/mod.rs` (`#[cfg(test)]`)

En `manifest_md` cuando `tracker == true`, extender el bloque YAML:

```yaml
tracker:
  provider: linear
  team_key: OSC
  project_id: lab-project-uuid
  state_map:
    backlog: Backlog
    done: Done
  labels:
    hu: hu
    pbi: pbi
    fix: fix
    kaizen: kaizen
```

Efecto: los 5 tests del sexteto que usan `register_lab_project(..., true)` propagan `tc.project_id` → request create con `project_id` → lab ACK.

Conservar asserts existentes (`success`, `tracker_ref` prefijo `OSC-`, idempotencia create_count, etc.).

### F2 — `forge_hu.rs` (`#[cfg(test)]`)

En `register_lab_project` cuando `tracker == true`, mismo campo `project_id: lab-project-uuid` en el bloque tracker.

Conservar assert `aut50_ca5_forge_hu_returns_tracker_ref` (`success` + `OSC-`).

### F3 — Verificación (Tekton / Argos)

| Paso | Comando |
|------|---------|
| Ola 0 | filtros de los 6 tests → `oracle-red.log` |
| Ola 1 | mismos 6 filtros verdes |
| Regresión | `sddia-qa run-cargo-test -- -p execute-process --lib` — 0 fallos en estos seis; no introducir nuevos |

Opcional (no bloqueante): filtro `forge_pbi` / `forge_hu` completo para confirmar vecinos dry_run/preflight siguen verdes.

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Los 6 tests del sexteto verdes con aduana AUT-294 activa. | filtros `--lib` listados |
| **AC-2** | Fixtures linear lab de forge_pbi/forge_hu declaran `tracker.project_id` no vacío. | lectura `manifest_md` / `register_lab_project` |
| **AC-3** | Sin `#[ignore]`; sin cambios productivos fuera de `#[cfg(test)]` en los dos módulos citados. | diff |
| **AC-4** | Código de error `LINEAR_PROJECT_ID_REQUIRED` / `reject_project_slug_without_id` intacto. | diff adaptador vacío |
| **AC-5** | Vecinos dry_run / preflight / sin-tracker del mismo módulo siguen con su semántica. | filtros opcionales + `--lib` |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/handlers/forge_pbi/mod.rs` | Solo `#[cfg(test)]` — `manifest_md` + `project_id` lab |
| `SddIA/engine/execute-process/src/engine/handlers/forge_hu.rs` | Solo `#[cfg(test)]` — bloque tracker de `register_lab_project` |
| `docs/fixes/aut-316/` | `oracle-red.log` (Ola 0); `implementation.md` / `execution.md` / `validacion.md` en fases posteriores |

## Fuera de alcance

- Mutar `linear-tracker-adapter`, `tracker_lifecycle_port::inject_tracker_scope`, o handlers productivos forge.
- Exigir `project_id` fail-closed en forge cuando el manifiesto linear no lo trae (hardening productivo → PBI aparte).
- Otros tests lab (stamp, refine, e2e linear_direct_cycle) salvo colisión demostrada en Ola 1.
- Forja genómica / `entity-manager` / normas.
- Semillas `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).

## Riesgos / no-regresión

- Unificar el id lab (`lab-project-uuid`) con el precedente AUT-294 evita divergencia de fixtures; no inventar UUID distintos por test.
- `seed_parent` del store lab no necesita `project_id` para cerrar este rojo (el fallo es en create request); no ampliar el seed salvo que Ola 1 demuestre mismatch de afinidad.
- Forge sigue sin pasar por el puerto: el fixture debe aportar el id; no asumir que L1 del puerto “arregla” forge.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-294 | introdujo aduana `LINEAR_PROJECT_ID_REQUIRED` |
| AUT-50 / AUT-29 | oráculos de negocio de los tests forge |
| AUT-236 | precedente fixtures-only + sin `plan.md` |

## Remisiones

| Ítem | Destino |
|------|---------|
| Fixture PBI | `forge_pbi/mod.rs` `manifest_md` / sexteto tests |
| Fixture HU | `forge_hu.rs` `register_lab_project` / `aut50_ca5_*` |
| Producto create | `forge_pbi` `tracker_registration_phase`; `forge_hu::run` request |
| Aduana | `linear-tracker-adapter` + md v1.1.2; AUT-294 L3 |
| Patrón verde | `tracker_lifecycle_port::same_verb_input_on_file_and_linear` (`project_id: lab-project-uuid`) |
| Oráculo | `sddia-qa run-cargo-test -- -p execute-process --lib <filtros>` |

## Nota blueprint

No se emite `plan.md`: reparación quirúrgica de helpers de fixture en dos módulos `#[cfg(test)]`. Contrato completo (Ola 0/1, F1–F3, AC-1..5) en este `spec.md`.
