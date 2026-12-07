---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_DIFF_TREE_FIRST_PARENT: APTO
  AC2_INVERSE_PATH_DEPS_SEAL: APTO
  AC3_HYGIENE_TESTS_KA_TOR_DA2: APTO
branch: fix/aut-186-accept-pr-recycle-diff-tree-transitive-seal
branch_name: fix/aut-186-accept-pr-recycle-diff-tree-transitive-seal
feature_name: aut-186-accept-pr-recycle-diff-tree-transitive-seal
created: 2026-12-07
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-186-accept-pr-recycle-diff-tree-transitive-seal
tracker_ref: AUT-186
document_id: PBI-CORE-ACCEPT-PR-RECYCLE-DIFF-TREE-TRANSITIVE-SEAL
execution_id: 3682a069-14cd-4da4-a0d1-60692fadea1c
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_source: native_state
previous_verdict: NO_APTO
unblock_note: 'Re-aduana: KA-TOR-01 stale_count=0 (execute-process/sddia-qa resueltos); vacunas aut186 5/5'
git_changes:
- SddIA/engine/execute-process/src/engine/runtime_recycle.rs
- SddIA/engine/execute-process/src/engine/capsule_seal.rs
- SddIA/engine/execute-process/src/engine/capsule_digest.rs
- docs/fixes/aut-186-accept-pr-recycle-diff-tree-transitive-seal/
validated_base_sha: ac54be17c2fcb0dcb089775ddfae10750345626f
validated_head_sha: fd63e9ae571964eaf391a297258e8b7da27a53a2
validated_tree_sha: c7e93d29497d0eb6740c37ffb038878997d97fa2
diff_digest: sha256:55d683a8819ea0d7e1a90c8031d7f7ee0c8696171deb12e05f92a84797149b22
---

# Validación — AUT-186 (Argos / Verificación)

## global

**APTO** (`ok`) — Re-aduana tras bloqueo Argos previo por KA-TOR `stale_count=2`. AC-1/AC-2 verdes (código + vacunas `aut186`). AC-3 cierra: tests 5/5, KA-TOR `41==41` / `stale_count=0`, DA-2 limpio. Evidence Bridge R1/R2 y KM R3 en verde.

| Campo | Valor |
|-------|-------|
| process / phase | `bug-fix` / Verificación |
| execution_id | `3682a069-14cd-4da4-a0d1-60692fadea1c` |
| branch_name | `fix/aut-186-accept-pr-recycle-diff-tree-transitive-seal` |
| persist_ref | `docs/fixes/aut-186-accept-pr-recycle-diff-tree-transitive-seal` (PersistKind::Fix) |

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `2026-12-07T09:58:07Z`, `source: native_state`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`; notes `handoff-git-apto; handoff-formal-scan; idempotent-hit`. Session evidence coherente. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque `native_state` (`git_manager_invoked: true`). No se inventa stdout; MCP `git_status` materializado en sesión Argos. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría solo `docs/todos/**`: `pending/` vacío; porcelain sin paths KM. Tekton/Argos no escribieron semillas bajo `docs/todos/`. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | **APTO** | `DIFF_TREE_MERGE_ARGS_PREFIX` = `diff-tree --no-commit-id --name-only -r -m --first-parent`; `changed_paths_in_merge` usa esos flags. Live: T1/T2 `aut186_*` ok (merge `--no-ff` temporal; ciego sin flags). |
| AC-2 | **APTO** | `expand_seal_targets_with_inverse_path_deps` + `collect_path_dep_dirs` en `resolve_seal_targets` solo sin `names`. Live: T3 `sddia-qa` ← `execute-process`; T4 names explícitos sin expansión; T5 no-regresión. |
| AC-3 | **APTO** | Ver detalle abajo. |

### AC-3 — detalle (higiene)

1. **Tests (live Argos):** `sddia-qa run-cargo-test --json -- -p execute-process --lib aut186` → `ok: true`, **5 passed / 0 failed** (T1–T5).
2. **KA-TOR-01 (live Argos):** `sddia-qa verify-compiled-capsules --json` → `crate_count: 41`, `binary_count: 41`, `missing_count: 0`, **`stale_count: 0`**, **`success: true`**. Bloqueo previo Argos (`stale` execute-process/sddia-qa) **resuelto**.
3. **DA-2:** 0 writes bajo `docs/todos/` en la entrega; `pending/` vacío; sin genomas/KM ilegítimos en porcelain del fix.

### Oráculos (Argos — re-aduana)

| Oráculo | Resultado |
|---------|-----------|
| `run-cargo-test -p execute-process --lib aut186` | **ok** 5/5 |
| `verify-compiled-capsules --json` | **OK** stale_count=0 |
| Evidence machine R1/R2 | **APTO** (copia handoff) |
| KM `docs/todos/**` | **APTO** sin writes ilegítimos |

## git_changes

Entrega (paths relativos al piloto / PersistKind::Fix), según `implementation.md` / `execution.md` + código verificado MCP:

- `SddIA/engine/execute-process/src/engine/runtime_recycle.rs` — AC-1 (`-m --first-parent`) + T1/T2
- `SddIA/engine/execute-process/src/engine/capsule_seal.rs` — AC-2 expansión path inversa + T3–T5
- `SddIA/engine/execute-process/src/engine/capsule_digest.rs` — `collect_path_dep_dirs` pub (SSOT)
- `docs/fixes/aut-186-accept-pr-recycle-diff-tree-transitive-seal/` — persist Fix (spec/plan/implementation/execution/validacion)

Porcelain MCP `git_status` al auditar:

```text
?? docs/fixes/aut-186-accept-pr-recycle-diff-tree-transitive-seal/_agent_handoff.md
```

Touchpoints de código **no** dirty → working tree ya aplicado/commiteado; sin `docs/todos/**`.

## branch

- `branch_name`: `fix/aut-186-accept-pr-recycle-diff-tree-transitive-seal`
- `persist_ref`: `docs/fixes/aut-186-accept-pr-recycle-diff-tree-transitive-seal`
- `execution_id`: `3682a069-14cd-4da4-a0d1-60692fadea1c`
- `tracker_ref`: AUT-186
- `document_id`: PBI-CORE-ACCEPT-PR-RECYCLE-DIFF-TREE-TRANSITIVE-SEAL

## Notas Argos

- `_agent_handoff.md` no reescrito (lectura del bloque machine).
- Sin writes KM bajo `docs/todos/`.
- Git destructivo no invocado; evidencia git de cápsula nativa / MCP `git_status`.
- Primera aduana `NO_APTO` (KA-TOR stale) supersedida por esta re-aduana con oráculos en verde.