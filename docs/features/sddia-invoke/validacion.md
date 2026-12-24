---
feature_name: sddia-invoke
created: 2026-12-24
updated: 2026-12-24T18:10:39Z
process: feature
phase: Verificación
agent: argos
agents: argos
branch: feat/sddia-invoke
branch_name: feat/sddia-invoke
persist_ref: docs/features/sddia-invoke
tracker_provider: linear
tracker_ref: AUT-340
pbi_ref: AUT-340
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN
execution_id: 99f6961d-999f-48a5-aa68-36d042d3ec28
refinement_execution_id: 841f4a71-b48a-41c3-aad6-ffb0deccbc4f
norm_ref: features-documentation-pattern
global: APTO
verdict: ok
approval_status: aprobado
delivery_state: ready-for-dcc
pbi_archived: false
git_manager_invoked: true
git_evidence_source: evidence-bridge-session-prosthesis_subprocess+handoff-machine+mcp-git_status
formal_execute_process: true
formal_evidence_detail: 'handoff machine prosthesis_subprocess @ 2026-12-24T18:10:39Z; formal:verify-process-integrity: OK; session TECH=APTO GIT=APTO; mcp git_status exit=0'
git_evidence_digest: f27d93c7e49610a4e010a6d0df0eb2d7
AC-1: APTO
AC-2: APTO
AC-3: APTO
AC-4: APTO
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
  DOC_OBJECTIVES: APTO
  DOC_CLARIFY: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  DOC_ORACLE_RED: APTO
  DOC_ORACLE_GREEN: APTO
  KA_TOR_01: APTO
oracle_evidence:
  oracle_red_log: docs/features/sddia-invoke/oracle-red.log
  oracle_green_log: docs/features/sddia-invoke/oracle-green.log
  custody_execution_md: docs/features/sddia-invoke/execution.md
  custody_implementation_md: docs/features/sddia-invoke/implementation.md
  verify_process_integrity: OK
  run_cargo_test_sddia_invoke: exit=0 ok=true; 16 lib + 2 cli_contract passed
  verify_compiled_capsules: success=true; binary_count==crate_count; missing_count=0; stale_count=0; slug sddia-invoke presente
  capabilities_manifest: exit=0; compiled_capsules.items incluye slug sddia-invoke; 0 rutas absolutas de host en JSON
  ka_tor_01_live: binary_count==crate_count; stale_count=0; missing_count=0; success=true
git_changes:
  branch: feat/sddia-invoke
  base: main
  source: mcp-sddia-workspace-server.git_status+evidence-bridge
  paths:
  - SddIA/Cargo.lock
  - SddIA/Cargo.toml
  - SddIA/engine/sddia-invoke/
  - docs/audits/AUT-340.md
  - docs/features/sddia-invoke/
  porcelain_observed:
  - ' M SddIA/Cargo.lock'
  - ' M SddIA/Cargo.toml'
  - ?? SddIA/engine/sddia-invoke/
  - ?? docs/audits/AUT-340.md
  - ?? docs/features/sddia-invoke/
blocking_findings: []
non_blocking_findings:
- 'Porcelain de ciclo IDE sin commits Tekton (execution.md: sin git commit en turno IDE); superficie acotada al crate + workspace + persist_ref + audit AUT-340.'
- tests/cli_contract.rs cubre flag desconocido y kinds duales; slug NFT ilegal cubierto en dispatch::nft_invalid_slug_errors_without_dispatch.
- serde_yaml declarado en Cargo.toml del crate como auxiliar de serialización del frontmatter NFT (tipo serde_yaml::Value de parse_frontmatter).
- Argos no materializó validated_*_sha / diff_digest en esta sesión — no inventados.
- Smoke ELF sddia-invoke vía MCP run_check denegado por whitelist Cerbero; AC-2 cerrado con sddia-qa run-cargo-test.
validated_base_sha: 8bdfcf502fbf8c8d9e575192b51f7c2a94bdb7bb
validated_head_sha: 20435a0d774164ab8b8d7b06c7d3f73a18c2644e
validated_tree_sha: 7f355fb57f50db10d4350ac184b251a1877d33f5
diff_digest: sha256:5c147afc3af97b2594f1f5f2f3f82b3b81d48c72a11678b76207cc975919d0c1
---

# Validación — sddia-invoke (`AUT-340`)

Argos / Verificación. Evidence Bridge `prosthesis_subprocess` @ `2026-12-24T18:10:39Z`: `TECH_FORMAL_EXECUTE_PROCESS=APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER=APTO` (`verify-process-integrity: OK`; digest `f27d93c7e49610a4e010a6d0df0eb2d7`). Session inject: TECH/GIT APTO. **Global: APTO** · **verdict: ok**.

PBI: canal `.SddIA/state/tracker-outbound/AUT-340.jsonl`; semilla refinada `PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN`. Dependencia **AUT-339** APTO. `persist_ref` tipado: `docs/features/sddia-invoke`. Provider `linear` → `pbi_archived: false`.

## Criterios de aceptación

| AC | Estado | Evidencia |
|----|--------|-----------|
| AC-1 | APTO | `SddIA/engine/sddia-invoke/Cargo.toml` path-deps `sddia-aduana` + `sddia-io`; auxiliares `serde` / `serde_json` / `serde_yaml`; dev `tempfile`. 0 `execute-process`. Porcelain MCP sin `SddIA/sddia-io/`. `default-members` incluye `engine/sddia-invoke`. |
| AC-2 | APTO | Oráculo vivo `sddia-qa run-cargo-test --json -- -p sddia-invoke` → `exit_code: 0`, `ok: true`. 16 tests lib (`--skill|--tool|--action|--nft`, exclusión, `--inputs`/`--inputs-file`, `--prefer-native`) + 2 contrato CLI. |
| AC-3 | APTO | Oráculo vivo `sddia-qa verify-compiled-capsules --json` → `success: true`, `binary_count == crate_count`, `missing_count: 0`, `stale_count: 0`, inventario incluye `sddia-invoke`. ELF `SddIA/target/{release,debug}/sddia-invoke` presentes. Custodia `oracle-green.log` alineada. |
| AC-4 | APTO | Oráculo vivo `sddia-qa capabilities-manifest --json` → exit 0; `compiled_capsules.items` con `slug: sddia-invoke` y `elf_rel: SddIA/target/release/sddia-invoke`; JSON sin rutas absolutas de host. |

## Aduana Evidence Bridge + KM

| Check | Estado | Nota |
|-------|--------|------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia handoff machine: `formal_execute_process: true`; `verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Copia bridge (`git_manager_invoked: true`; digest `f27d93c7e49610a4e010a6d0df0eb2d7`) + `git_status` MCP (exit 0) — sin inventar stdout |
| RBAC_AUTHORING_KM_POLICY | APTO | Porcelain sin `docs/todos/**`; `pending/` vacío; kitchen sin semillas AUT-340; Argos 0 writes KM |
| branch | APTO | Inject / cascada / HEAD MCP: `feat/sddia-invoke` |
| git_changes | APTO | Superficie acotada: crate `sddia-invoke`, `SddIA/Cargo.toml`/`Cargo.lock`, persist_ref, `docs/audits/AUT-340.md` |

## Oráculos (vivos Argos + cadena de custodia)

| Oráculo | Tekton (`oracle-green.log`) | Argos |
|---------|------------------------------|-------|
| `verify-process-integrity` | APTO — OK | Copia machine Evidence Bridge |
| `run-cargo-test -p sddia-invoke` | APTO — 18 passed | Re-ejecutado MCP: `ok: true`, 16+2 |
| `verify-compiled-capsules` | APTO — igualdad binarios/crates, stale/missing 0, incluye `sddia-invoke` | Re-ejecutado MCP: `success: true`, stale/missing 0, slug presente |
| `capabilities-manifest` | APTO — slug `sddia-invoke` | Re-ejecutado MCP: slug presente; 0 abs host |
| KA-TOR-01 | APTO — parity stale/missing 0 | Vivo + custody |
| `verify-tools-index` | — | Auxiliar vivo: `success: true`, `findings_count: 0` |
| `gate-no-env-bypass` | APTO — `ok: true` | Re-ejecutado MCP: `ok: true`, `violation_count: 0` |

## Coherencia documental y contrato de código

- Cascada: `objectives`, `clarify`, `spec`, `plan`, `implementation`, `execution`, `oracle-red.log`, `oracle-green.log`, `validacion.md`.
- `phases_closed` T0–T4 1:1 con plan/ejecución. Plan sin fases abiertas.
- Delegación productiva: `dispatch.rs` llama `sddia_aduana::invoke_capability`; `prefer_wasm = !prefer_native`; `process_name = Some("sddia-invoke")`; sin `install_ports`.
- CLI orquestador `execute-process` conserva `--process`/`--tool`/`--action`/`--forge`.
- `SddIA/nfts` ausente; NFT-ready en binario con passthrough de genoma ausente.
- Fuera de alcance preservado: 0 mutación `sddia-io`; 0 path-dep `execute-process`; 0 writes KM desde Tekton/Argos.
- `tracker.provider: linear` → `pbi_archived: false`.

## Veredicto

ok — ACs (oráculos vivos + estático MCP), KA-TOR-01 y aduana Evidence Bridge (TECH/GIT/KM/branch/git_changes) en APTO. Apto para DCC.