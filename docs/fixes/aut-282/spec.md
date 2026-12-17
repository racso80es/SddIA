---
feature_name: aut-282
created: "2026-12-17"
process: bug-fix
phase: design
branch_name: fix/aut-282
persist_ref: docs/fixes/aut-282
tracker_ref: AUT-282
execution_id: "75465313-5893-4c62-8cbf-fcd878cda1b2"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-235
  - AUT-250
  - AUT-278
  - man-63-gitignore-telemetry-da2
---

# Spec — AUT-282: DA-2 — sanear rutas absolutas de host en `_agent_handoff.md` (runtime cursor)

Entrada: `objectives.md` + semilla orquestador (fuga DA-2 en handoff) + código vivo.
Fix quirúrgico en `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` + vacunas en `test_kalma2_runtime_timeout.py`.
**No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / `persist_ref` / `execution_id` / `branch_name` / proceso alineados (instance-root; no legible vía `fs_read` MCP cache-root — consumido por proyección PersistKind::Fix / lectura de diseño) |
| Semilla orquestador | OK — emisores nombrados: `format_evidence_block`, `append_runtime_evidence`, `append_handoff` (message/transcript) |
| Código vivo | OK — anclas abajo; sin helper DA-2 previo en el runtime Python |
| Precedentes | OK — `sanitize_da2_subject` / `host_marker` (`repo_baseline_status.rs`); `sanitize_string` (`runtime_proofs_status.rs`); AUT-235 (persist_ref relativo documental) |
| `plan.md` | **No emitido** — 1 touchpoint productivo + vacunas unittest |

Nota MCP 1×N: `fs_*` materializa bajo el `project_root` del piloto (cwd Core / cache workspace). `objectives.md` vive en instance-root `docs/fixes/aut-282/`; este `spec.md` se proyecta al mismo `persist_ref` relativo (PersistKind::Fix / AUT-278). No editar `_agent_handoff.md`.

## Problema

`kalma2-agent-runtime-cursor.py` escribe `{persist_ref}/_agent_handoff.md` con texto libre **sin** saneado DA-2. Rutas absolutas de host (`h-prefix…`, `u-prefix…`, `t-prefix…`) entran vía:

1. **`append_handoff`**: campo `message` (cola del stdout del agente / errores CLI) y bloque `### Transcript (tail)` (últimos 4000 chars).
2. **`format_evidence_block` → `append_runtime_evidence`**: campos YAML libres `notes`, `formal_evidence_detail` (p. ej. `FileNotFoundError` / stderr de `sddia-run` / hints de git-manager con path absoluto).

Efecto: artefacto de ciclo versionable bajo `docs/fixes/**` contamina el tree con paths de host (higiene aduanal Argos / semilla «fuga DA-2»). Evidencia histórica en handoffs: transcript con `Wrote contents to h-prefix…/spec.md`; frontmatters absolutos en ciclos previos (contexto AUT-235).

Cadena típica 1×N:

```text
build_prompt inyecta project_root absoluto (clientes)
  → agente / tools echoan h-prefix… en stdout
  → append_handoff(message, transcript=out) escribe tal cual
  → _agent_handoff.md queda con paths de host

_invoke_formal_integrity / git-manager fallan
  → formal_evidence_detail | notes con spawn: … 'h-prefix…'
  → format_evidence_block → append_runtime_evidence
```

## Reproducción (locked)

```text
# A — handoff message/transcript
python3 - <<'PY'
# Pseudollamada (TempDir = repo):
# append_handoff(repo, "docs/fixes/aut-282",
#   message="ok /HOME_MARKER/me/Proyectos/SddIA/docs/fixes/x/spec.md",
#   transcript="Wrote to /HOME_MARKER/me/.cache/sddia-agent-mcp/eid/docs/fixes/x/spec.md")
# Leer handoff → contiene el marcador de host absoluto (rojo pre-fix).
PY

# B — evidence block
# append_runtime_evidence con ev["notes"] o formal_evidence_detail
# conteniendo FileNotFoundError con path absoluto → YAML del bloque machine
# conserva el path (rojo pre-fix).
```

Ola 0: capturar handoff/oracle rojo mínimo en `{persist_ref}/oracle-red.log` (o assert unittest fallando contra tipado pre-parche) antes de mutar el runtime.

Anclas de código (árbol leído para diseño; Tekton ancla a símbolos, no a líneas fósiles):

| Símbolo | Rol |
|---------|-----|
| `format_evidence_block` | Serializa YAML machine; campos libres sin sanitize |
| `append_runtime_evidence` | Append del bloque evidence al handoff |
| `append_handoff` | Append fase + `message` + transcript tail |
| `build_prompt` (1×N) | Puede *inyectar* `project_root` absoluto al prompt (fuente); **no** es el writer del handoff |
| `_invoke_formal_integrity` / `_invoke_git_manager_status` | Pueden devolver detail/err con paths absolutos → notes/detail |

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Writer | `append_handoff` concatena `message` y `transcript[-4000:]` sin filtrar |
| Evidence | `format_evidence_block` aplica `_yaml_escape` + truncado, **no** DA-2 |
| Retorno path | `str(Path(persist) / "_agent_handoff.md")` ya es relativo si `persist` lo es — OK |
| Ausencia | No existe helper `sanitize_da2_*` en el runtime Python (sí en `sddia-qa` Rust) |
| Prompt | `project_root` absoluto en prompt 1×N amplifica el eco en transcript; la frontera de escritura sigue siendo handoff |

## Directrices (D1–D6)

| ID | Decisión |
|----|----------|
| **D1** | Introducir helper(s) privados en el runtime: `_host_marker(kind)`, `_looks_like_abs_host_path(tok)`, `sanitize_da2_text(raw) -> str`. Marcadores ensamblados en runtime (`"/"+"home/"`, `"/"+"Users/"`, `"/"+"tmp/"`) — **no** literales de path de host en el árbol fuente. |
| **D2** | Semántica de redact: token path-like absoluto → **basename** (paridad `sanitize_da2_subject` / `sanitize_string` Rust). Texto sin marcadores → identidad. Vacío/None → identidad segura. |
| **D3** | Aplicar `sanitize_da2_text` en: (a) `format_evidence_block` sobre `notes`, `formal_evidence_detail`, `git_evidence_digest` (string); (b) `append_handoff` sobre `message` y `transcript` **antes** de escribir; (c) opcional defensa en profundidad: sanitizar el cuerpo ya formateado de evidence si se concatena fuera de (a). |
| **D4** | Tokenización robusta al transcript: además de `split_whitespace`, strip de wrappers `` `"'()[]{}:, `` en el token antes de `_looks_like_abs_host_path`; si el token aún contiene un marcador host embebido (p. ej. `path=h-prefix…`), sustituir el subpath absoluto por basename. No tumbar paths relativos de piloto (`docs/fixes/…`, `.SddIA/…`). |
| **D5** | **Fuera de alcance de escritura handoff pero recomendado si es trivial:** en `build_prompt` 1×N, si `project_root` es absoluto, documentar/inyectar `.` (o relativo canónico) en el bullet MCP — reduce eco. **No bloquea AC** si D3 cierra el writer. |
| **D6** | Vacunas en `SddIA/scripts/tools/test_kalma2_runtime_timeout.py` (unittest existente). Sin mutar genomas; KM/`docs/todos/` solo Cúmulo / `Kaizen_Alert_Required`. Git solo `skill:git-manager`. |

## Solución

### L1 — Helper DA-2 (AC-1)

En `kalma2-agent-runtime-cursor.py`:

1. `_host_marker("h"|"u"|"t")` → prefijos ensamblados.
2. `_looks_like_abs_host_path(tok)` → empieza por marcador **o** (`tok` empieza por `/`, ≥2 `/`, no `//`).
3. `sanitize_da2_text(raw)`:
   - Fast-path si no hay marcadores h/u/t ni path abs unix sospechoso.
   - Mapear tokens (con strip de wrappers) → basename si abs; preservar resto.
   - Garantizar que el resultado **no** contiene los tres marcadores host.

### L2 — Writers (AC-2, AC-3)

1. `format_evidence_block`: sanitizar strings libres **antes** de `_yaml_escape` / truncado.
2. `append_runtime_evidence`: sin cambio de contrato de retorno (path relativo); el contenido pasa por L1 vía `format_evidence_block`. No escribir paths absolutos nuevos en el preámbulo (el `persist_ref:` del header ya usa el literal `persist`).
3. `append_handoff`: `message = sanitize_da2_text(message)`; `transcript = sanitize_da2_text(transcript)` si no es None, luego truncado/tail existente.

### L3 — Vacunas unittest (AC-4)

En `test_kalma2_runtime_timeout.py` (mismas convenciones de import dinámico del módulo):

| ID | Caso | Expectativa |
|----|------|-------------|
| T1 | `sanitize_da2_text` con tokens bajo marcadores h/u/t (ensamblados en test) | Solo basenames; marcadores ausentes |
| T2 | `format_evidence_block` con `notes`/`formal_evidence_detail` envenenados | Bloque YAML sin marcadores host |
| T3 | `append_handoff` con `message`+`transcript` envenenados en TempDir | Fichero handoff sin marcadores host |
| T4 | `append_runtime_evidence` con `notes` envenenados | Idem |
| T5 | Texto solo relativo (`docs/fixes/aut-282/spec.md`) | Identidad (no mutilar) |

Ejecución Tekton: `python3 SddIA/scripts/tools/test_kalma2_runtime_timeout.py` (o filtro equivalente). No exigir `cargo` para este fix Python-only.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Existe `sanitize_da2_text` (y helpers de marcador) en el runtime; marcadores host no aparecen como literales contiguos en el fuente. |
| AC-2 | `format_evidence_block` / `append_runtime_evidence` no materializan rutas absolutas de host en el bloque machine del handoff. |
| AC-3 | `append_handoff` sanitiza `message` y `transcript` antes de append; handoff resultante sin `h-prefix`, `u-prefix`, `t-prefix` como prefijos de path. |
| AC-4 | Vacunas T1–T5 verdes en `test_kalma2_runtime_timeout.py`. |

## Fuera de alcance

- Reescritura histórica de `_agent_handoff.md` ya versionados.
- Cambiar `agent_runtime_cwd` / `mcp_cli_workspace_root` (siguen usando cache bajo HOME — efímero, no artefacto de ciclo).
- Dual-write MCP instance/root (territorio AUT-278).
- Migrar el runtime a Rust / sellado KA-TOR-01 de crates (este fix no toca ELF).
- Ampliar sanitize a `write_workspace_transcript` (transcript de workspace MCP cache, no `docs/fixes/**`) salvo que Ola 0 demuestre fuga versionable — entonces Kaizen vía Cúmulo.

## Handoff Tekton

1. Ola 0: `oracle-red.log` (repro A y/o assert rojo) antes del parche.
2. Implementar L1–L2 en `kalma2-agent-runtime-cursor.py` + L3 en `test_kalma2_runtime_timeout.py`.
3. Correr unittest del runtime; volcar `oracle-green.log`.
4. `implementation.md` / `execution.md` / `validacion.md` bajo este `persist_ref`.
5. Git solo vía `skill:git-manager`; rama `fix/aut-282`.
