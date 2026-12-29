---
feature_name: memory-batch-embed-lazy-port
created: "2026-12-29"
updated: "2026-12-29"
process: feature
branch_name: feat/memory-batch-embed-lazy-port
persist_ref: docs/features/memory-batch-embed-lazy-port
pbi_ref: AUT-353
refinement_execution_id: "b167f380-96b0-4de8-9e5b-ff133a887c9f"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: blueprint-ready
phases:
  - id: T0-ola0-oracle-red
    status: done
    intent: Capturar oracle-red.log de tests nuevos AC-1…AC-5 antes de cambios productivos
  - id: T1-gemini-batch-embed
    status: done
    intent: Override embed_batch con :batchEmbedContents, chunks ≤ 100, L2, 429, mock HTTP local
  - id: T2-reindex-batch-repos
    status: done
    intent: reindex_embeddings ×4 con embed_batch + merge_insert por lote; dry_run; idempotencia; reanudación
  - id: T3-lazy-compact-status
    status: done
    intent: open_maintenance; run lazy; compact y status sin proveedor ni clave
  - id: T4-verify-ac-capsules
    status: done
    intent: AC-1…AC-5, seal, KA-TOR, DCC, docs forja
rbac_ok: true
scope: "Batch HTTP Gemini + reindex por lote ×4 + lazy port compact/status; 0 B sddia-io y core/memory; P7; KA-TOR satélite"
tracker_channel: "linear:AUT-353"
baseline_sha: e996e678
depends_on: []
execution_id: "c153db7e-c690-4550-b393-126a6a4b5732"
---
# Plan / Blueprint — memory-batch-embed-lazy-port

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-353**).

`target_executor_rbac.allowed_policies` de Tekton: `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations` (más `chaos-engineering` y `tracker-operations`, no usadas aquí).

## Viabilidad RBAC

Cruce mecánico contra `tekton.md` `allowed_policies` y el `context` de cada cápsula:

| Cápsula | context | ¿Permitida? |
|---------|---------|-------------|
| `skill:filesystem-manager` | `filesystem-ops` | sí |
| `skill:shell-executor` | `system-operations` | sí (`cargo test/clippy/build` selectivo) |
| `skill:git-manager` | `source-control` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` | `ecosystem-evolution` | sí — seal-capsules y, si aplica, `entity-manager` para `lancedb-memory-adapter.md` (**L-CAPSULE**) |
| `quality-assurance` como política Tekton | — | **no** está en `allowed_policies`; tests van por `skill:shell-executor` |
| entity-manager mutando genoma ajeno por FS directo | — | **no**; cápsula indexada solo vía `execute-process` → `entity-manager` |

**Prohibido:** fallback a hashing; mutar `SddIA/core/memory` o `SddIA/sddia-io`; handlers / `match process_name`; TODOs bajo `docs/todos/`; `--workspace` en `release`; número mágico de binarios; atajo in-process en tests AC-1 cuando hay URL mock; compact vía `open_with_embedder`.

## Patrones aplicados

| UUID | Título | Uso |
|------|--------|-----|
| `b6a9ed14-3a0d-4f5b-8444-d1b867335daf` | ssot-paths-resolution | `persist_ref`, Cúmulo, Lance path y evidencia bajo rutas SSOT; **[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]** en T0/T4 docs |

---

## Fases declarativas

```yaml
phases:
  - name: "T0 Ola 0 oracle red"
    intent: "Añadir solo tests nuevos de AC-1…AC-5 y capturar oracle-red.log antes de código productivo."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager"]
  - name: "T1 Gemini batch embed"
    intent: "Override embed_batch :batchEmbedContents; chunk ≤ 100; L2; 429; mock HTTP local."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 Reindex batch repos"
    intent: "embed_batch + merge_insert por lote ×4; dry_run; idempotencia; reanudación."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 Lazy compact + status"
    intent: "open_maintenance; run sin puerto en compact/status; tests AC-3 sin clave."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor", "action:execute-process"]
  - name: "T4 Verify AC + capsules"
    intent: "AC-1…5: tests, P7/IO, seal, verify-compiled-capsules, DCC, docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Ola 0 oráculo en rojo (**KZ-PRM-01**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | Baseline hermético | Registrar en `execution.md`: `git status --porcelain` (vía git-manager); ausencia de `.events` / `orchestration` / `telemetry` / `_lab` en raíz; `systemctl --user list-units 'sddia-*'`; tests baseline con `env -u SDDIA_EVENT_STORE -u SDDIA_EXECUTE_PROCESS_BIN` |
| T0.2 | Tests nuevos **sin** lógica productiva | Añadir únicamente los tests nombrados de `spec.md` §6. El comando AC-4 en baseline viejo puede estar verde: **no** usar ese verde como Ola 0 |
| T0.3 | Oráculos AC-1…AC-5 | Ejecutar AC-4. **Debe** fallar por los tests nuevos |
| T0.4 | `oracle-red.log` | Persistir stdout/stderr + exit codes bajo `docs/features/memory-batch-embed-lazy-port/oracle-red.log` **[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]** |
| T0.5 | Gate | **No** iniciar T1 productivo sin `oracle-red.log` materializado en rojo |

**Commit** (`git-manager`): `test(memory): capture batch embed lazy port oracle red baseline`.

---

## T1 — `GeminiHttpEmbedder::embed_batch` (**AC-1** / **L-BATCH** / **L-LAB** / **L-OLLAMA**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | Config | `batch_chunk_size` default 100; clamp 1–100; env `SDDIA_EMBEDDING_BATCH_CHUNK` |
| T1.2 | Override | `embed_batch`: vacío `Ok([])`; ítem vacío `EmptyInput`; chunks; POST `:batchEmbedContents` |
| T1.3 | Parseo | cardinalidad; dim 384; L2 por vector; `InvalidResponse` si mismatch |
| T1.4 | 429 | Reutilizar `post_json` |
| T1.5 | Lab | Con `SDDIA_LAB_MOCK_GEMINI_URL`: HTTP real. Tests con `TcpListener` local |
| T1.6 | Ollama | `embed_batch` secuencial; **0** AC |
| T1.7 | Suite vieja | `contract_suite_passes_on_deterministic_lab_mock` permanece verde (atajo solo sin URL) |
| T1.8 | Verde parcial | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p gemini-http-embed --lib` |

**Commit:** `feat(memory): batch Gemini embeddings via batchEmbedContents`.

---

## T2 — Reindex por lote ×4 (**AC-2** / **L-REINDEX** / **L-SEM**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | Evolution | chunks 100; `embed_batch` sobre `payload`; un `merge_insert(&["id"])` multi-fila |
| T2.2 | Atoms | `atom_embed_text`; `merge_insert(&["id"])` |
| T2.3 | Thought | `content`; `merge_insert(&["node_id"])` |
| T2.4 | Preferences | `canonical_embedding_text`; `merge_insert(&["revision_id"])` |
| T2.5 | Semántica | `dry_run` sin embed/mutación; homogéneas omitidas; segunda pasada 0; reanudación tras fallo de lote |
| T2.6 | Spy | reindex N>1: `embed_batch` usado; `embed_text` no usado en ese camino |
| T2.7 | Helper test | `reindex_embeddings_batched` con `batch_size` 2 para oráculo de reanudación |
| T2.8 | Verde parcial | `cargo test --lib` de los 4 `-p sddia-infrastructure-lancedb-*` |

**Commit:** `feat(memory): reindex LanceDB tables with embed_batch and merge_insert lots`.

---

## T3 — Lazy port (**AC-3** / **L-LAZY** / **L-AC3** / **L-FAILCLOSED**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | Adapters | `embedder: Option<Arc<...>>`; `open_maintenance`; métodos de embed fallan cerrado si `None` |
| T3.2 | Satélite `run` | compact **antes** de `resolve_embedding_port`; abre con `open_maintenance` |
| T3.3 | Status | early-return intacto |
| T3.4 | Tests AC-3 | compact + status sin `SDDIA_EMBEDDING_PROVIDER` ni `GEMINI_API_KEY`; reindex sigue exigiendo proveedor |
| T3.5 | Hashing | **prohibido** instanciar `LocalHashingEmbedder` en compact productivo |
| T3.6 | Doc cápsula | Actualizar `lancedb-memory-adapter.md` (entity-manager si indexado) |
| T3.7 | Verde parcial | `cargo test -p lancedb-memory-adapter --lib` |

**Commit:** `feat(memory): resolve EmbeddingPort lazily for compact and status`.

---

## T4 — Verificación AC + cápsulas (**AC-1**…**AC-5** / **L-IO** / **L-P7** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T4.1 | AC-4 comando | `spec.md` §6.1 con `RUSTFLAGS="-Dwarnings"` |
| T4.2 | AC-4 IO/kernel | `skill:git-manager` diff `SddIA/sddia-io/` y `SddIA/core/memory/` vs `origin/main` → vacío |
| T4.3 | P7 | 0 handlers nuevos; 0 ramas `match process_name` |
| T4.4 | Clippy | `-D warnings` en los `-p` del alcance `--all-targets` |
| T4.5 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p lancedb-memory-adapter` y cualquier `-p` stale; **PROHIBIDO `--workspace`**. Repetir perfil debug si el host sella `profile: debug` |
| T4.6 | Seal | `execute-process --seal-capsules` con JSON `names` del blast radius, `write_genome: false`, `write_witness: true`, perfiles `release` y `debug` |
| T4.7 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| T4.8 | DCC | `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → `oracle-green.log` bajo `persist_ref` |
| T4.9 | Docs | `implementation.md`, `execution.md`, `validacion.md` mapa plano `AC-n: APTO` **[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]** |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

1. **T0** obligatorio (rojo de tests nuevos) antes de código productivo.
2. **T1** batch HTTP usable con mock local.
3. **T2** reindex por lote ×4.
4. **T3** lazy compact/status.
5. **T4** congelación `--lib` → build `-p` → seal → KA-TOR-01 → DCC → docs.

### Secuencia de build obligatoria (T4 — sin `--workspace`)

1. **Congelar y validar debug:** clippy + `--lib` AC-4.
2. **Detectar stale:** `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json`.
3. **Release/debug solo `-p` afectados** — PROHIBIDO `--workspace`.
4. **Resellar** `release` + `debug` (`write_genome: false`, `write_witness: true`).
5. **KA-TOR-01** — igualdad binarios/crates; stale/missing 0; success true.
6. **`--lib` post-seal + DCC** — evidencia bajo `docs/features/memory-batch-embed-lazy-port/`.
7. **Coherencia:** `execution.md` sin literales prohibidos; `validacion.md` `AC-1: APTO` … `AC-5: APTO`.

No mutar `sddia-io` ni `SddIA/core/memory`. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-5 según `spec.md` / `objectives.md`, cada uno con oráculo de `spec.md` §6.
- `oracle-red.log` antes de Ola 1; `oracle-green.log` al cierre.
- Laudos L-MISSION, L-BATCH, L-REINDEX, L-SEM, L-LAZY, L-AC3, L-FAILCLOSED, L-LAB, L-IO, L-P7, L-CAPSULE, L-OLLAMA, L-SCOPE, L-TRACKER, L-GIT respetados.
- Decisiones D5 de `spec.md` §1 aplicadas.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-353**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Tests AC-1 pasan por atajo in-process | URL mock obliga HTTP; assert de path `:batchEmbedContents` (**L-LAB**) |
| AC-4 baseline ya verde | T0 añade tests nuevos; rojo = esos tests (**KZ-PRM-01**) |
| Compact sin puerto abre hashing | `open_maintenance` + `embedder: None`; fail-closed (**L-FAILCLOSED**) |
| `dry_run` dispara HTTP | 0 `embed_batch` / 0 `merge_insert` (**L-SEM**) |
| Fallo parcial duplica o pierde filas | chunks ya homogéneos se omiten; reanudación (**L-SEM**) |
| Cardinalidad batch mentirosa | abortar lote sin persistir (**L-BATCH**) |
| Chunk > 100 | clamp duro a 100 |
| Ampliar AC-3 a reindex | reindex sigue fail-closed sin proveedor (**L-AC3**) |
| Diff accidental kernel/I/O | Diff gate T4 (**L-IO**) |
| Engordar execute-process | P7; blast radius = rebuild `-p` si stale (**L-P7**) |
| Saltar Ola 0 | Gate T0: sin `oracle-red.log` rojo no hay T1 |
| Semilla «1 binario» | Done = invariante KA-TOR-01 (**L-CAPSULE**) |
| Mutar `.md` de tool a mano | `entity-manager` + cobertura EDA |
