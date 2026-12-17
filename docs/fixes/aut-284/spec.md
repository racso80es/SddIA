---
feature_name: aut-284
created: "2026-12-17"
process: bug-fix
phase: design
branch_name: fix/aut-284
persist_ref: docs/fixes/aut-284
tracker_ref: AUT-284
pbi_ref: AUT-284
execution_id: "32a56a59-ae99-4f32-b914-9cbc40d438ae"
priority: high
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-116
  - AUT-146
friction:
  - GATE_NO_ENV_BYPASS
---

# Spec — AUT-284: migrar `SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE` a DI en `accept_pr_remote_ci`

Entrada: `objectives.md` + semilla orquestador + oráculo rojo `sddia-qa gate-no-env-bypass --json` + código vivo.
Fix quirúrgico en frontera `accept_pr_remote_ci` (+ composición en callers ya legacy). **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; `bug-fix` no exige plan; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / `persist_ref` / `execution_id` / `branch_name` / proceso alineados (instance-root; no legible vía `fs_read` MCP cache-root — consumido por proyección PersistKind::Fix / lectura de diseño) |
| Semilla orquestador | OK — migrar `SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE` en `accept_pr_remote_ci.rs:18` a DI; alinear legado en `gate_no_env_bypass.rs` si procede; gate `--json` verde |
| Código vivo | OK — anclas abajo; violación única confirmada en tipado de diseño |
| Precedentes | OK — AUT-116 (`HumanizedNotifyPort` / 0 `SDDIA_LAB_SKIP_*` en frontera migrada + `LEGACY_SKIP_PENDING_DI` decreciente); AUT-146 (gate CI remoto) |
| `plan.md` | **No emitido** — frontera DI + 2 callers + vacunas; sin blueprint |

Nota MCP 1×N: `fs_*` materializa bajo el `project_root` del piloto (cwd Core / cache workspace). `objectives.md` vive en instance-root `docs/fixes/aut-284/`; este `spec.md` se proyecta al mismo `persist_ref` relativo (PersistKind::Fix / AUT-278). No editar `_agent_handoff.md`.

## Problema

`sddia-qa gate-no-env-bypass` (AUT-116) prohíbe literales `SDDIA_LAB_SKIP_*` en código productivo fuera de `#[cfg(test)]` y fuera de la lista **decreciente** `LEGACY_SKIP_PENDING_DI`.

Estado tipado (Ola 0 / pre-fix):

```json
{"ok":false,"scanned_files":352,"violation_count":1,"violations":[{"path":"SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs","line":18,"snippet":"std::env::var(\"SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE\")"}]}
```

Causa: `lab_skip_remote_pr_ci_gate()` lee el env **dentro** de `accept_pr_remote_ci.rs`, y ese path **no** está en `LEGACY_SKIP_PENDING_DI`. El gate CI remoto (AUT-146) sigue siendo correcto funcionalmente; el defecto es el **bypass vía env en la frontera** (política DI), no la semántica `statusCheckRollup`.

Cadena:

```text
assess_for_accept_merge / assess_remote_pr_ci
  → lab_skip_remote_pr_ci_gate()          ★ std::env::var("SDDIA_LAB_SKIP_…")
  → si truthy: RemoteCiAssessment { ci_green: true, blocked: false, … }
  → si no: gh statusCheckRollup / fail-closed

gate-no-env-bypass scan_file(accept_pr_remote_ci.rs)
  → violación L18 (único rojo del tipado)
```

Callers productivos (composición):

| Caller | Uso |
|--------|-----|
| `accept_pr.rs` ≈ L360 | Fusión Soberana → `assess_for_accept_merge` |
| `pull_request_review.rs` ≈ L749 | handoff PPR → mismo assess |
| Tests | `accept_pr.rs` `aut146_*` (remove_var); `pull_request_review.rs` `aut147_handoff_infers_*` (set_var=1) |

Nota: `accept_pr.rs` y `pull_request_review.rs` **sí** figuran en `LEGACY_SKIP_PENDING_DI` — pueden conservar el puente env→flag temporalmente sin tumbar el gate. `accept_pr_remote_ci.rs` **no** debe añadirse a la lista (sería regresión de la política decreciente).

## Reproducción (locked)

```text
# Desde raíz del repo piloto
sddia-qa gate-no-env-bypass --json
# Pre-fix (rojo): ok=false, violation_count=1,
#   path=SddIA/engine/execute-process/src/engine/accept_pr_remote_ci.rs line=18
# Post-fix (verde): ok=true, violation_count=0
```

Anclas de código (Tekton ancla a símbolos; líneas = tipado al diseño):

| Símbolo / zona | Rol |
|----------------|-----|
| `lab_skip_remote_pr_ci_gate` L17–21 | ★ Lectura env — **eliminar** de esta frontera |
| `assess_remote_pr_ci` L71–75 | Consume skip; early-return lab |
| `assess_for_accept_merge` L210–217 | Wrapper; debe propagar skip inyectado |
| `accept_pr` Fusión ≈ L360 | Composición: resolver skip + llamar assess |
| `pull_request_review::handoff_*` ≈ L749 | Idem composición |
| `LEGACY_SKIP_PENDING_DI` | Lista decreciente — **no** añadir `accept_pr_remote_ci.rs` |
| `is_lab_simulated_pr_url` | Camino lab por URL simulada — **inalterado** |

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Política AUT-116 | Fronteras migradas = 0 literales `SDDIA_LAB_SKIP_*`; resto solo vía lista decreciente. |
| Frontera AUT-146 | Skip lab quedó acoplado a `std::env` dentro del módulo de assess, no inyectado. |
| Gate | Escaneo estático por substring; un solo hit fuera de legacy → `violation_count: 1`. |
| Remedio incorrecto | Meter `accept_pr_remote_ci.rs` en `LEGACY_SKIP_PENDING_DI` (crece la lista; contradice misión DI). |

## Directrices (D1–D6)

| ID | Decisión |
|----|----------|
| **D1** | Migrar la frontera `accept_pr_remote_ci`: **cero** literales `SDDIA_LAB_SKIP_` fuera de `#[cfg(test)]` en ese fichero. Eliminar `lab_skip_remote_pr_ci_gate()` basada en env (o relegarla solo a test helpers sin el literal productivo). |
| **D2** | DI mínima: `assess_remote_pr_ci(repo, pr_url, skip_lab: bool)` y `assess_for_accept_merge(..., skip_lab: bool)` (o struct/`RemoteCiSkipPolicy` con `fn skip(&self) -> bool` si se prefiere simetría AUT-116). El early-return lab usa **solo** el flag inyectado. Semántica post-skip idéntica (ci_green=true, blocked=false, checks=[]). |
| **D3** | Composición en callers: `accept_pr.rs` y `pull_request_review.rs` resuelven `skip_lab` **antes** de llamar. Precedencia: flag explícito en `inputs`/`state` (p. ej. `lab_skip_remote_pr_ci_gate` truthy) **gana**; si ausente, puente legacy `env_truthy("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE")` permitido **solo** en esos módulos ya listados en `LEGACY_SKIP_PENDING_DI`. |
| **D4** | `gate_no_env_bypass.rs`: **no** añadir `accept_pr_remote_ci.rs` a `LEGACY_SKIP_PENDING_DI`. Alinear «si procede» = sin cambio de lista si D1 cierra el rojo; opcional vacuna unittest que un fixture con `SDDIA_LAB_SKIP_*` en path migrado siga violando (ya existe `rejects_sddia_lab_skip_in_migrated_prod_code`). Prohibido hinchar la lista. |
| **D5** | Tests: `aut146_fusion_blocks_without_resolvable_pr` pasa `skip_lab=false` (sin depender de remove_var para el assess). `aut147_handoff_infers_refactor_persist_*` puede seguir con set_var **mientras** el puente env viva en `pull_request_review` (legacy), o migrar el test a flag en inputs/state. Añadir vacuna `aut284_*` en `accept_pr_remote_ci`: skip inyectado true → no bloquea sin PR; false → `remote_pr_unresolvable`. |
| **D6** | Oráculos: (1) `sddia-qa gate-no-env-bypass --json` → `ok: true`, `violation_count: 0`; (2) `sddia-qa run-cargo-test -- -p execute-process --lib aut284` (y regresión `aut146` / handoff afectado). Ola 0: capturar rojo en `{persist_ref}/oracle-red.log` antes del parche. Git solo `skill:git-manager`. KM/`docs/todos/` solo Cúmulo / `Kaizen_Alert_Required`. |

## Contrato de cambio (Tekton)

### L1 — Frontera DI (`accept_pr_remote_ci.rs`)

1. Borrar (o dejar de usar en prod) `lab_skip_remote_pr_ci_gate` con `std::env::var("SDDIA_LAB_SKIP_REMOTE_PR_CI_GATE")`.
2. Firmar assess con `skip_lab: bool` (o port equivalente).
3. `if skip_lab { return Ok(RemoteCiAssessment { ci_green: true, … blocked: false }) }` — comportamiento lab preservado.
4. Resto del rollup / fail-closed / `is_lab_simulated_pr_url` **sin cambios de semántica**.

### L2 — Composición callers

1. Helper local (p. ej. `resolve_lab_skip_remote_pr_ci(inputs, state) -> bool`) en `accept_pr.rs` y/o compartido vía función en módulo legacy; **no** reintroducir el literal env en `accept_pr_remote_ci.rs`.
2. Actualizar L360 (`accept_pr`) y L749 (`pull_request_review`) para pasar el bool.
3. Actualizar firmas de tests que llamen `assess_for_accept_merge` directamente.

### L3 — Gate legado

1. No tocar `LEGACY_SKIP_PENDING_DI` salvo evidencia de otro path nuevo (no prevista).
2. Confirmar oráculo gate verde.

### Fuera de alcance

- Migrar el resto de módulos de `LEGACY_SKIP_PENDING_DI`.
- Cambiar política AUT-146 de checks remotos / friction_ids.
- Sustituir el skip lab por `SDDIA_LAB_MOCK_OUTBOUND` (señal distinta; no requerida).
- Reescritura de `accept-pr.md` más allá de una nota de que el skip llega por DI/composición (opcional, no bloquea AC).

## Acceptance criteria

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | `accept_pr_remote_ci.rs` productivo sin literal `SDDIA_LAB_SKIP_` | `rg` / gate |
| **AC-2** | `assess_*` reciben skip por DI; lab skip=true bypasea; skip=false fail-closed sin PR | `aut284_*` + `aut146_*` |
| **AC-3** | Callers Fusión + handoff PPR compilan y resuelven skip en composición | `cargo test -p execute-process --lib` filtros aut146/aut147/aut284 |
| **AC-4** | `LEGACY_SKIP_PENDING_DI` **no** incluye `accept_pr_remote_ci.rs` | review diff |
| **AC-5** | `sddia-qa gate-no-env-bypass --json` → `ok: true`, `violation_count: 0` | CLI JSON |
| **AC-6** | Semántica CI remoto (pending/failed/unresolvable) intacta con skip=false | tests AUT-146 existentes |

## Orden de forja sugerido

1. Ola 0: materializar `oracle-red.log` (JSON gate rojo).
2. L1 firma + early-return DI; vacunas `aut284_*`.
3. L2 callers + tests de firma.
4. L3 verificar gate verde; no ampliar legacy.
5. `implementation.md` / `execution.md` / `validacion.md` bajo este `persist_ref`.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Olvidar un call site → no compila | Firma nueva obliga al compilador |
| Meter el path en LEGACY «para verde rápido» | D4 / AC-4 lo prohíben explícitamente |
| Test aut147 depende de set_var y el puente se mueve | Preferir flag en inputs/state en el test; si se mantiene set_var, el puente env debe vivir en caller legacy |
| Falso verde del gate por escanear mal | Oráculo JSON `violation_count: 0` + path ausente en violations |

## Veredicto de diseño

**design-ready** — contrato DI quirúrgico suficiente; `plan.md` no requerido.
