---
global: NO_APTO
verdict: blocked
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC1_CANONICAL_BUG_FIX_DOR: APTO
  AC2_ZERO_TRACKER_WRITES_CLARIFICATION: APTO
  AC3_DOT_SDDIA_PATH_INTEGRITY: APTO
  AC4_REGRESSION_DA2_KA_TOR: NO_APTO
branch: fix/aut-175-refine-item-dor-extractor-fix
feature_name: aut-175-refine-item-dor-extractor-fix
created: "2026-12-05"
process: bug-fix
phase: verification
branch_name: fix/aut-175-refine-item-dor-extractor-fix
persist_ref: docs/fixes/aut-175-refine-item-dor-extractor-fix
tracker_ref: AUT-175
document_id: PBI-CORE-REFINE-ITEM-DOR-EXTRACTOR-FIX
execution_id: "1eedb021-eea7-41c8-9dc8-2dee0e3a8d02"
agent: argos
formal_evidence_detail: "verify-process-integrity: OK"
git_evidence_digest: "593f057c8a826c9d4fc8ca0c7c8a71d2"
git_changes:
- .SddIA/lab-linear-store.json
- SddIA/core/eda-coverage.json
- SddIA/engine/execute-process/src/engine/handlers/refine_item/dor.rs
- SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs
- SddIA/engine/execute-process/src/engine/item_lifecycle_frontmatter.rs
- docs/audits/AUT-175.md
- docs/fixes/aut-175-refine-item-dor-extractor-fix/
blocking_findings:
- "AC-4 DA-2: git_status muestra M .SddIA/lab-linear-store.json (≠ 0 paths .SddIA/)"
- "AC-4 oráculos cargo/KA-TOR-01 no re-ejecutables vía MCP run_check (CERBERO_DENY / PATH)"
- "Handoff Tekton status=blocked vs execution.md verdict=ok — no se inventa resolución"
---

# Validación — AUT-175 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **blocked** (`NO_APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `1eedb021-eea7-41c8-9dc8-2dee0e3a8d02` |
| branch_name | `fix/aut-175-refine-item-dor-extractor-fix` |
| persist_ref | `docs/fixes/aut-175-refine-item-dor-extractor-fix` (PersistKind::Fix) |
| Evidencia runtime (machine) | `TECH_FORMAL_EXECUTE_PROCESS: APTO`, `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`, `source: prosthesis_subprocess`, digest `593f057c8a826c9d4fc8ca0c7c8a71d2` |
| KM (`docs/todos/**`) | Sin writes ilegítimos Tekton/Argos → **APTO** |
| Oráculos re-ejecutados por Argos | **No** (`cargo` CERBERO_DENY; `sddia-qa` / `verify-compiled-capsules` no en whitelist/PATH MCP) |

**Síntesis:** AC-1…AC-3 se confirman por auditoría estática MCP del código locked (`dor.rs`, `run.rs`, `item_lifecycle_frontmatter.rs`; `prepare.rs` sin diff, hereda D1). **AC-4 no apto** por árbol con `.SddIA/lab-linear-store.json` modificado y por imposibilidad de re-materializar `cargo test -p execute-process` / KA-TOR-01 desde esta aduana. No se declara éxito global.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` → Runtime evidence (machine) `source: prosthesis_subprocess`; `formal_evidence_detail: verify-process-integrity: OK`; sesión Argos `prosthesis_subprocess` |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque (`git_manager_invoked: true`, digest `593f057c…`); cápsula MCP `git_status` materializada |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | `git_status` sin paths bajo `docs/todos/**`; `docs/todos/pending` vacío; ningún TODO semilla por Tekton/Argos |

### Criterios de aceptación (auditoría estática MCP)

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Paridad `bug`/`fix` DoR sin colisión `dor_profile` | **APTO** | `dor::canonicalize_item_type`; `required_sections`/`dor_ok`/`resolve_item_type` canónicos; `run.rs` compara `canonicalize(dto.dor_profile) == canonicalize(item_type)`; tests `aut175_type_bug_*`, `aut175_dor_profile_bug_*` |
| AC-2 | 0 writes tracker en `needs_clarification` | **APTO** | Rama `!wants_refined` retorna sin `update_issue_description` / `update_issue_state` / `create_comment` de resellado; `clarification_tracker_write_ops() -> &[]`; test `aut175_clarification_zero_tracker_write_ops` |
| AC-3 | Integridad paths `.SddIA/...` | **APTO** | Regex `r"(?:\.SddIA|SddIA)(?:/[\w.\-]+)+"` (`.SddIA` primero); test `aut175_extract_preserves_dot_sddia_prefix` |
| AC-4 | Regresión suite + KA-TOR-01 + DA-2 (0 `.SddIA/` en diff) | **NO_APTO** | Ver bloqueo abajo |

### AC-4 — detalle de bloqueo

1. **DA-2 (observable ahora):** MCP `git_status` lista `M .SddIA/lab-linear-store.json`. Contradice el criterio «0 ficheros bajo `.SddIA/`» y la nota de `execution.md` («efectos e2e revertidos»). También aparece `M SddIA/core/eda-coverage.json` (fuera de superficie locked).
2. **Oráculos no re-ejecutables:** `run_check cargo` → CERBERO_DENY; `sddia-qa` / `verify-compiled-capsules` → no en PATH/whitelist. Tekton documenta filtro `aut175_` 6/6 y KA-TOR-01 `stale_count: 0`, pero Argos **no** re-materializa esa evidencia.
3. **Cadena de custodia inconsistente:** handoff Tekton `status: blocked` (1 fail e2e ajeno / KA-TOR no ejecutado en ese momento) vs `execution.md` `verdict: ok`. Sin re-run, no se elige el verdicto feliz.

### Oráculos (cadena de custodia)

| Oráculo | Tekton (`execution.md`) | Argos re-run |
|---------|-------------------------|--------------|
| Tests `aut175_*` (filtro) | ok (6 passed) | **NO_EJECUTABLE** — CERBERO_DENY / PATH |
| `cargo test -p execute-process` completo | nota: e2e Linear puede fallar en paralelo | **NO_EJECUTABLE** |
| KA-TOR-01 `verify-compiled-capsules` | ok (`stale_count: 0`) | **NO_EJECUTABLE** |
| DA-2 0 paths `.SddIA/` | ok (claim) | **NO_APTO** — `M .SddIA/lab-linear-store.json` en `git_status` |

## git_changes

Fuente: MCP `git_status` (git-manager; digest handoff `593f057c8a826c9d4fc8ca0c7c8a71d2`). Working tree **sin commit** de cierre.

**Modified:**

- `.SddIA/lab-linear-store.json` ← **bloqueante DA-2**
- `SddIA/core/eda-coverage.json` ← fuera de superficie locked
- `SddIA/engine/execute-process/src/engine/handlers/refine_item/dor.rs`
- `SddIA/engine/execute-process/src/engine/handlers/refine_item/run.rs`
- `SddIA/engine/execute-process/src/engine/item_lifecycle_frontmatter.rs`

**Untracked:**

- `docs/audits/AUT-175.md`
- `docs/fixes/aut-175-refine-item-dor-extractor-fix/`

**Sin diff de código en** `prepare.rs` (herencia D1 vía `dor::resolve_item_type`, coherente con `implementation.md`).

**KM:** ningún path `docs/todos/**` en el diff → `RBAC_AUTHORING_KM_POLICY: APTO`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-175-refine-item-dor-extractor-fix` |
| Origen | semilla / `implementation.md` / `execution.md` |
| Estado | Rama de feature; cambios locales sin sellar; cierre delivery pendiente |
| Nota | No se valida `origin/main...HEAD` commitado: el working tree aún arrastra `.SddIA/` dirty |

## Veredicto Argos

**blocked** — `NO_APTO`. Evidence Bridge y KM en verde; AC-1…AC-3 aptos por código; **AC-4 bloquea** por dirty `.SddIA/` + oráculos no re-ejecutados + inconsistencia handoff/execution. Remediación mínima antes de re-aduana: revertir/limpiar `.SddIA/lab-linear-store.json` (y drift `eda-coverage.json` si no pertenece al fix) y materializar evidencia verde de suite/KA-TOR vía canal permitido.
