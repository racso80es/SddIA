---
feature_name: mem3-p2-semantic-adapter-reindex
created: "2026-12-26"
updated: "2026-12-26"
process: feature
branch_name: feat/mem3-p2-semantic-adapter-reindex
persist_ref: docs/features/mem3-p2-semantic-adapter-reindex
pbi_ref: AUT-348
document_id: PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX
execution_id: "78bcbec2-3fdb-4677-bcc2-51c9733cf0b3"
refinement_execution_id: "8759eb30-555c-4ae1-bf3f-e60aac9ed7ca"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: ejecucion-tekton
status: ready-for-verification
phases:
  - id: T0-ola0-oracle-red
    status: done
    intent: Capturar oracle-red.log de AC-1…AC-5 antes de cambios productivos
  - id: T1-gemini-http-embed
    status: done
    intent: Crate lib gemini-http-embed; suite mock 384 L2; clave; Ollama opt-in
  - id: T2-inject-repos-guard
    status: done
    intent: Inyectar EmbeddingPort en 4 repos; extract payload; guardia fail-closed; compact preferences
  - id: T3-satellite-reindex
    status: done
    intent: Satélite lib+bin; DI fail-closed; helper clave B1; op reindex
  - id: T4-verify-ac-capsules
    status: done
    intent: AC-1…AC-5, seal, KA-TOR, DCC, docs forja
rbac_ok: true
scope: "Adaptador semántico + cutover LanceDB + reindex; 0 B sddia-io; P7; KA-TOR satélite"
tracker_channel: "linear:AUT-348"
baseline_sha: e1887e18
depends_on:
  - AUT-347
---

# Plan / Blueprint — mem3-p2-semantic-adapter-reindex

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-348** / **PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX**).

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test/clippy/build` selectivo) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → seal-capsules | sí — post-forja (**L-CAPSULE**) |
| entity-manager mutando genoma ajeno | **no** |

**Prohibido:** fallback a hashing; HTTP en kernel; diff `sddia-io`; handlers / `match process_name` / deps en `execute-process`; TODOs bajo `docs/todos/`; `--workspace` en `release`; número mágico de binarios; `{name}.md` de tool para el crate lib; `src/main.rs` en `gemini-http-embed`.

## Patrones aplicados

| UUID | Título | Uso |
|------|--------|-----|
| `b6a9ed14-3a0d-4f5b-8444-d1b867335daf` | ssot-paths-resolution | `persist_ref`, Cúmulo, Lance path y evidencia bajo rutas SSOT; **[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]** en T0/T4 docs |

---

## Fases declarativas

```yaml
phases:
  - name: "T0 Ola 0 oracle red"
    intent: "Capturar oracle-red.log de AC-1…AC-5 antes de código productivo."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager"]
  - name: "T1 gemini-http-embed"
    intent: "Crate lib HTTP aislado; suite mock 384 L2; clave inyectable; Ollama opt-in."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 Inject repos + guard"
    intent: "Arc<dyn EmbeddingPort> en 4 repos; extract_atom_payload_text; guardia; compact preferences."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 Satellite + reindex"
    intent: "lib+bin; DI; helper B1; reindex idempotente dry_run all/skipped."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T4 Verify AC + capsules"
    intent: "AC-1…5: tests, P7/IO, seal, verify-compiled-capsules, DCC, docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Ola 0 oráculo en rojo (**KZ-PRM-01**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | Baseline hermético | Registrar en `execution.md`: `git status --porcelain` (vía git-manager); ausencia de `.events` / `orchestration` / `telemetry` / `_lab` en raíz; `systemctl --user list-units 'sddia-*'`; tests baseline con `env -u SDDIA_EVENT_STORE -u SDDIA_EXECUTE_PROCESS_BIN` |
| T0.2 | Oráculos AC-1…AC-5 | Ejecutar el comando AC-5. En baseline **debe** fallar (crate `gemini-http-embed` ausente; satélite sin `--lib`) |
| T0.3 | `oracle-red.log` | Persistir stdout/stderr + exit codes bajo `docs/features/mem3-p2-semantic-adapter-reindex/oracle-red.log` **[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]** |
| T0.4 | Gate | **No** iniciar T1 sin `oracle-red.log` materializado |

**Commit** (`git-manager`): `test(memory): capture mem3-p2 semantic adapter oracle red baseline`.

---

## T1 — Crate `gemini-http-embed` (**AC-1** / **AC-2** parcial / **L-CRATE** / **L-GEMINI** / **L-MOCK** / **L-KEY** / **L-OLLAMA**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | Layout | `SddIA/tools/gemini-http-embed/{Cargo.toml,src/lib.rs}`; lib-only; glob `tools/*`; **fuera** de `default-members`; **sin** `.md` de tool; **sin** `main.rs` |
| T1.2 | `GeminiHttpEmbedder` | `EmbeddingPort`; `:embedContent` / `:batchEmbedContents`; `outputDimensionality: 384`; L2 cliente; descriptor `gemini` / `gemini-embedding-001` / `384` / `l2` |
| T1.3 | Clave | `api_key` inyectable o `std::env::var("GEMINI_API_KEY")`; Debug redactado |
| T1.4 | Mock | Suite contra servidor local + `lab_mock_gemini_url`; mock determinista por texto |
| T1.5 | 429 | Retry §4.3 de `spec.md` |
| T1.6 | Ollama | Opt-in apagado; tests mock local |
| T1.7 | Deps | Test que parsea `Cargo.toml` y rechaza `execute-process`, `sddia-qa`, `sddia-aduana` |
| T1.8 | Verde parcial | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p gemini-http-embed --lib` |

**Commit:** `feat(memory): add gemini-http-embed EmbeddingPort adapter`.

---

## T2 — Inyección, extract, guardia, compact (**AC-3** / **L-INJECT** / **L-STAMP** / **L-EXTRACT** / **L-PAYLOAD** / **L-GUARD** / **L-COMPACT** / **L-TESTPORT**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | Constructores | `open_with_embedder` en los 4 repos; `open` solo `#[cfg(test)]` con hashing |
| T2.2 | Sello | Escrituras usan `descriptor().model/dim/norm` |
| T2.3 | Atoms payload | Columna `payload` = JSON; embedding = `extract_atom_payload_text` + fallback `atom_id` |
| T2.4 | Test extract | Orden de claves; ausencia de ruido JSON; fallback `{}`; `EmptyInput` en `embed_text("   ")` |
| T2.5 | Guardia | `assert_rows_compatible_with_port`; knn/hybrid fail-closed; escritura en tabla no vacía fail-closed |
| T2.6 | Tests mismatch | Modelo distinto → `ModelMismatch`; `embedding_dim` distinto → `DimensionMismatch` |
| T2.7 | Compact preferences | `compact_versions` homólogo + test idempotente |
| T2.8 | Hashing productivo | Fuentes de repo fuera de `cfg(test)` sin `LocalHashingEmbedder` |
| T2.9 | Verde parcial | `cargo test --lib` de los 4 `-p sddia-infrastructure-lancedb-*` |

**Commit:** `feat(memory): inject EmbeddingPort into LanceDB repos with fail-closed guard`.

---

## T3 — Satélite lib+bin, clave B1, `reindex` (**AC-2** / **AC-3** / **AC-4** / **L-ORACLE** / **L-REINDEX** / **L-TABLE** / **L-KEY**)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | lib+bin | `src/lib.rs` + `main.rs` fino; tests en lib; `[lib]` en Cargo.toml |
| T3.2 | DI | `EmbeddingDiFactory`; capas MAN-36; registra Gemini; hashing solo si id `local-hashing`; unresolved → `ProviderUnavailable` |
| T3.3 | Helper B1 | OS ≻ jerarquía repo; read-only; 0 dep aduana; test precedencia + no fuga |
| T3.4 | Ops existentes | `open_with_embedder` con el puerto resuelto; tests satélite con `local-hashing` |
| T3.5 | `reindex` | tablas + `preferences`→`user_preferences`; `dry_run`; `all`/`skipped`; preservar campos; idempotencia; 429; compact post-mutación |
| T3.6 | Compact op | Ampliar `resolve_compact_table` con `preferences` / `user_preferences` e incluirla en `all` |
| T3.7 | Doc cápsula | Actualizar `lancedb-memory-adapter.md` con `reindex` |
| T3.8 | Verde parcial | `cargo test -p lancedb-memory-adapter --lib` |

**Commit:** `feat(memory): add LanceDB reindex and fail-closed embedding DI in satellite`.

---

## T4 — Verificación AC + cápsulas (**AC-1**…**AC-5** / **L-IO** / **L-P7** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T4.1 | AC-5 comando | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p gemini-http-embed -p lancedb-memory-adapter -p sddia-infrastructure-lancedb-atoms -p sddia-infrastructure-lancedb-evolution -p sddia-infrastructure-lancedb-thought -p sddia-infrastructure-lancedb-preferences --lib` |
| T4.2 | AC-2 Cargo | Tests parsean Cargo.toml del alcance; 0 `execute-process` / `sddia-aduana` |
| T4.3 | AC-2/5 IO | `skill:git-manager` diff `SddIA/sddia-io/` vs `origin/main` → vacío |
| T4.4 | P7 | 0 handlers nuevos; 0 ramas `match process_name`; execute-process sigue en 26 deps / 30 handlers |
| T4.5 | Clippy | `-D warnings` en los `-p` del alcance `--all-targets` |
| T4.6 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p lancedb-memory-adapter` y cualquier `-p` stale; **PROHIBIDO `--workspace`**. Repetir perfil debug si el host sella `profile: debug` |
| T4.7 | Seal | `execute-process --seal-capsules` con JSON `names` del blast radius, `write_genome: false`, `write_witness: true`, perfiles `release` y `debug` |
| T4.8 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |
| T4.9 | DCC | `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → `oracle-green.log` bajo `persist_ref` |
| T4.10 | Docs | `implementation.md`, `execution.md`, `validacion.md` mapa plano `AC-n: APTO` **[PATTERN-b6a9ed14-3a0d-4f5b-8444-d1b867335daf]** |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

1. **T0** obligatorio (rojo) antes de código productivo.
2. **T1** crate semántico usable con suite mock.
3. **T2** repos inyectables + guardia + extract.
4. **T3** satélite + reindex.
5. **T4** congelación `--lib` → build `-p` → seal → KA-TOR-01 → DCC → docs.

### Secuencia de build obligatoria (T4 — sin `--workspace`)

1. **Congelar y validar debug:** clippy + `--lib` AC-5.
2. **Detectar stale:** `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json`.
3. **Release/debug solo `-p` afectados** — PROHIBIDO `--workspace`.
4. **Resellar** `release` + `debug` (`write_genome: false`, `write_witness: true`).
5. **KA-TOR-01** — igualdad binarios/crates; stale/missing 0; success true.
6. **`--lib` post-seal + DCC** — evidencia bajo `docs/features/mem3-p2-semantic-adapter-reindex/`.
7. **Coherencia:** `execution.md` sin literales prohibidos; `validacion.md` `AC-1: APTO` … `AC-5: APTO`.

No mutar `sddia-io`. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-5 según `spec.md` / `objectives.md`, cada uno con oráculo de `spec.md` §9.
- `oracle-red.log` antes de Ola 1; `oracle-green.log` al cierre.
- Laudos L-MISSION, L-CRATE, L-GEMINI, L-MOCK, L-KEY, L-OLLAMA, L-INJECT, L-STAMP, L-EXTRACT, L-PAYLOAD, L-GUARD, L-REINDEX, L-TABLE, L-COMPACT, L-TESTPORT, L-ORACLE, L-IO, L-P7, L-CAPSULE, L-DEP, L-TRACKER, L-GIT respetados.
- Decisiones D5 de `spec.md` §1 aplicadas.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-348** / documento **PBI-CORE-MEM3-P2-SEMANTIC-ADAPTER-REINDEX**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| `--lib` hueco en crate bin-only | lib+bin; tests en `lib.rs` (**L-ORACLE**) |
| Fallback silencioso a hashing | Fábrica fail-closed; hashing solo id explícito o `cfg(test)` (**L-FAILCLOSED**) |
| Mezclar espacios 384 hashing vs Gemini | Guardia por `embedding_model` de fila (**L-GUARD**) |
| Guardia en `open` impide `reindex` | Guardia en consulta vectorial y escritura mixta; `reindex` exento |
| Reescribir columna `payload` | Split JSON vs texto de embedding (**L-PAYLOAD**) |
| Romper `contract_suite` con `payload: {}` | Fallback `atom_id: <id>` solo en texto de embedding |
| Fuga de `GEMINI_API_KEY` | Redacción + test de secreto sintético (**L-KEY**) |
| Dep `sddia-aduana` desde el satélite | Helper local read-only |
| Crate lib bajo `tools/` infla KA-TOR | Sin `main.rs` → no entra en `discover_crates` (**L-CAPSULE**) |
| Alta de `{name}.md` huérfano en tools index | No catalogar el crate como tool |
| `dry_run` muta Lance | Cero merge_insert / compact; fingerprint invariante |
| Preferences sin compact | Homólogo `compact_versions` (**L-COMPACT**) |
| Diff accidental `sddia-io` | Diff gate T4 (**L-IO**) |
| Engordar `execute-process` | P7; blast radius = rebuild `-p` si stale (**L-P7**) |
| Saltar Ola 0 | Gate T0: sin `oracle-red.log` no hay T1 |
| Suite Gemini no determinista | Mock función pura del texto (**L-MOCK**) |
