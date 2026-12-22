---
feature_name: aut-325
created: "2026-12-22"
process: bug-fix
phase: design
branch_name: fix/aut-325
persist_ref: docs/fixes/aut-325
pbi_ref: AUT-325
tracker_ref: AUT-325
document_id: PBI-PERS-0b
execution_id: "f893bfe5-33ca-4245-be23-f584763fc945"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - MAN-60
  - MAN-61
  - AUT-36
  - AUT-39
  - AUT-40
  - AUT-42
  - AUT-191
impacts_doc: false
---

# Spec — AUT-325: paridad de `diff_digest` L1 y reseal que conserva `validacion.md`

Entrada: `objectives.md` (misión inyectada, cuerpo truncado en `src/ops/`) + semilla de runtime `PBI-PERS-0b` / **AUT-325** (completa las dos mitades). PersistKind::Fix → `docs/fixes/aut-325`.
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo cruza el adaptador Git L1, la op de librería `reseal_validacion` y, si aparece, el cableado que instancia `RepoGitRevResolver`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — rama `fix/aut-325`, `execution_id`, misión truncada a mitad de la segunda ruta. |
| Semilla runtime AUT-325 / PBI-PERS-0b | OK — (1) `RepoGitRevResolver::diff_digest` alineado a `diff_seal.rs` 693–717; (2) `reseal_validacion.rs` 9–41 conserva cuerpo y claves extra. |
| Cuerpo Linear AUT-325 | No materializado en esta sesión (MCP sin adaptador Linear). ACs anclados a semilla + árbol. |
| `git_rev_resolver.rs` | OK — `diff_digest` invoca `git diff --binary <base> <head>`, hashea con SHA-256 y emite hex **sin** prefijo `sha256:`; sin `-c diff.renames=false` ni pathspecs de exclusión. |
| `diff_seal.rs` `recompute_digest_excluding_validacion` | OK — SSOT del sello: `git -c diff.renames=false diff <base>..<head> -- . :(exclude)<persist>/validacion.md :(exclude)docs/**/validacion.md`; digest `sha256:{:x}`. `git_output` recorta whitespace (`trim`). |
| `RepoGitRevResolver` | OK — solo guarda `root`. El puerto `GitRevResolverPort::diff_digest(base, head)` no recibe `persist_ref`. |
| `reseal_validacion.rs` | OK — lee manifiesto tipado, actualiza sellos y **reescribe** el fichero como `---` + YAML canónico + `# Validación` / `Sello actualizado por sw-cycle-persist.` |
| `read_validacion.rs` | OK — extrae solo el bloque YAML; el cuerpo Markdown no entra en `ValidacionManifest`. |
| `validacion_manifest.rs` | OK — serde descarta claves desconocidas; `to_canonical_yaml` emite solo campos tipados. |
| `apply_diff_seal_to_validacion` | OK — sello productivo de CI/pre-push parchea frontmatter vía `seal_markdown` y **conserva** cuerpo y claves extra. |
| `validacion.md` de ciclos recientes (p. ej. AUT-324) | OK — `diff_digest: sha256:…` + claves extra (`verdict`, `branch`, `tracker_ref`, …) + cuerpo narrativo de Argos. |
| Test actual `reseal_writes_canonical_sequence_and_seal` | OK — afirma `diff_digest` y `id:`; **no** afirma cuerpo ni claves extra. |
| Test actual de `git_rev_resolver` | OK — solo cubre `FakeGitRevResolver`; no hay vacuna de `RepoGitRevResolver::diff_digest`. |
| MCP `git_status` | `?? docs/fixes/aut-325/` |
| `cargo` / `rg` / `git` en Diseño | Cerbero MCP deniega `cargo`, `rg` y `git`. Inventario de callers y oráculos de compilación quedan a Tekton en host autorizado. |

## Problema

Hay dos divergencias en la cadena L1 de sello de ciclo (`sw-cycle-persist` + adaptador `RepoGitRevResolver`):

1. **Digest L1 ≠ digest canónico.** `verify_diff_seal` / `reseal_validacion` obtienen `diff_digest` del puerto. El adaptador productivo hashea el parche **completo** (`--binary`, sin exclusiones, sensible a `diff.renames` local) y serializa hex desnudo. El sello de CI, PPR, pre-push y `validacion.md` usa `recompute_digest_excluding_validacion`: renames apagados, exclusión de `validacion.md` del `persist_ref` y de `docs/**/validacion.md`, prefijo `sha256:`. Un sello escrito por el camino canónico no coincide con el recálculo L1, y un reseal L1 escribe un digest que CI rechaza.
2. **Reseal L1 destruye el artefacto.** `reseal_validacion` sustituye el Markdown de Argos y tira claves de frontmatter que no caben en `ValidacionManifest` (`branch`, `verdict`, `tracker_ref`, `pbi_archived`, `pr_presented_event_id`, …). El camino canónico `apply_diff_seal_to_validacion` no hace eso.

Impacto: falso mismatch de sello entre L1 y CI; pérdida de dictamen, correlación Presented y metadatos de ciclo al resellar por la op de librería/cápsula.

## Reproducción (locked)

1. `fs_read` `SddIA/engine/execute-process/src/engine/cycle_persist/git_rev_resolver.rs` → `diff_digest` con `--binary`, sin `-c diff.renames=false`, sin `:(exclude)`, hex sin `sha256:`.
2. `fs_read` `SddIA/engine/execute-process/src/engine/diff_seal.rs` función `recompute_digest_excluding_validacion` → argv canónico + `sha256:`.
3. `fs_read` `.../ops/reseal_validacion.rs` → `format!` que impone `# Validación` / `Sello actualizado por sw-cycle-persist.` y `to_canonical_yaml`.
4. `fs_read` un `docs/fixes/*/validacion.md` sellado → cuerpo narrativo + claves extra + `diff_digest` con prefijo `sha256:`.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| SSOT digest | `recompute_digest_excluding_validacion` (AUT-40 / AUT-191) |
| Adaptador L1 | `RepoGitRevResolver::diff_digest` implementado aparte, sin persist_ref |
| Puerto | `diff_digest(base, head)` — no ampliar la firma en este fix |
| Formato sellado | `validacion-diff-seal`: `diff_digest` = `sha256:…` |
| Reseal L1 | Reescritura total desde `ValidacionManifest` |
| Reseal canónico | Parche de sellos; cuerpo y extras intactos |
| Manifiesto tipado | No modela extras ni cuerpo; el round-trip tipado no basta para conservar el artefacto |

Cadena causal:

```text
RepoGitRevResolver::diff_digest
  → git diff --binary base head   (parche completo, renames locales, hex desnudo)
  → ≠ recompute_digest_excluding_validacion
  → verify/reseal L1 discrepan del sello CI / validacion.md

reseal_validacion
  → to_canonical_yaml + cuerpo plantilla
  → pierde Markdown de Argos y claves extra
  → el artefacto deja de ser el dictamen de ciclo
```

## Directrices (D1–D7)

| ID | Decisión |
|----|----------|
| **D1** | Un solo cálculo de digest de sello: el de `recompute_digest_excluding_validacion`. `RepoGitRevResolver::diff_digest` **delega** en esa función (mismo crate `execute-process`). Si Tekton demuestra un ciclo de módulos que impida el `use`, replica **byte a byte** el argv, el `trim` de `git_output` y `sha256:{:x}`; no un tercer algoritmo. |
| **D2** | No cambiar la firma de `GitRevResolverPort`. El adaptador guarda `persist_ref` opcional. Constructores: `new(root)` (grafo: `merge_base` / `is_ancestor` / `resolve_tree_sha`) y `for_persist(root, persist_ref)` (digest de sello). `diff_digest` sin `persist_ref` enlazado → `GitRevError::Graph` fail-closed (no hashear el árbol completo). |
| **D3** | Path de exclusión = `{persist.as_relative_path()}/validacion.md` (respeta alias `docs/refactor/`). Segundo pathspec fijo: `:(exclude)docs/**/validacion.md`. Política `-c diff.renames=false` obligatoria. |
| **D4** | Todo caller productivo que invoque `diff_digest` / `verify_cycle_diff_seal` / `reseal_cycle_validacion` con `RepoGitRevResolver` debe construirlo con `for_persist`. `new(root)` queda para ops de grafo. Tekton inventará callers en host autorizado (`rg` denegado en Diseño) y actualizará solo esos sitios. |
| **D5** | `reseal_validacion`: si `{persist}/validacion.md` existe, conservar **cuerpo Markdown** (texto tras el `---` de cierre) y **claves de frontmatter** ausentes de `ValidacionManifest`. Actualizar sellos (`validated_*_sha`, `diff_digest`) y reemitir `checks` en secuencia canónica (MAN-60 AC-3). No imponer el cuerpo plantilla. |
| **D6** | Si el fichero no existe, materializar documento mínimo: frontmatter canónico + cuerpo vacío o el mínimo ya usado para lectura. Prohibido reintroducir «Sello actualizado por sw-cycle-persist» cuando había artefacto. |
| **D7** | `FakeGitRevResolver` y `RequestGit` de la cápsula siguen devolviendo el digest inyectado tal cual. No cambiar ops, schemaVersion ni el puerto. No tocar `sddia-core`, `sddia-io` ni `lancedb-memory-adapter`. No reescribir `diff_seal.rs` salvo el `use` de delegación si hiciera falta visibilidad (`pub` ya lo es). |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` `git_rev_resolver.rs`: `--binary`, ausencia de `-c` / `diff.renames=false` / `:(exclude)` / `sha256:`.
2. `fs_read` `recompute_digest_excluding_validacion`: argv canónico presente.
3. `fs_read` `reseal_validacion.rs`: cuerpo plantilla y `to_canonical_yaml` como única emisión.
4. Inventario de `RepoGitRevResolver::new` / `for_persist` (host autorizado).

No mutar producto hasta capturar ese rojo.

### L1 — Digest alineado (AC-1, AC-2)

En `git_rev_resolver.rs`:

- Campo `persist_ref: Option<String>`.
- `for_persist(root, persist_ref)`.
- `diff_digest`: exige persist; delega en `recompute_digest_excluding_validacion(root, base, head, persist)`.
- Dejar de hashear `git diff --binary` y de emitir hex sin prefijo.

`merge_base` / `is_ancestor` / `resolve_tree_sha` no cambian de contrato.

### L2 — Cableado de constructores (AC-2)

Tras el inventario Ola 0, cada instanciación usada para digest/verify/reseal pasa a `for_persist(repo, persist.as_relative_path())`. Si en HEAD no hay callers productivos, documentarlo en `implementation.md`; las vacunas construyen el adaptador con persist.

### L3 — Reseal conservador (AC-3, AC-4)

En `reseal_validacion.rs`:

1. Leer raw vía `ArtifactFsPort` (si falta → D6).
2. Separar frontmatter y cuerpo (misma frontera `---` / `\n---` que `read_validacion`).
3. Parsear el mapa YAML original; claves fuera del conjunto tipado se reinyectan al emitir.
4. Actualizar el manifiesto tipado (checks + sellos) como hoy.
5. Escribir `---` + YAML fusionado + cuerpo original.

Algoritmo de fusión locked:

- Conjunto tipado: `checks`, `validated_base_sha`, `validated_head_sha`, `validated_tree_sha`, `diff_digest`, `global`, `non_blocking_findings`.
- Partir del mapa original; sobrescribir solo claves tipadas presentes/actualizadas; conservar el resto con su valor original.
- `checks` se emite siempre como secuencia `[{id,name,result}]`.

No delegar esta op en `seal_markdown` de `execute-process`: la librería no depende del motor (DI / MAN-60).

### L4 — Vacunas y rebuild (AC-5)

Vacunas `--lib` (TempDir, nombres ≤ 128 B), prefijo `aut325_`:

| Vacuna | Crate | Oráculo |
|--------|-------|---------|
| `aut325_repo_digest_matches_canonical_excluding_validacion` | `execute-process` | Repo temporal: digest de `RepoGitRevResolver::for_persist` == `recompute_digest_excluding_validacion`; empieza por `sha256:`; mutar solo `validacion.md` no cambia el digest. |
| `aut325_repo_digest_invariant_across_diff_renames_config` | `execute-process` | Mismo digest con `diff.renames` `false` / `true` / `copies`. |
| `aut325_repo_digest_without_persist_fails_closed` | `execute-process` | `RepoGitRevResolver::new(root).diff_digest` → error. |
| `aut325_reseal_preserves_body_and_extra_frontmatter` | `sw-cycle-persist` | Semilla con `branch: feat/x`, cuerpo `# Dictamen Argos`; tras reseal ambos sobreviven; sellos actualizados; `checks` en secuencia. |
| `aut325_reseal_canonicalizes_legacy_checks_without_dropping_extras` | `sw-cycle-persist` | `checks: {AC-1: APTO}` + extra `tracker_ref`; tras reseal `id:` y `tracker_ref` presentes. |

El test existente `reseal_writes_canonical_sequence_and_seal` sigue verde; puede exigir que **no** aparezca el cuerpo plantilla si la semilla no lo traía.

Comandos (host autorizado; Cerbero MCP deniega `cargo`):

```text
cd SddIA && cargo test -p execute-process --lib aut325_
cargo test -p sw-cycle-persist --lib aut325_
cargo test -p sw-cycle-persist --lib reseal_
cargo test -p execute-process --lib aut191_
cargo build -p execute-process -p sw-cycle-persist
cargo build --release -p execute-process
```

KA-TOR-01: recompilar `execute-process` (y `sddia-qa` si el binario de ciclo se enlaza). `verify-compiled-capsules` si el rebuild toca ELF residentes.

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | `RepoGitRevResolver::diff_digest` usa `-c diff.renames=false`, excluye `{persist}/validacion.md` y `docs/**/validacion.md`, emite `sha256:` + hex. | Vacuna `aut325_repo_digest_matches_canonical_excluding_validacion` + `aut325_repo_digest_invariant_across_diff_renames_config`. Ola 0: `--binary` y hex desnudo. `fs_read` post-fix del adaptador. |
| **AC-2** | Digest L1 == `recompute_digest_excluding_validacion` para el mismo `(repo, base, head, persist)`. Sin persist enlazado, fail-closed. Callers de digest usan `for_persist`. | Misma vacuna de igualdad; `aut325_repo_digest_without_persist_fails_closed`; inventario de constructores en `implementation.md`. Regresión `aut191_*` verde. |
| **AC-3** | Reseal L1 conserva el cuerpo Markdown original de `validacion.md`. | Vacuna `aut325_reseal_preserves_body_and_extra_frontmatter`. Ola 0: cuerpo plantilla en `reseal_validacion.rs`. |
| **AC-4** | Reseal L1 conserva claves extra de frontmatter; sellos y checks canónicos se actualizan. | Vacunas `aut325_reseal_*`. `cargo test -p sw-cycle-persist --lib`. |
| **AC-5** | Alcance cerrado: cero diffs en `sddia-core`, `sddia-io`, `lancedb-memory-adapter`; puerto y ops de cápsula intactos; cero `docs/todos/`; rebuild KA-TOR-01 de binarios tocados. | Porcelain / diff de entrega vía git-manager; `fs_read` de los crates prohibidos sin cambios; `sddia-qa verify-compiled-capsules --json` si hay rebuild de ELF. |

## Fuera de alcance

- Cambiar `GitRevResolverPort` o añadir ops de cápsula.
- Reescribir `diff_seal.rs` más allá de seguir siendo el SSOT (delegación desde el adaptador).
- Sustituir el spawn `git` ya existente del adaptador por una migración a `skill:git-manager` (el adaptador ya encapsula el grafo; este fix no abre un canal nuevo).
- `write_validacion_canonical` (writer distinto de reseal).
- `sddia-qa reseal-diff-validacion` (ya usa `diff_seal` + `seal_markdown`).
- `sddia-core`, `sddia-io`, `lancedb-memory-adapter`.
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_DIFF_SEAL*`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/cycle_persist/git_rev_resolver.rs` | `persist_ref`, `for_persist`, digest delegado + vacunas `aut325_` |
| Callers de `RepoGitRevResolver` para digest | `for_persist` (solo si el inventario Ola 0 los encuentra) |
| `SddIA/library/codexes/codex-software-engineering/crates/sw-cycle-persist/src/ops/reseal_validacion.rs` | Fusión YAML + cuerpo; vacunas `aut325_` |
| `docs/fixes/aut-325/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** firma del puerto, `FakeGitRevResolver`, `RequestGit`, `read_validacion`, `diff_seal` SSOT, cápsula L2 salvo regresión de tests.

## Impacto en Documentación

- (ninguno) — `impacts_doc: false`. El contrato de sello ya exige `sha256:` y `validacion.md` narrativo.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | `PBI-PERS-0b` / **AUT-325** |
| Arquitectura L1 | **MAN-60** |
| Adaptadores | **MAN-61** |
| Sello `sha256:` | **AUT-36** / **AUT-39** / `docs/features/validacion-diff-seal` |
| Exclusión multi-scope | **AUT-40** |
| Reseal pre-push | **AUT-42** |
| `diff.renames=false` | **AUT-191** |
| Tormenta binaria | `KA-TOR-01` |

## Nota canal Linear

Cuerpo del issue **AUT-325** no materializado vía adaptador Linear/MCP. Diseño anclado en semilla inyectada + `objectives.md` (truncado) + evidencia de árbol; sin inventar campos tracker adicionales.
