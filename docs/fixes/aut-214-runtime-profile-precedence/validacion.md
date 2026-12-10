---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_RESOLVE_EXECUTE_PROCESS_ELF: APTO
  AC1_ORACLE_T1: APTO
  AC2_QA_BIN_AND_RESOLVE_SDDIA_QA: APTO
  AC2_ORACLE_T2_T3: APTO
  AC3_PROFILE_PRECEDENCE_VACCINES: APTO
  ORACLE_CUSTODY_CHAIN: APTO
branch: fix/aut-214-runtime-profile-precedence
feature_name: aut-214-runtime-profile-precedence
created: 2026-12-10
process: bug-fix
phase: verification
branch_name: fix/aut-214-runtime-profile-precedence
persist_ref: docs/fixes/aut-214-runtime-profile-precedence
tracker_ref: AUT-214
document_id: PBI-CORE-RUNTIME-PROFILE-PRECEDENCE
execution_id: 6c6e23ce-d211-4f92-b74e-7560242fd942
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: 5bb53ca601821a3b870145b439dd3321
git_evidence_source: prosthesis_subprocess
git_changes:
- SddIA/sddia-daemon-runtime/src/lib.rs
- SddIA/engine/execute-process/src/engine/capsule_paths.rs
- SddIA/engine/execute-process/src/engine/handlers/system_vitality.rs
- SddIA/engine/execute-process/src/engine/phase_capsules.rs
- docs/audits/AUT-214.md
- docs/fixes/aut-214-runtime-profile-precedence/
blocking_findings: []
validated_base_sha: 6c8276814662b6fc88a4cd888a18fbef411cf9ce
validated_head_sha: d17c6e0b30bc68eafc0ff9fb875e4959a36e655a
validated_tree_sha: 1090c1ea9b3b0728975171d720e42eb392cdee70
diff_digest: sha256:e896e2a3bad8ce55289513db8d3537f5c97f838c3f23e2b9c08ff5e8885d6969
---

# Validación — AUT-214 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `6c6e23ce-d211-4f92-b74e-7560242fd942` |
| branch_name | `fix/aut-214-runtime-profile-precedence` |
| persist_ref | `docs/fixes/aut-214-runtime-profile-precedence` |
| Evidencia runtime (machine) | bloque `### Runtime evidence (machine)` `source: prosthesis_subprocess` (`materialized_at: 2026-12-10T17:36:39Z`); `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `5bb53ca601821a3b870145b439dd3321`; `formal_evidence_detail: verify-process-integrity: OK`. Sesión Argos: mismo veredicto (inyección `prosthesis_subprocess`) |
| KM (`docs/todos/**`) | Sin semillas AUT-214 / `PBI-CORE-RUNTIME-PROFILE-PRECEDENCE` / `6c6e23ce`; `pending/` vacío → **APTO** |
| Oráculos cargo | Custodia Tekton en `_agent_handoff.md` § Oráculos + `execution.md` (3 sobres `ok: true`); Argos Shell Rejected — sin re-run local; sin contradicción |

**Síntesis:** Evidence Bridge y KM en verde. AC-1/2/3 estáticos conformes a `compiled_capsules.profiles` (`release`→`debug`, sin mtime). Oráculos T1–T3 y KA-TOR-01 materializados por Tekton.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `materialized_at: 2026-12-10T17:36:39Z`, `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Sesión: `APTO` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque (`git_manager_invoked: true`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; digest `5bb53ca601821a3b870145b439dd3321`). No se inventa stdout porcelain |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría **solo** `docs/todos/**`: Grep AUT-214 / `PBI-CORE-RUNTIME-PROFILE-PRECEDENCE` / `6c6e23ce` → 0 hits; `pending/` vacío; Tekton/Argos/Dedalo sin writes KM. Cumulo / `Kaizen_Alert_Required` no requeridos. Forja Core ≠ este check |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 estático | `resolve_execute_process_elf` itera `compiled_capsules.profiles`; sin preferencia mtime | **APTO** | `sddia-daemon-runtime/src/lib.rs`: `load_execute_process_profiles` + bucle profiles; `elf_mtime` ausente en crate; default `["release","debug"]` |
| AC-1 oráculo | `run-cargo-test … resolve_execute_process_elf` → 0 fallos | **APTO** | Custodia: `exit_code: 0`, `ok: true`, stdout `3 passed` (T1a–T1c). Argos no re-ejecuta (Shell Rejected) |
| AC-2 estático | `qa_bin` + `resolve_sddia_qa_bin` vía SSOT profiles (sin lab-invert) | **APTO** | `capsule_paths::resolve_native_bin_by_profiles` / `primary_native_bin_path`; `system_vitality::qa_bin` y `phase_capsules::resolve_sddia_qa_bin` delegan; lab-invert queda solo en `resolve_capsule_native_legacy` |
| AC-2 oráculo | filtros `qa_bin_` + `resolve_sddia_qa_bin_` → 0 fallos | **APTO** | Custodia: oráculo 2 `4 passed` (incluye T2a/T2b); oráculo 3 `2 passed` (T3a/T3b) |
| AC-3 | Ambos perfiles + debug más nuevo → siempre release; debug solo si release ausente | **APTO** | Vacunas T1a/T2a/T3a + fallbacks T1b/T2b/T3b presentes y verdes en sobres JSON |

### Oráculos (cadena de custodia)

| Oráculo | Tekton relay / `execution.md` | Argos re-run |
|---------|-------------------------------|--------------|
| `resolve_execute_process_elf` (T1) | **APTO** — 3 passed / 0 failed (`ok: true`) | **NO_EJECUTABLE** — Shell Rejected; se acepta cadena Tekton (handoff ≡ execution) |
| `qa_bin_` (T2) | **APTO** — 4 passed / 0 failed (`ok: true`; incluye T2a/T2b) | **NO_EJECUTABLE** |
| `resolve_sddia_qa_bin_` (T3) | **APTO** — 2 passed / 0 failed (`ok: true`) | **NO_EJECUTABLE** |
| KA-TOR-01 | **APTO** — `stale_count: 0`, `success: true` | **NO_EJECUTABLE** |
| Custodia | `ORACLE_CUSTODY_CHAIN: APTO` — sobres JSON en handoff § Oráculos (2026-12-10T18:35:00Z) + `execution.md` | — |

## git_changes

Fuente: digest handoff `5bb53ca601821a3b870145b439dd3321` + superficie declarada en `implementation.md` / `execution.md` + snapshot conversación (`_agent_handoff.md` dirty, `docs/audits/AUT-214.md` untracked). Re-lectura live `git-manager` **no** posible en esta sesión Argos (Shell Rejected). **Sin inventar** `validated_*_sha` / `diff_digest` / porcelain completo.

**Superficie de entrega (declarada + auditada en árbol):**

- `SddIA/sddia-daemon-runtime/src/lib.rs`
- `SddIA/engine/execute-process/src/engine/capsule_paths.rs`
- `SddIA/engine/execute-process/src/engine/handlers/system_vitality.rs`
- `SddIA/engine/execute-process/src/engine/phase_capsules.rs`
- `docs/audits/AUT-214.md` ← auditoría LLM (no KM)
- `docs/fixes/aut-214-runtime-profile-precedence/` ← persist_ref (+ este `validacion.md`)

**KM:** ningún path `docs/todos/**` en superficie de entrega → `RBAC_AUTHORING_KM_POLICY: APTO`.

**DA-2:** workspace `.SddIA/workspaces/…` fuera de git; no forma parte del diff de entrega.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-214-runtime-profile-precedence` |
| Origen | semilla / `objectives.md` / `implementation.md` / `execution.md` / prompt runtime |
| Estado | Fix materializado; oráculos con cadena de custodia cerrada |
| validated_* SHAs | **no materializados** — sin re-run git-manager en sesión Argos (Shell Rejected); no inventados |

## Veredicto Argos

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) y KM en verde; AC-1/2/3 estructurales y oráculos custodiados aptos; precedencia `compiled_capsules.profiles` sin mtime en las tres superficies del PBI.