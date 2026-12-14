---

feature_name: aut-234-kaizen-cursor-runtime-popen-stream
created: "2026-12-14"
updated: "2026-12-14"
process: feature
purpose: Blueprint mecanizable — Popen sin deadlock, margen timeout Rust↔Python y agent_stream.ndjson (AUT-234)
base: main
scope: prótesis kalma2-agent-runtime-cursor Popen/stream/timeout/NDJSON; invariante margen agent_runtime.rs; tests Python + lib agent_runtime bajo Cerbero
branch_name: feat/aut-234-kaizen-cursor-runtime-popen-stream
persist_ref: docs/features/aut-234-kaizen-cursor-runtime-popen-stream
tracker_ref: AUT-234
document_id: PBI-KAIZEN-CURSOR-RUNTIME-POPEN-STREAM
depends_on:
  - AUT-169
related:
  - AUT-169
  - KALMA2-AUD-4b9de6
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
execution_id: "aut234-lib-integration"
---
# Especificación técnica — aut-234-kaizen-cursor-runtime-popen-stream (`AUT-234`)

Laudos bloqueados: `L-DEADLOCK`..`L-SCOPE-OUT` (`clarify.md` / `objectives.md`). Esta spec fija nombres, paths, firmas y oráculos; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| Deadlock clásico en infer | `stream_infer_tokens` (~L1736–1759): `Popen(stdout=PIPE, stderr=PIPE)`, drena solo `stdout`, `stderr.read()` **tras** `wait` |
| Timeout sin cobertura de stream | Mismo bloque: `SDDIA_LLM_CLI_TIMEOUT_SECS` (default `120`) solo en `proc.wait(timeout=…)` post-iteración de stdout |
| AGENT_PHASE ya con pared | `run_cli` usa `subprocess.run(..., timeout=resolve_timeout_secs(...))` → `communicate` implícito (ambos pipes) |
| Margen Rust↔Python | Rust `DEFAULT_TIMEOUT_SECS=660`; Python `resolve_timeout_secs` default env/`600`; suelo Ejecución `2400` en ambos (`MIN_EXECUTION_TIMEOUT_SECS`) |
| stream-json + parse NDJSON | `_ensure_structured_output_flags`; `parse_cli_structured_stdout` (AUT-169) |
| Sin artefacto durable de stream | No existe writer de `agent_stream.ndjson`; `write_workspace_transcript` solo escribe `transcript.md` si **no** hay `persist_ref` |
| Tests existentes | `SddIA/scripts/tools/test_kalma2_runtime_timeout.py`; `agent_runtime.rs` `mod tests` (timeout kill, floor 2400, prop env) |
| Related | AUT-169 usage; KALMA2-AUD-4b9de6 timeout terminal ≠ soft |

## 1. Anti-deadlock (`AC-DEADLOCK` / `L-DEADLOCK` / `L-SCOPE-PY`)

### 1.1 Alcance obligatorio

| Touchpoint | Acción |
|------------|--------|
| `stream_infer_tokens` | **Obligatorio** — reemplazar drenaje asimétrico |
| Otros `Popen`/`run` con ambos `PIPE` | Inventario Dedalo: `run_cli`, `_invoke_git_manager_status`, `_invoke_formal_integrity`, `smoke_cursor_mcp_list` usan `subprocess.run`+timeout → **fuera** salvo regresión demostrada |

### 1.2 Helper canónico

```python
def drain_popen_with_wall(
    proc: subprocess.Popen[str],
    *,
    wall_secs: float,
    on_stdout_line: Callable[[str], None] | None = None,
) -> tuple[str, str, str]:
    """Drena stdout+stderr concurrente bajo un único deadline de pared.
    Retorna (stdout_text, stderr_text, outcome) con outcome ∈
    {"ok","timeout","wait_error"}. Al timeout: kill(+grace) del hijo."""
```

Reglas cerradas:

1. Arrancar **dos** lectores (hilos daemon o `selectors`/`communicate` con troceo) **antes** de bloquear en join/wait.
2. Deadline = `time.monotonic() + wall_secs` desde el spawn (no solo post-stream).
3. Al expirar: `proc.kill()` (o grupo si ya se usa `start_new_session`); join lectores con presupuesto residual corto; **no** dejar zombie.
4. `on_stdout_line` opcional: callback por línea (SSE infer / append NDJSON).
5. Prohibido el patrón actual: leer un solo pipe y diferir el otro al post-`wait`.

### 1.3 Cableado `stream_infer_tokens`

1. `Popen(..., text=True, stdout=PIPE, stderr=PIPE, stdin=PIPE)` como hoy.
2. Escribir+cerrar stdin (BrokenPipe → ignore).
3. `wall = float(os.environ.get("SDDIA_LLM_CLI_TIMEOUT_SECS", "120") or "120")`.
4. Invocar `drain_popen_with_wall`; si `outcome=="timeout"` → emitir `[infer timeout]` + señal terminal (no soft).
5. Conservar semántica de chunks/returncode/`REQUIRE_INFER` existente; stderr saturado **no** puede colgar al padre.

## 2. Timeout de pared + margen (`AC-WALL` / `AC-MARGIN` / `L-TIMEOUT-WALL` / `L-MARGIN`)

### 2.1 Pared en infer (`AC-WALL`)

| Antes | Después |
|-------|---------|
| Timeout solo en `wait` tras agotar stdout | Un deadline cubre lectura de pipes + reap |
| Stream infinito no dispara timeout | Al deadline → kill + timeout terminal |

Clasificación: timeout **terminal** (fuera de allowlist soft; coherente KALMA2-AUD-4b9de6). No reclasificar a soft-config / DNS transient.

`run_cli` (AGENT_PHASE) ya tiene pared vía `subprocess.run(timeout=…)`; **no** reescribir salvo bug demostrado. Si Tekton unifica, puede reutilizar `drain_popen_with_wall` solo si el contrato `run_cli` permanece bit-a-bit (stdout/stderr parciales en timeout).

### 2.2 Invariante de margen orquestador↔prótesis (`AC-MARGIN`)

| Capa | Default no-ejecución | Suelo Ejecución |
|------|----------------------|-----------------|
| Rust `agent_runtime` | `DEFAULT_TIMEOUT_SECS = 660` | `MIN_EXECUTION_TIMEOUT_SECS = 2400` |
| Python prótesis `resolve_timeout_secs` | env / `600` | `MIN_EXECUTION_TIMEOUT_SECS = 2400` |
| Margen defaults | **≥ 60 s** (`660 − 600`) | alineado (ambos 2400) |

**Prohibido:**

- Bajar default Rust a ≤ default Python.
- Subir default Python por encima del padre sin subir Rust manteniendo margen ≥ 60 s en no-ejecución.
- Romper suelo 2400 en fases `ejecuc*`.

Constantes de test (nombres sugeridos):

```rust
// agent_runtime.rs tests
const EXPECTED_PY_DEFAULT_TIMEOUT_SECS: u64 = 600;
const MIN_PARENT_MARGIN_SECS: u64 = 60;
// assert DEFAULT_TIMEOUT_SECS >= EXPECTED_PY_DEFAULT_TIMEOUT_SECS + MIN_PARENT_MARGIN_SECS
// assert MIN_EXECUTION_TIMEOUT_SECS == 2400
```

```python
# test_kalma2_runtime_timeout.py
RUST_DEFAULT = 660
PY_DEFAULT = 600
assert RUST_DEFAULT - PY_DEFAULT >= 60
assert resolve_timeout_secs("Verificación") == 600  # sin env
assert resolve_timeout_secs("Ejecución") == 2400
```

Env overrides: el invariante de **defaults** se prueba unitariamente; con env custom, documentar que el operador debe preservar `Rust > Python` (fail-soft log opcional; no bloquear lab).

## 3. `agent_stream.ndjson` (`AC-NDJSON` / `L-STREAM-FILE` / `L-COMPAT-169`)

### 3.1 Path canónico (homologación Dedalo)

Resolución en orden estricto:

1. Si `doc.workspace_path` (o `inputs.workspace_path`) no vacío →  
   **`{workspace_path}/agent_stream.ndjson`**
2. Else si `resolve_persist_ref(doc)` no vacío →  
   **`{persist_dir(repo, persist_ref)}/agent_stream.ndjson`**
3. Else → no escribir (fail-soft; log una línea).

Nombre de fichero fijo: `agent_stream.ndjson`.  
**Prohibido** append a `_agent_handoff.md`. **Prohibido** alterar peaje/`data.usage` AUT-169.

### 3.2 Helper

```python
def resolve_agent_stream_path(doc: dict[str, Any], repo: Path) -> Path | None: ...

def append_agent_stream_lines(path: Path, lines: Iterable[str]) -> None:
    """Append líneas NDJSON crudas. Fail-soft: OSError → log; no raise."""
```

Contenido: líneas crudas del stream (`stream-json` / stdout estructurado), una JSON por línea cuando la línea parsea; líneas no-JSON pueden omitirse o copiarse tal cual **solo** si ya vienen del CLI (preferir: escribir solo líneas que `json.loads` acepta, para AC-NDJSON «parseables»).

### 3.3 Puntos de escritura

| Flujo | Cuándo |
|-------|--------|
| `run_agent_phase` post-`run_cli` / post-SDK con stdout | Tras obtener `out`, si path resuelve: filtrar líneas JSON → `append_agent_stream_lines` (también en ramas failed/timeout si hubo captura parcial) |
| `stream_infer_tokens` | Por cada línea stdout drenada (callback), append fail-soft si hay path (CHAT_STREAM: construir `doc` mínimo con `workspace_path` si el caller lo aporta; si no hay path → skip) |

Parseo canónico de texto+usage permanece en `parse_cli_structured_stdout` / peaje AUT-169. El fichero es evidencia/debug, no fuente del peaje.

## 4. Touchpoints Tekton (mínimo)

| # | Artefacto | Mutación |
|---|-----------|----------|
| T1 | `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | `drain_popen_with_wall`; rewire `stream_infer_tokens`; `resolve_agent_stream_path` + `append_agent_stream_lines`; cablear en `run_agent_phase` |
| T2 | `SddIA/scripts/tools/test_kalma2_runtime_timeout.py` (u homólogo) | Tests AC-DEADLOCK / AC-WALL / AC-NDJSON / AC-MARGIN (lado Python) |
| T3 | `SddIA/engine/execute-process/src/engine/agent_runtime.rs` | Test(s) margen defaults + no-regresión floor 2400 / timeout kill; **sin** bajar `DEFAULT_TIMEOUT_SECS` |
| T4 | Cascada documental | `implementation.md` / `execution.md` / `validacion.md` en fase Ejecución–Verificación |

**Prohibido:** rediseño `cursor_sdk`; mutar captura usage AUT-169; semillas `docs/todos/`; bypass Cerbero; editar `_agent_handoff.md` a mano en este blueprint.

## 5. Tests deterministas

| ID | Suite | Caso |
|----|-------|------|
| PY-D1 | Python | Hijo mock: stdout lento + stderr abundante (≫ pipe buffer) → padre termina &lt; presupuesto; sin hang |
| PY-W1 | Python | Hijo que nunca cierra stdout → `outcome=timeout` + kill; error no soft |
| PY-N1 | Python | Fixture stdout stream-json multi-línea → existe `agent_stream.ndjson` con ≥1 `json.loads` OK |
| PY-M1 | Python | Defaults: Rust documentado 660 − Py 600 ≥ 60; Ejecución 2400 |
| RS-M1 | Rust lib | `DEFAULT_TIMEOUT_SECS >= 600 + 60`; `MIN_EXECUTION_TIMEOUT_SECS == 2400` |
| RS-T1 | Rust lib | Regresión `timeout_kills_hanging_command` + floor/prop existentes |
| PY-NR | Python | Soft-config / blocked verdict / usage parse fixtures existentes verdes |

## 6. Oráculos mecánicos (rojo → verde)

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-DEADLOCK | stderr abundante no cuelga | PY-D1 verde |
| AC-WALL | stream colgado → timeout+kill | PY-W1 verde |
| AC-MARGIN | Rust &gt; Python (≥60 s defaults; suelo 2400) | PY-M1 + RS-M1 |
| AC-NDJSON | `agent_stream.ndjson` con JSON parseable | PY-N1 + artefacto en lab |
| AC-RS-LIB | `cargo test -p execute-process --lib agent_runtime` | Corrida **bajo Cerbero** / `run_check` whitelist; sin inventar APTO |
| AC-PY | Suite timeout/deadlock/stream | `python3 …/test_kalma2_runtime_timeout.py` (o filtro) verde |
| AC-NONREG | AUT-169 / blocked / soft / git-manager path | Suites existentes sin regresión |

**Ola 0 (KZ-PRM-01):** capturar rojo documentado **antes** de mutar productivo:

1. Ausencia de `drain_popen_with_wall` / patrón post-`wait` stderr aún presente.
2. Test PY-W1/PY-D1 aún no existen o fallarían contra código actual.
3. Ausencia de writer `agent_stream.ndjson`.
4. Baseline opcional: `cargo test -p execute-process --lib agent_runtime` (solo si Cerbero/`run_check` lo permite; si no → reportar NO_APTO de evidencia, no fabricar).

Artefacto sugerido: `docs/features/aut-234-kaizen-cursor-runtime-popen-stream/oracle-red.log` (Tekton Ola 0).

## 7. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan **Diseño de Blueprint**. Sin `*.json` paralelos de fase bajo `persist_ref`. El runtime gestiona `_agent_handoff.md` — no editarlo en esta fase.

## 8. Fuera de alcance (reafirmado)

- Reabrir captura/propagación `llm_usage` (AUT-169) salvo no-regresión.
- Cambiar taxonomía soft-config / DNS transient / veredicto barrier.
- Rediseño SDK Cursor / chat SQLite más allá del drenaje seguro en `stream_infer_tokens`.
- Semillas KM en `docs/todos/` (solo `agent:cumulo` / `Kaizen_Alert_Required`).
- Bypass Cerbero o evidencia git raw destructiva.
- Inventar APTO de tests sin corrida autorizada (`L-TRUTH` / `L-CERBERO`).
