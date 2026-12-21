---

feature_name: aut-315
created: "2026-12-21"
process: bug-fix
phase: execution
branch_name: fix/aut-315
persist_ref: docs/fixes/aut-315
document_id: PBI-FIX-RUNTIME-PROOFS-QA-IS-VALID-SHA
tracker_ref: AUT-315
agent: tekton
verdict: ok
phases_closed:
  - t1-bind-is-valid-and-contract-tests
  - t2-verify-close
execution_id: "161fd516-b9b9-4bba-aa5d-96fe985e1916"
---
# Execution — AUT-315

## Qué se hizo

Materialización vía MCP `sddia-workspace-server` (`fs_write` / `run_check` / `git_status`) según `plan.md`/`spec.md`.

Touchpoints:

- `SddIA/tools/sddia-qa/src/runtime_proofs_status.rs` — binding `is_valid` + tests T1–T6 + assert D4 en AUT-256
- `docs/fixes/aut-315/oracle-red.log` — Ola 0
- `docs/fixes/aut-315/{implementation,execution}.md`

Git: MCP solo expone `git_status` (cápsula git-manager). Sin `git push` / commit en esta fase Tekton. Rama `fix/aut-315` no creada desde aquí (aduana sin mutación git).

## Oráculos (AUT-166)

Baseline MCP `git_status` post-forja:

```text
 M SddIA/tools/sddia-qa/src/runtime_proofs_status.rs
?? docs/audits/AUT-315.md
?? docs/fixes/aut-315/
```

### Ola 0 (rojo)

| Filtro | Resultado |
|--------|-----------|
| `-p sddia-qa --lib aut315_is_valid_false_when_commit_mismatches_head_sha` (evaluador TTL-only temporal) | **FAILED** — `is_valid=true` vs esperado `false`; evidencia `docs/fixes/aut-315/oracle-red.log` |

### Post T1 / T2 (verde)

| Filtro | Resultado |
|--------|-----------|
| `SddIA/target/release/sddia-qa run-cargo-test -- -p sddia-qa --lib runtime_proofs_status` | **ok** 14/14 (AUT-256 + T1–T6) |

Notas:

- `executable: sddia-qa` sin path → `executable not found on PATH`; reintento con `SddIA/target/release/sddia-qa` OK.
- `cargo`/`git` crudos: no invocados (Cerbero).
- SHA corto vs `head_sha` completo: igualdad exacta del string filtrado (D3); documentado para Argos/`validacion.md`.

## AC mapping

| AC | Evidencia | Estado |
|----|-----------|--------|
| AC-1 | T1 + T2 | **ok** |
| AC-2 | T3 + assert slug AUT-256 | **ok** |
| AC-3 | T4 | **ok** |
| AC-4 | T5 + suite AUT-256 | **ok** |
| AC-5 | T2 `expired==false`; DOMAIN_BLIND; diff solo evaluador/tests | **ok** |
| AC-6 | 0 `docs/todos/` Tekton; sin genoma | **ok** |

## Veredicto Tekton

**ok** — L1–L2 materializados; Ola 0 rojo capturado; oráculo `--lib runtime_proofs_status` verde 14/14; `phases_closed` = `t1-bind-is-valid-and-contract-tests`, `t2-verify-close`. `validacion.md` queda para Argos.
