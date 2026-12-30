---
feature_name: sddia-audit-contracts
created: "2026-12-30"
updated: "2026-12-30"
process: feature
branch_name: feat/sddia-audit-contracts
persist_ref: docs/features/sddia-audit-contracts
pbi_ref: AUT-355
document_id: PBI-AUD-1
execution_id: "a99cddb6-f73d-431a-8f25-da3882a00846"
refinement_execution_id: "2ad29e52-9bda-4246-914d-92a3d501f78e"
norm_ref: features-documentation-pattern
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: sddia-audit-contracts-pbi-aud-1-satellite-crate
phase: Estabilización de Requisitos
agents: mayeuta
depends_on: []
---

# Objetivos — sddia-audit-contracts

## Misión

Dotar al ecosistema de un **contrato cerrado y verificable** para informes de auditoría recurrente: **`AuditReportPayload`** y **`AuditReportDerived`** (`DerivableState`) en el crate librería satélite **`SddIA/crates/sddia-audit-contracts`**, con JSON Schema **`SddIA/contracts/sddia.audit.report.schema.json`** (`"$id": "sddia.audit.report"`, `schema_version: "1.0.0"`).

**Por qué:** sin payload cerrado (`#[serde(deny_unknown_fields)]`), primitivas léxicas (`RelRepoPath`, `GitSha40`) y derivación determinista, las auditorías no pueden persistirse vía `DualArtifactStore` ni validarse en `sddia-qa verify-contracts-parity`. Hoy no existen el directorio `SddIA/crates/`, el crate, ni el schema; el catálogo de familia tiene 18 schemas y el gate de paridad no conoce `sddia.audit.report`. El título heredado del issue nombra `sddia-core`; la sede efectiva es el crate satélite (Laudo P1–P4, Opción 1b) para preservar `DOMAIN_BLIND`.

## Punto objetivo

> **O-AUD-1:** El crate satélite compila con tipos cerrados, `GitSha40` local y enums de auditoría; `--lib` verde cubre rechazo estricto, DA-2, ejes `1..=4`, independencia de `wave_zero_matrix` y `DerivedMismatch` en los tres veredictos; el schema envelope está en paridad `schemars`; `verify-contracts-parity --json` queda `ok: true`; kernel, `sddia-io`, `execute-process` y `sw-cycle-persist` no se tocan.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Crate librería `SddIA/crates/sddia-audit-contracts` + alta en workspace `SddIA/Cargo.toml` | Alojar el contrato o `GitSha40` en `sddia-core` |
| `AuditReportPayload` + `AuditReportDerived` + `WaveZeroMatrix` cerrados | Strings libres en `audit_kind` / `severity` / `category` / `layer` / `effort_est` / `verdict` |
| Reutilizar `RelRepoPath::parse`, `Slug::parse`, `DerivableState`, `ArtifactEnvelope<P, D>` **sin mutar** `sddia-core` | Añadir serde/JsonSchema a primitivas del kernel |
| `GitSha40` local (40 hex minúsculas; rechaza simbólicos) | Dependencia o reexport desde `sw-cycle-persist` |
| Schema envelope Draft 2020-12 + fila en `contracts-contract.md` + conexión en `verify-contracts-parity` | Emisor nuevo dentro de `sddia-io` |
| Tests `--lib` del satélite; paridad; KA-TOR-01 sin conteo mágico | Writers de auditoría, handlers o deps en `execute-process` |
| `narrative_md` en `.md` hermano (`narrative_sha256`) | Incrustar narrativa en el payload JSON |

## Contrato estabilizado (P1–P4)

### P1 — `AuditReportPayload` + `AuditReportDerived`

- `schema_version`: exacto `"1.0.0"`.
- `audit_kind`: `system_deep_audit` \| `wave_zero_probe` (`snake_case`).
- `profile_or_initiative`: `Slug` kebab-case; perfiles `red-team-security` \| `constitutional-drift` \| `pruning-man30` \| `lab-meta-telemetry` o `initiative_id`.
- `base_head_sha`: `GitSha40` local.
- `findings[]`: `id` no vacío; `severity` `critical|high|medium|low`; `category` `security|contract_drift|dead_code|coupling|telemetry`; `invariant_ref`; `location` (`path` relativa válida, `line_start >= 1`, `line_end >= line_start`); `evidence`; `recommended_action`.
- `pbi_candidates[]`: `title`; `layer` `core|engine|capsule|genome`; `effort_est` exacto `S|M`; `linked_findings`; `acceptance_hint`.
- `wave_zero_matrix`: opcional. `unverified_gaps: Vec<String>`.
- Derivado: `counts_by_severity` + `total_findings` + `verdict` (`AUDIT_OK|AUDIT_PARTIAL|AUDIT_FINDINGS`).
- Regla: `total_findings > 0` → `AUDIT_FINDINGS`; si no, gaps no vacíos → `AUDIT_PARTIAL`; si no → `AUDIT_OK`. Discrepancia → `DerivedMismatch`.

### P2 — `WaveZeroMatrix`

- `initiative_id: Slug`; `constitution_ref` (`RelRepoPath` o ID de documento; 0 absolutas); `axes` (`1..=4`: `id`, `title`, `objective`, `summary`, `coupled_paths` relativas, `linked_findings`); `pbi_sequence`.
- Informativo: no altera conteos ni veredicto.

### P3 — Sede

- Satélite + `schemars` en su `Cargo.toml`.
- `0` `sddia-core` / `0 B` `sddia-io` / `0` `execute-process` / `0` acoplamiento `sw-cycle-persist`.
- Blast radius esperado: binario `sddia-qa`.

### P4 — Schema

- Fichero `SddIA/contracts/sddia.audit.report.schema.json`.
- Envelope completo persistible vía `DualArtifactStore` (compatibilidad de tipos; este corte no cablea writers).
- `$id` `sddia.audit.report` | `1.0.0` | Draft 2020-12 | `additionalProperties: false`.

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Crate satélite con tipos cerrados y primitivas reutilizadas sin mutar kernel | AC-1 |
| **O2** | Oráculo `--lib` de rechazo, DA-2, ejes, wave-zero y DerivedMismatch | AC-2 |
| **O3** | Schema envelope + paridad `schemars` conectada | AC-3 |
| **O4** | Gate de paridad verde + cápsulas saneadas | AC-4 |
| **O5** | Barreras de jurisdicción (kernel / io / orquestador / códice) | AC-5 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | Crate satélite `SddIA/crates/sddia-audit-contracts` compilando con `AuditReportPayload`, `AuditReportDerived`, `WaveZeroMatrix`, `GitSha40` local y todos los enums cerrados (`#[serde(deny_unknown_fields)]`), reutilizando `RelRepoPath`, `Slug`, `DerivableState` y `ArtifactEnvelope<P, D>` de `sddia-core`. |
| **AC-2** | `cargo test -p sddia-audit-contracts --lib` en verde (`RUSTFLAGS="-Dwarnings"`, `--manifest-path SddIA/Cargo.toml`), cubriendo: rechazo de campos desconocidos, rechazo de rutas absolutas (DA-2) y SHAs simbólicos, rechazo de `line_start < 1` o `line_end < line_start`, validación `axes` (`1..=4`), independencia de `wave_zero_matrix` en `DerivableState`, y detección de `DerivedMismatch` en los 3 estados de `AuditVerdict`. |
| **AC-3** | JSON Schema `SddIA/contracts/sddia.audit.report.schema.json` (`"$id": "sddia.audit.report"`, `schema_version: "1.0.0"`, Draft 2020-12, `additionalProperties: false`, envelope completo) generado con `schemars` desde `sddia-audit-contracts` y conectado en `SddIA/tools/sddia-qa/src/verify_contracts_parity.rs`. |
| **AC-4** | `sddia-qa verify-contracts-parity --json` retorna `ok: true` (`exitCode: 0`) e invariante `KA-TOR-01` cumplido (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |
| **AC-5** | `0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/`, `0` cambios en `SddIA/engine/execute-process/` y `0` acoplamiento con `sw-cycle-persist`. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-355** (Linear; canal `.SddIA/state/tracker-outbound/AUT-355.jsonl`) |
| Semilla | **PBI-AUD-1** refinada (`refine-item` `2ad29e52-9bda-4246-914d-92a3d501f78e`, verdict `refined`) |
| Dependencias | ninguna |
| Hueco vivo | `SddIA/crates/` inexistente; schema ausente; paridad ignora `sddia.audit.report`; workspace sin miembro `crates/*` |
| Fisura Filtro A | `RelRepoPath` no serializa; `0` cambios en kernel obliga a wrapper en el satélite |
| Baseline DoR | `4902a985` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `a99cddb6-f73d-431a-8f25-da3882a00846` |

## No objetivos

- Mutar `sddia-core`, crecer `sddia-io` o tocar `execute-process`.
- Acoplar o importar `GitSha40` desde `sw-cycle-persist`.
- Cablear persistencia/orquestación de auditorías (writers, handlers, procesos).
- Incrustar `narrative_md` en el JSON de estado.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- Ninguna PBI bloqueante (`depends_on: []`).
- SSOT de consumo: `RelRepoPath`, `Slug`, `DerivableState`, `ArtifactEnvelope<P, D>`, `DualArtifactStore` (referencia), `verify-contracts-parity`, `contracts-contract.md`.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
