---
feature_name: aut-260
created: "2026-12-16"
process: bug-fix
phase: design
branch_name: fix/aut-260
persist_ref: docs/fixes/aut-260
tracker_ref: AUT-260
execution_id: "0fdf6a54-ddcb-4d34-8224-3050c9e5c8ca"
priority: high
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-165
  - AUT-208
  - AUT-209
  - AUT-225
  - AUT-242
  - AUT-247
---

# Spec — AUT-260: alinear `map_friction_code` en friction_cluster con pareto + test reactivo

Entrada: `objectives.md` + semilla orquestador (clasificación + vacuna Raw_Execution_Finished).
Fix quirúrgico en `sddia-telemetry-rollup`. **No** se emite `plan.md`: un módulo de producto + tests; sin blueprint genómico ni mutación de proceso.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / `persist_ref` / `branch_name` / `execution_id` alineados |
| Semilla orquestador | OK — alinear `map_friction_code` en `friction_cluster.rs` con `pareto.rs` + test reactivo `Raw_Execution_Finished` |
| Código vivo | OK — `pareto.rs` `normalize_friction_entry` + `friction_pareto`; `friction_cluster.rs` `accumulate_friction_clusters` / `evaluate_and_emit`; `sddia_io::map_friction_code`; disparo reactivo `evaluate_telemetry_friction_cluster` (`telemetry_reactive.rs`) |
| Precedentes | OK — AUT-209 / AUT-225 (reclassify Unclassified en Pareto); AUT-165 / AUT-208 (cluster reactivo) |
| `plan.md` | **No emitido** — touchpoint único de lógica + vacuna en el mismo crate |

Nota MCP 1×N: `fs_*` del `sddia-workspace-server` materializa bajo el `project_root` del piloto (cwd Core / cache workspace). `objectives.md` vive en instance-root `docs/fixes/aut-260/`; este `spec.md` se escribe vía MCP en el mismo `persist_ref` relativo. Runtime/PPR proyecta PersistKind::Fix — no editar `_agent_handoff.md`.

## Problema

`friction_pareto` (`pareto.rs`) **reclasifica** entradas `FrictionCodeDto::Unclassified` con `sddia_io::map_friction_code(&raw)` vía `normalize_friction_entry` **antes** de agrupar. `accumulate_friction_clusters` (`friction_cluster.rs`) usa `code_key(f.code, &f.raw_code)` **sin** esa normalización.

Consecuencia en el camino reactivo `Raw_Execution_Finished` → `evaluate_telemetry_friction_cluster` → `TelemetryRollupEngine::evaluate_friction_clusters` → `evaluate_and_emit`:

- Raws clasificables (corpus AUT-225 / AUT-209) quedan en bucket `UNCLASSIFIED` + `raw_code` distinto.
- No se acumula umbral sobre el código canónico → falsos negativos de `Kaizen_Friction_Cluster_Detected`.
- Pareto e informes de ventana/ítem ya muestran el código mapeado → **divergencia** entre rollup batch y alarma reactiva.

## Reproducción (locked)

```text
# Oráculo unitario (rojo esperado pre-fix en friction_cluster):
# 3 runs en ventana 24h con code=Unclassified y raw clasificable idéntico
# (p.ej. "diff material sin evolution correlacionada" → EVOL_MATERIAL_UNREGISTERED).
sddia-qa run-cargo-test -- -p sddia-telemetry-rollup --lib \
  aut260_cluster_reclassifies_unclassified_like_pareto
# Esperado (rojo pre-fix): hits vacíos o friction_code=UNCLASSIFIED;
# post-fix: 1 hit con código canónico (no UNCLASSIFIED).

# Contraste ya verde (Pareto sí normaliza):
sddia-qa run-cargo-test -- -p sddia-telemetry-rollup --lib \
  aut209_reclassifies_unclassified_corpus \
  aut225_rollup_20261211_friction_pareto_zero_unclassified
```

Ola 0 (Tekton): capturar rojo del nuevo `aut260_*` → `{persist_ref}/oracle-red.log` **antes** del parche (KZ-PRM-01).

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Pareto | `normalize_friction_entry`: si `code == Unclassified` → `map_friction_code(&raw)`; luego `code_key(norm.code, &norm.raw_code)`. |
| Cluster | `accumulate_friction_clusters` itera `r.friction_codes` y llama `code_key(f.code, &f.raw_code)` **directo** — sin `map_friction_code`. |
| Camino reactivo | `evaluate_telemetry_friction_cluster` ancla `finished_at_utc` del payload `Raw_Execution_Finished` y delega en el engine; no reclasifica en execute-process. |
| Duplicación | `code_key` está copiado en ambos módulos; el desvío funcional es solo la ausencia de normalize en cluster. |

```text
Raw_Execution_Finished
  → evaluate_telemetry_friction_cluster
  → evaluate_and_emit → accumulate_friction_clusters
  → code_key(Unclassified, raw)     ★ sin map_friction_code
  → buckets fragmentados / umbral no alcanza código canónico

friction_pareto
  → normalize_friction_entry → map_friction_code(raw)
  → code_key(mapped, …)             ✓
```

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1** | En `accumulate_friction_clusters`, aplicar la **misma** semántica que `pareto::normalize_friction_entry` antes de `code_key` (Unclassified → `map_friction_code`; resto intacto). |
| **D2** | Preferir **helper compartido** en el crate (p. ej. `engine::friction_normalize` o función `pub(crate)` usada por pareto + cluster) para evitar nuevo drift; aceptable duplicar el cuerpo de 4 líneas **solo** si Tekton documenta laudo y añade assert de paridad en test. |
| **D3** | No cambiar `map_friction_code` / catálogo `sddia_io` salvo bug demostrado; no tocar dedupe FS, umbral/ventana default, ni sink Kaizen. |
| **D4** | Vacuna `aut260_*` en `sddia-telemetry-rollup` (`friction_cluster` tests o módulo test del engine): ≥3 telemetrías en ventana con `Unclassified` + raw clasificable → `evaluate_and_emit` emite 1 hit con `friction_code` canónico (wire JSON, p.ej. `EVOL_MATERIAL_UNREGISTERED`), `raw_code` coherente con clave post-normalize, y señal `Kaizen_Friction_Cluster_Detected`. Enmarcar el estímulo como el que alimenta el suscriptor `Raw_Execution_Finished` (comentario / nombre de test). |
| **D5** | Alcance = rollup cluster + tests del crate. Cambios en `telemetry_reactive.rs` **fuera** salvo regresión demostrada en Ola 1 (el handler ya delega). KM: Tekton/Argos no escriben `docs/todos/`. |

## Solución

### L1 — Normalizar en accumulate (AC-1, AC-2)

1. Introducir (o reutilizar) `normalize_friction_entry` idéntico a Pareto.
2. En `accumulate_friction_clusters`: `let norm = normalize_friction_entry(f); let key = code_key(norm.code, &norm.raw_code);`.
3. Conservar orden estable / `dedupe_key` / umbral / ventana.

### L2 — Vacuna reactiva `aut260_*` (AC-3, AC-4)

1. Test `--lib` con FakeKaizenSignalSink + FakeFrictionClusterDedupe + `FrictionClusterConfig::default()`.
2. Corpus mínimo: raw que `map_friction_code` mapea (p.ej. AUT-209) o subset AUT-225; **prohibido** raw que siga Unclassified.
3. Asserts: `hits.len() == 1`, `hits[0].friction_code != "UNCLASSIFIED"`, igual al wire del DTO mapeado; `sink.signals()[0].kind == "Kaizen_Friction_Cluster_Detected"`.
4. Opcional same-file: assert de paridad `friction_pareto` vs cluster key sobre el mismo corpus (blindaje anti-drift).

### L3 — Verificación (Tekton / Argos)

| Paso | Comando |
|------|---------|
| Ola 0 | filtro `aut260_` → `oracle-red.log` |
| Ola 1 | `aut260_*` + `aut209_*` / `aut225_*` / `ac_cluster_*` verdes |
| Regresión | `sddia-qa run-cargo-test -- -p sddia-telemetry-rollup --lib` |

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | `accumulate_friction_clusters` reclasifica `Unclassified` con `map_friction_code` igual que Pareto. | review + test |
| **AC-2** | Entradas ya clasificadas no se remapean. | review / test negativo breve |
| **AC-3** | `aut260_*`: 3× mismo raw clasificable Unclassified en ventana → 1 emisión cluster con código canónico (no `UNCLASSIFIED`). | `--lib` |
| **AC-4** | Señal `Kaizen_Friction_Cluster_Detected`; dedupe_key estable post-normalize. | fake sink/dedupe |
| **AC-5** | Sin cambios de umbral/ventana/FS dedupe; sin `#[ignore]`; sin semillas `docs/todos/` desde Tekton/Argos. | diff |
| **AC-6** | Suite `--lib` del crate verde; porcelain sin colaterales atribuibles. | `sddia-qa` + git |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/sddia-telemetry-rollup/src/engine/friction_cluster.rs` | normalize antes de `code_key` + tests `aut260_*` |
| `SddIA/engine/sddia-telemetry-rollup/src/engine/pareto.rs` y/o módulo helper | Extraer/compartir `normalize_friction_entry` (D2) |
| `docs/fixes/aut-260/` | `oracle-red.log`, `implementation.md`, `execution.md`, `validacion.md` en fases posteriores |

## Fuera de alcance

- Ampliar catálogo `map_friction_code` / nuevos `FrictionCodeDto`.
- Reabrir AUT-208 (payload plano observe), AUT-242/247 (filenames dedupe).
- Mover agregación a execute-process o cambiar suscripciones EDA.
- Forja genómica / entity-manager / normas.
- Editar `_agent_handoff.md` (runtime).

## Riesgos / no-regresión

- Tras reclasificar, `dedupe_key` deja de usar `UNCLASSIFIED\|raw\|…` para esos raws → posibles **re-emisiones** one-shot vs atestaciones legadas; aceptable (corrige falso negativo). Documentar en `implementation.md`.
- Raws que sigan Unclassified tras `map_friction_code` conservan `raw_code` en la clave (comportamiento actual de `code_key`).
- No debilitar tests `ac_cluster_*` existentes (usan códigos ya clasificados).

## Dependencias

| Ítem | Relación |
|------|----------|
| `sddia_io::map_friction_code` | SSOT de clasificación |
| AUT-209 / AUT-225 | corpus / precedente Pareto |
| AUT-165 / AUT-208 | camino reactivo cluster |
| `FakeKaizenSignalSink` / `FakeFrictionClusterDedupe` | harness tests |

## Remisiones

| Ítem | Destino |
|------|---------|
| Normalize Pareto | `pareto.rs` `normalize_friction_entry` / `friction_pareto` |
| Accumulate defectuoso | `friction_cluster.rs` `accumulate_friction_clusters` |
| Engine reactivo | `rollup.rs` `evaluate_friction_clusters` |
| Handler REF | `telemetry_reactive.rs` `evaluate_telemetry_friction_cluster` |
| Mapper | `sddia-io` `execution_telemetry_contracts.rs` `map_friction_code` |
| Oráculo | `sddia-qa run-cargo-test -- -p sddia-telemetry-rollup --lib` |

## Artefactos de diseño

Emitidos en esta fase: `spec.md` (este). `plan.md` no requerido.
