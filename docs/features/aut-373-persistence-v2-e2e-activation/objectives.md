---
feature_name: aut-373-persistence-v2-e2e-activation
created: "2027-01-01"
updated: "2027-01-01"
process: feature
purpose: "Objetivos estabilizados de AUT-373 (PBI-4e): suite E2E de convivencia V1ReadOnly / V2Strict, activación v2 por defecto y validación Cerbero R2 seal"
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-373-persistence-v2-e2e-activation
persist_ref: docs/features/aut-373-persistence-v2-e2e-activation
pbi_ref: AUT-373
tracker_ref: AUT-373
refinement_execution_id: "8e83cb6e-b981-4e8c-9213-2382e097cc80"
norm_ref: features-documentation-pattern
value_class: FIABILIDAD
effort_est: S
priority: medium
mayeuta_verdict: ok
audit_source: .SddIA/audits/1970-01/9c8b5eb8-0dc5-46ba-b897-35ac4bd4bf6e/audit-report.json
audit_findings:
  - WZ-E1-02
  - WZ-E2-04
  - WZ-E3-01
depends_on:
  - AUT-372
enables:
  - PBI-5
execution_id: "bb169870-1af0-4d82-ad3a-5bfc23e6ac2d"
status: requisitos-estabilizados
---
# Objetivos — aut-373-persistence-v2-e2e-activation

## Misión

Persistencia v2 (**PBI-4e**, hallazgos `WZ-E1-02`, `WZ-E2-04` y `WZ-E3-01`): consolidar la suite E2E de convivencia `V1ReadOnly` / `V2Strict`, activar la emisión v2 por defecto en expedientes nuevos (levantando la guarda de transición de AUT-370), completar el ciclo v2 de `feature` y `bug-fix` con escritores duales de `plan`/`execution`, certificar Barrera P7 y `KA-TOR-01`, y verificar el grant Cerbero R2 `tool:sw-cycle-persist#seal`.

**Por qué:** AUT-370 dejó génesis v2 bajo opt-in y default V1. AUT-371 y AUT-372 cerraron gates y sello v2. Sin default v2, sin pares `plan`/`execution` y sin suite E2E, Bloque 2 no puede certificar convivencia ni habilitar PBI-5.

## Objetivos

| ID | Objetivo | Métrica |
|----|----------|---------|
| **O-1** | Suite E2E de convivencia | Ciclos completos `feature` y `bug-fix` en `V2Strict`, fixtures `V1ReadOnly` y alias `docs/refactor/` en verde (AC-1) |
| **O-2** | Activación v2 por defecto | Expedientes nuevos emiten pares v2, sello criptográfico y gates binarios verdes de extremo a extremo (AC-2) |
| **O-3** | Escritores duales de ciclo | En `V2Strict`, `plan` y `execution` emiten par `{json,md}`; un `.md` huérfano falla `MixedSchemaVersion` |
| **O-4** | Grant Cerbero R2 `seal` | Pruebas deterministas deny/allow de `tool:sw-cycle-persist#seal` y `verify-contracts-parity --json` verde (AC-3) |
| **O-5** | Barrera P7 y `KA-TOR-01` | `0` cambios en `sddia-core/`, `0 B` en `sddia-io/`, `0` handlers/deps nuevas; `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (AC-4) |

## Alcance

**Dentro:**

- Default de génesis v2 en censo `New` (`resolve_genesis_schema_from` / `workspace_init`).
- Escritores duales de `plan` y `execution` en época `V2Strict` (Dedalo, Tekton, proyección MCP).
- Suite E2E/integración: ciclo `objectives` → `spec`/`plan`/`execution` → `validacion` → `diff_seal` → `delivery_close` → `accept_pr` en `feature` y `bug-fix`.
- Regresión de fixtures `V1ReadOnly` (`fixture-lab-done-gate-lab` y equivalentes) y alias `docs/refactor/`.
- Verificación del grant `tool:sw-cycle-persist#seal` en pruebas y contratos en paridad.
- Auditoría de cierre de Bloque 2: Barrera P7 + `KA-TOR-01`.
- Este expediente permanece V1 (`clarify.md` + `objectives.md`, sin `objectives.json`).

**Fuera:**

- PBI-5 (retirada de scraping textual).
- `WZ-TEL-01` / `wave-zero-probe.md`.
- Conversión de históricos v1, incluido este `persist_ref`.
- `SddIA/sddia-core/`, `SddIA/sddia-io/`, handlers o deps nuevas en `execute-process/Cargo.toml`.
- Semillas Kaizen en `docs/todos/`.
- Grant `seal` implícito por `filesystem-ops` o a agentes de ciclo.

## Criterios de aceptación

AC-1 a AC-4 y oráculos de cierre detallados en `clarify.md` (sección **D4**); decisiones vinculantes en **D3** y handoff técnico a Dedalo en **D6**.

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-373** (Linear; canal `.SddIA/state/tracker-outbound/AUT-373.jsonl`) |
| Semilla | PBI refinado (`refine-item` `8e83cb6e-b981-4e8c-9213-2382e097cc80`, verdict `refined`, `open_questions: []`) |
| Dependencia | **AUT-372** APTO; `accept-pr` 2027-01-01T14:32:06Z |
| Hueco vivo | Default de génesis sigue V1; escritores de `plan`/`execution` siguen solo-`.md`; no hay suite E2E v1/v2 |
| Baseline de semilla | `02fe1e0f` (locked); `HEAD` de esta fase `a54f8722` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `bb169870-1af0-4d82-ad3a-5bfc23e6ac2d` |
| `persist_ref` tipado | `docs/features/aut-373-persistence-v2-e2e-activation` (`PersistKind::Feature`) |

## Dependencias

- **AUT-372** — PBI-4d cerrado APTO (`docs/features/aut-372-diff-seal-v2`).
- Custodia previa: AUT-370 (productores v2 opt-in) y AUT-371 (gates binarios), ambos APTO.
- Habilita **PBI-5**.
- SSOT: `features-documentation-pattern` 1.3.0, `epoch_io.rs`, `epoch.rs`, `cerbero_di_rbac.rs`, procesos `feature` / `bug-fix`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter).
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`.
- Materialización del piloto solo vía MCP `sddia-workspace-server`.
