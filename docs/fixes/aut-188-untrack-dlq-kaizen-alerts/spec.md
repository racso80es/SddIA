---
feature_name: aut-188-untrack-dlq-kaizen-alerts
created: "2026-12-08"
process: bug-fix
phase: design
branch_name: fix/aut-188-untrack-dlq-kaizen-alerts
persist_ref: docs/fixes/aut-188-untrack-dlq-kaizen-alerts
document_id: PBI-CORE-UNTRACK-DLQ-KAIZEN-ALERTS
tracker_ref: AUT-188
related:
  - AUT-180
  - AUT-182
  - AUT-183
  - AUT-141
  - AUT-117
execution_id: "016fe3ee-6e00-49c1-a18f-c75b21e18238"
refinement_execution_id: "dc5a6f27-4f5d-4a93-88fd-bf14eb56ca94"
refined_by: mayeuta
priority: medium
effort_est: S
value_class: HIGIENE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
---

# Spec — AUT-188: desindexar `dlq-kaizen-alerts.json` (estado de instancia)

Entrada: `objectives.md` + semilla refinada `PBI-CORE-UNTRACK-DLQ-KAIZEN-ALERTS` / tracker **AUT-188**.
Fix quirúrgico de higiene Git + coherencia PPR. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; este `spec.md` es contrato suficiente para Tekton.

## Problema

`.SddIA/state/dlq-kaizen-alerts.json` es estado operativo de instancia escrito por `ProdDlqAlertSink` (`dlq_kaizen_alert.rs`, `ALERTS_STATE_REL`), pero está **versionado** y **ausente** de `.gitignore`. Cada alerta DLQ ensucia el worktree (`M .SddIA/state/dlq-kaizen-alerts.json`) y obliga a `pull-request-review` a restaurarlo desde `HEAD` vía `restore_ppr_ephemeral_state` / allowlist `PPR_EPHEMERAL_STATE_PATHS`.

Impacto:

1. Worktree sucio entre ciclos (fricción `dirty-worktree` / ruido en audits).
2. Riesgo de commitear estado de instancia en PRs (violación DA-2).
3. Pérdida del registro anti-duplicado de alertas al `git restore --source=HEAD` en el cierre PPR (AUT-141 AC-3 trató el síntoma, no la causa).

## Reproducción (locked)

1. Provocar una alerta DLQ Kaizen (escritura de `ProdDlqAlertSink` → `.SddIA/state/dlq-kaizen-alerts.json`).
2. `git status --porcelain` muestra `M .SddIA/state/dlq-kaizen-alerts.json`.
3. PPR depende de `restore_ppr_ephemeral_state` (allowlist `PPR_EPHEMERAL_STATE_PATHS`) para devolverlo a `HEAD` y descarta así el estado de alerta acumulado.

Testigo de fricción recurrente: audits/PRs previos (`AUT-178` porcelain, `AUT-125` worktree hygiene).

## Causa raíz

| Pieza | Hecho verificado en árbol |
|-------|---------------------------|
| Escritor | `ProdDlqAlertSink` lee/escribe `.SddIA/state/dlq-kaizen-alerts.json` (`dlq_kaizen_alert.rs` L12, L35–70). |
| `.gitignore` | Cubre `.SddIA/state/active-executions.json` (+ `.tmp`) y `tracker-outbound/` (L36–38); **no** incluye `dlq-kaizen-alerts.json`. |
| Índice | El fichero está tracked en Git → toda mutación aparece como `M`. |
| PPR | `PPR_EPHEMERAL_STATE_PATHS = &[".SddIA/state/dlq-kaizen-alerts.json"]` (`pull_request_review.rs` L208). |
| Restore | `restore_ppr_ephemeral_state` hace `git ls-files` + `git restore --source=HEAD --worktree` (L210–246); invocado desde `residual_runner` post-PPR (L1340). |
| Vacuna | `restore_ppr_ephemeral_state_cleans_dirty_tracked_alerts` (L1199–1228) **exige** restore a contenido de HEAD → codifica el contrato AUT-141, incompatible con estado local durable. |

Cadena causal:

```text
ProdDlqAlertSink.mark_alerted
  → muta .SddIA/state/dlq-kaizen-alerts.json (tracked)
  → porcelain: M
  → PPR finally: restore_ppr_ephemeral_state
  → git restore --source=HEAD
  → se pierde el mapa signatures anti-duplicado local
```

Contraste: `active-executions.json` ya está ignorado (mismo bloque `.SddIA/state/`); este fichero quedó fuera del genoma de exclusión.

## Directrices (D1–D4)

| ID | Decisión |
|----|----------|
| **D1** | Tratar `dlq-kaizen-alerts.json` como estado de instancia (paridad con `active-executions.json`): entrada en `.gitignore` de raíz. |
| **D2** | Desindexar con `git rm --cached` (vía `skill:git-manager`); el fichero **permanece en disco**; `ProdDlqAlertSink` no cambia de ruta ni de schema. |
| **D3** | Vaciar / retirar la ruta de `PPR_EPHEMERAL_STATE_PATHS`. `restore_ppr_ephemeral_state` deja de restaurar alertas desde HEAD (allowlist vacía o sin esa entrada; la función puede seguir existiendo como no-op seguro). |
| **D4** | Adaptar la vacuna `restore_ppr_ephemeral_state_cleans_dirty_tracked_alerts` al nuevo contrato; oráculos `--lib` vía `sddia-qa run-cargo-test`; paridad `KA-TOR-01`; `0` violaciones DA-2 en el diff de entrega. |

## Solución

### L1 — Ignorar (AC-1)

Añadir al bloque de estado de instancia en `.gitignore` (junto a `active-executions.json`):

```gitignore
.SddIA/state/dlq-kaizen-alerts.json
```

Comentario breve anclando DA-2 / anti-duplicado DLQ (`AUT-117`/`AUT-188`).

### L2 — Desindexar sin pérdida (AC-2)

1. `git rm --cached -- .SddIA/state/dlq-kaizen-alerts.json` (cápsula `skill:git-manager`; no borrar el working tree).
2. Verificar en disco: fichero sigue legible; `ProdDlqAlertSink::{already_alerted,mark_alerted}` sin cambios de path.
3. Commit de higiene junto al resto del fix (un commit o commits atómicos por tarea si Tekton emite `plan` local; **este diseño no exige** `plan.md`).

### L3 — PPR coherente (AC-3)

En `pull_request_review.rs`:

```text
PPR_EPHEMERAL_STATE_PATHS: &[&str] = &[];  // o retirar la única entrada
```

Efectos:

- `restore_ppr_ephemeral_state` → `restored: []` (no toca alertas).
- Contenido local de alertas sobrevive al cierre PPR.
- `residual_runner` L1340 puede seguir llamando el helper (no-op); no hace falta retirar el call-site salvo limpieza opcional.

**Vacuna:** reescribir `restore_ppr_ephemeral_state_cleans_dirty_tracked_alerts` para el contrato nuevo. Opciones canónicas (elegir una, preferir la más explícita):

| Opción | Expectativa |
|--------|-------------|
| **A (preferida)** | Con allowlist vacía + fichero dirty en disco → `restored` vacío y contenido dirty **intact** (no restore). |
| **B** | Afirmar que `PPR_EPHEMERAL_STATE_PATHS` no contiene `dlq-kaizen-alerts.json` + smoke de restore no-op. |

Renombrar el test si el nombre miente (`…_cleans_dirty_tracked_alerts` → p. ej. `…_skips_unlisted_or_empty_allowlist`).

### L4 — Oráculos e higiene (AC-4)

| Oráculo | Comando / gate |
|---------|----------------|
| Vacunas unitarias | `sddia-qa run-cargo-test` sobre crate `execute-process` `--lib` (filtros del test PPR ephemeral + DLQ sink si aplica). **Prohibido** `--test` / `bash` crudo en MCP. |
| Paridad binaria | `KA-TOR-01`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. |
| DA-2 | Diff `origin/main...HEAD`: **0** paths versionados bajo `.SddIA/` (el untrack del JSON es el objetivo; no re-añadir estado). |
| check-ignore | `git check-ignore -v .SddIA/state/dlq-kaizen-alerts.json` resuelve contra `.gitignore` de raíz. |

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `.SddIA/state/dlq-kaizen-alerts.json` figura en `.gitignore` junto a `.SddIA/state/active-executions.json`. | `git check-ignore -v` → regla en `.gitignore` raíz. |
| **AC-2** | Sale del índice (`git rm --cached`) conservándose en disco; `ProdDlqAlertSink` sigue leyendo/escribiendo la misma ruta. | `git ls-files` vacío para la ruta; fichero existe en WT; tests sink / smoke lectura-escritura. |
| **AC-3** | `PPR_EPHEMERAL_STATE_PATHS` / `restore_ppr_ephemeral_state` no restauran alertas desde HEAD; vacuna adaptada. | Test `--lib` adaptado: dirty intact + `restored` sin esa ruta. |
| **AC-4** | Vacunas `--lib` vía `sddia-qa run-cargo-test` con `0` fallos; `KA-TOR-01` limpio; `0` violaciones DA-2. | Salida QA + paridad + `git diff --name-only origin/main...HEAD` sin `.SddIA/**` versionado. |

## Fuera de alcance

- Cambiar schema `dlq-kaizen-alerts/1.0`, ruta `ALERTS_STATE_REL` o lógica de firma/`Kaizen_Alert_Required`.
- Migrar el estado a otra store (redb, etc.).
- Ampliar `PPR_EPHEMERAL_STATE_PATHS` con otras rutas.
- Mutar genoma bajo `SddIA/process/`, `norms/`, `agents/` (Forja).
- Semillas Kaizen en `docs/todos/` (solo `agent:cumulo` / `Kaizen_Alert_Required`).
- Reescribir `{persist}/_agent_handoff.md` entero.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `.gitignore` | Añadir `.SddIA/state/dlq-kaizen-alerts.json` junto a `active-executions.json`. |
| Índice Git | `git rm --cached` de `.SddIA/state/dlq-kaizen-alerts.json` (fichero permanece en disco). |
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | Vaciar allowlist `PPR_EPHEMERAL_STATE_PATHS`; adaptar vacuna L1199–1228. |
| `docs/fixes/aut-188-untrack-dlq-kaizen-alerts/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores. |

**No tocar (salvo regresión):** `dlq_kaizen_alert.rs` (path/sink), call-site `residual_runner.rs` L1340 (tolerado como no-op).

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | `PBI-CORE-UNTRACK-DLQ-KAIZEN-ALERTS` / **AUT-188** |
| Sink / estado | `AUT-117` (`ProdDlqAlertSink`) |
| Restore PPR (legado) | `AUT-141` AC-3 — supersedido para esta ruta |
| Relacionados | `AUT-180`, `AUT-182`, `AUT-183` |
| Aislamiento instancia | **DA-2** |
| Tormenta / impacto binario | `KA-TOR-01` (rebuild `execute-process` tras cambio Rust) |
| Evidencia locked | `PPR_EPHEMERAL_STATE_PATHS`, `restore_ppr_ephemeral_state`, vacuna L1199–1228, `.gitignore` L36–38 |

## Nota blueprint

No se emite `plan.md`: cambio acotado (gitignore + untrack + allowlist PPR + vacuna). Contrato completo en este `spec.md`.

## Nota canal Linear

Cuerpo del issue **AUT-188** no materializado en esta sesión vía adaptador Linear/MCP (herramientas de fetch rechazadas). Diseño anclado en semilla inyectada + `objectives.md` + evidencia de código locked; sin inventar campos tracker adicionales.
)
