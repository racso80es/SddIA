---
feature_name: aut-322
created: "2026-12-22"
process: bug-fix
branch_name: fix/aut-322
persist_ref: docs/fixes/aut-322
document_id: PBI-CORE-GITIGNORE-FRACTURE-DEDUP
tracker_ref: AUT-322
execution_id: "9cdac224-4c10-4e34-8119-344044c6ccdc"
agent: tekton
phase: Ejecución
verdict: ok
---

# Execution — AUT-322

## Materialización de código

| Path | Estado |
|------|--------|
| `.gitignore` | escrito (dos rutas `fracture-dedup*` + comentario AUT-218 / AUT-322 / DA-2) |
| `docs/fixes/aut-322/oracle-red.log` | escrito (Ola 0, antes de mutar `.gitignore`) |
| `docs/fixes/aut-322/implementation.md` | escrito |
| `docs/fixes/aut-322/execution.md` | escrito |
| `.SddIA/state/fracture-dedup.json` | fixture Ola 0; permanece en disco |
| `.SddIA/state/fracture-dedup.json.tmp` | fixture residual; permanece en disco |

`fracture_dedup.rs`, `route_domain_core.rs`, `workspace_init.rs` y `cumulo.paths.json` intactos. Sin writes bajo `docs/todos/`. Sin `SDDIA_LAB_ALLOW_DIRTY=1`.

## Oráculos (AUT-166 / MCP gobernado)

### Ola 0 — git_status — EJECUTADO (rojo)

Vía MCP `git_status` → git-manager. Pre-L1, con fixtures en disco:

```
?? .SddIA/state/fracture-dedup.json
?? .SddIA/state/fracture-dedup.json.tmp
?? docs/audits/AUT-322.md
?? docs/fixes/aut-322/
```

`fs_read` `.gitignore`: ambas rutas ausentes. `fs_read` `.git/info/exclude`: sin regla `fracture-dedup`. Rutas untracked (`??`), no `M`/`D`/staged → D3 untrack no aplica.

### L1 / AC-1 — `fs_read` `.gitignore` — EJECUTADO

Tras L1, `.gitignore` de raíz declara:

```
# Dedup de fracturas de instancia (AUT-218 / AUT-322; DA-2 — no versionar)
.SddIA/state/fracture-dedup.json
.SddIA/state/fracture-dedup.json.tmp
```

Sin glob de directorio `.SddIA/state/`.

### git check-ignore -v — NO EJECUTADO

MCP `run_check` executable `git` → **CERBERO_DENY: executable not in whitelist**. Sin stdout inventado. Proxy AC-1: `fs_read` `.gitignore` + AC-2 porcelain.

### L2 / AC-2 — git_status post-L1 — EJECUTADO

Con ambos ficheros aún en disco (`fs_read` / `fs_list` `.SddIA/state`):

```
 M .gitignore
?? docs/audits/AUT-322.md
?? docs/fixes/aut-322/
```

**0** líneas cuya ruta sea `fracture-dedup.json` o `fracture-dedup.json.tmp`. `.git/info/exclude` sigue sin esas reglas (el ignore resuelve contra `.gitignore` de raíz).

### sddia-qa run-cargo-test — EJECUTADO

| Invocación | Resultado |
|------------|-----------|
| `sddia-qa` (PATH) | executable not found on PATH → reintento con release |
| `SddIA/target/release/sddia-qa run-cargo-test -- -p execute-process --lib fracture_dedup` | **ok** — `fracture_dedup_roundtrip_and_retention ... ok`; 1 passed; 0 failed; 1372 filtered out |

`KA-TOR-01`: sin mutación Rust; filtro `fracture_dedup` testigo de que el escritor AUT-218 sigue verde y de que la vía gobernada `run-cargo-test` opera (Cerbero deniega `cargo`/`git` crudos).

### sddia-qa verify-compiled-capsules --json — EJECUTADO

```text
binary_count: 41 crate_count: 41 stale_count: 0 missing_count: 0 success: true
```

Sin rebuild: el fix no toca código compilado.

### L3 / AC-3 inventario — EJECUTADO (porcelain)

Inventario worktree post-L1: `M .gitignore`; `?? docs/fixes/aut-322/`; `?? docs/audits/AUT-322.md`. **0** paths porcelain bajo `.SddIA/` por estas rutas. Diff formal `origin/main...HEAD` post-commit **NO EJECUTADO** (HEAD sin commit de este fix; commit en cierre de proceso). Capa `delivery_close` efectiva (`workspace_init` / gate pre-PR) diferida al resume canónico (precedente MAN-63).

## Criterios de aceptación (estado Tekton)

| ID | Estado |
|----|--------|
| AC-1 (`.gitignore` declara ambas rutas) | **APTO** vía `fs_read`; `check-ignore` NO EJECUTADO (Cerbero) |
| AC-2 (porcelain limpio con ficheros en disco) | **APTO** vía `git_status` + `fs_read`/`fs_list` + exclude limpio |
| AC-3 (alcance `.gitignore` + persist; escritor intacto) | **APTO** inventario porcelain; `fs_read` `fracture_dedup.rs`; diff de rango formal diferido post-commit |

## Veredicto

**ok** — cambio de código materializado; oráculos gobernados `git_status` y `sddia-qa run-cargo-test` ejecutados y verdes. Validación formal Argos en fase posterior.
