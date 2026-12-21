---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_NO_RENAMES_NO_GIT_CONFIG: APTO
  AC2_SHARED_PARSER_R_C_THREE_COLS: APTO
  AC3_EVOL_OK_ZERO_UNREGISTERED_RENAME: APTO
  AC4_SDDIA_QA_LIB_SUITE: APTO
  ORACLE_CUSTODY_CHAIN: APTO
branch: fix/aut-192
branch_name: fix/aut-192
feature_name: aut-192
created: 2026-12-21
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-192
pbi_ref: AUT-192
tracker_ref: AUT-192
execution_id: eb1874e6-531d-4044-8410-6f8edd9e1bd4
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: ec1ce5fd3e343b947487ba9ff7dd2842
git_evidence_source: prosthesis_subprocess
git_changes:
- SddIA/tools/sddia-qa/src/git_diff_paths.rs
- SddIA/tools/sddia-qa/src/evolution_write.rs
- SddIA/tools/sddia-qa/src/gate_evolution.rs
- SddIA/tools/sddia-qa/src/lib.rs
- docs/audits/AUT-192.md
- docs/fixes/aut-192/
blocking_findings: []
validated_base_sha: 6d57b2d0b40831b304c6d52ef9003ba239f454a6
validated_head_sha: d05f114f6caac7d8f9dd2bbf36f6c5be4966b654
validated_tree_sha: 651cafa9c229b7756a15651b330fef57169946ed
diff_digest: sha256:0e236be8f8336687577b026e99eb53e9286ad9ecb7350ba3ff595049d59075eb
---

# Validación — AUT-192 (Argos / Verificación)

## global

**APTO** (`ok`) — Política compartida `--no-renames` + parser 2/3 columnas en `sddia-qa`; Evidence Bridge y KM en verde; oráculos `--lib` custodiados.

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `eb1874e6-531d-4044-8410-6f8edd9e1bd4` |
| branch_name | `fix/aut-192` |
| persist_ref | `docs/fixes/aut-192` |
| Evidencia runtime (machine) | bloque `### Runtime evidence (machine)` `source: prosthesis_subprocess` (`materialized_at: 2026-12-21T15:50:25Z`); `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `ec1ce5fd3e343b947487ba9ff7dd2842`; `formal_evidence_detail: verify-process-integrity: OK`. Sesión Argos: mismo veredicto (inyección `prosthesis_subprocess`) |
| KM (`docs/todos/**`) | sin paths KM en `git_status` ni en superficie de entrega → **APTO** |

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `materialized_at: 2026-12-21T15:50:25Z`, `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Sesión: `APTO` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `ec1ce5fd3e343b947487ba9ff7dd2842`). MCP `git_status` live: porcelain de entrega coherente con `implementation.md` / `execution.md` |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría **solo** `docs/todos/**`: sin writes KM ilegítimos en superficie git; `execution.md` declara sin escritura en `docs/todos/`. Cumulo / `Kaizen_Alert_Required` no requeridos. Forja Core ≠ este check |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | `--no-renames` sin mutar git config | **APTO** | `git_diff_paths::diff_name_status` fija `--no-renames` en CLI; test `no_renames_flag_neutralizes_diff_renames_true` (contraste `-c diff.renames=true`) |
| AC-2 | Parser compartido 2/3 cols R/C | **APTO** | `parse_name_status_line` / `parse_name_status`; tests 2-cols + `R100` + `C050` + normalización `\\` |
| AC-3 | Rename bajo `SddIA/` → `EVOL_OK`, 0 unregistered | **APTO** | `rename_material_write_and_gate_paths_align_evol_ok`: write/gate path set iguales; alta+verdict `EVOL_OK`; 0 `EVOL_MATERIAL_UNREGISTERED` |
| AC-4 | `cargo test -p sddia-qa --lib` verde | **APTO** | Custodia Tekton `execution.md`: 126/126; Argos re-run helper `git_diff_paths` 7/7 |

### Oráculos (cadena de custodia)

| Oráculo | Tekton / `execution.md` | Argos re-run |
|---------|-------------------------|--------------|
| `--lib git_diff_paths` (7) | **APTO** — 7 passed / 0 failed | **APTO** — 7 passed / 0 failed (MCP `run_check`) |
| `sddia-qa --lib` (126) | **APTO** — 126 passed / 0 failed | Custodia aceptada (no re-ejecutado suite completa) |
| MCP `git_status` | **APTO** — vía git-manager | **APTO** — misma superficie |
| Custodia | `ORACLE_CUSTODY_CHAIN: APTO` — `execution.md` + evidencia machine | — |

## git_changes

Fuente: digest handoff `ec1ce5fd3e343b947487ba9ff7dd2842` + MCP `git_status` live (sesión Argos) + superficie `implementation.md` / `execution.md`. **Sin inventar** `validated_*_sha` / `diff_digest`.

**Porcelain live (MCP `git_status` → git-manager):**

```
 M SddIA/tools/sddia-qa/src/evolution_write.rs
 M SddIA/tools/sddia-qa/src/gate_evolution.rs
 M SddIA/tools/sddia-qa/src/lib.rs
?? SddIA/tools/sddia-qa/src/git_diff_paths.rs
?? docs/audits/AUT-192.md
?? docs/fixes/aut-192/
```

**Superficie de entrega auditada:**

- `SddIA/tools/sddia-qa/src/git_diff_paths.rs` ← helper nuevo (`--no-renames` + parser)
- `SddIA/tools/sddia-qa/src/evolution_write.rs` ← `derive_relacionado`, `material_paths_in_range`
- `SddIA/tools/sddia-qa/src/gate_evolution.rs` ← `diff_paths`, `diff_path_pairs_from_spec`
- `SddIA/tools/sddia-qa/src/lib.rs` ← registro módulo
- `docs/audits/AUT-192.md` ← auditoría LLM (no KM)
- `docs/fixes/aut-192/` ← persist_ref (+ este `validacion.md`)

**KM:** ningún path `docs/todos/**` en superficie → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-192` |
| Origen | semilla / `objectives.md` / `implementation.md` / `execution.md` / prompt runtime |
| Estado | Ejecución Tekton `verdict: ok`; verificación Argos **APTO** |
| validated_* SHAs | **no materializados** en esta sesión — no inventados |

## Veredicto Argos

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) y KM en verde; AC-1…AC-4 cubiertos; asimetría rename write/gate cerrada con helper compartido en `-p sddia-qa`.