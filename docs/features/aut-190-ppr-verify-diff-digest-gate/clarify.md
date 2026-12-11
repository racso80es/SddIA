---
feature_name: aut-190-ppr-verify-diff-digest-gate
created: "2026-12-11"
purpose: Estabilización de requisitos — gate verify-diff-digest bloqueante en PPR (AUT-190)
process: feature
branch_name: feat/aut-190-ppr-verify-diff-digest-gate
persist_ref: docs/features/aut-190-ppr-verify-diff-digest-gate
document_id: PBI-CORE-PPR-VERIFY-DIFF-DIGEST-GATE
tracker_ref: AUT-190
related:
  - AUT-182
  - AUT-184
execution_id: "481b888c-93c1-4b02-b690-a128f14a9f56"
phase: mayeuta-stabilization
agents: mayeuta
---

# Clarificación — aut-190-ppr-verify-diff-digest-gate

Semilla `PBI-CORE-PPR-VERIFY-DIFF-DIGEST-GATE` (type: `kaizen`, effort_est: `S`, value_class: `BLINDAJE`). Laudos de requisitos sellados en Linear (`refinement: refined`).

## D0 — Problema

`pull-request-review` puede emitir `qa-attestation/1.0` con `verdict: aprobado` cuando `{persist_ref}/validacion.md` tiene `diff_digest` ausente o desincronizado respecto al `HEAD` auditado (caso `AUT-184` / `EXEC 582fd66e`).

## D1 — Laudos

| Ref | Laudo |
|-----|-------|
| L-GATE-SCOPE | Gate en `Triaje técnico` (perfil `full`) y en `Triaje documental` (perfil `docs-only`), más salvaguarda en `qa_attestation::try_write_from_ppr` antes de escribir atestación. |
| L-FAIL-CLOSED | Si falla `verify_diff_seal_at_head`, fase/triaje `NO_APTO`; prohibido `aprobado` en atestación. |
| L-OUT-OF-SCOPE | Sin cambios en cálculo de `diff_seal.rs` ni política `diff.renames`; sin tocar fases de `accept-pr`. |

## D2 — Criterios de aceptación

- AC-1: mismatch `full` bloquea triaje/try_write.
- AC-2: mismatch `docs-only` bloquea triaje documental/try_write.
- AC-3: sellado coherente permite camino feliz sin mutar worktree indebidamente.
- AC-4: vacunas `aut190_*` en `--lib`; KA-TOR-01 limpio tras rebuild.