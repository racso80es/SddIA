---

feature_name: aut-371-epoch-gates-v1-v2
created: "2027-01-01"
updated: "2027-01-01"
process: feature
purpose: "Objetivos estabilizados de AUT-371 (PBI-4c): gates deterministas binarios V1ReadOnly / V2Strict en execute-process"
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-371-epoch-gates-v1-v2
persist_ref: docs/features/aut-371-epoch-gates-v1-v2
pbi_ref: AUT-371
tracker_ref: AUT-371
refinement_execution_id: "1f007e48-b73e-44b8-bee1-76adbb33891c"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
audit_source: .SddIA/audits/1970-01/9c8b5eb8-0dc5-46ba-b897-35ac4bd4bf6e/audit-report.json
audit_findings:
  - WZ-E2-04
depends_on:
  - AUT-369
execution_id: "657be651-7892-4adb-8ad4-a0c6f1f08cf8"
---
# Objetivos — aut-371-epoch-gates-v1-v2

## Misión

Persistencia v2 (**PBI-4c**, hallazgo `WZ-E2-04`): implementar la regla binaria determinista `V1ReadOnly` / `V2Strict` en los cinco gates de coherencia y cierre de `execute-process` (`apto_coherence`, `parental_close_gate`, `done_gate`, `pull_request_review` y `qa_attestation`), leyendo sobres JSON tipados v2 mediante `FsDualArtifactStore::read(ReadMode::Full)` en cierre y fallando cerrado ante cualquier violación de integridad o mezcla de épocas, sin regresiones sobre expedientes históricos `V1ReadOnly` y respetando íntegramente la Barrera P7.

## Objetivos

| ID | Objetivo | Métrica |
|----|----------|---------|
| **O-1** | Coherencia APTO y `doc_closure` epoch-aware | `validate_apto_coherence` y `validate_doc_closure_coherence` invocan `detect_epoch`; en `V2Strict` evalúan C2, C3, C5 y checks troncales exclusivamente sobre sobres v2 en `ReadMode::Full` sin exigir frontmatter YAML en `validacion.md` |
| **O-2** | Bloqueo fail-closed determinista | `MixedSchemaVersion`, `PairIncomplete`, `DerivedMismatch` y `StateIntegrityMismatch` (más errores de lectura/narrativa v2) bloquean en los 5 gates antes de cualquier retorno temprano, sin degradar a `Git` ni retornar `Ok` |
| **O-3** | Cierre parental, Done, PPR y atestación en `V2Strict` | `parental_close_gate`, `done_gate`, `pull_request_review` y `qa_attestation` operan con `ReadMode::Full` en cierre; ningún veredicto en memoria ni triaje docs-only por `.md` sustituye al sobre tipado; verificación de sello v2 sin no-op por ausencia de frontmatter |
| **O-4** | Regresión histórica 0 % | 100 % verde en fixtures `V1ReadOnly` y compatibilidad total con productores v2 opt-in de `AUT-370` (default `V1`) |
| **O-5** | Calidad, gobernanza y Barrera P7 | Tests filtrados `--lib` + integración `aut371_epoch_gates` verdes vía `sddia-qa run-cargo-test`; `sddia-qa verify-contracts-parity --json` verde; `KA-TOR-01` (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`); 0 cambios en `sddia-core/`, 0 B en `sddia-io/`, 0 handlers/deps nuevas en `execute-process`, presupuesto LOC `<= 109_000` |

## Alcance

**Dentro:**

- `SddIA/engine/execute-process/src/engine/apto_coherence.rs` (`validate_apto_coherence`, `validate_doc_closure_coherence`).
- `SddIA/engine/execute-process/src/engine/parental_close_gate.rs` (resolución v2, AC abiertos, `claims_success`, evidencia de refine en artefactos no pareados).
- `SddIA/engine/execute-process/src/engine/done_gate.rs` (`resolve_done_gate`, `pre_push_check` fail-closed sin `.unwrap_or(DoneGate::Git)`, preservación de `L-DEGRADE`).
- `SddIA/engine/execute-process/src/engine/pull_request_review.rs` (`promote_ppr_verdict_after_veredicto`, `documental_triage_deterministic`, `verify_diff_digest_ppr_from_inputs`, `handoff_accept_pr`).
- `SddIA/engine/execute-process/src/engine/qa_attestation.rs` (`ppr_verdict_aprobado`, `try_write_from_ppr` y verificación de sello v2 vía `verify_cycle_diff_seal`).
- Helpers compartidos epoch-aware con errores tipados en el crate librería `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist` (ya declarado en `execute-process/Cargo.toml:26`, 0 dependencias nuevas).
- Suite de integración `SddIA/engine/execute-process/tests/aut371_epoch_gates.rs` (fuera del cómputo P7 `walkdir_rs`).

**Fuera:**

- `SddIA/sddia-core/`, `SddIA/sddia-io/` (incluido `imprenta.rs`), nuevos handlers en `execute-process/src/engine/handlers/` y nuevas dependencias en `execute-process/Cargo.toml` o `sw-cycle-persist/Cargo.toml`.
- Modificaciones en `SddIA/engine/execute-process/src/engine/diff_seal.rs`, DCC, `accept-pr` y CI (`PBI-4d`).
- Suite E2E completa v1/v2 (`PBI-4e`) y retirada de scraping v1 (`PBI-5`).
- Escritores v2 de agentes (`plan`, `execution`), cambios de esquema en DTO v2, migración de expedientes históricos y semillas Kaizen en `docs/todos/`.

## Criterios de aceptación

AC-1 a AC-3 y oráculos de cierre detallados en `clarify.md` (sección **D4**); decisiones vinculantes en **D3** y handoff técnico a Dedalo en **D6**.

## Ley aplicada

- `features-documentation-pattern`.
- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
- KM exclusivamente vía `agent:cumulo` o `Kaizen_Alert_Required`.
- Escritura en piloto exclusivamente vía aduana MCP `sddia-workspace-server`.
