---
feature_name: man-58-evolution-write-determinista
created: "2026-12-01"
process: feature
purpose: Registro de implementación Tekton — evolution-write determinista + intent tipado + orden DCC
branch_name: feat/man-58-evolution-write-determinista
persist_ref: docs/features/man-58-evolution-write-determinista
tracker_ref: MAN-58
document_id: PBI-EVOLUTION-WRITE-DETERMINISTA
execution_id: "69300554-bc05-4bd7-afa9-ed1f71533489"
---

# Implementación — man-58-evolution-write-determinista

## Entregables materializados (MCP)

| Tarea | Artefacto |
|-------|-----------|
| T0 | `docs/features/man-58-evolution-write-determinista/oracle-red.log` |
| T1 | `SddIA/contracts/sddia.evolution.intent.schema.json` + `EvolutionIntentDto` (`sddia-io` contracts/validate/lib) + brazo `verify-contracts-parity` + tests `evolution_intent::` |
| T2 | `SddIA/tools/sddia-qa/src/evolution_write.rs` + brazo CLI `evolution-write` en `main.rs`; orquesta `sddia_evolution_register::execute` + persistencia atómica host; bump altas nuevas a `contrato_version` **1.1.2** en cápsula |
| T3 | Derivación host `relacionado` desde `git diff origin/main...HEAD` con L-EXCL/L-SELF; tests unitarios de filtro/mapa tipológico |
| T4 | Fase **Materializar evolution** en `delivery-close-cycle.md` antes de Aduana/Sello; `capsule_evolution_write_before_digest` + test `delivery_close_evolution_before_digest` |
| T5 | Norma `sddia-evolution-sync.md`, skill md `sddia-evolution-register.md`, mandato Cúmulo `[EVOLUTION_WRITE]` |

## Diseño host `evolution-write`

1. Valida envelope `sddia.evolution.intent@1.0.0` (rechazo mecánicos `hash_integrity`/`relacionado`/`id_cambio`/`fecha`/`contrato_version`).
2. Mapa D-E2 `change_type` → `tipo_operacion`.
3. Diff material → `relacionado` (vacío ⇒ skip L-SELF sin escritura).
4. Fecha host ISO date; `descripcion_breve` desde title/motive.
5. Cápsula `execute(alta|…)` con hash SSOT; persist detail+index atómico (`EVOL_ATOMICITY`).
6. `--dry-run`: cero escritura.

## Residuales explícitos

- **Cerbero MCP:** `run_check` niega `cargo` → no recompilación ni `cargo test` en esta sesión; binario `SddIA/target/debug/sddia-qa` puede estar desfasado respecto al source.
- **DA-2:** mutaciones de genoma indexado (norma/skill/codex/agents) se aplicaron vía MCP fs; conviene reseello/`entity-manager` + `recalc-process-hash-signatures` para `delivery-close-cycle.md` / skill hash.
- **Registro evolution de cierre** `bc07b5a4-…` quedó en `contrato_version: 1.1.1` (histórico de esta feature); altas nuevas tras bump salen 1.1.2 — sin migración histórica (D-E8).

## Oráculos post-rebuild (fuera de Cerbero MCP)

```text
SddIA/target/debug/sddia-qa verify-contracts-parity --json
cargo test --manifest-path SddIA/Cargo.toml -p sddia-io evolution_intent::
cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa evolution_write::
cargo test --manifest-path SddIA/Cargo.toml -p execute-process delivery_close_evolution_before_digest::
```
