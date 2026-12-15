---
feature_name: aut-266-verify-tools-index-prune
created: "2026-12-15"
process: bug-fix
phase: design
branch_name: fix/aut-266-verify-tools-index-prune
persist_ref: docs/fixes/aut-266-verify-tools-index-prune
tracker_ref: AUT-266
document_id: PBI-FIX-VERIFY-TOOLS-INDEX-PRUNE
execution_id: "55553109-cb4a-47aa-b365-341d2d35ad12"
priority: high
effort_est: S
value_class: HIGIENE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-257
---

# Spec — AUT-266: poda de walk en `audit_legacy_tools_dirs`

Entrada: `objectives.md` + semilla orquestador (baseline **70141 ms**). Esfuerzo **S / HIGIENE**. Se emite también `plan.md` (blueprint 3 olas) porque hay **fix productivo** + **vacunas TempDir** + **oráculo de duración** frente a baseline.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / rama / `execution_id` / poda + tests TempDir |
| Semilla orquestador | OK — stems a podar; baseline 70141 ms; oráculo `--lib` + CLI `--json` |
| Código vivo (`SddIA/tools/sddia-qa/src/verify_tools_index.rs`) | OK — `audit_legacy_tools_dirs` ~L138–174: walk recursivo **sin** skip |
| Tests existentes AUT-257 (`aut257_verify_tools_index_json_*`) | OK — TempDir + `collect_report`; ampliar con `aut266_*` |
| Corrida `verify-tools-index` / `--lib` en esta sesión Dedalo | **No materializada** — aduana MCP no expone `cargo`/`sddia-qa` aquí; T0/T2 obligatorias en Ejecución (Tekton) |

## Problema

`audit_legacy_tools_dirs` recorre **todo** el árbol del repo buscando directorios legacy `.SddIA/Tools` (simetría fractal). El walk actual entra en árboles pesados o irrelevantes:

- `target/`
- `.git/`
- `node_modules/`
- `.SddIA/workspaces/`

Impacto: `verify-tools-index` ~**70141 ms** en baseline medida; ruido I/O y latencia en gates/CI locales sin beneficio de detección.

## Reproducción (locked)

```text
# Wall-clock / JSON del binario (medir duration_ms externo o wrapper QA)
# Baseline semilla: 70141 ms
verify-tools-index --json
# o vía crate:
cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa --lib
```

T0: capturar duración pre-fix + salida JSON → `{persist_ref}/oracle-red.log` (o nota de baseline) **antes** de editar el walk.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Función | `audit_legacy_tools_dirs` → closure `walk` (~L139–172) |
| Detección legacy | Si `file_name == ".SddIA"`, lee hijos y flaggea `Tools` (`LEGACY_LOCAL_DIRNAME`) como `fractal_legacy` |
| Recursión | Tras el chequeo `.SddIA`, **siempre** `walk(&path, …)` sin filtrar stems |
| Coste | `target`, `.git`, `node_modules` y workspaces de agentes dominan el fan-out |

```text
walk(repo)
  → entra target / .git / node_modules / .SddIA/workspaces
  → I/O masivo
  → duración ~70s (baseline 70141 ms)
```

## Directrices (D1–D7)

| ID | Decisión |
|----|----------|
| **D1** | Podar **solo** durante la recursión: no entrar en dirs cuyo basename sea `target`, `.git` o `node_modules`. |
| **D2** | Podar `.SddIA/workspaces`: si basename del hijo es `workspaces` **y** basename del padre es `.SddIA`, no recursar. Seguir entrando en `.SddIA` para detectar `Tools` y otros hijos legítimos. |
| **D3** | **No** perder detección de `.SddIA/Tools` en raíces válidas (repo root `.SddIA`, o `.SddIA` anidados fuera de rutas podadas). |
| **D4** | Helper puro `#[cfg(test)]`-friendly (p. ej. `fn should_prune_walk_dir(path: &Path) -> bool`) testeable sin FS real de store. |
| **D5** | Tests unitarios **solo** en `TempDir` (`tempfile`); **0** literales de store/ruta real del piloto en `#[cfg(test)]` (gate-eda-unit-no-real-backend). |
| **D6** | No cambiar semántica de `audit_scope` / catálogo / AUT-257 JSON shape salvo campos opcionales de telemetría si Tekton los necesita; el oráculo de duración puede ser wall-clock externo. |
| **D7** | KM: Tekton/Argos **no** escriben `docs/todos/`; semillas Kaizen solo Cumulo / `Kaizen_Alert_Required`. Git solo `skill:git-manager`. |

## Solución

### L1 — Predicado de poda + walk

```text
should_prune_walk_dir(path):
  name = file_name(path)
  if name in {"target", ".git", "node_modules"} → true
  if name == "workspaces" && parent_name == ".SddIA" → true
  else false

walk(dir):
  for child in read_dir(dir):
    if !child.is_dir() → continue
    if child.name == ".SddIA" → audit Tools sibling (igual que hoy)
    if should_prune_walk_dir(child) → continue   // no recursar
    walk(child)
```

- Mantener `push_finding` / mensajes de texto retrocompatibles.
- Preferir constante de stems (`PRUNE_DIR_STEMS`) + regla especial workspaces para evitar magic strings sueltos.

### L2 — Vacunas TempDir (`aut266_*`)

| Test | Layout TempDir | Expectativa |
|------|----------------|-------------|
| `aut266_prunes_target_git_node_modules` | Bajo repo: `target/.../.SddIA/Tools`, `.git/.../.SddIA/Tools`, `node_modules/.../.SddIA/Tools` + basura profunda | `collect_report` **sin** finding `fractal_legacy` por esas rutas (poda = no visitadas) |
| `aut266_prunes_sddia_workspaces` | `.SddIA/workspaces/.../.SddIA/Tools` (o Tools anidado bajo workspaces) | sin finding por esa ruta |
| `aut266_detects_legacy_tools_intact` | `.SddIA/Tools` en raíz del TempDir (y opcionalmente otro `.SddIA/Tools` bajo subdir no podado, p. ej. `apps/foo/.SddIA/Tools`) | findings `legacy`/`fractal_legacy` presentes; tokens relativos sin path absoluto host |
| Budget nombre | Reutilizar `assert_filename_budget` ≤128 B en fixtures | DA-2 / higiene nombres |

Conservar tests AUT-257 verdes.

### L3 — Verificación (Tekton / Argos)

| Paso | Comando | Expectativa |
|------|---------|-------------|
| T0 | `verify-tools-index --json` (+ timing) | documentar baseline ≥ semilla o re-medir; `oracle-red.log` |
| Post L1/L2 | `cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa --lib` | verde; filtros `verify_tools_index::` |
| T2 | `verify-tools-index --json` | `duration_ms` (wall-clock) **&lt; 70141**; `findings_count` sin regresiones nuevas atribuibles; preferible `success` estable vs baseline |

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | Walk no entra en `target`, `.git`, `node_modules`. | tests TempDir + review |
| **AC-2** | Walk no entra en `.SddIA/workspaces`. | test TempDir |
| **AC-3** | Detección de `.SddIA/Tools` legítima intacta (raíz y/o subárbol no podado). | test TempDir + review |
| **AC-4** | 0 literales de store/ruta real del piloto en `#[cfg(test)]` del módulo. | review / gate-eda-unit-no-real-backend |
| **AC-5** | `cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa --lib` verde. | oráculo semilla |
| **AC-6** | Tras fix, `verify-tools-index --json` con `duration_ms` &lt; **70141** y 0 regresiones de findings atribuibles. | CLI + timing vs baseline |
| **AC-7** | Sin `#[ignore]`; sin ampliar alcance a otros gates/crates. | diff |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/tools/sddia-qa/src/verify_tools_index.rs` | `should_prune_walk_dir` + skip en `walk`; tests `aut266_*` |
| `docs/fixes/aut-266-verify-tools-index-prune/` | `oracle-red.log` (T0); `implementation.md` / `execution.md` / `validacion.md` en fases posteriores |

## Fuera de alcance

- Reescritura de `audit_scope`, parser de índice, o `gate_capsule_kind`.
- Podar stems adicionales no listados en semilla (p. ej. `dist`, `.venv`) salvo laudo explícito en `implementation.md` si T0 demuestra otro hot-path dominante **sin** romper AC-3.
- Forja genómica / normas / `docs/todos/` desde Tekton/Argos.
- Editar `_agent_handoff.md` (runtime).

## Riesgos / no-regresión

- Un `Tools` legacy **dentro** de `target`/`.git`/`node_modules`/workspaces dejaría de reportarse — aceptable: no es superficie legítima de tools SddIA.
- Basename `workspaces` fuera de `.SddIA` **no** se poda (solo padre `.SddIA`).
- Symlinks a árboles pesados: fuera de alcance salvo que T0 demuestre fuga; no seguir symlinks de forma especial en S.
- AUT-257: shape JSON (`success`, conteos, `findings`) debe seguir siendo consumible; no introducir paths absolutos host (DA-2).

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-257 | JSON `--json` / findings relativos; tests base a conservar |
| `tempfile` | ya usado en tests del módulo |
| gate-eda-unit-no-real-backend | 0 literales store real en tests |

## Remisiones

| Ítem | Destino |
|------|---------|
| Walk legacy | `verify_tools_index.rs` `audit_legacy_tools_dirs` ~L138–174 |
| Const legacy | `LEGACY_LOCAL_DIRNAME = "Tools"` |
| Oráculo unitario | `cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa --lib` |
| Oráculo duración | `verify-tools-index --json` vs baseline **70141 ms** |

## Artefactos de diseño

Emitidos en esta fase: `spec.md` (este), `plan.md`.
