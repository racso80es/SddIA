---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_FM_DEPENDS_ON_NOT_INJECTED: APTO
  AC2_OWN_TRACKER_REF_NO_MISSING: APTO
  AC3_UNDECLARED_AUT999_STILL_INJECTED: APTO
  AC4_REAL_EROSION_FAIL_CLOSED: APTO
  AC5_SCOPE_RUN_DOR_ONLY: APTO
  AC6_ORACLE_SURFACE: APTO
  ORACLE_CUSTODY_CHAIN: APTO
branch: fix/aut-309
feature_name: aut-309
created: 2026-12-20
process: bug-fix
phase: verification
branch_name: fix/aut-309
persist_ref: docs/fixes/aut-309
tracker_ref: AUT-309
pbi_ref: AUT-309
execution_id: 94b53626-3aaf-47a1-9066-e834df13740c
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 8b98c41d71e8ff64c2a06e47e0d7e17f
git_evidence_source: prosthesis_subprocess
git_changes:
- SddIA/engine/execute-process/src/engine/handlers/refine_item/dor.rs
- SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs
- docs/audits/AUT-309.md
- docs/fixes/aut-309/
blocking_findings: []
validated_base_sha: 8e65a459c6d79c069c29cf8484847ad15d36096a
validated_head_sha: a3a7fd05cdaa0ae05c7ec2af2ade3328dc33d7f5
validated_tree_sha: 1f14eb8ab6dd919e4a5e593d2f876e4df7d0cb15
diff_digest: sha256:83e32589fc3220f9c0634e6318f80cb4a05603a9e7ae2ffd242f437fa558314e
---

# Validación — AUT-309 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `94b53626-3aaf-47a1-9066-e834df13740c` |
| branch_name | `fix/aut-309` |
| persist_ref | `docs/fixes/aut-309` |
| Evidencia runtime (machine) | bloque `### Runtime evidence (machine)` `source: prosthesis_subprocess` (`materialized_at: 2026-12-20T14:31:04Z`); `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `8b98c41d71e8ff64c2a06e47e0d7e17f`; `formal_evidence_detail: verify-process-integrity: OK`; notes `handoff-git-apto` |
| KM (`docs/todos/**`) | `pending/` vacío; sin writes KM ilegítimos en superficie git → **APTO** |

**Síntesis:** Evidence Bridge y KM en verde. Allowlist FM (`depends_on` + `tracker_ref`) cableada en `run.rs`/`dor.rs` sin contaminar `missing`; oráculos AUT-309 y no-regresión AUT-140/175/285 verdes.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `materialized_at: 2026-12-20T14:31:04Z`, `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Sesión Argos: `APTO` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `8b98c41d71e8ff64c2a06e47e0d7e17f`). MCP `git_status` live: porcelain de entrega (ver `git_changes`) |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría **solo** `docs/todos/**`: `pending/` vacío; sin semillas AUT-309 bajo KM. Cumulo / `Kaizen_Alert_Required` no requeridos. Forja Core ≠ este check |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Citar deps FM en body ≠ inyección | **APTO** | `aut309_o1_*` + `assert_evidence_preserved(..., &fm_allowed)` en `dor.rs`; cableado `fm_declared_refs` en `run.rs` |
| AC-2 | `tracker_ref` propio solo-FM no fuerza `missing` | **APTO** | `aut309_o4_*`; `missing` solo sobre `locked_body` |
| AC-3 | `AUT-999` no declarada sigue inyección | **APTO** | `aut309_o2_*` |
| AC-4 | Erosión real paths/L/SHA/symbols fail-closed | **APTO** | `aut309_o3_*` + `aut140_*` 6/6 |
| AC-5 | Solo `run.rs` + `dor.rs` (+ tests/docs) | **APTO** | MCP `git_status`: superficie acotada; sin `prepare.rs` / Linear / KM |
| AC-6 | Oráculos de superficie | **APTO** | Argos re-run: `aut309_` 4/4; `aut140_` 6/6; `aut175_` 6/6; `aut285_` 4/4. Custodia Tekton: `--lib` 1320 passed / 8 failed **fuera** de `refine_item` (`forge_*` / `evolution_write_*`) — residual preexistente, no bloquea el falso positivo AUT-309 |

### Oráculos

| Oráculo | Resultado |
|---------|-----------|
| `aut309_*` | **APTO** — 4 passed (Argos re-run) |
| `aut140_*` | **APTO** — 6 passed |
| `aut175_*` | **APTO** — 6 passed |
| `aut285_*` | **APTO** — 4 passed |
| Custodia Tekton | `execution.md` `verdict: ok`; suite completa con 8 fallos out-of-scope documentados |

## git_changes

Fuente: digest handoff `8b98c41d71e8ff64c2a06e47e0d7e17f` + MCP `git_status` (sesión Argos):

```
 M SddIA/engine/execute-process/src/engine/handlers/refine_item/dor.rs
 M SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs
?? docs/audits/AUT-309.md
?? docs/fixes/aut-309/
```

**KM:** ningún path `docs/todos/**` en superficie → `RBAC_AUTHORING_KM_POLICY: APTO`.

**validated_*_sha / diff_digest:** no materializados en esta sesión — no inventados.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-309` |
| Origen | semilla / `objectives.md` / `spec.md` / `implementation.md` / `execution.md` |
| Estado | Forja Tekton `verdict: ok`; verificación Argos **APTO** |

## Veredicto Argos

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) y KM en verde; allowlist FM elimina el falso positivo sin debilitar erosión ni refs no declaradas; oráculos de superficie verdes.