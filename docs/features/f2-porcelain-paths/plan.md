---
feature_name: f2-porcelain-paths
created: "2026-12-22"
updated: "2026-12-22"
process: feature
purpose: Blueprint de ejecución — porcelain_paths[] acotado en repo-baseline-status --json (AUT-329)
phases:
  - id: ola0_red_oracles_porcelain_paths
    status: done
  - id: parser_collect_baseline_json
    status: done
  - id: tempdir_lib_vaccines
    status: done
  - id: release_gates_doc_close
    status: done
branch_name: feat/f2-porcelain-paths
persist_ref: docs/features/f2-porcelain-paths
pbi_ref: AUT-329
document_id: AUT-329
tracker_ref: AUT-329
depends_on: []
related:
  - AUT-255
  - PEGAMENTO_COGNITIVO
execution_id: "834d6cf4-dc65-4ae1-995f-8687adbcfd49"
refinement_execution_id: "74848892-5cf9-474a-8ced-d7b77d6560ca"
norm_ref: features-documentation-pattern
agent: dedalo
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: blueprint-ready
mayeuta_verdict: ok
laudo: f2-porcelain-paths-bounded-relative-array
effort: S
rbac_ok: true
scope: "Extensión aditiva porcelain_paths/porcelain_truncated en sddia-qa repo-baseline-status; vacunas TempDir; sin reescribir consumidores F2"
---

# Plan — f2-porcelain-paths (`AUT-329`)

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` (**AUT-329**).

Esfuerzo **S**. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md` / `implementation.md`. Git de proceso **solo** `skill:git-manager`. Sin semillas bajo `docs/todos/`.

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test` / `sddia-qa` selectivo) |
| `skill:git-manager` | sí — única vía Git de proceso (**L-GIT**) |
| `tool:sddia-qa` | sí — oráculos `repo-baseline-status`, `run-cargo-test`, `verify-compiled-capsules` |
| `action:execute-process` → seal-capsules | sí — post-forja (**L-CAPSULE**) |
| entity-manager mutando genoma ajeno | **no** |

**Prohibido:** mutar Git/stash/disco desde el subcomando; recortar `porcelain_count`; reescribir consumidores F2; TODOs bajo `docs/todos/`; rutas absolutas de host en JSON; `--workspace` en `release`.

---

## Fases declarativas (ejecutables por Tekton)

```yaml
phases:
  - id: ola0_red_oracles_porcelain_paths
    name: "Ola 0 — oráculos en rojo + baseline hermético"
    status: pending
    intent: >-
      Evidencia skill:git-manager (status); demostrar CLI sin porcelain_paths
      y filtro aut329_ ausente; capturar oracle-red.log bajo persist_ref antes
      de tocar genoma productivo (KZ-PRM-01 / KZ-PRM-03).
    delegates_to: ["agent:tekton", "skill:git-manager", "tool:sddia-qa"]
    verification:
      - "git status vía skill:git-manager registrado en execution.md (porcelain real del árbol)"
      - "sddia-qa repo-baseline-status --json sin clave porcelain_paths"
      - "cargo test -p sddia-qa --lib aut329_ → ausente/rojo"
      - "oracle-red.log materializado en persist_ref"

  - id: parser_collect_baseline_json
    name: "T1 — parser porcelain + collect_baseline + JSON fallo"
    status: pending
    intent: >-
      Captura porcelain sin trim de extremos; parse_porcelain_v1_paths;
      PORCELAIN_PATHS_LIMIT=64; claves porcelain_paths y porcelain_truncated
      en éxito y en el JSON de fallo de run; DA-2; 0 mutaciones.
    delegates_to: ["agent:tekton", "skill:filesystem-manager"]
    verification:
      - "collect_baseline emite porcelain_paths y porcelain_truncated"
      - "porcelain_count permanece no acotado; worktree_clean = porcelain_count == 0"
      - "JSON de fallo parseable con porcelain_paths: [] y porcelain_truncated: false"
      - "0 rutas absolutas de host en payload serializado"

  - id: tempdir_lib_vaccines
    name: "T2 — vacunas TempDir --lib"
    status: pending
    intent: >-
      Tests aut329_* limpio/untracked/modificado/rename/quoted/límite 64/
      truncado 65/compat AUT-255/DA-2; ampliar asserts aut255_* aditivos;
      file_name.len() <= 128.
    delegates_to: ["agent:tekton", "skill:shell-executor", "tool:sddia-qa"]
    verification:
      - "cargo test -p sddia-qa --lib aut329_ verde"
      - "cargo test -p sddia-qa --lib aut255_ verde"
      - "AC-1, AC-2, AC-3 cubiertos por oráculos de spec.md §6"

  - id: release_gates_doc_close
    name: "T3 — release + gates + cierre documental"
    status: pending
    intent: >-
      cargo test -p sddia-qa; build --release -p sddia-qa; CLI --json;
      verify-compiled-capsules por invariante; implementation.md +
      execution.md; handoff Argos; commits skill:git-manager; sin docs/todos/.
    delegates_to: ["agent:tekton", "agent:argos", "tool:sddia-qa", "skill:git-manager", "action:execute-process"]
    verification:
      - "AC-4 cargo test -p sddia-qa verde"
      - "CLI repo-baseline-status --json incluye porcelain_paths y porcelain_truncated; DA-2"
      - "AC-5 binary_count == crate_count, stale_count: 0, missing_count: 0, success: true"
      - "implementation.md y execution.md bajo persist_ref"
```

---

## T0 / Ola 0 — oráculos en rojo (**KZ-PRM-01**)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | Baseline | `skill:git-manager` status; anotar porcelain real (hoy: untracked documentales de esta ejecución) |
| T0.2 | Hueco CLI | `SddIA/target/release/sddia-qa repo-baseline-status --json` — `porcelain_count` coherente con el árbol; clave `porcelain_paths` ausente |
| T0.3 | Filtro tests | `cargo test -p sddia-qa --lib aut329_` ausente o rojo |
| T0.4 | Log | `docs/features/f2-porcelain-paths/oracle-red.log` |

Sin cambios productivos en esta ola.

---

## T1 — Parser y contrato JSON (**AC-1** / **AC-2** / **AC-3** / **L-PATH** / **L-BOUND** / **L-COUNT** / **L-FAILJSON** / **L-DA2**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | Captura preserve | `git status --porcelain` sin `.trim()` de extremos; sondas restantes conservan `git_stdout` |
| T1.2 | Parser | `parse_porcelain_v1_paths`: XY, rename/copy → dest, unquote C, DA-2 basename si abs host |
| T1.3 | Límite | `PORCELAIN_PATHS_LIMIT = 64`; recorte estable por orden Git; `porcelain_truncated` siempre emitido |
| T1.4 | `collect_baseline` | Añadir ambas claves; conservar campos AUT-255 |
| T1.5 | `run` fallo | Brazo `Err(_)` incluye `porcelain_paths: []`, `porcelain_truncated: false` |
| T1.6 | Solo lectura | 0 checkout/commit/stash/clean/add/write |

**Commit** (`git-manager`): `feat(aut-329): expose bounded porcelain_paths in repo-baseline-status`.

---

## T2 — Vacunas `--lib` TempDir (**AC-1**…**AC-3**)

| # | Test | Expectativa |
|---|------|-------------|
| T2.1 | `aut329_clean_emits_empty_porcelain_paths` | `[]`, `porcelain_truncated == false`, `porcelain_count == 0`, `worktree_clean == true` |
| T2.2 | `aut329_untracked_lists_exact_relative_path` | contiene el nombre untracked exacto; `worktree_clean == false`; `porcelain_count >= 1` |
| T2.3 | `aut329_modified_lists_exact_relative_path` | contiene `README.md` tras reescritura |
| T2.4 | `aut329_rename_emits_destination_path` | destino presente; ningún elemento igual al token crudo `orig -> dest` |
| T2.5 | `aut329_parser_preserves_leading_xy_space` | ` M README.md` → `README.md` |
| T2.6 | `aut329_quoted_path_unescapes` | path con espacio desescapado |
| T2.7 | `aut329_limit_boundary_not_truncated` | 64 untracked: len 64, truncated false, count 64 |
| T2.8 | `aut329_truncation_sets_porcelain_truncated` | 65 untracked: count 65, len 64, truncated true |
| T2.9 | `aut329_compat_preserves_aut255_fields` | claves AUT-255 presentes; `stash_top` intacto en el escenario stash |
| T2.10 | `aut329_json_has_no_absolute_host_paths` | DA-2 sobre JSON serializado |
| T2.11 | Ampliar `aut255_*` | limpio/sucio/lista de claves incluyen `porcelain_paths` / `porcelain_truncated` |

Nombres de fixture: `p00.txt`…`p64.txt` (`len <= 128`).

**Commit:** `test(aut-329): porcelain_paths vaccines for clean dirty truncate and da2`.

---

## T3 — Release, cápsulas y docs (**AC-4** / **AC-5** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T3.1 | Suite crate | `sddia-qa run-cargo-test --json -- -p sddia-qa` (AC-4) |
| T3.2 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p sddia-qa` — **prohibido `--workspace`** |
| T3.3 | CLI canónico | `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa repo-baseline-status --json` — claves nuevas presentes; DA-2; `porcelain_count` / `worktree_clean` / `stash_top` coherentes |
| T3.4 | Seal pre-suite si el gate lo exige | `execute-process --seal-capsules --inputs '<JSON inline>'` |
| T3.5 | KA-TOR / AC-5 | `verify-compiled-capsules --json`: igualdad binarios/crates; stale/missing 0; success true; **sin** número mágico |
| T3.6 | Docs forja | `implementation.md`, `execution.md` (sin literales prohibidos de cierre); handoff Argos `validacion.md` mapa `AC-n` |

**Commit(s):** `chore(aut-329): release sddia-qa and capsule parity` y docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

```text
T0 → T1 → T2 → T3
```

- `depends_on: []` — sin bloqueo externo.
- Custodia **AUT-255**: no reabrir el contrato más allá de esta extensión; vacunas `aut255_*` deben seguir verdes.
- Related **PEGAMENTO_COGNITIVO**: consumidores F2 adoptan el contrato **fuera** de este PBI.

### Secuencia de build (T3 — sin `--workspace`)

1. Congelar y validar: `cargo test -p sddia-qa`.
2. Detectar stale: `verify-compiled-capsules --json`.
3. Release solo `-p sddia-qa` (y `-p` stale si el gate lo exige).
4. Resellar si aplica (JSON inline).
5. AC-5 por invariante.
6. CLI `--json` + docs forja.

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-------------|
| Ola 0 | CLI `--json`; `cargo test -p sddia-qa --lib aut329_` | ausencia / rojo → `oracle-red.log` |
| Post T1 | Compila; `collect_baseline` emite claves nuevas | shape `spec.md` §2 |
| Post T2 | `--lib aut329_` y `--lib aut255_` | AC-1…AC-3 verdes |
| Post T3 | suite `-p sddia-qa`; CLI release; `verify-compiled-capsules` | AC-4 / AC-5 |

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git de proceso/ecosistema exclusivamente `skill:git-manager`.
- Sondas RO del subcomando: `git` CLI local sin escritura (precedente AUT-255).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-MISSION`…`L-STOP`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos.
- Verdad objetiva: sin corrida autorizada → no inventar APTO.
- Paths relativos / tokens (DA-2). Ancla locked: `ef177fb4`, L78, L90.

## Mapa tarea → commit (orientativo)

| Fase | Mensaje orientativo |
|------|---------------------|
| T1 | `feat(aut-329): expose bounded porcelain_paths in repo-baseline-status` |
| T2 | `test(aut-329): porcelain_paths vaccines for clean dirty truncate and da2` |
| T3 | `chore(aut-329): release sddia-qa and capsule parity` |

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| `git_stdout.trim()` corrompe XY de la primera línea | Captura preserve solo para porcelain (**D-CAPTURE**) |
| Recortar también `porcelain_count` | **L-COUNT** + vacuna de truncado (count 65 vs array 64) |
| Emitir línea porcelain cruda `XY path` | Parser **D-PARSE**; vacuna untracked con path exacto |
| Untracked dir con `/` final | **D-UNTRACKED-DIR** — path exacto de Git |
| Truncado silencioso | `porcelain_truncated` siempre presente (**D-TRUNC**) |
| JSON de fallo sin claves nuevas | **D-FAILJSON** + vacuna de shape |
| Capsule count al tocar `sddia-qa` | Invariante igualdad; sin número mágico (**L-CAPSULE**) |
| Acrecer consumidores F2 | Abort scope creep (**L-SCOPE**) |

## Criterios de salida del blueprint

- AC-1…AC-5 según `spec.md` / `objectives.md`.
- Laudos L-MISSION, L-EMPTY, L-PATH, L-BOUND, L-COUNT, L-COMPAT, L-FAILJSON, L-RO, L-DA2, L-CAPSULE, L-SCOPE, L-TRACKER, L-GIT respetados.
- Decisiones Dedalo D-LIMIT…D-SANITIZE implementables sin reabrir Mayeuta.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-329**.

## Veredicto Dedalo

**ok / blueprint-ready** — fases con `delegates_to` canónicos (`agent:tekton`, `agent:argos`, `skill:git-manager`, `skill:filesystem-manager`, `skill:shell-executor`, `tool:sddia-qa`, `action:execute-process`); Ola 0 obligatoria; oráculos AC-1…AC-5 mapeados.
