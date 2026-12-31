---
feature_name: aut-364
created: "2026-12-31"
process: bug-fix
phase: design
branch_name: fix/aut-364
persist_ref: docs/fixes/aut-364
pbi_ref: AUT-364
execution_id: "89589e2a-25d2-413e-b53c-5f64a42aa89e"
agent: dedalo
spec_ref: docs/fixes/aut-364/spec.md
status: design-ready
---

# Plan — AUT-364 (blueprint Tekton)

Contrato: `spec.md` (D1–D8, AC-1…AC-6). Orden estricto; cada paso con evidencia real o declaración explícita de bloqueo.

## P0 — Baseline (sin mutar)

1. `git_status` vía `skill:git-manager` → esperado: solo `docs/fixes/aut-364/`.
2. `skill:shell-executor`:
   - `python3 SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py`
   - `python3 SddIA/scripts/tools/test_kalma2_runtime_aut361.py`
   - `python3 SddIA/scripts/tools/test_kalma2_runtime_timeout.py`
3. `sddia-qa run-cargo-test --json` en `-p sddia-aduana --lib aut346`, `-p execute-process --lib aut346`, `-p sddia-telemetry-rollup --lib llm_coverage`.
4. `sddia-qa verify-compiled-capsules --json`.

## P1 — Ola 0: vacunas en rojo

1. Crear `SddIA/scripts/tools/test_kalma2_runtime_aut364.py` (carga del módulo igual que `test_kalma2_runtime_llm_usage.py`: `importlib.util.spec_from_file_location`).
2. Fixture NDJSON con forma real (copiada de `agent_stream.ndjson` vivo, sin texto largo):

```text
{"type":"system","subtype":"init","apiKeySource":"env","session_id":"s","model":"Composer 2.5","permissionMode":"default"}
{"type":"assistant","message":{"content":"Veredicto: ok"}}
{"type":"result","subtype":"success","is_error":false,"result":"Veredicto: ok","session_id":"s","usage":{"inputTokens":42,"outputTokens":12074,"cacheReadTokens":785561,"cacheWriteTokens":55111}}
```

3. Implementar las 6 vacunas de `spec.md` §L2. Para `aut364_run_agent_phase_emits_sealed_pair_from_init`: `mock.patch.object` sobre `run_cli`, `append_handoff`, `write_workspace_transcript`, `resolve_agent_stream_path` (→ `None`), `resolve_cli` (→ `["cursor-agent","--print"]`), y `emit` con side effect que guarda `data` y lanza `SystemExit`; ajustar el set mínimo de mocks a lo que `run_agent_phase` toque realmente sin cambiar el oráculo. Doc mínimo con `backend` CLI, sin `SDDIA_AGENT_RUNTIME_MOCK`, `resolved_model: "claude-opus-5-5"`, `repo_root` en tmpdir.
4. Ejecutar y volcar salida real a `docs/fixes/aut-364/oracle-red.log` (vía MCP `fs_write`). Esperado rojo: AC-1 (`model` ausente). Las vacunas de AC-2/AC-3 que ya pasen se anotan como «verde de guarda».

## P2 — Fix (D1–D3)

En `parse_cli_structured_stdout` (`kalma2-agent-runtime-cursor.py` L229-298):

```python
init_model: str | None = None
for rec in records:
    typ = str(rec.get("type") or "").strip().lower()
    if typ == "system" and str(rec.get("subtype") or "").strip().lower() == "init":
        m = rec.get("model")
        if isinstance(m, str) and m.strip():
            init_model = m.strip()
    # … resto del bucle sin cambios …

# tras copiar model/provider del terminal:
if "model" not in result and init_model is not None:
    result["model"] = init_model
```

Actualizar docstring. No tocar `seal_verified_llm_attrs` ni `run_agent_phase` salvo que una vacuna lo exija (D4).

## P3 — Verde y regresión

1. Repetir P0.2–P0.4 + `python3 SddIA/scripts/tools/test_kalma2_runtime_aut364.py` → todo verde.
2. Volcar a `docs/fixes/aut-364/oracle-green.log`.
3. `git_status` → solo `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py`, `SddIA/scripts/tools/test_kalma2_runtime_aut364.py`, `docs/fixes/aut-364/`.
4. Materializar `implementation.md` y `execution.md` en `docs/fixes/aut-364/` vía MCP.

## P4 — Handoff a Argos

- AC-1…AC-5 con logs.
- AC-6: leer `phase_reports.json` de esta ejecución tras la fase de verificación; reportar `data.usage.model` observado o «no aplicable» si el runtime no fue `cursor-agent` CLI.

## Bloqueos posibles (declarar, no esquivar)

- `python3` denegado también en `skill:shell-executor` → `blocked` con evidencia; no marcar tests como pasados.
- `run_agent_phase` no aislable con mocks razonables → mantener las 5 vacunas unitarias y declarar AC-1 e2e como parcial en `execution.md`.
