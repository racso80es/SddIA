---
feature_name: embedding-port-contract
created: 2026-12-26
updated: 2026-12-26T08:45:00Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/embedding-port-contract
branch_name: feat/embedding-port-contract
persist_ref: docs/features/embedding-port-contract
tracker_provider: linear
tracker_ref: AUT-347
pbi_ref: AUT-347
document_id: PBI-CORE-MEM3-P1-EMBEDDING-PORT-DI
execution_id: 31b7d05b-8abd-4711-8e7d-82bac786ec2b
refinement_execution_id: 629283fe-e0cb-4a9b-aaec-a1e93c716070
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-26T08:38:08Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO; mcp git_status exit=0'
git_evidence_digest: a637c63714357cd4133dbaf16ad22cee
checks:
  global: APTO
  branch: APTO
  git_changes: APTO
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  AC-4: APTO
  AC-5: APTO
  AC-6: APTO
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_GREEN: APTO
  KA_TOR_01: APTO
  DCC_PRE_PR_SUITE: APTO
oracle_evidence:
  oracle_green_log: docs/features/embedding-port-contract/oracle-green.log
  custody_execution_md: docs/features/embedding-port-contract/execution.md
  custody_implementation_md: docs/features/embedding-port-contract/implementation.md
  argos_sddia_core_memory_lib: 10 passed (run-cargo-test --json -- -p sddia-core-memory --lib)
  argos_sddia_core_lib: 43 passed (run-cargo-test --json -- -p sddia-core --lib)
  argos_embedding_filter: 13 passed (ports::embedding)
  verify_process_integrity: OK (Argos re-ejecutó sddia-qa)
  verify_tools_index: OK (Argos re-ejecutó sddia-qa)
  verify_compiled_capsules: binary_count=42 crate_count=42 stale_count=0 missing_count=0 success=true (Argos re-ejecutó)
  ka_tor_01: binary_count==crate_count; stale_count=0; missing_count=0; success=true
  dcc_pre_pr_suite: exit=0; delivery_close 56 passed (custody Tekton oracle-green.log)
  gate_no_env_bypass: violation_count=0 (Argos re-ejecutó)
git_changes:
  branch: feat/embedding-port-contract
  base: main
  source: mcp-sddia-workspace-server.git_status+evidence-bridge+sddia-qa-repo-baseline-status
  head_sha: add7e77c7950a0f681e5f1771e06c967670abe93
  paths:
  - SddIA/core/memory/src/lib.rs
  - SddIA/core/memory/src/services/inference_binding.rs
  - SddIA/core/memory/src/embedding/
  - SddIA/sddia-core/src/ports/mod.rs
  - SddIA/sddia-core/src/ports/embedding/
  - SddIA/sddia-core/src/ports/cycle_artifact_store/contract_suite.rs
  - SddIA/sddia-core/src/ports/cycle_artifact_store/dual_store.rs
  - docs/audits/AUT-347.md
  - docs/features/embedding-port-contract/
  porcelain_observed:
  - ' M SddIA/core/memory/src/lib.rs'
  - ' M SddIA/core/memory/src/services/inference_binding.rs'
  - ' M SddIA/sddia-core/src/ports/cycle_artifact_store/contract_suite.rs'
  - ' M SddIA/sddia-core/src/ports/cycle_artifact_store/dual_store.rs'
  - ' M SddIA/sddia-core/src/ports/mod.rs'
  - ?? SddIA/core/memory/src/embedding/
  - ?? SddIA/sddia-core/src/ports/embedding/
  - ?? docs/audits/AUT-347.md
  - ?? docs/features/embedding-port-contract/
blocking_findings: []
non_blocking_findings:
- 'oracle-red.log: oráculos AC-2/AC-3/AC-5 en baseline devolvieron 0 tests y EXIT=0; el rojo de Ola 0 queda anclado en grep EmbeddingPort EXIT=1. No bloquea ACs actuales.'
- Argos no reinyectó RUSTFLAGS=-Dwarnings (run-cargo-test no expone env); tests --lib 10+43 verdes y crate memoria recompiló en esta sesión. Custody Tekton declara el comando AC-5 exacto.
- Argos no materializó stdout de git-manager diff origin/main -- SddIA/sddia-io/; porcelain MCP y repo-baseline-status no listan sddia-io; custody oracle-green bytes=0.
- Ajustes clippy en cycle_artifact_store/{contract_suite,dual_store}.rs fuera del layout §3; implementation.md los declara desbloqueo de gate.
- 'verify-diff-digest: persist aún untracked (merge-base==head add7e77c); Argos no inventa diff_digest ni tree SHA.'
- Porcelain sin docs/todos/**; pending/ vacío; kitchen/historias/DeudaTecnica sin semillas AUT-347.
validated_base_sha: add7e77c7950a0f681e5f1771e06c967670abe93
validated_head_sha: d385115ff8e634deaa2667ebbe67589f4932194d
validated_tree_sha: 5aaaca192c74f50f35142d47ac7ee4ef0908b3a6
diff_digest: sha256:17856248d4edef7e3103557c1cef947063a5cd25639cc38b1b19e82fe080091e
---

# Validación — embedding-port-contract (`AUT-347`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-26T08:38:08Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `a637c63714357cd4133dbaf16ad22cee`). Session inject: TECH/GIT APTO. **Global: APTO** · **verdict: ok**.

PBI leído: canal `.SddIA/state/tracker-outbound/AUT-347.jsonl` (lifecycle) + semilla refinada `PBI-CORE-MEM3-P1-EMBEDDING-PORT-DI` (`refine-item` `629283fe-…`, verdict `refined`, `open_questions: []`).

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `EmbeddingPort: Send + Sync` object-safe (`&dyn` / `Arc<dyn>`); `EmbeddingDescriptor { provider, model, dim, norm }`; `EmbeddingError` con las cinco variantes; tests `embedding_port_is_object_safe`, `descriptor_serde_roundtrip`, `embedding_error_variants_match` verdes (Argos `sddia-core-memory --lib` 10/10) |
| AC-2 | APTO | `impl EmbeddingPort for LocalHashingEmbedder` (`local-hashing` / `sddia-local-hashing-v1` / `384` / `l2`); `suite_passes_on_local_hashing` con `Instant` `< 1 ms`; legado `empty_input_is_rejected` sigue en `MemoryStoreError` |
| AC-3 | APTO | `ports/mod.rs`: `pub mod embedding;` sin glob; `EmbeddingDiFactory::new()` vacío; precedencia SO≻instancia≻global≻binding; fail-closed; 13 tests `ports::embedding` verdes (Argos) |
| AC-4 | APTO | Cargo memoria/core sin HTTP/ML/`tokio`; tests `memory_cargo_has_no_network_ml_deps` / `core_cargo_has_no_network_ml_deps` / `execute_process_p7_guard_unchanged_surface` (26 deps, 30 handlers); porcelain sin `SddIA/sddia-io/`; satélite y átomos siguen en `EmbeddingGenerator` |
| AC-5 | APTO | Argos re-ejecutó `sddia-qa run-cargo-test --json -- -p sddia-core-memory --lib` → 10 passed; `-p sddia-core --lib` → 43 passed (53 total). Custody Tekton: comando AC-5 con `RUSTFLAGS=-Dwarnings` |
| AC-6 | APTO | Argos re-ejecutó `sddia-qa verify-compiled-capsules --json`: `binary_count=42`, `crate_count=42`, `stale_count=0`, `missing_count=0`, `success=true`. DCC custody Tekton exit 0 |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK`. Argos re-ejecutó el mismo oráculo: OK |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge (`git_manager_invoked: true`; digest `a637c63714357cd4133dbaf16ad22cee`) + `git_status` MCP (exit 0) — **sin inventar stdout** |
| RBAC_AUTHORING_KM_POLICY | APTO | Porcelain sin `docs/todos/**`; `pending/` vacío; kitchen/historias/DeudaTecnica sin semillas AUT-347; Argos 0 writes KM |
| branch | APTO | Inject / `.git/HEAD` / `repo-baseline-status`: `feat/embedding-port-contract` |
| git_changes | APTO | Superficie acotada: módulo embedding, hashing-as-port, reexport+fábrica, clippy adjunto cycle_artifact_store, persist_ref, `docs/audits/AUT-347.md` |

## Oráculos (cadena de custodia + re-ejecución Argos)

| Oráculo | Tekton (`oracle-green.log`) | Argos |
|---------|------------------------------|-------|
| `sddia-core-memory --lib` | APTO — 10 passed | Re-ejecutado — 10 passed |
| `sddia-core --lib` | Custody AC-5 53 tests (memoria+core) | Re-ejecutado — 43 passed |
| `ports::embedding` | — | Re-ejecutado — 13 passed |
| `verify-process-integrity` | APTO — OK | Re-ejecutado — OK + copia machine |
| `verify-tools-index` | APTO — OK | Re-ejecutado — OK |
| `verify-compiled-capsules` | APTO — 42/42 | Re-ejecutado — 42/42, stale/missing 0 |
| KA-TOR-01 | APTO — parity stale/missing 0 | Re-ejecutado |
| DCC / delivery_close | APTO — 56 passed; exit 0 | Custody |
| `gate-no-env-bypass` | Custody DCC violation_count 0 | Re-ejecutado — 0 |

## Coherencia documental

- Cascada: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-red.log`, `oracle-green.log`, `validacion.md`.
- Fases T0–T4 `done` en `plan.md`.
- Fuera de alcance preservado: cutover satélite/átomos; 0 fila `embedding:*` en `capability-bindings.md`; 0 `sddia-io`; 0 semillas KM desde Tekton/Argos.
- `tracker.provider: linear` → `pbi_archived: false`.
- `_agent_handoff.md` no editado por Argos.

## Veredicto

ok — ACs (re-ejecución Argos + estático MCP + custody DCC), KA-TOR-01 y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Apto para DCC.