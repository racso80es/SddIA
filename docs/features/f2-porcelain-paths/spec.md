---
feature_name: f2-porcelain-paths
created: "2026-12-22"
updated: "2026-12-22"
process: feature
purpose: Blueprint mecanizable — porcelain_paths[] acotado y DA-2 en repo-baseline-status --json (AUT-329)
base: main
scope: >-
  Extensión aditiva de collect_baseline y del JSON de éxito/fallo de run en
  repo_baseline_status.rs; parser porcelain v1; límite 64; vacunas TempDir --lib;
  sin reescribir consumidores F2 ni mutar Git/stash/disco.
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
phase: diseno-blueprint
status: blueprint-ready
mayeuta_verdict: ok
laudo: f2-porcelain-paths-bounded-relative-array
baseline_sha: ef177fb4
live_head: a95e95c0
effort_est: S
---

# Especificación técnica — f2-porcelain-paths (`AUT-329`)

Laudos bloqueados: `L-MISSION`…`L-STOP` (`clarify.md` / `objectives.md`). Esta spec fija contrato JSON, parser porcelain, límite, touchpoints y oráculos. El laudo permanece cerrado.

Entrada: `objectives.md` (cuerpo = `refined_requirements`) + `clarify.md` + semilla `item.refined.md` (refine `74848892-5cf9-474a-8ced-d7b77d6560ca`, verdict `refined`). Custodia **AUT-255** (`aut-255-repo-baseline-status`, `validacion.md` global APTO). `depends_on: []`.

## 0. Inventario de evidencia (pre-blueprint, revalidado Dedalo)

| Hecho | Evidencia viva |
|-------|----------------|
| `collect_baseline` ejecuta `git status --porcelain`, cuenta líneas no vacías, deriva `worktree_clean` y descarta la lista de rutas | `SddIA/tools/sddia-qa/src/repo_baseline_status.rs` — bloque porcelain; ancla locked L78 / L90; `baseline_sha` `ef177fb4` |
| `git_stdout` aplica `.trim()` al stdout completo | mismo módulo — `String::from_utf8_lossy(&out.stdout).trim()`; recorta el espacio líder XY de la primera línea (` M path`, ` D path`, `?? path` no; ` M` sí) |
| JSON de éxito de `collect_baseline` | Campos: `branch`, `head_short`, `head_full`, `head_eq_main_eq_origin`, `porcelain_count`, `worktree_clean`, `vscode_present`, `vscode_ignored`, `stash_top`, `success`. Ausentes: `porcelain_paths`, `porcelain_truncated` |
| JSON de fallo de `run` | Mismo conjunto AUT-255; `collect_baseline` hoy siempre retorna `Ok`; el brazo `Err(_)` permanece defensivo y debe emitir las claves nuevas |
| CLI vivo | `SddIA/target/release/sddia-qa repo-baseline-status --json` → `success: true`, `branch: feat/f2-porcelain-paths`, `head_short: a95e95c0`, `porcelain_count: 2`, `worktree_clean: false`, sin `porcelain_paths` |
| MCP `git_status` de la misma sesión | `?? docs/audits/AUT-329.md` y `?? docs/features/f2-porcelain-paths/` — esas rutas no viajan en el contrato JSON |
| Tests `--lib` actuales (`aut255_*`) | Cubren limpio/sucio/stash/DA-2/`stash_top`; la lista de claves de `aut255_json_has_no_absolute_host_paths` omite `porcelain_paths` / `porcelain_truncated` |
| Helpers DA-2 | `sanitize_da2_subject`, `looks_like_abs_host_path`, `json_has_absolute_host_paths` ya presentes |
| Registro CLI / lib | `main.rs` `usage` + brazo `repo-baseline-status`; `lib.rs` `pub mod repo_baseline_status` — **sin** cambio de invocación en este corte |
| Cápsulas | `verify-compiled-capsules --json`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. El AC-5 se mide por invariante |
| Proceso | `SddIA/library/codexes/codex-software-engineering/process/feature.md` — fase `design` → `agent:dedalo` produce `spec.md` / `plan.md` |

Hueco observable: `porcelain_count: 2` y omisión de `porcelain_paths`. Mayeuta reconfirmó `porcelain_count: 1` en su parada; el árbol vivo de esta fase enumera dos untracked. El contrato sigue sin lista de rutas.

## 1. Decisiones Dedalo (huecos D5 de Mayeuta)

Mayeuta dejó abiertos el valor del límite, el parser porcelain, la forma de detectar truncado y el JSON de fallo. Quedan fijados así, alineados a **L-PATH** / **L-BOUND** / **L-COUNT** / **L-COMPAT** / **L-FAILJSON** / **L-DA2** / **L-RO**:

| ID | Decisión |
|----|----------|
| **D-LIMIT** | `PORCELAIN_PATHS_LIMIT: usize = 64`. Constante con nombre en el módulo. Techo duro del array. |
| **D-TRUNC** | Clave siempre presente: `porcelain_truncated: bool`. `true` ssi el número de rutas parseadas **antes** del recorte supera 64. `false` en caso contrario, incluido árbol limpio. |
| **D-CAPTURE** | Porcelain se captura **sin** `.trim()` del stdout completo (`git_stdout_preserve` o equivalente). `porcelain_count` sigue siendo el recuento de líneas no vacías de esa misma captura. El resto de sondas (`rev-parse`, `symbolic-ref`, stash) conserva `git_stdout` con trim. |
| **D-PARSE** | Por cada línea porcelain no vacía se extrae **una** ruta relativa (ver §3). Orden = orden de aparición de Git. Sin dedupe. |
| **D-RENAME** | En `orig -> dest` (rename/copy) la entrada es `dest` (path de trabajo resultante). Una línea → una entrada. |
| **D-QUOTE** | Paths C-quoted de porcelain v1 se desescapan antes de emitir. |
| **D-UNTRACKED-DIR** | Si Git emite un directorio untracked con `/` final, la entrada conserva ese token exacto. El subcomando no recorre el directorio. |
| **D-FAILJSON** | El brazo `Err(_)` de `run` emite `porcelain_paths: []` y `porcelain_truncated: false` junto a los campos AUT-255. JSON parseable; `success: false`. |
| **D-ALWAYS-KEYS** | Éxito y fallo incluyen siempre ambas claves nuevas. Array vacío en limpio (**L-EMPTY**). |
| **D-SANITIZE** | Tras extraer la ruta: si es absoluta de host o `looks_like_abs_host_path`, se reduce al basename (misma política DA-2 que `sanitize_da2_subject`). Separadores `\\` → `/`. Token vacío tras parse: se omite del array; `porcelain_count` sigue contando la línea. |

## 2. Contrato JSON aditivo (**L-COMPAT** / **L-COUNT** / **L-EMPTY** / **L-BOUND**)

### 2.1 Invocación (inalterada)

```text
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> repo-baseline-status --json
```

- Subcomando y flag `--json` como AUT-255. Sin `--json` → stderr breve + exit `1`.
- Solo lectura: 0 mutaciones Git/stash/disco (**L-RO**).
- `cwd` = raíz resuelta por `find_repo_root()`.

### 2.2 Shape de éxito (stdout, una línea JSON objeto)

```json
{
  "branch": "feat/f2-porcelain-paths",
  "head_short": "a95e95c0",
  "head_full": "a95e95c0f3b153533523dac6c9ef7b97a48668c1",
  "head_eq_main_eq_origin": true,
  "porcelain_count": 2,
  "porcelain_paths": [
    "docs/audits/AUT-329.md",
    "docs/features/f2-porcelain-paths/"
  ],
  "porcelain_truncated": false,
  "worktree_clean": false,
  "vscode_present": true,
  "vscode_ignored": true,
  "stash_top": null,
  "success": true
}
```

El ejemplo ilustra forma y tipos. Los valores de `branch` / SHA / stash del árbol vivo **no** se hardcodean en producción ni en asserts de cápsula.

| Campo | Tipo | Regla |
|-------|------|-------|
| Campos AUT-255 | intactos | `branch`, `head_short`, `head_full`, `head_eq_main_eq_origin`, `porcelain_count`, `worktree_clean`, `vscode_present`, `vscode_ignored`, `stash_top`, `success` (**L-COMPAT**) |
| `porcelain_count` | u64 | Recuento **no acotado** de líneas porcelain no vacías (**L-COUNT**) |
| `worktree_clean` | bool | `porcelain_count == 0` (**L-COUNT**) |
| `porcelain_paths` | string[] | Rutas relativas; `[]` si limpio; como máximo 64 entradas |
| `porcelain_truncated` | bool | `true` ssi hubo más de 64 rutas parseadas |

Invariante de cardinalidad (sin truncado y sin líneas cuyo path parseado quede vacío):

```text
porcelain_paths.len() == porcelain_count
porcelain_truncated == false
```

Con truncado:

```text
porcelain_count > 64
porcelain_paths.len() == 64
porcelain_truncated == true
worktree_clean == false
```

`porcelain_count` puede superar `porcelain_paths.len()` cuando hay truncado. Nunca se recorta `porcelain_count` al límite del array.

### 2.3 Shape de fallo (`L-FAILJSON`)

```json
{
  "branch": "",
  "head_short": "",
  "head_full": "",
  "head_eq_main_eq_origin": false,
  "porcelain_count": 0,
  "porcelain_paths": [],
  "porcelain_truncated": false,
  "worktree_clean": false,
  "vscode_present": false,
  "vscode_ignored": false,
  "stash_top": null,
  "success": false
}
```

Campos AUT-255 del brazo actual se conservan. Las dos claves nuevas son aditivas.

### 2.4 DA-2 (**L-DA2**)

- 0 rutas absolutas de host en el JSON serializado (`json_has_absolute_host_paths` falso).
- Cada entrada de `porcelain_paths` es un token relativo (`/` como separador; sin prefijo de host).
- Prohibido hardcodear SHAs, ramas o conteos de binarios en producción.

## 3. Captura y parser porcelain v1 (**L-PATH** / **D-CAPTURE** / **D-PARSE**)

### 3.1 Captura

```text
porcelain_raw <- git status --porcelain     # stdout SIN trim de extremos
porcelain_count <- count(lines where trim_end no vacío)
worktree_clean <- porcelain_count == 0
parsed <- []
for line in lines(porcelain_raw):
    if trim_end(line) vacío: continue
    path <- parse_porcelain_v1_path(line)   # §3.2
    path <- sanitize_relative_da2(path)     # §3.3
    if path no vacío: parsed.push(path)
porcelain_truncated <- parsed.len() > 64
porcelain_paths <- parsed[0 .. min(parsed.len(), 64)]
```

Sin `-z` en este corte (mismo contrato porcelain v1 que AUT-255 / **L-SCOPE**).

Motivo de **D-CAPTURE**: `git_stdout` hace `.trim()` y convierte la primera línea ` M README.md` en `M README.md`. El recuento de líneas sobrevive; la extracción XY+path queda corrupta. La captura porcelain debe preservar el espacio líder de XY.

### 3.2 `parse_porcelain_v1_path(line) -> Option<String>`

Formato porcelain v1 (sin `-z`):

```text
XY PATH
XY ORIG -> DEST
```

Reglas:

1. Si `line.len() < 3`: `None`.
2. `xy = line[0..2]` (puede incluir espacios). `rest = line[3..]` si `line[2]` es espacio; si `line` fue recortada y `line[2] != ' '`, aceptar `rest = line[2..]` como degradación defensiva y registrar el caso en test de regresión ` M`.
3. `rest` se recorta solo a la derecha (`trim_end`).
4. Si `rest` contiene el separador ` -> ` (espacio-flecha-espacio) **y** `xy` contiene `R` o `C`: `token =` lado derecho (`dest`).
5. Si no: `token = rest`.
6. Si `token` empieza y termina en `"`: desescape C-style Git (`\\`, `\"`, `\t`, `\n`, octales `\nnn`) → path crudo. Si el desescape falla: usar `token` sin comillas externas y continuar (fail-soft de parse; DA-2 sigue aplicando después).
7. Devolver el path; vacío → `None`.

Códigos XY cubiertos: modificados (` M`, `M `, `MM`, `A `, `AM`, ` D`, `D `, `R `, `C `), untracked (`??`), unmerged (`DD`, `AU`, `UD`, `UA`, `DU`, `AA`, `UU`). Ignorados (`!!`) no aparecen sin `--ignored`.

### 3.3 Sanitización DA-2 de cada path

```text
path <- replace('\\', '/')
if looks_like_abs_host_path(path) OR path empieza por '/':
    path <- basename(path)
si path vacío o path == '.' o path == '..': descartar entrada
```

Git porcelain emite paths relativos al repo; esta rama es vacuna DA-2, no el caso nominal.

### 3.4 Helpers sugeridos (testabilidad `--lib`)

```rust
pub(crate) const PORCELAIN_PATHS_LIMIT: usize = 64;

pub(crate) fn parse_porcelain_v1_paths(porcelain_raw: &str) -> Vec<String>;

pub(crate) fn bound_porcelain_paths(paths: Vec<String>) -> (Vec<String>, bool);
```

`collect_baseline` usa la misma captura para `porcelain_count` y para `parse_porcelain_v1_paths`. Tests unitarios del parser pueden alimentar strings fijos sin TempDir; las vacunas de contrato usan TempDir + `git init`.

## 4. Pseudocódigo de `collect_baseline` (solo lectura)

```text
# sondas AUT-255 intactas (branch, heads, parity, vscode, stash_top)

porcelain_raw <- git_stdout_preserve ["status", "--porcelain"]
porcelain_count <- non_empty_lines(porcelain_raw)
worktree_clean <- porcelain_count == 0
all_paths <- parse_porcelain_v1_paths(porcelain_raw)  # ya DA-2
(porcelain_paths, porcelain_truncated) <- bound 64

emit JSON AUT-255 + porcelain_paths + porcelain_truncated
```

Jurisdicción Git: sondas RO del binario QA usan `git` CLI local (precedente AUT-255 / `verify_diff_digest`). Mutaciones de proceso/ecosistema: exclusivamente `skill:git-manager` (**L-GIT**).

## 5. Touchpoints de forja

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/repo_baseline_status.rs` | Captura preserve; parser; `PORCELAIN_PATHS_LIMIT`; claves nuevas en `collect_baseline` y en el JSON de fallo de `run`; vacunas `aut329_*`; ampliar asserts `aut255_*` de claves/limpio/sucio |
| `SddIA/tools/sddia-qa/src/lib.rs` | Sin cambio (módulo ya público) |
| `SddIA/tools/sddia-qa/src/main.rs` | Sin cambio (subcomando ya registrado) |

**Fuera de touchpoints:** consumidores F2 / Guardrail de Densidad de Prompt; semántica de `porcelain_count` / `worktree_clean` / `stash_top`; contrato AUT-255 más allá de esta extensión; `docs/todos/`; `_agent_handoff.md`.

## 6. Oráculos mecánicos (`KZ-PRM-01` / AC-1…AC-5)

Cada AC tiene oráculo ejecutable. Ola 0 captura rojo en `docs/features/f2-porcelain-paths/oracle-red.log` **antes** de genoma productivo.

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | `Árbol limpio` → `porcelain_paths: []` | `cargo test -p sddia-qa --lib aut329_clean_emits_empty_porcelain_paths` (TempDir); también assert en `aut255_clean_worktree_reports_clean` |
| **AC-2** | Cambios o untracked → rutas relativas exactas; JSON con 0 rutas absolutas de host | `aut329_untracked_lists_exact_relative_path`; `aut329_modified_lists_exact_relative_path`; `aut329_json_has_no_absolute_host_paths`; CLI `repo-baseline-status --json` + `json_has_absolute_host_paths` |
| **AC-3** | Conserva `porcelain_count`, `worktree_clean`, `stash_top`; truncado observable | `aut329_compat_preserves_aut255_fields`; `aut329_truncation_sets_porcelain_truncated` (65 untracked: `porcelain_count == 65`, `porcelain_paths.len() == 64`, `porcelain_truncated == true`); stash: tests `aut255_stash_top_*` siguen verdes |
| **AC-4** | `cargo test -p sddia-qa` en verde | `sddia-qa run-cargo-test --json -- -p sddia-qa` |
| **AC-5** | Cápsulas saneadas | `sddia-qa verify-compiled-capsules --json`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (**L-CAPSULE**) |

Vacunas adicionales recomendadas (refuerzan D-*):

- `aut329_rename_emits_destination_path` — `git mv` staged; array contiene destino y omite el token crudo `old -> new`.
- `aut329_parser_preserves_leading_xy_space` — línea ` M README.md` → `README.md`.
- `aut329_quoted_path_unescapes` — untracked con espacio en el nombre → path desescapado exacto.
- `aut329_failure_json_includes_porcelain_keys` — shape del brazo `Err` parseable con `porcelain_paths` / `porcelain_truncated`.
- `aut329_limit_boundary_not_truncated` — exactamente 64 untracked: `len == 64`, `porcelain_truncated == false`, `porcelain_count == 64`.

Prefijo de tests nuevos: `aut329_`. Prefijo `aut255_` permanece y se amplía solo con asserts aditivos de las claves nuevas.

Fixtures TempDir: `file_name.len() <= 128` (guarda ecryptfs, ya presente en helpers AUT-255). Nombres `p00.txt`…`p64.txt` caben en el presupuesto.

### 6.1 Ola 0 — captura en rojo

| Prueba | Expectativa rojo (pre-forja) | Artefacto |
|--------|------------------------------|-----------|
| CLI `repo-baseline-status --json` | `porcelain_count > 0` y clave `porcelain_paths` ausente | `oracle-red.log` |
| `collect_baseline` / fuente | bloque porcelain sin array de rutas | `oracle-red.log` |
| `cargo test -p sddia-qa --lib aut329_` | 0 tests / ausente | `oracle-red.log` |
| `aut255_json_has_no_absolute_host_paths` | lista de claves sin `porcelain_paths` | `oracle-red.log` |

Baseline hermético (Tekton, `execution.md`): evidencia `skill:git-manager` del porcelain; los untracked documentales de esta ejecución (`docs/features/f2-porcelain-paths/`, `docs/audits/AUT-329.md` si sigue) se registran tal cual, sin maquillar el árbol.

## 7. Criterios de aceptación (trazabilidad)

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-1 | Tests unitarios verifican `porcelain_paths: []` en árbol limpio | `aut329_clean_emits_empty_porcelain_paths` |
| AC-2 | Con cambios o untracked, cada entrada es ruta relativa exacta; payload con 0 rutas absolutas de host | `aut329_untracked_*` / `aut329_modified_*` / vacuna DA-2 |
| AC-3 | Conserva `porcelain_count`, `worktree_clean`, `stash_top`; truncado observable | `aut329_compat_*` / `aut329_truncation_*` |
| AC-4 | `cargo test -p sddia-qa` verde | `run-cargo-test -p sddia-qa` |
| AC-5 | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` | `verify-compiled-capsules --json` |

## 8. Fuera de alcance (**L-SCOPE** / **L-TRACKER**)

- Mutar Git/stash/disco desde `repo-baseline-status`.
- Reescribir consumidores F2 o el Guardrail de Densidad de Prompt.
- Alterar la semántica de `porcelain_count` / `worktree_clean` / `stash_top`.
- Renombrar o retirar campos AUT-255.
- Porcelain `-z` / formato v2.
- Recorrer directorios untracked para expandir ficheros internos.
- Semillas Kaizen bajo `docs/todos/` (Cumulo / `Kaizen_Alert_Required`).
- Reabrir el resto del contrato AUT-255.

## 9. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan **Diseño de Blueprint**. Patrón v1: solo `.md`. El runtime gestiona `_agent_handoff.md`.

## 10. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `docs/features/f2-porcelain-paths/clarify.md` |
| Objetivos | `docs/features/f2-porcelain-paths/objectives.md` |
| Semilla | `.SddIA/workspaces/refine-item/74848892-5cf9-474a-8ced-d7b77d6560ca/item.refined.md` |
| Tracker | **AUT-329** → `.SddIA/state/tracker-outbound/AUT-329.jsonl` |
| Custodia | `docs/features/aut-255-repo-baseline-status/` |
| Código | `SddIA/tools/sddia-qa/src/repo_baseline_status.rs` |
| Proceso | `SddIA/library/codexes/codex-software-engineering/process/feature.md` |
| Norma | `SddIA/library/norms/features-documentation-pattern.md` |
| Topología | `SddIA/core/cumulo.paths.json` (`paths.featurePath` = `docs/features`) |

## 11. Veredicto Dedalo

**ok / blueprint-ready** — requisitos estables; límite 64, parser porcelain v1, truncado siempre observable y JSON de fallo parseable quedan fijados; oráculos AC-1…AC-5 mecanizables para Tekton vía `plan.md`.

## Evidencia locked (sin erosión)

`SddIA/tools/sddia-qa/src/repo_baseline_status.rs` · `L78` · `L90` · `ef177fb4` · `SddIA/tools/sddia-qa/src/repo_baseline_status.rs:78-90` · `baseline_sha` · `collect_baseline` · `porcelain_count` · `porcelain_paths` · `porcelain_truncated` · `sddia-qa` · `stash_top` · `worktree_clean`

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Oráculo primero (`KZ-PRM-01`)
- Tracker Linear: sin fichero nuevo en `docs/todos/`
- Persistencia piloto solo vía MCP `sddia-workspace-server`
