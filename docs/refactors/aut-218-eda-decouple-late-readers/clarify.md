---
feature_name: aut-218-eda-decouple-late-readers
created: "2026-12-10"
process: refactorization
purpose: Estabilización de decisiones D1..D8 — desacople de 6 lectores tardíos EventManagerPort sobre processed (AUT-218; supersede AUT-217)
branch_name: refactor/aut-218-eda-decouple-late-readers
persist_ref: docs/refactors/aut-218-eda-decouple-late-readers
tracker_ref: AUT-218
document_id: PBI-CORE-EDA-DECOUPLE-LATE-READERS
execution_id: "7b27c71f-d807-4bc0-8ff8-dffc0a8215b9"
refinement_execution_id: "b8146b9e-4d40-469b-a25a-c465b290205f"
status: clarificado
norm_ref: features-documentation-pattern
---

# Clarificación — aut-218-eda-decouple-late-readers

## Origen y refinamiento

- Semilla: `PBI-CORE-EDA-DECOUPLE-LATE-READERS` / tracker `AUT-218` / `type: refactor` / `value_class: BLINDAJE` / `effort_est: M`.
- Refine previo: `.SddIA/workspaces/refine-item/b8146b9e-4d40-469b-a25a-c465b290205f/` (`verdict: refined`, `open_questions: []`, `refined_by: mayeuta`).
- Fricción: lectores productivos asumen que el historial `processed` del Event Manager retiene hechos de ciclo (p. ej. `PullRequest_Presented`); el barrido síncrono los elimina.
- Auditoría ancla: `RECON-EVENT-MANAGER-V1.1`, baseline `main @ 6c8276814662b6fc88a4cd888a18fbef411cf9ce`.
- Relación: `supersedes: AUT-217` (paginar `load_domain_ecsts` es insuficiente); `related: AUT-216` (solape de ficheros; coordinación de rama).

## Causa raíz estabilizada

- Tras enrutar, `archive_event_after_sweep` en `eda_bus_topology.rs` (`L898-L920`) purga el evento del bus (pending/headers/`processed`/DLQ vía puerto).
- Consecuencia observada: `accept-pr` / metadatos PBI que buscan `PullRequest_Presented` vía `load_domain_ecsts` reportan falsos `orphan_merge` aunque el PR se presentó correctamente.
- Corolario: cualquier lector “tardío” que trate el store histórico como SSOT de hechos de ciclo es incorrecto por construcción.

## Decisiones estabilizadas (`D1` .. `D8`)

- **D1 (corpus cerrado = 6 módulos):** Alcance operativo = exactamente los 6 call-site clusters del DoR (accept-pr/tracker_pbi_meta, kalma2-bridge, github_bridge, eda_bus, route_domain_core, eda_bus_topology). No se amplía a otros `load_domain_ecsts` del árbol sin reabrir estabilización.
- **D2 (sustitución, no paginación):** Queda invalidado el enfoque `AUT-217`. La remediación es **artefacto soberano en disco** o **consulta a estado vivo** (`list_pending` / `list_dlq` / tracker / GitHub API), nunca historial `processed` como fuente de verdad.
- **D3 (mapa de reemplazo por módulo):**
  1. Presentación PR → `.SddIA/proofs/pr-presented/<tracker_ref>.json` + `validacion.md` + `diff_digest` + estado GitHub.
  2. Kalma2 → PEC/correlación en `.SddIA/proofs`; workspaces; telemetría en `.SddIA/telemetry/{cards,rollups,clusters}/`.
  3. Daemon GitHub bridge → `.SddIA/.dev/github_bridge_state.json` + API GitHub.
  4. Dedup dominio → índices `SddIA/*/index.md` + frontmatter / `x-sddia`.
  5. Dedup fractura → `.SddIA/state/fracture-dedup.json` + `SddIA/core/fracture-signatures.json`.
  6. Tracker Done reconcile → vivos `list_pending`/`list_dlq`, prueba local o estado tracker.
- **D4 (bus = transporte vivo):** Tras el refactor, estos módulos solo usan el bus para colas activas (`pending`/`dlq`) cuando el hecho aún no está materializado; no para reconstrucción histórica.
- **D5 (escritores mínimos in-scope):** Emitir/actualizar las pruebas y ledgers citados (p. ej. desde `delivery-close-cycle` hacia `.SddIA/proofs/pr-presented/` y el ledger del github bridge) es parte del trabajo; no es “feature aparte”.
- **D6 (superficie `tracker_pbi_meta`):** Las tres llamadas locked `L108` / `L148` / `L205` pertenecen al módulo 1. Aunque `L108` (`merged_in_store`) filtra `PullRequest_Merged` y `L148`/`L205` filtran `PullRequest_Presented`, **AC-1 obliga** a erradicar `load_domain_ecsts` sobre `processed` en todo el módulo; el reemplazo de merge usa las mismas fuentes soberanas (prueba/validacion/GitHub) que fije Dedalo en `spec.md`, sin reabrir D2.
- **D7 (ancla topológica L976-L997):** En HEAD actual, `L976-L997` implementa `pending_tracker_sync_failed_for_ref` (único `load_domain_ecsts` de esa unidad), invocado por `tracker_stamp_done_reconciled`. Ambos quedan como **una** unidad de remediación del módulo 6; el nombre simbólico del DoR no fragmenta el alcance.
- **D8 (coordinación `AUT-216`):** `eda_bus_topology.rs` y `route_domain_core.rs` son territorio compartido. Prohibido merge/ejecución en ramas paralelas; serializar con `AUT-216` o integrar en la misma línea de entrega. No bloquea el diseño documental.

## Asunciones de trabajo

- La purga `L898-L920` permanece; no se “arregla” reteniendo `PullRequest_Presented` en `processed`.
- `SddIA/core/fracture-signatures.json` existe y es consumible; el índice `.SddIA/state/fracture-dedup.json` se introduce con retención acotada (detalle en spec).
- El fallback PEC→`.SddIA/proofs` en `kalma2-bridge` `main.rs` `L1079` es precedente a generalizar, no excepción ad hoc.
- Baseline de auditoría y paths locked del refine son SSOT de evidencia; Dedalo no inventa módulos fuera de D1.

## Preguntas abiertas

- Ninguna bloqueante (`open_questions: []` en refine). Detalle de contratos JSON de pruebas/ledgers y DI se fija en `spec.md` / plan sin reabrir D1–D8.

## Bloqueadores

- Ninguno documental. Riesgo operativo: solape de ficheros con `AUT-216` (D8) — coordinación de rama, no gap de requisitos.
