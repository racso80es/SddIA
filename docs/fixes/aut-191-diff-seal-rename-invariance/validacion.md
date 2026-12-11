---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_DIFF_RENAMES_POLICY: APTO
  AC2_SINGLE_DIGEST_POINT: APTO
  AC3_ORACLES_KA_TOR_DA2: APTO
branch: fix/aut-191-diff-seal-rename-invariance
branch_name: fix/aut-191-diff-seal-rename-invariance
feature_name: aut-191-diff-seal-rename-invariance
created: 2026-12-11
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-191-diff-seal-rename-invariance
tracker_ref: AUT-191
document_id: PBI-CORE-DIFF-SEAL-RENAME-INVARIANCE
execution_id: 9b40acc0-657f-409e-806b-45c8cd4437a5
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_source: prosthesis_subprocess
validated_base_sha: cf837959b5472159cdb45a234219ead99a6a8659
validated_head_sha: 8959a203e9f74fe0efdad5854446c9685c814167
validated_tree_sha: 1282d2dec9222ce479e40c98041e8ed9138fe734
diff_digest: sha256:99b127aa54be714e6332509c283bcef111d57135134982f492640d71645e5af5
---

# Validación — AUT-191 (Argos / Verificación)

## global

**APTO** (`ok`) — Política `diff.renames=false` fijada en `recompute_digest_excluding_validacion`; vacuna `aut191` verde; KA-TOR-01 `41/41` / `stale_count: 0`. Evidence Bridge y KM sin fricción.

## checks

| Check | Veredicto | Evidencia |
|-------|-----------|-----------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | Commits vía `git-manager`; `verify-process-integrity: OK` en stdout de commit. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Dos commits en rama `fix/aut-191-diff-seal-rename-invariance` (código + docs). |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Sin writes en `docs/todos/pending` ni `docs/todos/done` (provider linear). |

### Criterios de aceptación

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | **APTO** | `diff_seal.rs`: args `-c`, `diff.renames=false` antes de `diff`. |
| AC-2 | **APTO** | Consumidores sin cambio; único cálculo en `recompute_digest_excluding_validacion`. |
| AC-3 | **APTO** | `run-cargo-test -p execute-process --lib aut191` → 1/0; `verify-compiled-capsules` success, stale 0. |

### Oráculos

| Oráculo | Resultado |
|---------|-----------|
| `sddia-qa run-cargo-test -- -p execute-process --lib aut191` | **ok** 1 passed / 0 failed |
| `cargo build --release -p execute-process` (`RUSTFLAGS=-D warnings`) | **ok** |
| `sddia-qa verify-compiled-capsules --json` | **OK** 41/41, `stale_count: 0` |
| `sddia-qa gate-allowlist-ratchet --json` | **OK** `violations: []` |