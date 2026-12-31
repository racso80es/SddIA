---
feature_name: aut-369
created: "2026-12-31"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-369
persist_ref: docs/fixes/aut-369
pbi_ref: AUT-369
execution_id: "412efc4a-03d6-406d-9f6f-be935341988f"
status: ready_for_execution
---

# Spec — AUT-369 (PBI-4a): endurecer Piso 2 en `sw-cycle-persist` y escritura atómica de `RepoArtifactFs`

> Fuente: semilla de `objectives.md` / `async_inputs.json`. El fichero `AUT-369` y el acta `9c8b5eb8` **no** son localizables en la raíz del piloto (búsqueda por nombre y contenido sin resultados). La correspondencia hallazgo → defecto se infiere del orden de la semilla y debe confirmarse contra el acta si aparece.

Raíz de crate abreviada: `SWCP = SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src`.

## 1. Diagnóstico (evidencia leída)

| # | Hallazgo | Defecto | Evidencia |
|---|----------|---------|-----------|
| D1 | WZ-E1-03 | `CheckOutcome::NoApto` cuenta como **cerrado** → `ValidacionDerivedV2.all_closed == true` con checks NO_APTO | `SWCP/dto_v2/check.rs::is_closed` (incluye `NoApto { .. }`); consumidor `SWCP/dto_v2/validacion.rs::compute_derived` |
| D2 | WZ-E1-04 | `CheckResult::parse` no reconoce `NO_APLICABLE` / `NO-APLICABLE` (castellano) → cae en `Other` → check abierto falso | `SWCP/validacion_manifest.rs::parse` (solo `N/A`, `NA`, `NOT_APPLICABLE`…) |
| D3 | WZ-E2-01 | `patch_state` y `seal` leen el `.md` con `unwrap_or_default()` y **reescriben** el `.md`: si falta lo crean vacío; si está manipulado lo consolidan sin verificar `narrative_sha256` | `SWCP/fs_dual_store.rs::patch_state` / `seal` → `write_envelope_and_md`; mismo `unwrap_or_default` en `sddia-core/src/ports/cycle_artifact_store/dual_store.rs::patch_state` |
| D4 | WZ-E2-02 | `check_open_acs` es fail-open en `V2Strict`: `objectives.json` ausente → `Ok(vec![])`; lectura `StateOnly` (no verifica par ni narrativa); `if let Ok(val) = read_validacion(..)` traga errores de integridad | `SWCP/ops/check_open_acs.rs::open_from_objectives_v2` y `check_open_acs`; `SWCP/ops/read_validacion.rs::project_validacion_v2` (`ReadMode::StateOnly`) |
| D5 | WZ-E2-03 | `EvidenceAnchor::Artifact { rel_path: String }` acepta rutas absolutas / `..` / `\\` | `SWCP/dto_v2/check.rs` |
| D6 | WZ-E2-05 | `RepoArtifactFs` (motor) escribe con `std::fs::write` (no atómico) y resuelve rutas con `root.join(trim)` sin validación léxica (traversal) — divergente de la cápsula `tools/sw-cycle-persist/src/main.rs::StdArtifactFs`, que ya usa `RelRepoPath` + `write_bytes_atomic` | `SddIA/engine/execute-process/src/engine/cycle_persist/repo_artifact_fs.rs` |

Comprobaciones de impacto:
- No existe ningún `validacion.json` v2 bajo `docs/` → cambiar la semántica de `NoApto` (D1) **no** invalida `derived` persistido; sin migración.
- `sddia-core` depende de `serde` pero **no** de `schemars`; `sw-cycle-persist` sí (patrón `GitSha40`).
- `sddia_core::atomic_write::write_bytes_atomic` es público (`sddia-core/src/lib.rs`).
- P7: `aut354_oracles.rs` limita `execute-process` (excluye `tests/`) a `109_000` líneas.

## 2. Diseño del fix

### 2.1 D1 — `NoApto` no cierra (`SWCP/dto_v2/check.rs`)

```rust
pub fn is_closed(&self) -> bool {
    matches!(self, CheckOutcome::Apto | CheckOutcome::NotApplicable)
}
```

Efecto: `open_check_ids` incluye los NO_APTO y `all_closed == false`. La exención por `non_blocking_findings` sigue viviendo **solo** en `check_open_acs` (requiere `global == APTO`), no en `derived`.

### 2.2 D2 — `NO_APLICABLE` (`SWCP/validacion_manifest.rs`)

Añadir al brazo `NotApplicable`: `"NO_APLICABLE" | "NO-APLICABLE" | "NO APLICABLE"` (simetría con `NOT APPLICABLE`). Sin colisión con `NO_APTO`.
Además, en `check_open_acs` sustituir el `matches!(Apto | Pass | NotApplicable)` por `CheckResult::parse(..).is_closed()` (una sola fuente de verdad).

### 2.3 D3 — `patch_state` / `seal` sin mutar `.md` y narrativa fail-closed

En `SWCP/fs_dual_store.rs`:

1. Nuevo helper privado `read_verified_narrative(fs, loc, md_path, env) -> Result<(), _>`:
   - Si `loc.kind.paired`: `.md` ausente → `PairIncomplete(base_name)`; presente → `verify_narrative_hash(&narr, &env.integrity.narrative_sha256)?`.
   - Si no `paired` y existe `.md` → también verificar (no se acepta narrativa divergente).
2. Nuevo helper `write_envelope_only(fs, json_path, env)` (solo JSON, misma serialización `to_string_pretty + '\n'`).
3. `patch_state`: leer envelope → `verify_state_hash(&env)?` (no parchear sobre estado manipulado) → `read_verified_narrative` → recomputar `derived` + `state_sha256` → preservar `narrative_sha256` → `write_envelope_only`. Eliminar `unwrap_or_default`.
4. `seal`: leer envelope → `verify_state_hash` → `read_verified_narrative` → lógica de sellado actual → `write_envelope_only`. Eliminar `unwrap_or_default`.
5. `write_envelope_and_md` queda **solo** para `write` (D-WRITE: narrativa primero, JSON después).

Paridad de contrato en `sddia-core/src/ports/cycle_artifact_store/dual_store.rs` (`DualInMemoryBackend`): `patch_state` y `seal` → narrativa ausente en kind `paired` ⇒ `PairIncomplete`; presente ⇒ `verify_narrative_hash`. (El backend en memoria ya no reescribe narrativa; solo se elimina el `unwrap_or_default`.) Fuera de alcance: `tools/sddia-audit-kit/src/store.rs` (rechaza `patch_state`/`seal`).

### 2.4 D4 — `check_open_acs` fail-closed en `V2Strict` con par completo

En `SWCP/ops/check_open_acs.rs`:

- `open_from_objectives_v2`: `objectives.json` ausente ⇒ `Err("V2Strict: objectives.json ausente")`; lectura con `ReadMode::Full` (exige `.md`, verifica `state_sha256`, `narrative_sha256` y `derived`); `envelope == None` ⇒ `Err`.
- Validación en `V2Strict`:
  - Si no existe ni `validacion.json` ni `validacion.md` ⇒ sin checks (fase de verificación aún no ejecutada).
  - Si existe ⇒ `read_validacion(fs, persist)?` (error **propaga**; nunca `if let Ok`).
- `V1ReadOnly`: comportamiento actual intacto (fuera de alcance).

En `SWCP/ops/read_validacion.rs::project_validacion_v2`: `ReadMode::StateOnly` → `ReadMode::Full` (la proyección v2 exige par íntegro para todos los consumidores).

### 2.5 D5 — `RelRepoPath` en `EvidenceAnchor::Artifact`

- `sddia-core/src/primitives/rel_repo_path.rs`: `impl Serialize` (cadena) e `impl Deserialize` manual que invoca `RelRepoPath::parse` (`serde::de::Error::custom`), mismo patrón que `GitSha40`. Sin añadir `schemars` a `sddia-core`.
- `SWCP/dto_v2/check.rs`:

```rust
Artifact {
    #[schemars(with = "String")]
    rel_path: RelRepoPath,
},
```

  Wire format JSON sin cambios (string); el esquema publicado sigue siendo `string`. Deserializar `"/abs"`, `"../x"`, `"a\\b"` falla.

### 2.6 D6 — `RepoArtifactFs` atómico y léxicamente acotado

En `engine/execute-process/src/engine/cycle_persist/repo_artifact_fs.rs`, paridad con `StdArtifactFs`:

- `abs(&self, rel) -> Result<PathBuf, ArtifactFsError>`: `trim()` + `trim_start_matches("./")` (compat) → `RelRepoPath::parse` (error ⇒ `ArtifactFsError::Io`) → `root.join(p.as_str())`.
- `read_text`: propaga error de ruta inválida; mantiene mapeo `NotFound`.
- `write_text`: `sddia_core::atomic_write::write_bytes_atomic(&path, content.as_bytes())` (crea padre, temporal hermano RAII + `rename`); elimina `create_dir_all` + `std::fs::write`.
- `exists`: ruta inválida ⇒ `false`.

P7: neto esperado ≈ +5 líneas en `src/`. Si el margen de `aut354_ac3_p7_line_budget` no lo absorbe, mover el `#[cfg(test)] mod tests` inline de `repo_artifact_fs.rs` a `engine/execute-process/tests/` (contra API pública). Prohibido subir `P7_EXECUTE_PROCESS_LINE_BUDGET_OLA0`.

## 3. Fuera de alcance

- Ruta `V1ReadOnly` de `check_open_acs` (sigue tolerante; expedientes legacy de solo lectura).
- `tools/sddia-audit-kit` (store propio; ya rechaza `patch_state`/`seal`).
- Migración de expedientes v2 (no existen en `docs/`).
- Otros hallazgos del acta `9c8b5eb8` no listados en la semilla.

## 4. Criterios de aceptación

| AC | Criterio | Oráculo |
|----|----------|---------|
| AC-1 (D1) | `CheckOutcome::NoApto{..}.is_closed() == false`; `ValidacionPayloadV2` con un check `no_apto` ⇒ `derived.all_closed == false` y su id en `open_check_ids` | test unitario `dto_v2` |
| AC-2 (D2) | `CheckResult::parse` de `NO_APLICABLE`, `no-aplicable`, `No Aplicable` ⇒ `NotApplicable` y `is_closed()`; `NO_APTO` sigue ⇒ `NoApto` | test `validacion_manifest` |
| AC-3 (D3) | `patch_state` y `seal` no escriben el `.md`: contenido y existencia del `.md` idénticos antes/después (FS fake con contador de escrituras por ruta o comparación de bytes) | test `fs_dual_store` |
| AC-4 (D3) | `.md` manipulado ⇒ `patch_state`/`seal` → `NarrativeIntegrityMismatch` y `.json` sin cambios; `.md` ausente (kind paired) ⇒ `PairIncomplete` y `.md` **no** recreado | tests `fs_dual_store` |
| AC-5 (D3) | `state_sha256` manipulado ⇒ `patch_state` → `StateIntegrityMismatch` | test |
| AC-6 (D3) | Paridad `DualInMemoryBackend`: narrativa ausente/manipulada ⇒ mismo error; `contract_suite` verde | `cargo test -p sddia-core` |
| AC-7 (D4) | `V2Strict`: `objectives.json` ausente ⇒ `Err`; `objectives.md` manipulado ⇒ `Err`; `validacion.md` ausente con `validacion.json` presente ⇒ `Err`; `validacion.json` con hash corrupto ⇒ `Err` (no `Ok(vec![])`) | tests `check_open_acs` |
| AC-8 (D4) | `V2Strict` con par íntegro y check `no_apto` ⇒ id en abiertos salvo `global: apto` + `non_blocking_findings` que lo cubra; regresiones AUT-274/AUT-313 verdes | tests existentes + nuevo |
| AC-9 (D5) | `EvidenceAnchor::Artifact` con `rel_path` `"/abs"`, `"../x"`, `"a\\b"`, `""` ⇒ error de deserialización; `"docs/fixes/x/a.log"` roundtrip idéntico; esquema JSON de `rel_path` sigue `type: string` | tests `dto_v2` + `envelope_schema` |
| AC-10 (D6) | `RepoArtifactFs`: `write_text("../escape.txt")` y `"/abs"` ⇒ `Err` sin crear fichero fuera de `root`; `exists("../x") == false`; escritura válida no deja `*.tmp` en el directorio padre; `"./a/b.txt"` sigue aceptado | tests `repo_artifact_fs` |
| AC-11 | `cargo test -p sw-cycle-persist`, `-p sddia-core`, `-p execute-process` verdes; `aut354_ac3_p7_line_budget` ≤ 109000 con total en evidencia; sin warnings nuevos (`rust-warning-gate`) | CI local vía `run_check` |

## 5. Riesgos

- **Endurecimiento de `read_validacion` (Full):** cualquier consumidor v2 con `.md` ausente/editado a mano pasará a fallar. Es el comportamiento deseado (fail-closed); Tekton debe listar consumidores (`apto_coherence`, gates PPR) en evidencia.
- **`NoApto` abierto:** un expediente v2 con NO_APTO no exento bloquea el cierre — intencional.
- **Compat `./` en `RepoArtifactFs`:** se conserva el strip de `./`; cualquier otro prefijo exótico pasa a error explícito.
- **Acta no localizada:** si el acta `9c8b5eb8` asigna los IDs WZ-* de forma distinta, solo cambia la trazabilidad, no el diseño.
