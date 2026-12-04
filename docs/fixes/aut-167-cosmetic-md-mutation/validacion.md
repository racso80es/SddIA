---
global: APTO
verdict: apto
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_START_SDDIA_WRITE_GENOME_FALSE: APTO
  AC2_PATCH_LINE_ONLY_PRESERVE_QUOTES: APTO
  AC3_RUN_BATCH_DEFAULT_FALSE: APTO
  AC4_IGNITION_CLEAN_GENOMES: APTO
  AC5_TESTS_RED_GREEN: APTO
branch: fix/aut-167-cosmetic-md-mutation
branch_name: fix/aut-167-cosmetic-md-mutation
feature_name: aut-167-cosmetic-md-mutation
created: 2026-12-04
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-167-cosmetic-md-mutation
tracker_ref: AUT-167
document_id: PBI-CORE-FIX-COSMETIC-MD-MUTATION
execution_id: e607c45b-eed5-4ab8-8931-b11cca5daeba
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: cd9d3285564340629d25147f85065995
git_evidence_source: prosthesis_subprocess
git_changes:
- start-sddia.sh
- SddIA/engine/execute-process/src/engine/capsule_seal.rs
- SddIA/engine/execute-process/src/forges/common.rs
- docs/fixes/aut-167-cosmetic-md-mutation/
- docs/audits/AUT-167.md
validated_base_sha: 89364a7e77ce40079086f0bc201f1e4a32fcebf2
validated_head_sha: 73b3ecf664770caa43eba1256fc47d27020de07c
validated_tree_sha: 45b6133b3552cf5a11a974b21e5b551218107ea6
diff_digest: sha256:403e98e184184ff13d2c351e5f55d7092284de0e42a9fb594a0cb48a2265cefe
---

# Validación — AUT-167 (Argos / Verificación)

## global

**APTO** — Entrega alineada a `spec.md` (AC-1…AC-5). Evidencia machine (`kalma2-agent-runtime-evidence/v1`) APTO; código inspeccionado vía MCP; oráculo materializado en `oracle-green.log`. Porcelain MCP (`git_status`) sin dirty de los 4 genomas (solo untracked `.SddIA/telemetry/` y `_agent_handoff.md`).

## checks

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| TECH_FORMAL_EXECUTE_PROCESS | APTO | Copia de `_agent_handoff.md` → Runtime evidence (machine): `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `formal_evidence_detail: verify-process-integrity: OK` |
| GIT_EVIDENCE_VIA_GIT_MANAGER | APTO | Misma cápsula: `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_manager_invoked: true`; `git_evidence_digest: cd9d3285564340629d25147f85065995` (no se inventa stdout) |
| RBAC_AUTHORING_KM_POLICY | APTO | Auditoría solo `docs/todos/**`: `pending/` vacío; sin semilla AUT-167 ilegítima en kitchen/historias/.tmp; Forja Core fuera de este check |
| AC-1 | APTO | `start-sddia.sh`: 3× `--seal-capsules` con `write_genome:false` (órganos + execute-process/skills DCC); 0× `write_genome:true` |
| AC-2 | APTO | `patch_genome_source_sha256` en `forges/common.rs`: patch línea-única con regex `^source_sha256\s*:.*$`; sin `serde_yaml` round-trip; tests T1–T3 presentes |
| AC-3 | APTO | `RUN_BATCH_WRITE_GENOME_DEFAULT = false` en `capsule_seal.rs`; `run_batch` usa ese default; `run_entity_anchor` conserva opt-in `true` |
| AC-4 | APTO | `oracle-green.log`: seal de los 4 nombres con `write_genome:false` → porcelain vacío en los 4 `.md` |
| AC-5 | APTO | `oracle-green.log`: 3/3 `patch_genome_source_sha256_*` + 2/2 `run_batch_write_genome_*`. Re-ejecución live `cargo test` en esta sesión: CERBERO_DENY (whitelist); se acepta oráculo ya materializado + revisión de fuente |

## git_changes

Entrega (paths relativos al piloto / PersistKind::Fix):

- `start-sddia.sh` — AC-1
- `SddIA/engine/execute-process/src/forges/common.rs` — AC-2 + T1–T3
- `SddIA/engine/execute-process/src/engine/capsule_seal.rs` — AC-3 + T4–T5
- `docs/fixes/aut-167-cosmetic-md-mutation/` — spec/implementation/execution/oracle/validacion
- `docs/audits/AUT-167.md` — auditoría LLM

Estado MCP `git_status` al auditar: sin modificaciones staged/unstaged de esos touchpoints (ya en rama); untracked ajenos al AC: `.SddIA/telemetry/`, `docs/fixes/aut-167-cosmetic-md-mutation/_agent_handoff.md`.

## branch

- `branch_name`: `fix/aut-167-cosmetic-md-mutation`
- `persist_ref`: `docs/fixes/aut-167-cosmetic-md-mutation`
- `execution_id`: `e607c45b-eed5-4ab8-8931-b11cca5daeba`
- `tracker_ref`: AUT-167
- `document_id`: PBI-CORE-FIX-COSMETIC-MD-MUTATION

## Notas Argos

- `_agent_handoff.md` no reescrito (solo lectura parcial del bloque machine).
- Sin writes KM bajo `docs/todos/`.
- Git destructivo no invocado; evidencia git tomada de cápsula nativa / handler PPR.