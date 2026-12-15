---
feature_name: aut-255-repo-baseline-status
created: "2026-12-15"
process: feature
purpose: Blueprint mecanizable — subcomando sddia-qa repo-baseline-status --json (AUT-255)
base: main
scope: módulo repo_baseline_status en sddia-qa (lib+bin) + registro main.rs + vacunas TempDir --lib
branch_name: feat/aut-255-repo-baseline-status
persist_ref: docs/features/aut-255-repo-baseline-status
tracker_ref: AUT-255
document_id: PBI-CORE-REPO-BASELINE-STATUS
depends_on: []
related:
  - PEGAMENTO_COGNITIVO
  - AUT-246
execution_id: "ab86076d-4b32-47af-8a8c-b6d6ea0f7339"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-255-repo-baseline-status (`AUT-255`)

Laudos bloqueados: `L-CMD`…`L-ANCHOR` (`clarify.md` / `objectives.md`). Esta spec fija contrato JSON, touchpoints, oráculos y límites; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| `sddia-qa` sin subcomando baseline | `SddIA/tools/sddia-qa/src/` — **ausente** `repo_baseline_status.rs`; `usage()` / `match cmd` en `main.rs` no listan `repo-baseline-status` |
| Anclas de registro (semilla locked) | `main.rs` `usage()` ~L43–L81; `match cmd` ~L213–L322 (offsets a revalidar en forja; ancla semántica = string + brazo `match`) |
| Lib `--lib` mínima | `SddIA/tools/sddia-qa/src/lib.rs` solo exporta `iota_ci_smoke_asserts` — el módulo nuevo **debe** vivir en lib para vacunas `--lib` |
| Patrón JSON CLI | Otros subcomandos: `run(repo, json_out|args) -> i32`; `serde_json` a stdout; exit `0`/`1` |
| Lecturas Git en aduana | `verify_diff_digest.rs` usa `Command::new("git")` **solo lectura** (`rev-parse`) — precedente de sonda local en binario QA |
| Higiene `.vscode/` related | AUT-246: `.gitignore` ignora `.vscode/` en raíz; este PBI **solo observa** presencia/ignorado |
| Topología ancla | `SddIA/core/cumulo.paths.json` (evidencia locked SHA `48602be3`) — SSOT paths; **no** hardcodear en binario |
| Fricción F2 | Familia `PEGAMENTO_COGNITIVO` / `[BYPASS_PROVISIONAL_IDE]` — consumidores externos; este PBI entrega el contrato, no reescribe el Guardrail completo |

## 1. Superficie CLI (`CA-1` / `L-CMD` / `L-RO`)

### 1.1 Invocación canónica

```text
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> repo-baseline-status --json
```

- Subcomando: `repo-baseline-status`.
- Flag obligatorio de salida máquina: `--json` (sin `--json` → stderr con usage breve + exit `1`; **no** inventar formato texto paralelo en este PBI).
- `cwd` efectivo = raíz de repo resuelta por `find_repo_root()` (mismo patrón que el resto de `sddia-qa`).
- **0** mutaciones: prohibido `checkout`, `commit`, `stash push|pop|drop`, `clean`, `add`, escritura a disco fuera de stdout/stderr del proceso.

### 1.2 Registro en `main.rs`

| Touch | Cambio |
|-------|--------|
| `mod` / use | Consumir `sddia_qa::repo_baseline_status` (módulo **público** en lib; evitar `mod` duplicado solo en bin) |
| `usage()` | Añadir línea: `repo-baseline-status [--json]` en el bloque de comandos (ancla semilla L43–L81) |
| `match cmd` | Brazo `"repo-baseline-status" => repo_baseline_status::run(&repo, rest)` (ancla semilla L213–L322) |

## 2. Contrato JSON `DOMAIN_BLIND` (`CA-1`/`CA-4` / `L-JSON` / `L-DA2` / `L-BLIND`)

### 2.1 Shape fijo (stdout, una línea JSON objeto)

```json
{
  "branch": "string",
  "head_short": "string",
  "head_full": "string",
  "head_eq_main_eq_origin": true,
  "porcelain_count": 0,
  "worktree_clean": true,
  "vscode_present": false,
  "vscode_ignored": false,
  "stash_top": null,
  "success": true
}
```

`stash_top` cuando hay `stash@{0}`:

```json
{
  "ref": "stash@{0}",
  "short_sha": "abcdef1",
  "subject": "…"
}
```

| Campo | Tipo | Regla |
|-------|------|-------|
| `branch` | string | Nombre de rama activa (`symbolic-ref --short HEAD` o equivalente); si detached → literal estable p. ej. `HEAD` / `DETACHED` **sin** ruta de host |
| `head_short` | string | Prefijo corto de `HEAD` (7–12 hex típico; no hardcodear longitud mágica en asserts de prod) |
| `head_full` | string | SHA completo 40 hex de `HEAD` |
| `head_eq_main_eq_origin` | bool | `true` **solo** si `HEAD` == `main` == `origin/main` (tres refs resolubles y SHA idéntico); si falta `main` u `origin/main` → `false` (`L-PARITY`) |
| `porcelain_count` | u64/usize | Nº de líneas no vacías de `git status --porcelain` (sin `-z` en v1; contar líneas UTF-8 trim-right) |
| `worktree_clean` | bool | `porcelain_count == 0` (`L-WT`) |
| `vscode_present` | bool | Existe entrada `.vscode` (dir o file) en raíz del repo bajo test/`find_repo_root` |
| `vscode_ignored` | bool | `git check-ignore -q .vscode` (o `.vscode/`) exit 0 → `true`; si no ignorado → `false` (`L-VS`) |
| `stash_top` | object\|null | Cabecera de `stash@{0}` (`ref`, `short_sha`, `subject`) o `null` si no hay stash (`L-STASH`) |
| `success` | bool | `true` si todas las sondas de lectura completaron sin error fatal de spawn/parse; `false` si falla Git/repo (sigue emitiendo JSON con campos best-effort + `success:false`, exit `1`) |

### 2.2 Invariantes DA-2 / DOMAIN_BLIND

- **0** rutas absolutas de host en **ningún** valor JSON (ni en `subject` si el mensaje de stash las contuviera: sanitizar/omitir path absolutos → preferir subject tal cual del log **solo** si no introduce `/home/…`; si el subject trae path absoluto, truncar a basename o dejar subject vacío + documentar en test).
- **Prohibido** hardcodear en producción: conteos de binarios, SHAs concretos, nombres de rama de un cliente, rutas IDE.
- Agnóstico de cliente e IDE: `.vscode/` es **señal de directorio**, no acoplamiento a VS Code/Cursor (`L-BLIND`).

### 2.3 Pseudocódigo de recolección (solo lectura)

```text
repo = find_repo_root()
git = |args| Command::new("git").args(args).current_dir(repo).output()  // RO only

branch     <- git ["symbolic-ref", "--short", "HEAD"] | fallback detached label
head_full  <- git ["rev-parse", "HEAD"]
head_short <- git ["rev-parse", "--short", "HEAD"]
sha_main   <- git ["rev-parse", "main"]           // Err => parity false
sha_om     <- git ["rev-parse", "origin/main"]    // Err => parity false
head_eq_main_eq_origin <- sha_main.ok() && sha_om.ok() && head_full == sha_main == sha_om

porcelain  <- git ["status", "--porcelain"]
porcelain_count <- non_empty_lines(porcelain)
worktree_clean <- porcelain_count == 0

vscode_present <- repo.join(".vscode").exists()
vscode_ignored <- git ["check-ignore", "-q", ".vscode"].status.success()

stash_top <- if git ["rev-parse", "--verify", "stash@{0}"] ok {
               { ref: "stash@{0}",
                 short_sha: rev-parse --short stash@{0},
                 subject: log -1 --pretty=%s stash@{0}  // DA-2 sanitize }
             } else { null }

success <- all_required_probes_ok
print JSON; exit 0 if success else 1
```

**Nota de jurisdicción Git:** las sondas RO del binario QA usan `git` CLI local (precedente `verify_diff_digest`). Mutaciones de proceso/ecosistema siguen **exclusivamente** `skill:git-manager`. Prohibido que este subcomando invoque operaciones de escritura.

## 3. Módulo y lib (`L-MOD` / `L-TEST`)

### 3.1 Archivos locked (touch list)

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/repo_baseline_status.rs` | **Nuevo** — `pub fn run`, helpers puros testables, `#[cfg(test)]` vacunas TempDir |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod repo_baseline_status;` |
| `SddIA/tools/sddia-qa/src/main.rs` | usage + match + use del módulo lib |

**No tocar** (salvo compilación mínima): Guardrail Densidad de Prompt, consumidores F2, AUT-246 product code, `cumulo.paths.json` contenido.

### 3.2 API sugerida (testabilidad)

```rust
pub fn run(repo: &Path, args: &[String]) -> i32;

/// Núcleo puro: construye el Value del contrato sin println.
pub fn collect_baseline(repo: &Path) -> Result<serde_json::Value, String>;
```

Tests ejercitan `collect_baseline` (o helpers) sobre `tempfile::TempDir` + `git init` sintético; `run` cubre wiring `--json` / exit codes.

## 4. Oráculos mecánicos (`CA-1`…`CA-4` / KZ-PRM-01)

Vacunas `--lib` (`cargo test -p sddia-qa --lib` vía `sddia-qa run-cargo-test` / Cerbero). Repo sintético: `git init`, identity local, commit semilla, remote `origin` con ref `main` según caso.

| ID | Caso | Expectativa |
|----|------|-------------|
| AC-1a | CLI release + `--json` en repo real/lab | JSON con **todos** los campos; regex DA-2: 0 matches de paths absolutos host (`/(home\|Users\|tmp)/` o equivalente) |
| AC-2a | Worktree limpio (solo commits) | `worktree_clean==true`, `porcelain_count==0` |
| AC-2b | Untracked o modificado | `worktree_clean==false`, `porcelain_count>=1` |
| AC-2c | `.vscode/` presente + en `.gitignore` | `vscode_present==true`, `vscode_ignored==true` |
| AC-2d | Paridad: HEAD tip = main = origin/main | `head_eq_main_eq_origin==true` |
| AC-2e | Falta `origin/main` o diverge | `head_eq_main_eq_origin==false` |
| AC-2f | Con `stash@{0}` / sin stash | `stash_top` objeto / `null` |
| AC-3 | Suite `--lib` TempDir | Tests anteriores verdes |
| AC-4 | Revisión estática / asserts | Sin strings de cliente/IDE; campos DOMAIN_BLIND |

Nombres de test sugeridos (prefijo estable):

- `aut255_clean_worktree_reports_clean`
- `aut255_untracked_sets_dirty_porcelain`
- `aut255_vscode_dir_ignored`
- `aut255_stash_top_present_and_absent`
- `aut255_json_has_no_absolute_host_paths`

**Ola 0 (rojo):** capturar en `docs/features/aut-255-repo-baseline-status/oracle-red.log` (Tekton):

1. `repo-baseline-status` ausente → `comando desconocido`.
2. Fichero `repo_baseline_status.rs` inexistente.
3. Filtro `--lib aut255_` ausente/rojo.

## 5. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan **Diseño de Blueprint**. Sin `*.json` paralelos de fase bajo `persist_ref`. El runtime gestiona `_agent_handoff.md` — no editarlo.

## 6. Fuera de alcance (reafirmado)

- Mutaciones Git / stash / clean.
- Sustitución completa del Guardrail de Densidad de Prompt fuera de entregar el contrato que sustituye bypasses F2.
- Hardcodes de SHAs/ramas/conteos en binario de producción.
- Semillas Kaizen bajo `docs/todos/` (Cumulo / `Kaizen_Alert_Required`).
- Reabrir laudos Mayeuta `L-CMD`…`L-ANCHOR`.
