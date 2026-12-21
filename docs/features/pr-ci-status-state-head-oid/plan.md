---
feature_name: pr-ci-status-state-head-oid
created: "2026-12-21"
updated: "2026-12-21"
process: feature
branch_name: feat/pr-ci-status-state-head-oid
persist_ref: docs/features/pr-ci-status-state-head-oid
pbi_ref: AUT-314
document_id: AUT-314
uuid: c7e4a91b-3f28-4d6a-9b15-8a2e6f0d4c73
execution_id: "6ff11c3a-928c-47cd-81f8-5a5440006065"
refinement_execution_id: "9aee1fcb-ecb0-4983-9af7-3f1192fdbc67"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: blueprint-ready
phases:
  - id: T0-remote-ci-identity-fields
    status: done
    intent: Struct + gh --json ampliado + extract_pr_identity + early-returns None + tests engine
  - id: T1-assessment-json-additive
    status: done
    intent: assessment_json aditivo en pr_ci_status + tests QA DA-2
  - id: T2-verify-ac-capsules
    status: done
    intent: clippy/tests, seal, KA-TOR-01, DCC, docs forja AC-1…5
rbac_ok: true
scope: "Campos aditivos state/OIDs en RemoteCiAssessment y pr-ci-status --json; superficie locked; sin redesign F3"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-314.jsonl"
baseline_sha: "8ef775ac"
---

# Plan / Blueprint — pr-ci-status-state-head-oid

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-314**). Esfuerzo **S**.

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test/clippy/build` selectivo) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → seal-capsules | sí — post-forja (**L-CAPSULE**) |
| entity-manager mutando genoma ajeno | **no** |

**Prohibido:** nuevos flags CLI F3; REST/SDK GitHub; romper `ci_green`/`blocked`/`checks`; TODOs bajo `docs/todos/`; rutas absolutas host en JSON; `--workspace` en `release`; número mágico de binarios.

---

## Fases declarativas

```yaml
phases:
  - name: "T0 remote CI identity fields"
    intent: "RemoteCiAssessment + gh JSON ampliado + extract_pr_identity; tests engine aut314_*."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T1 assessment_json additive"
    intent: "pr_ci_status assessment_json + tests QA; 0 DA-2."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 Verify AC + capsules"
    intent: "AC-1…5: tests, seal, verify-compiled-capsules, DCC, docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Identidad en `accept_pr_remote_ci` (**AC-1** / **AC-2** / **L-GH** / **L-FIELDS**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | Struct | Añadir `pr_state`, `head_ref_oid`, `merge_commit_oid: Option<String>` |
| T0.2 | Consulta | `--json state,headRefOid,mergeCommit,statusCheckRollup` (sustituye `statusCheckRollup` solo) |
| T0.3 | Helper | `extract_pr_identity` según `spec.md` §3.2 (`mergeCommit.oid` canónico; string tolerado; null→None) |
| T0.4 | Early-returns | **Todos** los literales `RemoteCiAssessment { … }` del módulo (incl. `GhViewFailed`) con tres `None` |
| T0.5 | Poblado | Tras parseo `gh`, asignar identidad también en caminos blocked (pending/failed/empty) |
| T0.6 | Tests `--lib` | `aut314_*` en `accept_pr_remote_ci.rs` (§5.1 spec): fields literal, object oid, null merge, early-return None |

**Commit** (`git-manager`): `feat(engine): expose pr state and OIDs in RemoteCiAssessment`.

---

## T1 — JSON F3 aditivo (**AC-3** / **AC-4** / **L-COMPAT** / **L-DA2**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | `assessment_json` | Emitir las tres claves (valor `null` si `None`); conservar `ci_green`/`blocked`/`pr_url`/`friction_id`/`checks` |
| T1.2 | Tests `--lib` | `aut314_assessment_json_emits_additive_fields`; `aut314_assessment_json_no_absolute_host_paths` |
| T1.3 | Regresión | Tests AUT-292/296/297 existentes siguen verdes (skip_lab / lab URL → campos nuevos `null`) |

**Commit:** `feat(qa): include pr state and OIDs in pr-ci-status json`.

---

## T2 — Verificación AC + cápsulas (**AC-5** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T2.1 | Congelar código + `--lib` | `cargo clippy` / `cargo test --lib` en `-p execute-process` y `-p sddia-qa` (filtros `aut314_` + regresión) **antes** de `release` `-p` |
| T2.2 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-qa` (y deps stale detectadas); **PROHIBIDO `--workspace`** |
| T2.3 | Seal pre-suite | `execute-process --seal-capsules --inputs '<JSON inline>'` (`write_genome: false`, `write_witness: true`; **nunca** ruta de fichero) |
| T2.4 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (**sin** número mágico) |
| T2.5 | `--lib` final + DCC | Pasada post-sellado + `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → log bajo `persist_ref` |
| T2.6 | Docs y coherencia | `implementation.md`, `execution.md` (**NO** literales prohibidos/descartados de `clarify.md`) y `validacion.md` mapa plano `AC-n: APTO` |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

```text
T0 → T1 → T2
```

1. **T0** (engine identity + tests) → **T1** (JSON QA; depende del struct público).
2. **T2** congelación `--lib` → build `-p` release → seal → KA-TOR-01 → DCC → docs.

### Secuencia de build obligatoria (T2 — sin `--workspace`)

1. **Congelar y validar debug:** clippy + `--lib` en paquetes tocados (`file_name.len() <= 128` B).
2. **Detectar stale:** `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`.
3. **Release solo `-p` afectados** — PROHIBIDO `--workspace`.
4. **Resellar** con JSON inline (`write_genome: false`, `write_witness: true`).
5. **KA-TOR-01** — igualdad binarios/crates; stale/missing 0; success true.
6. **`--lib` post-seal + DCC** — evidencia bajo `docs/features/pr-ci-status-state-head-oid/`.
7. **Coherencia:** `execution.md` sin literales prohibidos; `validacion.md` `AC-1: APTO` … `AC-5: APTO`.

No materializar KM en `docs/todos/`. No adelantar redesign F3 ni transporte REST.

## Criterios de salida del blueprint

- AC-1…AC-5 según `spec.md` / `objectives.md`.
- Laudos L-MISSION, L-GH, L-FIELDS, L-COMPAT, L-SCOPE, L-NO-BYPASS, L-TESTS, L-CAPSULE, L-DA2, L-TRACKER, L-GIT respetados.
- Parseo `mergeCommit.oid` + early-returns `None` fijados en `spec.md` §3 (D5 cerrado).
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-314**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Olvidar un literal `RemoteCiAssessment` → no compila | T0.4 checklist exhaustivo del módulo |
| Tratar `mergeCommit` como string y romper | §3.2: objeto `.oid` canónico + tolerancia string + null→None |
| Romper rollup al ampliar `--json` | Seguir leyendo solo `statusCheckRollup`; identidad paralela |
| DA-2 en JSON | Assert `json_has_absolute_host_paths` (**L-DA2**) |
| Capsule count al tocar engine/qa | Invariante igualdad; sin número mágico (**L-CAPSULE**) |
| Acrecer CLI/flags | Abort scope creep (**L-SCOPE**) |
| Dejar bypass documentado | Métrica L-NO-BYPASS; campos habilitan decisión sin `gh` manual |
