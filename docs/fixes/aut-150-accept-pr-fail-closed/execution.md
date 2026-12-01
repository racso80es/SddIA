---
feature_name: aut-150-accept-pr-fail-closed
created: "2026-12-01"
process: bug-fix
branch_name: fix/aut-150-accept-pr-fail-closed
persist_ref: docs/fixes/aut-150-accept-pr-fail-closed
tracker_ref: AUT-150
execution_id: "ee194fe4-a77a-45ec-adbd-409c482ca75d"
---

# Ejecución — AUT-150

1. Consumidos `spec.md` / `plan.md` (Dedalo). Causa raíz: `run_generic` continúa tras F1 `failed`; F2 sin guarda de `qa_attestation_execution_id` (caso empírico `66bdbbfb-…` / PR `#494`).
2. Materialización vía MCP `sddia-workspace-server`:
   - `SddIA/engine/execute-process/src/engine/residual_runner.rs` (L1 + tests)
   - `SddIA/engine/execute-process/src/engine/accept_pr.rs` (L2 + test guarda)
   - `SddIA/library/codexes/codex-software-engineering/process/accept-pr.md` v2.2.0 + `index.md`
3. `entity-manager` update `hash_refresh_only` sobre `accept-pr`: `success: true`, `handoff_version: 2.2.0`, `handoff_hash_signature_new == old` (`sha256:0706128202e013ba6adf2a965a6fbcfc05ffbae2e2f369e3e22469541f148622`) — esperado: integridad por fases YAML sin cambio; `Domain_Entity_Updated` `eda://domain/1ea1cc84-34bc-408a-b748-cf7fe769eb2f` (`idempotent: true`).
4. Tests locales (cwd Core; `cargo` no está en allowlist gobernada MCP `run_check`):

```text
cd SddIA && cargo test -p execute-process --lib aut150_ -- --nocapture
# aut150_should_short_circuit_failed_without_fail_soft ... ok
# aut150_fusion_requires_qa_attestation_execution_id ... ok
# aut150_accept_pr_phase1_fail_skips_tail_without_invoking_later_phases ... ok
# 3 passed; 0 failed
```

5. Git: rama objetivo `fix/aut-150-accept-pr-fail-closed` (delivery/`git-manager` fuera de esta fase Tekton de código). Worktree al inicio: untracked `docs/fixes/aut-150-accept-pr-fail-closed/` + `docs/audits/AUT-150.md`.
6. `validacion.md` / Argos / tracker Done: fase siguiente (Validación), no cerrada aquí.

## Veredicto Tekton

`ok` — código + contrato + tests AUT-150 materializados. Validación formal y delivery pendientes.
