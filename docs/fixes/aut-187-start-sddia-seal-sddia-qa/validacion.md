---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_START_SDDIA_RESIDUAL_LIVE_SEAL: APTO
  AC2_SEAL_VACCINE_LIB: APTO
  AC3_HYGIENE_TESTS_KA_TOR_DA2: APTO
branch: fix/aut-187-start-sddia-seal-sddia-qa
branch_name: fix/aut-187-start-sddia-seal-sddia-qa
feature_name: aut-187-start-sddia-seal-sddia-qa
created: 2026-12-07
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-187-start-sddia-seal-sddia-qa
tracker_ref: AUT-187
document_id: PBI-CORE-START-SDDIA-SEAL-SDDIA-QA
execution_id: 830dc9f8-6dff-445c-85a5-c10a669a52d9
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_source: native_state
re_aduana: post-KA-TOR-reseal
git_changes:
- start-sddia.sh
- SddIA/sddia-runtime-parity/src/lib.rs
- docs/fixes/aut-187-start-sddia-seal-sddia-qa/
validated_base_sha: a826285181486a1e09aa0e2a853bcb5235a0e76c
validated_head_sha: 9ec115ea9f493ac1a916e0df44f70152e01a9111
validated_tree_sha: 83443abfbcc8e70740b52fc003f048fd15bc55f1
diff_digest: sha256:6fa211bd34c90ee6b56c75913260383f7792a9a3bb6d1b7e3e0d32e2ecafe7b4
---

# Validación — AUT-187 (Argos / Verificación — re-aduana post reseal)

## global

**APTO** (`ok`) — Re-aduana tras reseal KA-TOR. AC-1/AC-2/AC-3 verdes. Evidence Bridge R1/R2 y KM R3 en verde. No se inventa higiene: oráculos live Argos.

| Campo | Valor |
|-------|-------|
| process / phase | `bug-fix` / Verificación |
| execution_id | `830dc9f8-6dff-445c-85a5-c10a669a52d9` |
| branch_name | `fix/aut-187-start-sddia-seal-sddia-qa` |
| persist_ref | `docs/fixes/aut-187-start-sddia-seal-sddia-qa` (PersistKind::Fix) |
| re_aduana | post-KA-TOR-reseal (previa Argos: NO_APTO stale_count=3) |

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `2026-12-07T11:18:20Z`, `source: native_state`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`; notes `handoff-formal-scan; idempotent-hit`. Session evidence coherente (`TECH_FORMAL_EXECUTE_PROCESS: APTO`). |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque (`git_manager_invoked: true`; notes `handoff-git-apto`). No se inventa stdout; MCP `git_status` materializado en sesión Argos. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Auditoría solo `docs/todos/**`: `pending/` vacío; sin semillas AUT-187 / execution_id bajo KM desde Tekton/Argos. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Resultado | Evidencia |
|----|-----------|-----------|
| AC-1 | **APTO** | `start-sddia.sh` `_ensure_orchestrator`: 4º batch `--seal-capsules` con `names` `[sddia-qa, iota-publish-relay, telegram-watcher, github-bridge-watcher, email-watcher]`, `write_genome:false`, `write_witness:true`, comentario jurisdicción AUT-187. |
| AC-2 | **APTO** | Módulo `start_sddia_seal_vaccine` en `SddIA/sddia-runtime-parity/src/lib.rs` (T1–T3). Live Argos: `SddIA/target/release/sddia-qa run-cargo-test -- -p sddia-runtime-parity --lib start_sddia_seal` → **3 passed / 0 failed**. |
| AC-3 | **APTO** | Ver detalle abajo. |

### AC-3 — detalle (higiene)

1. **Tests (live Argos):** vacuna AC-2 **ok** 3/3 (arriba).
2. **KA-TOR-01 (live Argos, post-reseal):** `SddIA/target/release/sddia-qa verify-compiled-capsules --json` → `crate_count: 41`, `binary_count: 41`, `missing_count: 0`, **`stale_count: 0`**, **`success: true`**, `stale: []`.
3. **DA-2:** 0 writes bajo `docs/todos/` en la entrega; `pending/` vacío; batches con `write_genome:false`.

### Oráculos (Argos)

| Oráculo | Resultado |
|---------|-----------|
| `run-cargo-test -p sddia-runtime-parity --lib start_sddia_seal` | **ok** 3/3 |
| `verify-compiled-capsules --json` | **ok** stale_count=0 success=true |
| Evidence machine R1/R2 | **APTO** (copia handoff native_state) |
| KM `docs/todos/**` | **APTO** sin writes ilegítimos |

## git_changes

Entrega (paths relativos al piloto / PersistKind::Fix), según `implementation.md` / código verificado MCP:

- `start-sddia.sh` — AC-1 4º batch órganos vivos residuales
- `SddIA/sddia-runtime-parity/src/lib.rs` — AC-2 vacuna T1–T3
- `docs/fixes/aut-187-start-sddia-seal-sddia-qa/` — persist Fix (spec/implementation/execution/validacion)

Porcelain MCP `git_status` al auditar (re-aduana):

```text
 M docs/audits/AUT-187.md
?? docs/fixes/aut-187-start-sddia-seal-sddia-qa/_agent_handoff.md
?? docs/fixes/aut-187-start-sddia-seal-sddia-qa/validacion.md
```

Touchpoints de código **no** dirty → working tree ya aplicado/commiteado; sin `docs/todos/**`.

## branch

- `branch_name`: `fix/aut-187-start-sddia-seal-sddia-qa`
- `persist_ref`: `docs/fixes/aut-187-start-sddia-seal-sddia-qa`
- `execution_id`: `830dc9f8-6dff-445c-85a5-c10a669a52d9`
- `tracker_ref`: AUT-187
- `document_id`: PBI-CORE-START-SDDIA-SEAL-SDDIA-QA

## Notas Argos

- `_agent_handoff.md` no reescrito (lectura del bloque machine).
- Sin writes KM bajo `docs/todos/`.
- Git destructivo no invocado; evidencia git de cápsula nativa / MCP `git_status`.
- Re-aduana: la validación previa (`NO_APTO`, KA-TOR stale_count=3) queda supersedida por oráculo live post-reseal (`stale_count=0`, `success: true`).