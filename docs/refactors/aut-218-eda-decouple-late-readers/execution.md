---
feature_name: aut-218-eda-decouple-late-readers
created: "2026-12-10"
process: refactorization
branch_name: refactor/aut-218-eda-decouple-late-readers
persist_ref: docs/refactors/aut-218-eda-decouple-late-readers
tracker_ref: AUT-218
document_id: PBI-CORE-EDA-DECOUPLE-LATE-READERS
execution_id: "7b27c71f-d807-4bc0-8ff8-dffc0a8215b9"
agent: tekton
phase: ejecucion
status: oracle-green-pending-dcc
verdict: ok-oracles
norm_ref: features-documentation-pattern
phases_closed:
  - ola0-red-oracles-baseline
  - writers-proofs-ledgers-cumulo
  - module-1-accept-pr-tracker-meta
  - module-2-kalma2-bridge
  - module-3-github-bridge
  - modules-4-5-6-domain-fracture-topology
  - regress-lib-ka-tor-close
---

# Execution — AUT-218

**Veredicto Tekton (reanudación host): `ok-oracles`.** Implementación T1–T5 materializada; AC-1 estático y oráculos `--lib` / bin `kalma2-bridge` en verde vía `sddia-qa run-cargo-test`; KA-TOR-01 en verde tras `--release --workspace` + `execute-process --seal-capsules` (`write_genome: false`, `write_witness: true`). Pendiente: fase Argos `validacion.md` + DCC del proceso.

| Tarea | Estado | Evidencia |
|-------|--------|-----------|
| T0 | done | `oracle-red.log` |
| T1 | done | `pr_cycle_proofs.rs`, `fracture_dedup.rs`, writers en `actions.rs`, `paths.fractureDedup` |
| T2 | done | `tracker_pbi_meta` / `accept_pr`; tests `orphan_merge`, enrich proof-first |
| T3 | done | `eda_productive.rs` + `main.rs` status/telemetry proof-first |
| T4 | done | `github_bridge.rs` ledger ∪ proofs; tests `github_bridge` |
| T5 | done | `eda_bus` / `route_domain_core` / `eda_bus_topology` |
| T6 | oracles-green | ver § Oráculos y KA-TOR-01 |

## AC

| AC | Estado |
|----|--------|
| AC-1 `K-NO-PROCESSED-READ` | **verde** — 0× `load_domain_ecsts` en 6 módulos productivos; `aut218_no_processed_reads_*` `exit_code: 0` |
| AC-2 `K-ACCEPT-PR-PROOF` | **verde** — `accept_pr` + `tracker_pbi_meta` packs `exit_code: 0` |
| AC-3 `K-LIB-GREEN` | **verde** — packs `execute-process` (`aut218`, `pr_cycle_proofs`, `fracture_dedup`, `tracker_pbi_meta`, `accept_pr`), `kalma2-bridge`, `sddia-daemon-runtime` (`github_bridge`) |
| AC-4 `K-KA-TOR-01` | **verde** — `verify-compiled-capsules --json` |

## Oráculos (sobres host)

Captura consolidada en ejecución Tekton host (`/tmp/aut218_oracles.json`). Resumen:

```json
{
  "execute-process_aut218": 0,
  "execute-process_pr_cycle": 0,
  "execute-process_fracture": 0,
  "execute-process_tracker": 0,
  "execute-process_accept_pr": 0,
  "kalma2-bridge": 0,
  "sddia-daemon-runtime_github": 0
}
```

## KA-TOR-01 (sobre host)

```json
{
  "success": true,
  "binary_count": 41,
  "crate_count": 41,
  "stale_count": 0,
  "missing_count": 0
}
```

Sellado testigos: `execute-process --seal-capsules` con `write_genome: false`, `write_witness: true` (`count_ok: 9` cápsulas drift).