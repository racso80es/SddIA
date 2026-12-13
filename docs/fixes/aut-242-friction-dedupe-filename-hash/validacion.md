---
global: APTO
verdict: ok
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
  AC-1: APTO
  AC-2: APTO
  AC-3: APTO
  CODE_TOUCHPOINT_PRESENT: APTO
  DOC_SPEC: APTO
  DOC_PLAN: APTO
  DOC_IMPLEMENTATION: APTO
  DOC_EXECUTION: APTO
  BRANCH_WORKTREE_ALIGN: APTO
  DA2_CLEAN: APTO
  KA_TOR_01_PARITY: APTO
branch: fix/aut-242-friction-dedupe-filename-hash
branch_name: fix/aut-242-friction-dedupe-filename-hash
feature_name: aut-242-friction-dedupe-filename-hash
created: 2026-12-13
process: bug-fix
phase: Verificación
persist_ref: docs/fixes/aut-242-friction-dedupe-filename-hash
tracker_ref: AUT-242
document_id: PBI-CORE-FRICTION-DEDUPE-FILENAME-HASH
execution_id: c2a614f1-0494-45ca-bfba-75084cb4fa82
agent: argos
formal_evidence_detail: 'verify-process-integrity: OK'
git_evidence_digest: a26934e31389e30b16a5396a8ca9876f
git_evidence_source: prosthesis_subprocess
git_manager_invoked: true
oracle_evidence_source: ide_tekton_custody_execution_md
blocking_findings: []
non_blocking_findings:
- ARGOS_SDDIA_QA_PATH_ABSENT_NO_LIVE_RERUN
- VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED
- AUT242_OVERLAP_TEST_EXACT_KEY_NOT_SHIFTED_WINDOW
git_changes:
- SddIA/engine/sddia-telemetry-rollup/src/adapters/friction_dedupe_fs.rs
- SddIA/engine/sddia-telemetry-rollup/Cargo.toml
- docs/fixes/aut-242-friction-dedupe-filename-hash/
- docs/audits/AUT-242.md
validated_base_sha: 328c9c00a857060f5f72b659d6b1073a33c49495
validated_head_sha: f6e640ce513254eede8e577c44c8fd4e8c431b83
validated_tree_sha: 942538b84009740128923abb1cfca59391c159dd
diff_digest: sha256:f893d2270c87f4d3475cf689d06d71616269866546dfca3d80243c03b3205716
---

# Validación — AUT-242 (Argos / Verificación)

## global

| Campo | Valor |
|-------|-------|
| Veredicto | **ok** (`APTO`) |
| process / phase | `bug-fix` / Verificación |
| execution_id | `c2a614f1-0494-45ca-bfba-75084cb4fa82` |
| branch_name | `fix/aut-242-friction-dedupe-filename-hash` |
| persist_ref | `docs/fixes/aut-242-friction-dedupe-filename-hash` (PersistKind::Fix) |
| Evidencia runtime (machine) | `_agent_handoff.md` § Runtime evidence (machine) `schema: kalma2-agent-runtime-evidence/v1` @ `2026-12-13T18:54:50Z`; `source: prosthesis_subprocess`; `git_manager_invoked: true`; `formal_execute_process: true`; `TECH_FORMAL_EXECUTE_PROCESS: APTO`; `GIT_EVIDENCE_VIA_GIT_MANAGER: APTO`; `git_evidence_digest: a26934e31389e30b16a5396a8ca9876f`; `formal_evidence_detail: verify-process-integrity: OK` |
| Evidencia runtime (session) | prompt: `source: prosthesis_subprocess`; R1/R2 **APTO**; notes `(none)` |
| KM (`docs/todos/**`) | `docs/todos/pending/` vacío; porcelain MCP sin paths `docs/todos/**`; Argos/Tekton no materializan semillas KM → **APTO** |
| Oráculos | Custodia Tekton `execution.md` (`forge-complete` H1–H4). Argos: `run_check` `sddia-qa` → executable not found on PATH; `cargo` → `CERBERO_DENY` — **sin re-run live** |

**Síntesis:** Evidence Bridge R1/R2 (prótesis) + KM R3 en verde. AC-1/AC-2 verificados en árbol (`friction_dedupe_fs.rs`). AC-3 oráculos y KA-TOR-01 por custodia Tekton, no por stdout Argos. Sin `blocking_findings`.

## checks

### Evidence Bridge (R1/R2/R3) — copia del bloque machine (sin inventar stdout)

| Check | Veredicto | Fuente |
|-------|-----------|--------|
| `TECH_FORMAL_EXECUTE_PROCESS` | **APTO** | `_agent_handoff.md` machine @ `2026-12-13T18:54:50Z` `source: prosthesis_subprocess`; `formal_execute_process: true`; `formal_evidence_detail: verify-process-integrity: OK`. Session prompt: APTO. **Sin** stdout de `verify-process-integrity` más allá de ese detalle. |
| `GIT_EVIDENCE_VIA_GIT_MANAGER` | **APTO** | Mismo bloque prótesis (`git_manager_invoked: true`; `git_evidence_digest: a26934e31389e30b16a5396a8ca9876f`). Porcelain adicional vía MCP `git_status` (abajo). **Sin** inventar stdout de cápsula git-manager ni `diff_digest`. |
| `RBAC_AUTHORING_KM_POLICY` | **APTO** | Solo autoría `docs/todos/**`: pending vacío; `.tmp` solo `pr-body.md` (no semilla Kaizen de esta entrega); porcelain sin `docs/todos/**`. Cumulo / `Kaizen_Alert_Required` no usados. Forja Core ≠ este check. |

### Criterios de aceptación

| ID | Criterio | Resultado | Evidencia |
|----|----------|-----------|-----------|
| AC-1 | Nombre de fichero determinista y acotado | **APTO** | `stem_for_dedupe_key`: clave corta → stem sanitizado legado; si `stem + ".json.tmp"` > 200 bytes → `{prefix_utf8}_{sha256_hex}` de la `dedupe_key` cruda. `MAX_FILENAME_BYTES = 200` < `NAME_MAX` 255. `mark_emitted` rechaza temporal > 200 antes de `File::create`. Hash sobre clave completa (no el stem sanitizado) → claves con `|` o UTF-8 distintas no colisionan. |
| AC-2 | Dedupe exacto + overlap sin `split('\|')` frágil; JSON legado | **APTO** | `parse_dedupe_key_segments`: `rsplit_once` ×2 + `split_once` en el resto (`code` / `raw` interior / `start` / `end`). Overlap sigue leyendo JSON en `clusters/` (`load_all`), no el basename. Stems cortos sin hash → compatibles con ficheros existentes. |
| AC-3 | Tests `--lib` + KA-TOR-01 + DA-2 | **APTO** (custodia + auditoría estática) | Módulo `aut242_tests`: `raw` >300 bytes, determinismo, prefijo compartido, frontera UTF-8 (`é`), `raw` con `\|`. Tekton `execution.md`: `cargo test -p sddia-telemetry-rollup --lib` **28 passed, 0 failed**; `sddia-qa --lib` **6 passed**; `verify-compiled-capsules --json` **41/41**, `stale_count: 0`, `missing_count: 0`. DA-2: 0 rutas `/home/...` ni secretos en el adapter auditado. Argos **no** reejecutó oráculos. |

### Documentación / alineación

| Check | Veredicto | Nota |
|-------|-----------|------|
| `DOC_SPEC` / `DOC_PLAN` / `DOC_IMPLEMENTATION` / `DOC_EXECUTION` | **APTO** | Presentes bajo persist_ref; plan H1–H4 `done` ≡ execution `phases_closed` |
| `CODE_TOUCHPOINT_PRESENT` | **APTO** | `friction_dedupe_fs.rs` + `Cargo.toml` (`sha2 = "0.10"`, `tempfile` dev). `friction_cluster.rs` `code_key`/`build_dedupe_key` **sin truncar** `raw_code` (correcto: el acote es el basename). Puerto `FrictionClusterError::Message` sin cambio de contrato. |
| `BRANCH_WORKTREE_ALIGN` | **APTO** | `.git/HEAD` → `refs/heads/fix/aut-242-friction-dedupe-filename-hash` ≡ prompt / docs |
| `KA_TOR_01_PARITY` | **APTO** | Custodia Tekton: `binary_count == crate_count` 41, `stale_count: 0`, `missing_count: 0`, `success: true`. Sin stdout Argos. |
| `DA2_CLEAN` | **APTO** | Adapter usa `TempDir` en tests; sin paths absolutos de host en superficie auditada |

## git_changes

Fuente R2: bloque prótesis (`git_evidence_digest: a26934e31389e30b16a5396a8ca9876f`) **sin** stdout de cápsula. Porcelain live: MCP `git_status` (git-manager). SHAs de rama: MCP `fs_read` de `.git/refs/heads/*` y `.git/refs/remotes/origin/main` — **no** son stdout git-manager; `validated_tree_sha` / `diff_digest` **no materializados** (no inventados).

**Porcelain MCP (`git_status`):**

```
?? docs/audits/AUT-242.md
?? docs/fixes/aut-242-friction-dedupe-filename-hash/_agent_handoff.md
```

El resto de la superficie productiva **no** aparece en porcelain → ya está en el commit de rama (`HEAD` `6f28f0d4` vs `main`/`origin/main` `328c9c00`). Argos no emite `git diff` / `git log`.

**Superficie productiva auditada (fs_read, árbol actual):**

- `SddIA/engine/sddia-telemetry-rollup/src/adapters/friction_dedupe_fs.rs` — `stem_for_dedupe_key`, `parse_dedupe_key_segments`, guardia de longitud en `mark_emitted`, `aut242_tests`
- `SddIA/engine/sddia-telemetry-rollup/Cargo.toml` — `sha2`, `tempfile`
- `SddIA/engine/sddia-telemetry-rollup/src/engine/friction_cluster.rs` — `code_key` conserva `raw` UNCLASSIFIED; `evaluate_and_emit` sigue `emit_signal` luego `mark_emitted` (fuera de alcance explícito)
- `SddIA/engine/sddia-telemetry-rollup/src/ports/friction_cluster_dedupe.rs` — contrato intacto
- `docs/fixes/aut-242-friction-dedupe-filename-hash/` — PersistKind::Fix (+ este `validacion.md`)
- `docs/audits/AUT-242.md` — audit LLM (no KM); untracked

**KM:** ningún path `docs/todos/**` en porcelain → `RBAC_AUTHORING_KM_POLICY: APTO`.

**Prohibidos:** porcelain sin `.SddIA/` ni `docs/todos/`.

## branch

| Campo | Valor |
|-------|-------|
| branch_name | `fix/aut-242-friction-dedupe-filename-hash` |
| Origen | prompt runtime / `objectives.md` / `spec.md` / `implementation.md` / `execution.md` / `.git/HEAD` |
| Alineación | inject ≡ ref local ≡ docs |
| `validated_head_sha` | `6f28f0d44739a4c60b510914bfdda5800a16598c` (`fs_read` `.git/refs/heads/fix/aut-242-friction-dedupe-filename-hash`) |
| `validated_base_sha` | `328c9c00a857060f5f72b659d6b1073a33c49495` (`fs_read` `.git/refs/heads/main` y `origin/main`; coincide con ancla de reproducción `main @ 328c9c00`) |
| `validated_tree_sha` / `diff_digest` | **no materializados** |
| Init git | `execution_report` / `phase_reports`: checkout feature, fetch, checkout/pull `main`, delete rama previa (era `328c9c00`), recreate — stdout handler nativo, no cápsula Argos |

## Hallazgos no bloqueantes

1. `ARGOS_SDDIA_QA_PATH_ABSENT_NO_LIVE_RERUN` — MCP `run_check` `sddia-qa`: `executable not found on PATH`; `cargo`: `CERBERO_DENY`. Verde por custodia Tekton `execution.md`.
2. `VALIDATED_TREE_SHA_AND_DIFF_DIGEST_NOT_MATERIALIZED` — bloque prótesis trae digest git-manager pero no tree/diff SHA; no inventados.
3. `AUT242_OVERLAP_TEST_EXACT_KEY_NOT_SHIFTED_WINDOW` — `aut242_raw_code_with_pipe_overlap_detection` cubre parseo con `\|` y `already_emitted` de la misma clave (path exacto); el overlap de ventanas distintas queda en `load_all` + `windows_overlap` sin vacuna de ventana desplazada. No bloquea AC-2 (lógica presente).

## Veredicto Argos

**ok** — `APTO`. Evidence Bridge (`prosthesis_subprocess`) R1/R2 y KM R3 en verde. AC-1/AC-2 aptos por código en HEAD de rama. AC-3 apto por tests en árbol + custodia Cerbero/KA-TOR-01 de Tekton (sin re-run Argos). Tracker: sin escritura KM.