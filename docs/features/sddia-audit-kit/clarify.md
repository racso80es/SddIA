---
feature_name: sddia-audit-kit
created: "2026-12-30"
updated: "2026-12-30"
process: feature
purpose: Estabilización Mayeuta — PBI-AUD-2 cápsula satélite Rust sddia-audit-kit (snapshot Canal 1 + persist DualArtifactStore)
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/sddia-audit-kit
persist_ref: docs/features/sddia-audit-kit
pbi_ref: AUT-356
document_id: PBI-AUD-2
execution_id: "b31627c0-ef28-4fff-bba8-040a58175b17"
refinement_execution_id: "df7bdfce-043e-468c-a807-19916e42fd3f"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: sddia-audit-kit-satellite-snapshot-persist-p7-zero-fat
open_decisions: 0
depends_on:
  - AUT-355
---

# Clarificación — sddia-audit-kit

Transcript Mayeuta (2026-12-30). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-AUD-2** / tracker **AUT-356** (`refine-item` `df7bdfce-043e-468c-a807-19916e42fd3f`, verdict `refined`, `open_questions: []`).
Dependencia: **AUT-355** / PBI-AUD-1 (`sddia-audit-contracts`) — canal tracker AUT-355 cierra con `accept-pr` (2026-12-30T16:16Z) → `Done`.
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: canal tracker AUT-356.
HEAD de referencia DoR: `a051992438e2bce77366d0eed0a5b6f251271767` (declarado en semilla; workspace-init recreó `feat/sddia-audit-kit` desde `main` actualizado). `git_status` vía git-manager: solo `?? docs/features/sddia-audit-kit/`.
Esta parada: `clarify.md` + `objectives.md`; diseño Dédalo después (`stop_after: design`).

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `sddia-audit-kit` |
| Rama | `feat/sddia-audit-kit` |
| `persist_ref` | `docs/features/sddia-audit-kit` |
| `document_id` | `PBI-AUD-2` |
| Tracker | **AUT-356** (Linear) |
| `execution_id` | `b31627c0-ef28-4fff-bba8-040a58175b17` |
| Refine previo | `df7bdfce-043e-468c-a807-19916e42fd3f` — DoR feature cerrado |
| Dependencia | **AUT-355** (contrato `AuditReportPayload` / `AuditReportDerived` / `GitSha40`) — `Done` |
| Stop planning | esta parada: estabilización; Dédalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR, una cápsula nueva.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `SddIA/tools/sddia-audit-kit` **no existe** (hueco vivo) | `fs_list SddIA/tools` |
| `tools/*` ya es miembro glob del workspace; `default-members` es lista explícita | `SddIA/Cargo.toml` |
| Contrato AUT-355 vivo: `AuditReportPayload`, `AuditReportDerived`, `GitSha40`, `AuditReportComputer` (impl `DerivableComputer`), `assert_derived_matches` (→ `DerivedMismatch`), `validate_audit_report_payload`, `AUDIT_REPORT_KIND_ID = "audit-report"`, `AUDIT_REPORT_KIND_PAIRED = true` | `SddIA/crates/sddia-audit-contracts/src/{lib,computer,envelope_schema}.rs` |
| `AuditReportPayload` es `deny_unknown_fields` y **rechaza** `narrative_md` dentro del JSON; rechaza rutas absolutas DA-2 (`/`, `~/`, `C:\`) | oráculos `rejects_unknown_fields_closed_structs`, `rejects_absolute_paths_da2` en `lib.rs` |
| `sddia-audit-contracts` depende de `sddia-core` (no de `sddia-io` ni `sw-cycle-persist`) | `crates/sddia-audit-contracts/Cargo.toml` + oráculo `satellite_manifest_has_no_sw_cycle_persist` |
| `DualArtifactStore` en Core es **solo trait** + backend **en memoria** (`DualInMemoryBackend`, `pub(crate)`; `InMemoryCycleArtifactStore` vía factory rol `test`) | `sddia-core/src/ports/cycle_artifact_store/{dual_port,dual_store,cycle_store_factory,mod}.rs` |
| Adaptador a disco existente (`FsDualArtifactStore`) vive en el **códice** `sw-cycle-persist` y su `directory_write_gate` está acoplado a `PAIRED_SLOTS` SE | `library/codexes/.../sw-cycle-persist/src/fs_dual_store.rs` |
| Integridad canónica: `state_sha256 = Sha256Digest::of_jcs({schema_version, identity, producer, derived, payload})`, `narrative_sha256 = of_bytes(md)`; orden D-WRITE: `.md` primero, `.json` después | `dual_store.rs` / `fs_dual_store.rs` |
| Patrón cápsula v2: `validate_meta` (`schemaVersion 2.0`, `entityKind tool`, `entityId`), `StdArtifactFs` con `RelRepoPath::parse` + `write_bytes_atomic`, `CapsuleOp` serde tag `op` + `deny_unknown_fields`, `read_capsule_json_from_args` / `emit_success` / `emit_error` | `tools/sw-cycle-persist/src/main.rs`, `capsule_ops.rs`, `Cargo.toml` |
| Precedente de Git en cápsula: **sin process**, evidencia Git preinyectada en request (`RequestGit`) | `tools/sw-cycle-persist/src/main.rs` (“Git stub — sin process”) |
| `skill:git-manager` ops cerradas: `status`, `branch_list`, `get_last_commit`, `diff_name_only`, `commit_summary`, … — **no existe op `log`/`log --stat`** | `SddIA/skills/git-manager/src/main.rs` (`allowed_ops`) |
| Los 7 subcomandos Canal 1 existen en `sddia-qa` | `tools/sddia-qa/src/{runtime_concurrency_status,repo_baseline_status,capabilities_manifest,verify_compiled_capsules,verify_contracts_parity,telemetry_rollup,list_anomalies}.rs` |
| `sddia-qa` hoy **no** depende de `lancedb`/`arrow`/`tokio`/`ureq` (sí de `execute-process`, `sddia-telemetry-rollup`, …) | `tools/sddia-qa/Cargo.toml` |
| `.SddIA/audits/` **no existe** aún | `fs_list .SddIA/audits` → ENOENT |
| Esquema `sddia.audit.report` presente | `SddIA/contracts/sddia.audit.report.schema.json` |
| Semilla canónica | EXEC `df7bdfce-043e-468c-a807-19916e42fd3f` (refine-item) |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Depender del códice `sw-cycle-persist` para reutilizar `FsDualArtifactStore` | *Acreción de deps / acoplamiento SE* (gate atado a `PAIRED_SLOTS`; fuera de la lista cerrada de deps) | **L-STORE** |
| L-02 | Añadir `FsDualArtifactStore` genérico a `sddia-core` | *Engorde Core* — viola P7 | **L-P7** / **L-STORE** |
| L-03 | Ejecutar `git log --stat` con `std::process::Command` desde la cápsula | *Bypass de `skill:git-manager`* | **L-GIT** |
| L-04 | Añadir op `log` a `git-manager` dentro de este PBI | *Acreción de alcance* | **L-GIT** (fuera; candidato Kaizen vía `agent:cumulo`) |
| L-05 | Enlazar `sddia-qa` / `sddia-telemetry-rollup` / `sddia-aduana` como librería para tipar Canal 1 o cargar `.env` | *Engorde* (arrastra `execute-process` y deps fuera de lista) | **L-QA** / **L-ENV** |
| L-06 | Cargar `.env` para conocer secretos y redactarlos | *Riesgo de fuga* | **L-ENV** |
| L-07 | Usar reloj del sistema para `window_days` / `<YYYY-MM>` | *No determinismo* | **L-CLOCK** |
| L-08 | Escribir `narrative_md` dentro del `.json` | *Contrato roto* (payload `deny_unknown_fields`) | **L-PAIR** |
| L-09 | Aceptar `derived` del llamante sin recomputar | *Integridad rota* | **L-DERIVED** |
| L-10 | Tocar `execute-process` (handler / rama `match process_name` / dep) para “cablear” la cápsula | *Barrera P7* | **L-P7** / **L-DISPATCH** |
| L-11 | Hardcodear `42`/`43` binarios en oráculos | *Oráculo frágil* | **L-CAPSULE** |
| L-12 | Mutar Git/worktree o llamar Linear desde la auditoría | *Efecto lateral* | **L-SIDEFX** |
| L-13 | Materializar PBI/seeds en `docs/todos/` | *Provider Linear* | **L-TRACKER** |
| L-14 | `cargo build --workspace` | *Compilación no selectiva* | **L-BUILD** |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Forjar la cápsula satélite `SddIA/tools/sddia-audit-kit` (`dynamic_asset/1.0`, `nft_ready: true`, `capsule-json-io v2`, agnóstica de proveedor/modelo LLM) con ops cerradas `snapshot` y `persist`, despachable como `tool:sddia-audit-kit#snapshot` / `#persist`. |
| **L-DEPS** | Deps cerradas: `sddia-audit-contracts`, `sddia-core`, `sddia-io`, `serde`, `serde_json`. Prohibido: `sw-cycle-persist` (crate o códice), `execute-process`, `sddia-qa` (lib), `sddia-telemetry-rollup`, `sddia-aduana`, `lancedb`, `arrow`, `tokio`, `ureq`. `AuditReportPayload` y `GitSha40` se importan de `sddia-audit-contracts` (no de `sddia-core`). |
| **L-META** | `validate_meta`: `schemaVersion == "2.0"`, `entityKind == "tool"`, `entityId == "sddia-audit-kit"`; `meta` ausente → error. `CapsuleOp` `#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]`; op desconocida o campo extra → error sin side-effects. |
| **L-STORE** | La cápsula provee **su propio adaptador local** que implementa el trait `DualArtifactStore` sobre disco, usando solo primitivas de Core (`RelRepoPath::parse`, `write_bytes_atomic`, `Sha256Digest::of_jcs`/`of_bytes`, `ArtifactEnvelope`/`IntegrityBlock`) y `AuditReportComputer` como `DerivableComputer`. Integridad bit-compatible con `FsDualArtifactStore` (mismo objeto JCS de `state_sha256`). Sin dependencia del códice SE y sin tocar Core. |
| **L-KIND** | `DualLocator { directory: .SddIA/audits/<YYYY-MM>/<execution_id>, kind: ArtifactKind::parse(AUDIT_REPORT_KIND_ID, AUDIT_REPORT_KIND_PAIRED), base_name: "audit-report" }`; `identity.artifact_id` = ruta relativa `<dir>/audit-report`. |
| **L-PAIR** | `persist` escribe el par `audit-report.md` (narrativa) → `audit-report.json` (envelope) con `write_bytes_atomic` por fichero (orden D-WRITE); `narrative_md` **solo** en el `.md`; ningún `.json` queda sin `.md` hermano; post-write lectura `ReadMode::Full` verificando ambos hashes. |
| **L-DERIVED** | `derived` siempre se recomputa con `AuditReportComputer`; si la request trae `derived` declarado y difiere → `CycleArtifactStoreError::DerivedMismatch` (vía `assert_derived_matches`) y **0 bytes escritos**. Payload inválido (`validate_audit_report_payload`) → error sin escritura. |
| **L-AUDITS-ROOT** | Escritura **exclusivamente** bajo `.SddIA/audits/<YYYY-MM>/<execution_id>/`; cualquier otra ruta (o `..`, absolutas) → rechazo antes de I/O. Directorio creado por la cápsula si no existe. |
| **L-QA** | `snapshot` obtiene Canal 1 invocando el **binario sellado** `sddia-qa` (solo lectura, `--json`) para los 7 subcomandos; su salida se trata como `serde_json::Value` opaco y saneado (no se enlaza `sddia-qa`/`sddia-telemetry-rollup` como lib). Telemetría LLM tipable con `LlmUsageDto` de `sddia-io` cuando aplique; `LlmUsageRollupDto` **no** se enlaza (dep fuera de lista) — se consume como JSON de `telemetry-rollup`. Fallo/ausencia de un subcomando → entrada en `unverified_gaps`, nunca éxito inventado. |
| **L-GIT** | La cápsula **no** lanza procesos `git`. La evidencia `git log --stat` llega **preinyectada** en la request (obtenida por el llamante vía `skill:git-manager` / handler nativo), y la cápsula la acota determinísticamente por `window_days` (respecto a `as_of`) y `scope_paths` (relativos). Sin evidencia → `unverified_gaps`. Nueva op `log` en git-manager: fuera de alcance. |
| **L-ENV** | 0 lecturas de `.env`; sin `load_hierarchical_env_merged` (vive en `sddia-aduana`, fuera de deps). Saneador determinista sobre toda la salida de `snapshot`: redacción de patrones de secreto (`KEY=valor` sensibles, prefijos de token conocidos, `Bearer …`) y de rutas absolutas host (DA-2: `/home/…`, `/Users/…`, `~/…`, `X:\…`) → tokens/relativos. |
| **L-CLOCK** | Sin reloj de sistema: `as_of` (RFC3339) obligatorio en request; de él derivan `<YYYY-MM>` y la ventana `window_days`. Misma entrada ⇒ misma salida. |
| **L-ECRYPTFS** | Cada componente de ruta generado ≤ 128 B (límite `ecryptfs`); oráculo sobre el nombre más largo posible. |
| **L-SIDEFX** | 0 mutaciones Git/worktree; 0 llamadas Linear/red; `snapshot` no escribe disco (solo stdout). |
| **L-P7** | Barrera «Cero Engorde»: 0 cambios en `SddIA/engine/execute-process/`, 0 en `SddIA/sddia-core/`, 0 B en `SddIA/sddia-io/`; 0 deps prohibidas en `SddIA/tools/sddia-qa/Cargo.toml`. |
| **L-DISPATCH** | Despacho vía `sddia-aduana` / `sddia-invoke` por manifiesto de tool (`SddIA/tools/sddia-audit-kit.md` + índice de tools), siguiendo `tools-contract`; si el despacho exigiera tocar `execute-process` → **blocked** (no se relaja P7). |
| **L-BUILD** | Compilación selectiva `-p sddia-audit-kit` (+ dependientes stale; nunca `--workspace`) en `release` y `debug` con `CARGO_TARGET_DIR=SddIA/target`; resellado en ambos perfiles (`execute-process --seal-capsules --inputs-file /tmp/...` con `names`, `write_genome: false`, `write_witness: true`). Registrar en `default-members` de `SddIA/Cargo.toml` si el inventario de cápsulas lo requiere. |
| **L-CAPSULE** | `sddia-qa verify-compiled-capsules --json` (KA-TOR-01): `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`; prohibido número mágico. |
| **L-TRACKER** | Canal **AUT-356**; sin fichero nuevo en `docs/todos/`; KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| **L-GITLAW** | Git del ciclo solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dédalo (`spec` / `plan`). |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | Crate `SddIA/tools/sddia-audit-kit` (`dynamic_asset/1.0`, `nft_ready: true`, `capsule-json-io v2`) con ops cerradas `snapshot` y `persist`; deps exactamente las de **L-DEPS**; `AuditReportPayload`/`GitSha40` desde `sddia-audit-contracts`; `validate_meta` v2. |
| **AC-2** | `snapshot` agrega los 7 subcomandos Canal 1 + `git log --stat` preinyectado acotado por `window_days`/`scope_paths`; salida con 0 rutas absolutas DA-2 y 0 secretos `.env`; huecos declarados en `unverified_gaps`. |
| **AC-3** | `persist` valida `AuditReportPayload`, hidrata `ArtifactEnvelope<AuditReportPayload, AuditReportDerived>` (`identity`/`producer`/`derived`/`integrity` con `state_sha256` + `narrative_sha256`) vía `DualArtifactStore`, rechaza `DerivedMismatch` sin escribir, y escribe el par `.json` + `.md` solo en `.SddIA/audits/<YYYY-MM>/<execution_id>/`, `narrative_md` fuera del JSON; sin Git/worktree/Linear. |
| **AC-4** | Compilación selectiva `release` + `debug` (`CARGO_TARGET_DIR=SddIA/target`) y resellado en ambos perfiles. |
| **AC-5** | `RUSTFLAGS="-Dwarnings" cargo test --manifest-path SddIA/Cargo.toml -p sddia-audit-kit -p sddia-audit-contracts --lib` verde (0 DA-2, `DerivedMismatch`, atomicidad del par, ≤128 B) + `sddia-qa verify-contracts-parity --json` verde. |
| **AC-6** | `sddia-qa verify-compiled-capsules --json` verde por invariante (sin `42`/`43`). |
| **AC-7** | Barrera P7 verificada (**L-P7**). |

Oráculos mecánicos (para Dédalo/plan, no implementación aquí): `meta_absent_fails`, `unknown_op/extra_field_rejected`; snapshot con fixtures Canal 1 + `git log --stat` que contienen `/home/x/...` y `TOKEN=secret` → 0 ocurrencias en salida; persist feliz → par en `.SddIA/audits/2026-12/<exec>/` y `ReadMode::Full` OK; `derived` manipulado → `DerivedMismatch` y 0 ficheros; ruta fuera de `.SddIA/audits` → rechazo; hash `state_sha256` igual al calculado por el algoritmo JCS de Core; diff de paths P7 vía `git-manager diff_name_only`.

---

## D5 — Preguntas abiertas

Ninguna bloqueante. DoR cerrado en refine-item; Filtro A confirma anclaje. Tres tensiones de la semilla quedan **resueltas por laudo** (no por suposición): (1) no hay adaptador FS de `DualArtifactStore` en Core → **L-STORE**; (2) `git-manager` carece de `log` → **L-GIT** (preinyección); (3) `LlmUsageRollupDto` / `load_hierarchical_env_merged` viven fuera de la lista de deps → **L-QA** / **L-ENV** (“cuando aplique” = no aplica como dep). Forma exacta de los DTO de request (`as_of`, `window_days`, `scope_paths`, `git_log_stat`, `derived?`, `producer`), catálogo de patrones de secreto y ruta del binario `sddia-qa` (vía `cumulo.paths.json`) los fija Dédalo respetando **L-***.

---

## D6 — Handoff a Dédalo

Entradas: semilla `item.refined.md` (PBI-AUD-2), este `clarify.md`, `objectives.md`, `sddia-audit-contracts/*` (AUT-355), `cycle_artifact_store/{dual_port,dual_store,envelope}.rs`, `fs_dual_store.rs` (referencia de algoritmo, no dependencia), `tools/sw-cycle-persist/{main,capsule_ops}.rs` + `sw-cycle-persist.md` (patrón cápsula/manifiesto), `skills/git-manager/src/main.rs` (ops disponibles), `tools/sddia-qa/src/*` (subcomandos Canal 1), `SddIA/core/cumulo.paths.json`.

Restricciones no relajables: deps cerradas; adaptador FS local; 0 process `git`; 0 `.env`; sin reloj; par atómico solo en `.SddIA/audits/`; `narrative_md` fuera del JSON; `DerivedMismatch` sin escritura; P7; KA-TOR-01 sin número mágico; sin KM desde Mayeuta/Tekton/Argos; sin `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Barrera P7 «Cero Engorde»
- Tracker Linear: sin materializar PBI en `docs/todos/`
