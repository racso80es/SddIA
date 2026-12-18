---
feature_name: aut-295-agent-runtime-root-cwd
created: "2026-12-18"
process: bug-fix
phase: design
branch_name: fix/aut-295-agent-runtime-root-cwd
persist_ref: docs/fixes/aut-295-agent-runtime-root-cwd
pbi_ref: AUT-295
tracker_ref: AUT-295
execution_id: "ec4e64f0-111e-4fe0-a8b4-25e9fa0f0298"
priority: high
effort_est: S
value_class: FRICCION
delivery_mode: branch_pr
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-278
  - AUT-291
  - AUT-275
  - AUT-269
friction:
  - CONTRABANDO_SUSTRATO
---

# Spec — AUT-295: `--root` absoluto y cwd de repo para agentes core

Entrada: `objectives.md` (misión truncada en «Opción A, solo») + semilla orquestador (criterio de cierre completo) + código vivo en rama `fix/aut-295-agent-runtime-root-cwd`. Fix quirúrgico **Opción A** solo en `agent_runtime.rs`. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; `bug-fix` no exige plan (`require_plan_for_process` solo `feature`|`refactorization`); este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — `persist_ref` / `execution_id` / `branch_name` / proceso alineados; misión cortada; completar con semilla |
| Semilla orquestador | OK — anclas `path_for_json` (DA-2), `agent_runtime_cwd`, argv `--root`; Opción A; sellado selectivo + KA-TOR-01 |
| Código vivo (rama) | OK — helpers `resolve_project_root_abs` / `project_root_is_this_repo` + tests unitarios ya presentes en `agent_runtime.rs` (commit `8ef6930e`); **binario sellado que spawnea esta sesión aún pasa `--root "."`** → sellado pendiente |
| Precedentes | OK — AUT-275/269 (DA-2 `project_root` → `"."` en JSON); AUT-278 (proyección cache→`persist_ref`) |
| `plan.md` | **No emitido** — un touchpoint de producto; sin L-olas de proceso |

Nota MCP 1×N: `fs_*` materializa bajo el `project_root` visto por el servidor (hoy cwd cache por el defecto; tras el fix, abs del repo core). Runtime proyecta PersistKind::Fix vía `project_mcp_design_artifacts_to_persist` — no editar `_agent_handoff.md`.

## Problema

`workspace_init` serializa `project_root` del propio repo como `"."` vía `path_for_json` (`diff_seal.rs`, preservar **DA-2**). Eso es correcto en el sobre JSON.

El defecto está en el spawn headless:

1. **`--root` relativo** — el bloque MCP de `agent_runtime` pasa el token crudo `"."` (o relativo) a `sddia-workspace-server`. El proceso hijo resuelve `"."` contra su cwd, no contra el repo Core.
2. **cwd en caché MCP** — `agent_runtime_cwd` envía agentes headless de **core** a `~/.cache/sddia-agent-mcp/<execution_id>` en lugar del repo. Combinado con (1), `fs_*` escribe/lee fuera del árbol instancia.

Impacto: Dedalo/Tekton no ven `objectives.md` en instance-root; artefactos quedan en cache; AUT-291 queda bloqueado hasta que el argv `--root` y el cwd sean coherentes con el repo cuando `project_root` es el propio Core. Proyectos externos deben seguir usando cache MCP.

Evidencia viva de esta sesión: `.cursor/mcp.json` spawneado con `"--root", "."` y `--sddia-repo` / `--instance-root` absolutos al repo — el servidor opera con aduana sobre la cache, no sobre el piloto real.

## Reproducción (locked)

1. Ciclo `bug-fix` / residual con `project_root` serializado `"."` (core).
2. Spawn agente MCP: `mcp.json` contiene `"--root": "."` (no abs del repo).
3. `agent_runtime_cwd` → `mcp_workspace_cache_root()/{execution_id}`.
4. `fs_read` de `docs/fixes/<slug>/objectives.md` → no encontrado; el fichero sí existe en instance-root.
5. `fs_write` de `spec.md` bajo el mismo `persist_ref` relativo aterriza en cache; sin proyección/resume el gate `design_artifacts_ready` falla.

Anclas (contrato post-fix; no mutar DA-2):

```text
diff_seal.rs::path_for_json                     ~L277–L282  // "" → "."  (PRESERVAR)
workspace_init → state.project_root             path_for_json(repo, …)
agent_runtime.rs::resolve_project_root_abs      NEW/USE — "."|rel → repo.join
agent_runtime.rs::project_root_is_this_repo     NEW/USE — vacío|"."|mismo dir
agent_runtime.rs::agent_runtime_cwd             repo si core; cache solo externo
agent_runtime.rs::mcp_servers args --root       abs vía resolve_project_root_abs
```

## Cambio requerido (Opción A)

| Área | Artefacto | Vía |
|------|-----------|-----|
| Resolución `--root` | `agent_runtime.rs` — `resolve_project_root_abs` | parche motor |
| Discriminación core vs externo | `agent_runtime.rs` — `project_root_is_this_repo` + `agent_runtime_cwd` | parche motor |
| Argv MCP | mismo fichero — `root_arg` absoluto en `mcp_servers` | parche motor |
| Tests | unitarios en `agent_runtime.rs` | mismo PR |
| Sellado | `cargo build --release` + sellado selectivo `execute-process` y `sddia-qa` | Tekton / ignición |

### Contrato

| `project_root` (token JSON) | Sobre JSON | argv `--root` | `agent_runtime_cwd` |
|-----------------------------|------------|----------------|---------------------|
| `"."` / vacío / abs del repo | `"."` o token DA-2 intacto | **abs del repo** | **repo** |
| relativo (`nested/app`) | relativo (DA-2) | **`repo/nested/app` abs** | cache si ≠ repo; repo si canónicamente igual |
| abs de proyecto externo | abs externo (fuera strip_prefix) | abs externo | **`mcp_workspace_cache_root()/{execution_id}`** |

Invariantes:

- **DA-2:** no tocar `diff_seal::path_for_json`, `workspace_init.rs`, serialización JSON de `project_root`.
- **Alcance cero:** sin cambios en `sddia-io`, `kalma2-bridge`, `diff_seal.rs`, `workspace_init.rs`, ni otros `Cargo.toml`.
- **Un solo fichero de producto:** `SddIA/engine/execute-process/src/engine/agent_runtime.rs`.

### Sellado (cierre operativo)

Tras el parche (o si el fuente ya está en rama):

1. `cargo build --release -p execute-process` (y dependencias QA según norma de sellado selectivo).
2. Sellado selectivo de binarios `execute-process` y `sddia-qa`.
3. KA-TOR-01: `binary_count == crate_count`, `stale_count: 0` (sin drift ELF en órganos tocados).

Sin sellado, spawns posteriores siguen leyendo el binario viejo (`--root "."`) aunque el fuente esté correcto — esta sesión lo demuestra.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| CA-1 | Token `"."` / vacío → `agent_runtime_cwd` = `repo` (no crea dir bajo cache) | `cargo test -p execute-process agent_runtime_cwd_dot_and_repo_abs_stay_on_repo` |
| CA-2 | `project_root` abs externo → cwd bajo `mcp_workspace_cache_root()/{execution_id}` y ≠ repo | `cargo test -p execute-process agent_runtime_cwd_is_outside_repo_when_project_bound` |
| CA-3 | `resolve_project_root_abs(".")` = repo; relativo se une a repo; abs se conserva | `cargo test -p execute-process resolve_project_root_abs_dot_and_relative` |
| CA-4 | Sobre JSON de `project_root` sigue pudiendo ser `"."` (DA-2); ningún cambio en `path_for_json` / `workspace_init` | `git diff` acotado a `agent_runtime.rs` (+ docs persist); `diff_seal.rs` / `workspace_init.rs` sin diff de producto |
| CA-5 | Argv MCP `--root` es ruta absoluta del proyecto resuelto (no el literal `"."`) cuando el token era `"."` o relativo | test de construcción de `mcp_servers` si existe; o inspección de `.cursor/mcp.json` tras spawn con binario sellado |
| CA-6 | `cargo build --release` de órganos afectados + sellado selectivo `execute-process` y `sddia-qa` | log de build + attestation de sellado |
| CA-7 | KA-TOR-01: `binary_count == crate_count` y `stale_count: 0` tras sellado | `sddia-qa` / verify_compiled_capsules sobre release |
| CA-8 | Cascada `spec`/`implementation`/`execution`/`validacion` APTO en el mismo PR de la rama | Argos + gate doc_closure |

## Fuera de alcance

- Mutar `path_for_json`, `workspace_init`, genoma o contratos de evento (DA-2).
- Cambios en `sddia-io`, `kalma2-bridge`, u otros crates/`Cargo.toml`.
- Rediseñar proyección cache→persist (AUT-278); este PBI la hace innecesaria para **core** al apuntar `--root`/cwd al repo.
- Implementar AUT-291 (desbloqueado por este fix; no contenido aquí).
- Emitir blueprint de proceso (`plan.md`).

## Notas para Tekton

- Preferir verificar/completar lo ya forjado en `8ef6930e` antes de reescribir: helpers + tests CA-1…CA-3.
- Prioridad de cierre: **sellado** (CA-6/CA-7) — sin él el runtime IDE/lab sigue spawneando con `--root "."`.
- Documentar en `implementation.md` / `execution.md` el diff real y el resultado KA-TOR-01.
