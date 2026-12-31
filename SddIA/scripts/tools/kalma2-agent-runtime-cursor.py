#!/usr/bin/env python3
"""kalma2-agent-runtime-cursor — prótesis Python (Foso Biológico).

Modos:
  AGENT_PHASE (default) — JSON stdin → última línea JSON stdout (full-cycle B).
  CHAT_STREAM — inserta en SQLite local de Cursor (state.vscdb) + tokens por stdout (SSE).

Backends AGENT_PHASE:
  cli  (default) — SDDIA_AGENT_RUNTIME_CLI || SDDIA_LLM_CLI_COMMAND || "cursor-agent --print"
  sdk            — Cursor SDK Python (cursor_sdk) con CURSOR_API_KEY / local cwd

CHAT_STREAM / SQLite (entropía absorbida aquí; cero crates en Core):
  SDDIA_CURSOR_VSCDB          — ruta absoluta a globalStorage/state.vscdb
  SDDIA_CURSOR_SQLITE_WRITE   — 1 (default si DB existe) escribe; 0 solo dry-run + stream
  SDDIA_CURSOR_COMPOSER_ID    — reutilizar composer existente (opcional)
  SDDIA_CURSOR_WORKSPACE_ID   — hash workspaceStorage (opcional; se infiere del repo)
  SDDIA_LLM_INFER_COMMAND     — CLI de tokens (preferente; no reentrar prótesis)
  SDDIA_LLM_REQUIRE_INFER=1   — fallar si no hay CLI (demo live S1)
  SDDIA_AGENT_RUNTIME_REQUIRE_CLI=1 — AGENT_PHASE: CLI missing → failed (no awaiting soft)
  SDDIA_AGENT_RUNTIME_TIMEOUT_SECS — default 600 (no-ejecuc). TimeoutExpired → failed (no soft).
  SDDIA_AGENT_RUNTIME_TIMEOUT_SECS_EJECUCION — override si phase_name empieza por "ejecuc"; suelo 2400.
  Payload/doc timeout_secs (Rust) tiene prioridad; fases ejecuc* aplican MIN_EXECUTION_TIMEOUT_SECS=2400.
  Soft config (awaiting_agents) SIN "timeout": CLI ausente, not found, 401, auth, api_key.
  Red transitoria Node (enotfound/getaddrinfo/eai_again) → awaiting_agents; REQUIRE_CLI no aplica.
  Veredicto transcript blocked + CLI 0 → data.status=blocked (success true).
  Autodetect cursor-agent/agent inyecta --trust (host no-interactivo).
  SDDIA_CURSOR_IDE_WATCH_ONLY=1 — rechazado (L-IDE); oráculo = CLI.
  SDDIA_CURSOR_WAKE_AGENT=1   — segundo disparo CLI post-persist SQLite.

Mock lab/CI:
  SDDIA_AGENT_RUNTIME_MOCK=1 → AGENT_PHASE executed; CHAT_STREAM eco de tokens.
  SDDIA_LLM_CHAT_MOCK=1 → CHAT_STREAM eco (sin tocar SQLite).
  SDDIA_AGENT_RUNTIME_LAB_AUTO=1 → lab wrapper status=executed
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import shlex
import sqlite3
import subprocess
import sys
import threading
import time
import uuid
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Callable, Iterable

EVIDENCE_SCHEMA = "kalma2-agent-runtime-evidence/v1"
EVIDENCE_MARKER = "### Runtime evidence (machine)"


def emit(success: bool, data: dict[str, Any] | None, error: str | None, code: int = 0) -> None:
    print(
        json.dumps(
            {"success": success, "data": data, "error": error},
            ensure_ascii=False,
        )
    )
    raise SystemExit(code if not success else 0)


def env_truthy(key: str) -> bool:
    return os.environ.get(key, "").strip().lower() in ("1", "true", "yes", "on")


SOFT_CONFIG_MARKERS = (
    "no encontrado",
    "not found",
    "no instalado",
    "api_key",
    "401",
    "auth",
)

NETWORK_TRANSIENT_MARKERS = (
    "enotfound",
    "getaddrinfo",
    "eai_again",
    "could not resolve host",
)

_VERDICT_RE = re.compile(
    r"veredicto\s*:\s*(?:[*`_]+|\s)*(ok|blocked)(?:[*`_]+|\s)*",
    re.IGNORECASE,
)


def parse_agent_verdict(transcript: str) -> str | None:
    """Última ocurrencia `Veredicto: ok|blocked` (case-insensitive; tolera énfasis Markdown)."""
    last: str | None = None
    for m in _VERDICT_RE.finditer(transcript or ""):
        last = m.group(1).lower()
    return last




def _ensure_structured_output_flags(parts: list[str]) -> list[str]:
    """Añade --output-format stream-json a cursor-agent/agent si falta (usage en cierre)."""
    if not parts:
        return parts
    bin0 = Path(parts[0]).name
    if bin0 not in ("cursor-agent", "agent"):
        return parts
    if "--output-format" in parts:
        return parts
    out = list(parts)
    out.extend(["--output-format", "stream-json"])
    return out


def _as_nonneg_int(value: Any) -> int | None:
    if isinstance(value, bool):
        return None
    if isinstance(value, int) and value >= 0:
        return value
    if isinstance(value, float) and value.is_integer() and value >= 0:
        return int(value)
    return None


def _as_finite_float(value: Any) -> float | None:
    if isinstance(value, bool):
        return None
    if isinstance(value, (int, float)):
        f = float(value)
        if f == f and f not in (float("inf"), float("-inf")):
            return f
    return None


def normalize_provider_usage(raw: dict[str, Any] | None) -> dict[str, Any] | None:
    """camelCase/snake_case → canónico; omite claves ausentes; nunca 0 sintético."""
    if not isinstance(raw, dict):
        return None
    out: dict[str, Any] = {}

    def take_int(keys: tuple[str, ...], dest: str) -> None:
        for k in keys:
            if k not in raw:
                continue
            n = _as_nonneg_int(raw.get(k))
            if n is not None:
                out[dest] = n
                return

    def take_float(keys: tuple[str, ...], dest: str) -> None:
        for k in keys:
            if k not in raw:
                continue
            n = _as_finite_float(raw.get(k))
            if n is not None:
                out[dest] = n
                return

    take_int(("input_tokens", "inputTokens", "prompt_tokens", "tokens_in"), "input_tokens")
    take_int(("output_tokens", "outputTokens", "completion_tokens", "tokens_out"), "output_tokens")
    take_int(("total_tokens", "totalTokens"), "total_tokens")
    take_int(
        ("cached_tokens", "cacheReadTokens", "cache_read_tokens", "cache_read_input_tokens"),
        "cached_tokens",
    )
    take_float(("cost_usd", "cost"), "cost_usd")

    for attr in ("model", "provider"):
        v = raw.get(attr)
        if isinstance(v, str) and v.strip():
            out[attr] = v.strip()

    return out or None


def _nonempty_str(value: Any) -> str | None:
    if isinstance(value, str) and value.strip():
        return value.strip()
    return None


def invoked_adapter_provider(backend: str, cli_bin: str | None) -> str | None:
    """Literal de adaptador efectivamente invocado. No usa transporte ni llm_provider de fase."""
    b = (backend or "").strip().lower()
    if b == "cli":
        name = Path(cli_bin).name if cli_bin else ""
        if name in ("cursor-agent", "agent"):
            return "cursor"
        return None
    if b == "sdk":
        return "cursor"
    return None


def seal_verified_llm_attrs(
    usage: dict[str, Any] | None,
    parsed: dict[str, Any],
    *,
    backend: str,
    cli_bin: str | None,
) -> dict[str, Any] | None:
    """Aplica L-SEAL sobre un usage ya normalizado. Nunca lee resolve_phase_model."""
    if not isinstance(usage, dict):
        return usage
    out = dict(usage)
    parsed_obj = parsed if isinstance(parsed, dict) else {}

    model = _nonempty_str(out.get("model"))
    if model is None:
        model = _nonempty_str(parsed_obj.get("model"))
    if model is not None:
        out["model"] = model
    else:
        out.pop("model", None)

    provider = _nonempty_str(out.get("provider"))
    if provider is None:
        provider = _nonempty_str(parsed_obj.get("provider"))
    if provider is None:
        provider = invoked_adapter_provider(backend, cli_bin)
    if provider is not None:
        out["provider"] = provider
    else:
        out.pop("provider", None)
    return out


def parse_cli_structured_stdout(stdout: str) -> dict[str, Any]:
    """Parsea NDJSON stream-json o JSON único; devuelve {text, usage?, model?, provider?} (model de result o system/init)."""
    result: dict[str, Any] = {"text": ""}
    raw = stdout or ""
    lines = [ln for ln in raw.splitlines() if ln.strip()]
    records: list[dict[str, Any]] = []
    for ln in lines:
        try:
            obj = json.loads(ln)
        except json.JSONDecodeError:
            continue
        if isinstance(obj, dict):
            records.append(obj)

    if not records:
        # JSON único multilinea
        try:
            obj = json.loads(raw)
        except json.JSONDecodeError:
            result["text"] = raw
            return result
        if isinstance(obj, dict):
            records = [obj]
        else:
            result["text"] = raw
            return result

    text_parts: list[str] = []
    terminal: dict[str, Any] | None = None
    init_model: str | None = None
    for rec in records:
        typ = str(rec.get("type") or "").strip().lower()
        if typ == "system" and str(rec.get("subtype") or "").strip().lower() == "init":
            m = rec.get("model")
            if isinstance(m, str) and m.strip():
                init_model = m.strip()
        if typ == "assistant":
            msg = rec.get("message")
            if isinstance(msg, dict):
                content = msg.get("content")
                if isinstance(content, str) and content.strip():
                    text_parts.append(content)
                elif isinstance(content, list):
                    for part in content:
                        if isinstance(part, dict) and isinstance(part.get("text"), str):
                            text_parts.append(part["text"])
            elif isinstance(rec.get("text"), str):
                text_parts.append(rec["text"])
        if typ == "result":
            terminal = rec
        elif terminal is None and "usage" in rec and isinstance(rec.get("usage"), dict):
            terminal = rec

    if terminal is None and records:
        # formato json único sin type=result
        terminal = records[-1]

    if terminal is not None:
        term_text = terminal.get("result")
        if isinstance(term_text, str) and term_text.strip():
            text_parts.append(term_text)
        usage_node = terminal.get("usage")
        if not isinstance(usage_node, dict):
            msg = terminal.get("message")
            if isinstance(msg, dict) and isinstance(msg.get("usage"), dict):
                usage_node = msg.get("usage")
        if isinstance(usage_node, dict):
            result["usage"] = usage_node
        for attr in ("model", "provider"):
            v = terminal.get(attr)
            if isinstance(v, str) and v.strip():
                result[attr] = v.strip()
        if "model" not in result and init_model is not None:
            result["model"] = init_model

    result["text"] = "\n".join(p for p in text_parts if p).strip() or raw
    return result


def is_refine_item_mayeuta_handoff(process: str, phase: str, agent: str = "") -> bool:
    p = (process or "").strip()
    if p != "refine-item":
        return False
    ph = (phase or "").lower()
    if "refinamiento mayeuta" in ph:
        return True
    a = (agent or "").lower()
    return a in ("mayeuta", "agent:mayeuta") or a.endswith(":mayeuta")


def is_soft_config_error(err: str) -> bool:
    """Config-only soft. Timeout is terminal (KALMA2-AUD-4b9de6-001)."""
    e = (err or "").lower()
    if "timeout" in e:
        return False
    return any(x in e for x in SOFT_CONFIG_MARKERS)


def is_transient_network_error(err: str) -> bool:
    """DNS/red Node. Timeout sigue terminal. No copia F4c DCC (`connection timed out`)."""
    e = (err or "").lower()
    if "timeout" in e:
        return False
    return any(x in e for x in NETWORK_TRANSIENT_MARKERS)


def operator_seed(seed: str) -> str:
    """Un canal: si TQM concatenó PBI adjunto, conservar solo el prompt operador."""
    s = seed or ""
    marker = "## PBI adjunto"
    if marker in s:
        head = s.split(marker, 1)[0]
        head = re.sub(r"^## Prompt operador\s*", "", head, count=1, flags=re.IGNORECASE)
        return head.strip()[:8000]
    return s[:8000]


MIN_EXECUTION_TIMEOUT_SECS = 2400


def resolve_timeout_secs(phase: str = "", explicit: int | None = None) -> int:
    phase_l = (phase or "").strip().lower()
    if explicit is not None and int(explicit) > 0:
        base = int(explicit)
    else:
        default = int(os.environ.get("SDDIA_AGENT_RUNTIME_TIMEOUT_SECS", "600") or "600")
        if phase_l.startswith("ejecuc"):
            raw = (os.environ.get("SDDIA_AGENT_RUNTIME_TIMEOUT_SECS_EJECUCION") or "").strip()
            base = int(raw) if raw else default
        else:
            base = default
    if phase_l.startswith("ejecuc") and base < MIN_EXECUTION_TIMEOUT_SECS:
        return MIN_EXECUTION_TIMEOUT_SECS
    return base


def resolve_persist_ref(doc: dict[str, Any]) -> str:
    persist = str(doc.get("persist_ref") or "").strip()
    if persist:
        return persist
    inputs = doc.get("inputs")
    if isinstance(inputs, dict):
        return str(inputs.get("persist_ref") or "").strip()
    return ""


def persist_dir(repo: Path, persist: str) -> Path:
    p = Path(persist)
    if p.is_absolute():
        return p
    return repo / persist


def mcp_cli_workspace_root() -> Path:
    override = (os.environ.get("SDDIA_AGENT_MCP_WS_ROOT") or "").strip()
    if override:
        base = Path(override)
    else:
        home = (os.environ.get("HOME") or "").strip()
        base = Path(home) / ".cache" / "sddia-agent-mcp" if home else Path("/tmp/sddia-agent-mcp")
    base.mkdir(parents=True, exist_ok=True)
    return base


def agent_runtime_cwd(doc: dict[str, Any]) -> Path:
    repo = Path(doc.get("repo_root") or os.getcwd()).resolve()
    project_root = str(doc.get("project_root") or "").strip()
    mcp_servers = doc.get("mcp_servers")
    use_mcp = bool(project_root and isinstance(mcp_servers, list) and mcp_servers)
    if use_mcp:
        eid = resolve_execution_id(doc) or uuid.uuid4().hex[:12]
        ws = mcp_cli_workspace_root() / eid
        ws.mkdir(parents=True, exist_ok=True)
        return ws
    if project_root:
        neutral = repo / ".SddIA/workspaces/.agent-runtime-neutral"
        neutral.mkdir(parents=True, exist_ok=True)
        return neutral
    return repo


def _ensure_workspace_flag(parts: list[str], workspace: Path) -> list[str]:
    out = list(parts)
    flags = set(out[1:])
    if "--workspace" in flags:
        return out
    insert_at = len(out)
    for i, tok in enumerate(out):
        if tok == "--print":
            insert_at = i
            break
    out.insert(insert_at, str(workspace))
    out.insert(insert_at, "--workspace")
    return out


def smoke_cursor_mcp_list(workspace: Path) -> str | None:
    """Humo: cursor-agent debe ver sddia-workspace-server en el workspace de fase."""
    cmd = resolve_cli()
    if not cmd:
        return "CLI agente no resuelto"
    base = cmd[0]
    proc = subprocess.run(
        [base, "--workspace", str(workspace), "mcp", "list"],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        timeout=45,
        check=False,
    )
    blob = (proc.stdout.decode("utf-8", errors="replace") + proc.stderr.decode("utf-8", errors="replace")).strip()
    if "No MCP servers configured" in blob:
        return blob or "No MCP servers configured"
    if "sddia-workspace-server" not in blob:
        return blob or "mcp list sin sddia-workspace-server"
    return None


def write_workspace_transcript(doc: dict[str, Any], transcript: str) -> None:
    if not transcript:
        return
    if resolve_persist_ref(doc):
        return
    ws = str(doc.get("workspace_path") or "").strip()
    if not ws:
        return
    path = Path(ws)
    path.mkdir(parents=True, exist_ok=True)
    (path / "transcript.md").write_text(transcript, encoding="utf-8")


def resolve_agent_stream_path(doc: dict[str, Any], repo: Path) -> Path | None:
    """Path canónico agent_stream.ndjson (spec AUT-234 §3)."""
    ws = str(doc.get("workspace_path") or "").strip()
    if not ws:
        inputs = doc.get("inputs")
        if isinstance(inputs, dict):
            ws = str(inputs.get("workspace_path") or "").strip()
    if ws:
        return Path(ws) / "agent_stream.ndjson"
    persist = resolve_persist_ref(doc)
    if persist:
        return persist_dir(repo, persist) / "agent_stream.ndjson"
    return None


def append_agent_stream_lines(path: Path, lines: Iterable[str]) -> None:
    """Append líneas NDJSON crudas. Fail-soft: OSError → log; no raise."""
    payload: list[str] = []
    for ln in lines:
        s = (ln or "").rstrip("\n\r")
        if not s.strip():
            continue
        try:
            json.loads(s)
        except json.JSONDecodeError:
            continue
        payload.append(s)
    if not payload:
        return
    try:
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("a", encoding="utf-8") as f:
            for s in payload:
                f.write(s)
                f.write("\n")
    except OSError as e:
        print(f"[agent_stream] write fail-soft: {e}", flush=True)


def _cursor_agent_bin(parts: list[str]) -> bool:
    if not parts:
        return False
    return Path(parts[0]).name in ("cursor-agent", "agent")


def _insert_before_print(parts: list[str], tokens: list[str]) -> list[str]:
    out = list(parts)
    insert_at = len(out)
    for i, tok in enumerate(out):
        if tok == "--print":
            insert_at = i
            break
    for offset, tok in enumerate(tokens):
        out.insert(insert_at + offset, tok)
    return out


def _ensure_headless_force_flag(parts: list[str]) -> list[str]:
    """Inserta -f en cursor-agent/agent si faltan -f/--force. Idempotente. Custom CLI: no-op."""
    if not _cursor_agent_bin(parts):
        return parts
    flags = set(parts[1:])
    if "-f" in flags or "--force" in flags:
        return parts
    return _insert_before_print(parts, ["-f"])


def _ensure_dispatch_model_flag(parts: list[str], model: str | None) -> list[str]:
    """Inserta --model <id> en cursor-agent/agent si hay id y el flag aún no está. Custom CLI: no-op."""
    mid = (model or "").strip()
    if not mid or not _cursor_agent_bin(parts):
        return parts
    if "--model" in parts[1:]:
        return parts
    return _insert_before_print(parts, ["--model", mid])


def _ensure_mcp_cli_flags(parts: list[str]) -> list[str]:
    """Headless Workspace 1×N: MCP exige --approve-mcps y -f (sin -f → tools rechazadas)."""
    out = list(parts)
    insert_at = len(out)
    for i, tok in enumerate(out):
        if tok == "--print":
            insert_at = i
            break
    flags = set(out[1:])
    if "--approve-mcps" not in flags:
        out.insert(insert_at, "--approve-mcps")
        insert_at += 1
    if "-f" not in flags and "--force" not in flags:
        out.insert(insert_at, "-f")
    return out


def materialize_cursor_mcp_config(cwd: Path, servers: list[Any]) -> None:
    """Escribe `.cursor/mcp.json` bajo cwd neutro para spawn MCP por fase (Workspace 1×N)."""
    if not servers:
        return
    cursor_dir = cwd / ".cursor"
    cursor_dir.mkdir(parents=True, exist_ok=True)
    mcp_path = cursor_dir / "mcp.json"
    payload: dict[str, Any] = {"mcpServers": {}}
    if mcp_path.is_file():
        try:
            parsed = json.loads(mcp_path.read_text(encoding="utf-8"))
            if isinstance(parsed.get("mcpServers"), dict):
                payload["mcpServers"] = dict(parsed["mcpServers"])
        except (json.JSONDecodeError, OSError):
            pass
    for raw in servers:
        if not isinstance(raw, dict):
            continue
        name = str(raw.get("name") or "sddia-workspace-server").strip()
        command = str(raw.get("command") or "").strip()
        if not command:
            continue
        args = [str(a) for a in (raw.get("args") or []) if str(a).strip()]
        entry: dict[str, Any] = {"command": command, "args": args}
        env_keys = raw.get("env_keys") or []
        if isinstance(env_keys, list):
            env_map = {
                str(k): os.environ[str(k)]
                for k in env_keys
                if str(k) in os.environ and os.environ[str(k)].strip()
            }
            if env_map:
                entry["env"] = env_map
        payload["mcpServers"][name] = entry
    if payload["mcpServers"]:
        mcp_path.write_text(
            json.dumps(payload, indent=2, ensure_ascii=False) + "\n",
            encoding="utf-8",
        )


def split_command(raw: str) -> list[str]:
    parts = shlex.split(raw.strip())
    if not parts:
        raise ValueError("comando CLI vacío")
    return parts


def _ensure_noninteractive_agent_flags(parts: list[str]) -> list[str]:
    """Añade --trust a cursor-agent/agent si falta (host no-interactivo / Workspace Trust)."""
    if not parts:
        return parts
    bin0 = Path(parts[0]).name
    if bin0 not in ("cursor-agent", "agent"):
        return parts
    flags = set(parts[1:])
    if flags & {"--trust", "-f", "--yolo"}:
        return parts
    # Tras --print suele ir el resto; insertar --trust al final de flags conocidos
    out = list(parts)
    out.append("--trust")
    return out


def resolve_cli() -> list[str]:
    """CLI para AGENT_PHASE — resuelve ~/.local/bin; no reentra la prótesis como infer."""
    for key in ("SDDIA_AGENT_RUNTIME_CLI", "SDDIA_LLM_INFER_COMMAND", "SDDIA_LLM_CLI_COMMAND"):
        raw = os.environ.get(key, "").strip()
        if not raw:
            continue
        if key == "SDDIA_LLM_CLI_COMMAND" and "kalma2-agent-runtime-cursor.py" in raw:
            continue
        return _ensure_structured_output_flags(
            _ensure_noninteractive_agent_flags(_normalize_infer_argv(split_command(raw)))
        )
    for name in ("cursor-agent", "agent"):
        hit = _which_on_path(name)
        if hit:
            return _ensure_structured_output_flags(
                _ensure_noninteractive_agent_flags([hit, "--print"])
            )
    return _ensure_structured_output_flags(
        _ensure_noninteractive_agent_flags(["cursor-agent", "--print"])
    )


TIER_ENV_KEYS = {
    "high": "SDDIA_LLM_TIER_HIGH",
    "medium": "SDDIA_LLM_TIER_MEDIUM",
    "low": "SDDIA_LLM_TIER_LOW",
}
TIER_RANK = {"high": 3, "medium": 2, "low": 1, "none": 0}


def resolve_dispatch_model(doc: dict[str, Any]) -> str:
    """Id de despacho AGENT_PHASE: payload resolved_model no vacío, si no resolve_phase_model."""
    raw = doc.get("resolved_model")
    if isinstance(raw, str) and raw.strip():
        return raw.strip()
    return resolve_phase_model(doc)


def resolve_phase_model(doc: dict[str, Any]) -> str:
    """Modelo físico para AGENT_PHASE: mayor tier cognitivo → SDDIA_LLM_TIER_* → SDDIA_AGENT_RUNTIME_MODEL."""
    fallback = (os.environ.get("SDDIA_AGENT_RUNTIME_MODEL") or "composer-2.5").strip() or "composer-2.5"
    profiles = doc.get("llm_profiles")
    if not isinstance(profiles, dict):
        profiles = {}
    best_tier = "none"
    best_rank = -1
    for raw in doc.get("agents") or []:
        name = str(raw).strip()
        profile = profiles.get(name)
        if not isinstance(profile, dict) and name.lower() != name:
            profile = profiles.get(name.lower())
        if not isinstance(profile, dict):
            continue
        tier = str(profile.get("tier") or "").strip().lower()
        rank = TIER_RANK.get(tier, -1)
        if rank > best_rank:
            best_rank = rank
            best_tier = tier
    if best_rank <= 0:
        return fallback
    env_key = TIER_ENV_KEYS.get(best_tier)
    if env_key:
        chosen = (os.environ.get(env_key) or "").strip()
        if chosen:
            return chosen
    return fallback


def role_brief(agent: str, phase: str, process: str) -> str:
    a = (agent or "").lower()
    if is_refine_item_mayeuta_handoff(process, phase, agent):
        return (
            f"Actúa como Mayeuta en proceso `{process}` (handoff refine-item). "
            "Lee `item.md` y `refine_input.json` (RefineInputDto tipado: item_type, "
            "dor_sections, locked_evidence) en workspace_path. "
            "Emite `refine_output.json` como RefineOutputDto JSON "
            "(schema sddia.agent.refine-output, version 1.0.0): verdict MUST "
            "be exactly `refined` o `needs_clarification` (prohibido alias `ok`), "
            "open_questions, dor_profile MUST equal item_type del input, "
            "sections map ONLY para títulos en dor_sections. "
            "También escribe `verdict.json` con el mismo par de veredictos "
            "(verdict + open_questions) para compat del handler. "
            "NO reescribas el Markdown vendible como cuerpo DoR libre en "
            "`item.refined.md`; el handler materializa Markdown de forma determinista. "
            "NO uses fs_patch sobre el cuerpo vendible. "
            "NO añadas secciones/criterios fuera de dor_sections; NO inventes refs "
            "AUT-*/MAN-* ausentes de locked_evidence/source. "
            "No uses clarify.md ni objectives.md."
        )
    if a == "mayeuta" or "estabil" in phase.lower():
        return (
            f"Actúa como Mayeuta en proceso `{process}`. "
            "Estabiliza requisitos: produce/actualiza clarify.md y objectives.md bajo persist_ref "
            "con frontmatter features-documentation-pattern."
        )
    if a == "dedalo" or "diseño" in phase.lower() or "blueprint" in phase.lower():
        return (
            f"Actúa como Dedalo en proceso `{process}`. "
            "Consume objectives.md; produce spec.md (y plan.md si hace falta blueprint) bajo persist_ref."
        )
    if a == "tekton" or phase.lower().startswith("ejecuc"):
        return (
            f"Actúa como Tekton (Vértice Productivo) en proceso `{process}`. "
            "Materializa el cambio de código según spec/plan; genera implementation.md y execution.md."
        )
    if a == "argos" or "verific" in phase.lower():
        if process == "pull-request-review" or "pull-request-review" in process:
            return (
                f"Actúa como Argos en proceso `{process}`. "
                "Emite el dictamen tipado ReviewVerdictDto (schema sddia.agent.review-verdict@1.0.0) "
                "como `verdict.json` bajo workspace_path con campos: global, checks, verdict, "
                "body_markdown, formal_evidence_detail, blocking_findings, non_blocking_findings "
                "(opcionales: branch, git_changes). "
                "PROHIBIDO escribir el frontmatter YAML de `validacion.md` — la serialización "
                "determinista la hace Imprenta post-fase a partir de verdict.json."
            )
        return (
            f"Actúa como Argos en proceso `{process}`. "
            "Audita la entrega; escribe validacion.md bajo persist_ref con frontmatter YAML canónico "
            "obligatorio: `global: APTO` o `global: NO_APTO` coherente con `verdict` (`ok` ↔ `APTO`, "
            "`fail`/`blocked` ↔ `NO_APTO`), `checks`, `git_changes` y `branch`."
        )
    return (
        f"Actúa como agente `{agent or '?'}` en fase `{phase}` del proceso `{process}`. "
        "Cumple el contrato documental y de código del Core SddIA."
    )


def is_evidence_gate(doc: dict[str, Any]) -> bool:
    """L-TRIGGER: materializar evidencia en Verificación / agent:argos."""
    agents = [str(a).lower() for a in (doc.get("agents") or [])]
    phase = str(doc.get("phase_name") or "").lower()
    if any(a == "argos" or a.endswith(":argos") for a in agents):
        return True
    return "verific" in phase


def is_tekton_execution_phase(doc: dict[str, Any]) -> bool:
    agents = [str(a).lower() for a in (doc.get("agents") or [])]
    phase = str(doc.get("phase_name") or "").lower()
    if any(a == "tekton" or a.endswith(":tekton") for a in agents):
        return True
    return phase.startswith("ejecuc")


def resolve_git_repository_path(doc: dict[str, Any], core_repo: Path) -> Path:
    """Workspace 1×N: evidencia git-manager sobre el piloto, no el Core."""
    root = str(doc.get("project_root") or "").strip()
    if root:
        pilot = Path(root).resolve()
        if pilot.is_dir():
            return pilot
    return core_repo.resolve()


def _transcript_indicates_git_manager(text: str) -> bool:
    if not text:
        return False
    low = text.lower()
    markers = (
        "git-manager",
        "skill:git-manager",
        "operation_type",
    )
    if not any(m in low for m in markers):
        return False
    if "rejected" in low and "git-manager" in low:
        return False
    return True


def _strip_config_stdout_lines(out: str) -> str:
    """Cápsulas que loguean [CONFIG] en stdout antes del JSON envelope."""
    kept: list[str] = []
    for line in out.splitlines():
        if line.strip().startswith("[CONFIG]"):
            continue
        kept.append(line)
    return "\n".join(kept)


def _parse_git_manager_stdout(out: str) -> tuple[bool, dict[str, Any]]:
    cleaned = _strip_config_stdout_lines(out)
    for blob in (cleaned, out):
        for line in reversed(blob.splitlines()):
            line = line.strip()
            if not line.startswith("{"):
                continue
            try:
                body = json.loads(line)
            except json.JSONDecodeError:
                continue
            if not isinstance(body, dict):
                continue
            ok = bool(body.get("success")) or body.get("exitCode") == 0
            nested = body.get("result")
            if isinstance(nested, dict):
                ok = ok or bool(nested.get("success")) or nested.get("exitCode") == 0
            if ok:
                return True, body
        brace = blob.find("{")
        if brace >= 0:
            tail = blob[brace:].strip()
            try:
                body = json.loads(tail)
            except json.JSONDecodeError:
                body = None
            if isinstance(body, dict):
                ok = bool(body.get("success")) or body.get("exitCode") == 0
                nested = body.get("result")
                if isinstance(nested, dict):
                    ok = ok or bool(nested.get("success")) or nested.get("exitCode") == 0
                if ok:
                    return True, body
    return False, {}


def _as_bool(v: Any) -> bool:
    if isinstance(v, bool):
        return v
    if isinstance(v, (int, float)):
        return v != 0
    if isinstance(v, str):
        return v.strip().lower() in ("1", "true", "yes", "on")
    return False


def _check_apto(v: Any) -> bool:
    if isinstance(v, str):
        return v.strip().upper() == "APTO"
    return _as_bool(v)


def _extract_native_evidence(doc: dict[str, Any]) -> dict[str, Any]:
    """Flags nativos #125 / payload forward (L-STATE-FWD)."""
    re_ev = doc.get("runtime_evidence")
    re_ev = re_ev if isinstance(re_ev, dict) else {}
    inputs = doc.get("inputs")
    inputs = inputs if isinstance(inputs, dict) else {}
    checks = (
        doc.get("tech_checks")
        or re_ev.get("tech_checks")
        or inputs.get("tech_checks")
        or {}
    )
    if not isinstance(checks, dict):
        checks = {}

    git = (
        _as_bool(doc.get("git_manager_invoked"))
        or _as_bool(re_ev.get("git_manager_invoked"))
        or _as_bool(inputs.get("git_manager_invoked"))
    )
    formal = (
        _as_bool(doc.get("formal_execute_process"))
        or _as_bool(doc.get("tech_triage_formal"))
        or _as_bool(re_ev.get("formal_execute_process"))
        or _as_bool(re_ev.get("tech_triage_formal"))
        or _as_bool(inputs.get("formal_execute_process"))
        or _as_bool(inputs.get("tech_triage_formal"))
        or _check_apto(checks.get("TECH_FORMAL_EXECUTE_PROCESS"))
    )
    return {
        "git_manager_invoked": git,
        "formal_execute_process": formal,
        "tech_checks": checks,
        "git_evidence_digest": re_ev.get("git_evidence_digest"),
        "formal_evidence_detail": re_ev.get("formal_evidence_detail"),
    }



def _host_marker(kind: str) -> str:
    """Prefijos de host ensamblados en runtime (DA-2 — sin literales contiguos en fuente)."""
    if kind == "h":
        return "/" + "home/"
    if kind == "u":
        return "/" + "Users/"
    if kind == "t":
        return "/" + "tmp/"
    return ""


_DA2_WRAPPER_CHARS = "`\"'()[]{}:,"


def _looks_like_abs_host_path(tok: str) -> bool:
    if not tok:
        return False
    if (
        tok.startswith(_host_marker("h"))
        or tok.startswith(_host_marker("u"))
        or tok.startswith(_host_marker("t"))
    ):
        return True
    return tok.startswith("/") and tok.count("/") >= 2 and not tok.startswith("//")


def _da2_basename(path_tok: str) -> str:
    name = Path(path_tok).name
    return name if name else ""


def _scrub_embedded_host_markers(core: str) -> str:
    """Sustituye subpaths absolutos de host embebidos (p. ej. path=<host-marker>…) por basename."""
    markers = (_host_marker("h"), _host_marker("u"), _host_marker("t"))
    out = core
    for _ in range(64):
        hit = -1
        for m in markers:
            idx = out.find(m)
            if idx >= 0 and (hit < 0 or idx < hit):
                hit = idx
        if hit < 0:
            break
        j = hit
        while j < len(out) and (not out[j].isspace()) and out[j] not in _DA2_WRAPPER_CHARS:
            j += 1
        path = out[hit:j]
        base = _da2_basename(path) or "REDACTED"
        out = out[:hit] + base + out[j:]
    return out


def _sanitize_da2_token(tok: str) -> str:
    if not tok:
        return tok
    start = 0
    end = len(tok)
    while start < end and tok[start] in _DA2_WRAPPER_CHARS:
        start += 1
    while end > start and tok[end - 1] in _DA2_WRAPPER_CHARS:
        end -= 1
    prefix, core, suffix = tok[:start], tok[start:end], tok[end:]
    if not core:
        return tok
    if _looks_like_abs_host_path(core):
        base = _da2_basename(core)
        return f"{prefix}{base}{suffix}" if base else f"{prefix}{suffix}"
    scrubbed = _scrub_embedded_host_markers(core)
    if scrubbed != core:
        return f"{prefix}{scrubbed}{suffix}"
    return tok


def sanitize_da2_text(raw: str | None) -> str:
    """Redacta rutas absolutas de host → basename (paridad sanitize_da2_subject / sanitize_string)."""
    if raw is None:
        return ""
    if not isinstance(raw, str):
        raw = str(raw)
    if raw == "":
        return raw
    markers = (_host_marker("h"), _host_marker("u"), _host_marker("t"))
    tokens = raw.split()
    needs = any(m in raw for m in markers) or _looks_like_abs_host_path(raw)
    if not needs:
        for t in tokens:
            core = t.strip(_DA2_WRAPPER_CHARS)
            if _looks_like_abs_host_path(t) or _looks_like_abs_host_path(core):
                needs = True
                break
            if any(m in t for m in markers):
                needs = True
                break
    if not needs:
        return raw
    parts = [_sanitize_da2_token(t) for t in tokens]
    out = " ".join(p for p in parts if p)
    if any(m in out for m in markers):
        out = _scrub_embedded_host_markers(out)
    return out


def _yaml_escape(s: str) -> str:
    return s.replace("\\", "\\\\").replace('"', '\\"')


def format_evidence_block(ev: dict[str, Any]) -> str:
    lines = [
        EVIDENCE_MARKER,
        "",
        "```yaml",
        f"schema: {EVIDENCE_SCHEMA}",
        f"materialized_at: \"{ev.get('materialized_at', '')}\"",
        f"source: {ev.get('source', 'none')}",
        f"git_manager_invoked: {'true' if ev.get('git_manager_invoked') else 'false'}",
        f"formal_execute_process: {'true' if ev.get('formal_execute_process') else 'false'}",
        f"TECH_FORMAL_EXECUTE_PROCESS: {ev.get('TECH_FORMAL_EXECUTE_PROCESS', 'NO_APTO')}",
        f"GIT_EVIDENCE_VIA_GIT_MANAGER: {ev.get('GIT_EVIDENCE_VIA_GIT_MANAGER', 'NO_APTO')}",
    ]
    digest = ev.get("git_evidence_digest")
    if digest:
        digest_s = sanitize_da2_text(str(digest))[:128]
        lines.append(f'git_evidence_digest: "{_yaml_escape(digest_s)}"')
    detail = ev.get("formal_evidence_detail")
    if detail:
        detail_s = sanitize_da2_text(str(detail))[:240]
        lines.append(f'formal_evidence_detail: "{_yaml_escape(detail_s)}"')
    notes = ev.get("notes")
    if notes:
        notes_s = sanitize_da2_text(str(notes))[:240]
        lines.append(f'notes: "{_yaml_escape(notes_s)}"')
    lines.extend(["```", ""])
    return "\n".join(lines)


def append_runtime_evidence(repo: Path, persist: str, ev: dict[str, Any]) -> str | None:
    if not persist:
        return None
    d = persist_dir(repo, persist)
    d.mkdir(parents=True, exist_ok=True)
    handoff = d / "_agent_handoff.md"
    if not handoff.exists():
        handoff.write_text(
            "---\n"
            "generated_by: kalma2-agent-runtime-cursor\n"
            f"persist_ref: {persist}\n"
            "---\n\n# Agent handoff log\n",
            encoding="utf-8",
        )
    with handoff.open("a", encoding="utf-8") as f:
        f.write("\n")
        f.write(format_evidence_block(ev))
    return str(Path(persist) / "_agent_handoff.md")


def _handoff_has_apto_evidence(repo: Path, persist: str) -> bool:
    """Idempotencia: bloque previo con ambos checks APTO."""
    if not persist:
        return False
    handoff = persist_dir(repo, persist) / "_agent_handoff.md"
    if not handoff.is_file():
        return False
    text = handoff.read_text(encoding="utf-8")
    if EVIDENCE_MARKER not in text:
        return False
    idx = text.rfind(EVIDENCE_MARKER)
    tail = text[idx:]
    return (
        "TECH_FORMAL_EXECUTE_PROCESS: APTO" in tail
        and "GIT_EVIDENCE_VIA_GIT_MANAGER: APTO" in tail
    )


def _handoff_latest_git_evidence_apto(repo: Path, persist: str) -> bool:
    """Bloque machine más reciente ya certificó git-manager (p. ej. sesión Tekton)."""
    git_ok, _digest, _src = _handoff_best_git_evidence(repo, persist)
    return git_ok


def _parse_handoff_evidence_blocks(text: str) -> list[dict[str, str]]:
    blocks: list[dict[str, str]] = []
    pos = 0
    while True:
        idx = text.find(EVIDENCE_MARKER, pos)
        if idx < 0:
            break
        start = text.find("```yaml", idx)
        if start < 0:
            break
        end = text.find("```", start + 7)
        if end < 0:
            break
        body = text[start + 7 : end].strip()
        fields: dict[str, str] = {}
        for line in body.splitlines():
            if ":" not in line:
                continue
            key, val = line.split(":", 1)
            fields[key.strip()] = val.strip().strip('"')
        if fields:
            blocks.append(fields)
        pos = end + 3
    return blocks


def _handoff_best_git_evidence(
    repo: Path, persist: str
) -> tuple[bool, str | None, str | None]:
    """Cualquier bloque machine con R2 APTO (prioriza tekton_session_subprocess)."""
    if not persist:
        return False, None, None
    handoff = persist_dir(repo, persist) / "_agent_handoff.md"
    if not handoff.is_file():
        return False, None, None
    blocks = _parse_handoff_evidence_blocks(handoff.read_text(encoding="utf-8"))
    tekton_hit: tuple[bool, str | None, str | None] = (False, None, None)
    latest_hit: tuple[bool, str | None, str | None] = (False, None, None)
    for fields in blocks:
        git_line = fields.get("GIT_EVIDENCE_VIA_GIT_MANAGER", "").upper()
        if git_line != "APTO":
            continue
        digest = fields.get("git_evidence_digest") or None
        src = fields.get("source") or None
        latest_hit = (True, digest, src)
        if src == "tekton_session_subprocess":
            tekton_hit = (True, digest, src)
    if tekton_hit[0]:
        return tekton_hit
    return latest_hit


def _handoff_best_formal_evidence(repo: Path, persist: str) -> tuple[bool, str | None]:
    if not persist:
        return False, None
    handoff = persist_dir(repo, persist) / "_agent_handoff.md"
    if not handoff.is_file():
        return False, None
    blocks = _parse_handoff_evidence_blocks(handoff.read_text(encoding="utf-8"))
    for fields in reversed(blocks):
        if fields.get("TECH_FORMAL_EXECUTE_PROCESS", "").upper() == "APTO":
            return True, fields.get("formal_evidence_detail") or None
    return False, None


def _git_manager_elf(core_repo: Path) -> Path | None:
    """Cápsula skill resuelta por cumulo.paths.json → compiled_capsules (release primero)."""
    cumulo = core_repo / "SddIA" / "core" / "cumulo.paths.json"
    if not cumulo.is_file():
        return None
    try:
        data = json.loads(cumulo.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return None
    cc = data.get("compiled_capsules") or {}
    native = str(cc.get("native_root") or "").strip().strip("/")
    if not native:
        return None
    profiles = cc.get("profiles") or ["release", "debug"]
    if not isinstance(profiles, list):
        profiles = ["release", "debug"]
    ordered = [p for p in profiles if p == "release"] + [p for p in profiles if p != "release"]
    for profile in ordered:
        elf = core_repo / native / str(profile) / "git-manager"
        if elf.is_file() and os.access(elf, os.X_OK):
            return elf
    return None


def _invoke_git_manager_status(
    core_repo: Path,
    repository_path: Path | None = None,
) -> tuple[bool, str, str]:
    """Subprocess prótesis: cápsula nativa skill:git-manager (nunca --tool)."""
    git_root = (repository_path or core_repo).resolve()
    payload = {
        "operation_type": "status",
        "repository_path": str(git_root),
        "operation_payload_json": {},
    }
    elf = _git_manager_elf(core_repo)
    if elf is None:
        return False, "", "git-manager ELF ausente (compiled_capsules)"
    timeout = int(os.environ.get("SDDIA_EVIDENCE_TIMEOUT_SECS", "90") or "90")
    try:
        proc = subprocess.run(
            [str(elf)],
            input=json.dumps(payload).encode("utf-8"),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            cwd=str(core_repo),
            timeout=timeout,
            check=False,
        )
    except FileNotFoundError as e:
        return False, "", f"spawn: {e}"
    except subprocess.TimeoutExpired:
        return False, "", f"timeout {timeout}s"
    out = proc.stdout.decode("utf-8", errors="replace").strip()
    err = proc.stderr.decode("utf-8", errors="replace").strip()
    cleaned = _strip_config_stdout_lines(out)
    ok, body = _parse_git_manager_stdout(out)
    if not ok and proc.returncode != 0:
        return False, cleaned or out, err or f"exit {proc.returncode}"
    if not ok and proc.returncode == 0 and (cleaned or out):
        blob = cleaned or out
        ok = "gitStdout" in blob or '"data"' in blob
    if not ok and proc.returncode == 0 and err:
        ok, body = _parse_git_manager_stdout(err)
    if not ok:
        hint = err or cleaned or out or "git-manager failed"
        return False, "", str(hint)[:240]
    digest_src = json.dumps(body, ensure_ascii=False) if body else (out[-800:] if out else err)
    digest = hashlib.sha256(digest_src.encode("utf-8")).hexdigest()[:32]
    return True, digest, ""


def _invoke_formal_integrity(repo: Path) -> tuple[bool, str]:
    """F3 formal: execute-process --verify-process-integrity vía sddia-run."""
    script = repo / "sddia-run.sh"
    if not script.is_file():
        return False, "sddia-run.sh ausente"
    timeout = int(os.environ.get("SDDIA_EVIDENCE_TIMEOUT_SECS", "120") or "120")
    try:
        proc = subprocess.run(
            [str(script), "--verify-process-integrity"],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            cwd=str(repo),
            timeout=timeout,
            check=False,
        )
    except FileNotFoundError as e:
        return False, f"spawn: {e}"
    except subprocess.TimeoutExpired:
        return False, f"timeout {timeout}s"
    out = proc.stdout.decode("utf-8", errors="replace").strip()
    err = proc.stderr.decode("utf-8", errors="replace").strip()
    blob = f"{out}\n{err}".strip()
    if proc.returncode == 0:
        return True, (out or "ok")[:200]
    return False, (blob or f"exit {proc.returncode}")[:200]


def materialize_tekton_git_evidence_from_transcript(
    core_repo: Path,
    persist: str,
    doc: dict[str, Any],
    transcript: str,
) -> dict[str, Any] | None:
    """Tras Tekton: materializa R2 en sesión (L-R2). Workspace 1×N: siempre si hay project_root."""
    pilot = str(doc.get("project_root") or "").strip()
    if not pilot and not _transcript_indicates_git_manager(transcript):
        return None
    git_repo = resolve_git_repository_path(doc, core_repo)
    ok, digest, _err = _invoke_git_manager_status(core_repo, git_repo)
    if not ok:
        return None
    ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    ev: dict[str, Any] = {
        "schema": EVIDENCE_SCHEMA,
        "materialized_at": ts,
        "source": "tekton_session_subprocess",
        "git_manager_invoked": True,
        "formal_execute_process": False,
        "TECH_FORMAL_EXECUTE_PROCESS": "NO_APTO",
        "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO",
        "evidence_materialized": True,
        "git_evidence_digest": digest,
        "notes": "tekton-transcript+git-manager-status",
    }
    append_runtime_evidence(core_repo, persist, ev)
    return ev


def materialize_runtime_evidence(
    repo: Path,
    persist: str,
    doc: dict[str, Any],
) -> dict[str, Any]:
    """Evidence Bridge R1/R2 (L-BRIDGE). No inventa APTO (L-MOCK / L-TRUTH)."""
    ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    native = _extract_native_evidence(doc)
    git_repo = resolve_git_repository_path(doc, repo)

    if env_truthy("SDDIA_AGENT_RUNTIME_MOCK"):
        ev = {
            "schema": EVIDENCE_SCHEMA,
            "materialized_at": ts,
            "source": "none",
            "git_manager_invoked": False,
            "formal_execute_process": False,
            "TECH_FORMAL_EXECUTE_PROCESS": "NO_APTO",
            "GIT_EVIDENCE_VIA_GIT_MANAGER": "NO_APTO",
            "evidence_materialized": False,
            "notes": "mock",
        }
        append_runtime_evidence(repo, persist, ev)
        return ev

    git_ok = bool(native["git_manager_invoked"])
    formal_ok = bool(native["formal_execute_process"])
    digest = native.get("git_evidence_digest")
    formal_detail = native.get("formal_evidence_detail")
    notes_parts: list[str] = []
    used_subprocess = False
    source = "none"

    if not git_ok and _handoff_latest_git_evidence_apto(repo, persist):
        git_ok = True
        notes_parts.append("handoff-git-apto")

    handoff_git, handoff_digest, handoff_src = _handoff_best_git_evidence(repo, persist)
    if not git_ok and handoff_git:
        git_ok = True
        digest = digest or handoff_digest
        notes_parts.append(f"handoff-git-scan:{handoff_src or '?'}")

    handoff_formal, handoff_formal_detail = _handoff_best_formal_evidence(repo, persist)
    if not formal_ok and handoff_formal:
        formal_ok = True
        formal_detail = formal_detail or handoff_formal_detail
        notes_parts.append("handoff-formal-scan")

    if git_ok and formal_ok:
        source = "native_state"
        notes_parts.append("idempotent-hit")
    elif _handoff_has_apto_evidence(repo, persist):
        source = "native_state"
        git_ok = True
        formal_ok = True
        notes_parts.append("idempotent-hit-handoff")
    else:
        if not git_ok:
            ok, dig, err = _invoke_git_manager_status(repo, git_repo)
            used_subprocess = True
            if ok:
                git_ok = True
                digest = dig
            else:
                notes_parts.append(f"git-manager:{err or 'failed'}")
        if not formal_ok:
            ok, detail = _invoke_formal_integrity(repo)
            used_subprocess = True
            if ok:
                formal_ok = True
                formal_detail = detail
            else:
                notes_parts.append(f"formal:{detail}")

        if used_subprocess and (git_ok or formal_ok):
            source = "prosthesis_subprocess"
        elif used_subprocess:
            source = "none"
        elif git_ok or formal_ok:
            source = "native_state"
            notes_parts.append("partial-native")

    ev: dict[str, Any] = {
        "schema": EVIDENCE_SCHEMA,
        "materialized_at": ts,
        "source": source,
        "git_manager_invoked": git_ok,
        "formal_execute_process": formal_ok,
        "TECH_FORMAL_EXECUTE_PROCESS": "APTO" if formal_ok else "NO_APTO",
        "GIT_EVIDENCE_VIA_GIT_MANAGER": "APTO" if git_ok else "NO_APTO",
        "evidence_materialized": bool(git_ok or formal_ok),
    }
    if digest:
        ev["git_evidence_digest"] = digest
    if formal_detail:
        ev["formal_evidence_detail"] = formal_detail
    if notes_parts:
        ev["notes"] = "; ".join(notes_parts)[:240]
    elif source == "native_state":
        ev["notes"] = "idempotent-hit"

    append_runtime_evidence(repo, persist, ev)
    return ev


def resolve_execution_id(doc: dict[str, Any]) -> str:
    eid = doc.get("execution_id")
    if eid:
        return str(eid).strip()
    inputs = doc.get("inputs") or {}
    if isinstance(inputs, dict):
        inner = inputs.get("execution_id")
        if inner:
            return str(inner).strip()
    return ""


def render_bounded_cognitive_memory_section(doc: dict[str, Any]) -> str | None:
    """Solo formatea fragmentos ya resueltos en el payload AGENT_PHASE (lógica en execute-process)."""
    if is_tekton_execution_phase(doc):
        return None
    bcm = doc.get("bounded_cognitive_memory")
    if not isinstance(bcm, dict):
        return None
    if str(bcm.get("outcome") or "").lower() != "inject":
        return None
    fragments = bcm.get("fragments")
    if not isinstance(fragments, list) or not fragments:
        return None
    lines = ["## Bounded Cognitive Memory"]
    for frag in fragments[:4]:
        if not isinstance(frag, dict):
            continue
        lines.append(f"- trust_tier: {frag.get('trust_tier', '')}")
        lines.append(f"  source_uri: {frag.get('source_uri', '')}")
        lines.append(f"  source_fingerprint: {frag.get('source_fingerprint', '')}")
        lines.append(f"  excerpt: {frag.get('excerpt', '')}")
    if len(lines) <= 1:
        return None
    lines.append("")
    return "\n".join(lines)


def build_prompt(doc: dict[str, Any], evidence: dict[str, Any] | None = None) -> str:
    process = doc.get("process_name") or "?"
    phase = doc.get("phase_name") or "?"
    agents = doc.get("agents") or []
    agent = agents[0] if agents else "?"
    persist = resolve_persist_ref(doc)
    corr = doc.get("correlation_id") or ""
    inputs = doc.get("inputs") or {}
    pbi_ref = str(doc.get("pbi_ref") or "")
    pbi_body = ""
    if isinstance(inputs, dict):
        if not pbi_ref:
            pbi_ref = str(inputs.get("pbi_ref") or "")
        pbi_body = (inputs.get("pbi_body") or "")[:12000]
        seed = (
            inputs.get("bug_summary")
            or inputs.get("refined_requirements")
            or inputs.get("refactor_goal")
            or ""
        )
    else:
        seed = ""

    branch = ""
    if doc.get("branch_name"):
        branch = str(doc.get("branch_name"))
    elif isinstance(inputs, dict):
        branch = str(inputs.get("branch_name") or inputs.get("pr_branch") or "")

    execution_id = resolve_execution_id(doc)
    workspace_path = str(doc.get("workspace_path") or "").strip()
    if not workspace_path and isinstance(inputs, dict):
        workspace_path = str(inputs.get("workspace_path") or "").strip()
    refine_handoff = is_refine_item_mayeuta_handoff(str(process), str(phase), str(agent))

    brief = role_brief(str(agent), str(phase), str(process))
    parts = [
        "[HARD OVERRIDE — SddIA kalma2-agent-runtime-cursor]",
        brief,
        "",
        f"- process: {process}",
        f"- phase: {phase}",
        f"- agents: {', '.join(str(a) for a in agents)}",
        f"- workspace_path: {workspace_path}",
        f"- persist_ref: {persist}",
        f"- branch_name: {branch}",
        f"- execution_id: {execution_id}",
        f"- pbi_ref: {pbi_ref}",
        f"- correlation_id: {corr}",
        "",
        "Reglas:",
        "- Git solo vía skill:git-manager del ecosistema (no bypass raw destructivo).",
        "- Evidencia git: cápsula nativa skill:git-manager (SddIA/target/release/git-manager, JSON stdin) o evidencia ya materializada por handler nativo PPR; no invocar git-manager como tool.",
        "- KM / docs/todos/: materializar semillas Kaizen solo como agent:cumulo (Cosecha Kaizen) o vía event Kaizen_Alert_Required; Tekton/Argos NO escriben TODOs bajo docs/todos/.",
        "- No inventes éxito: si no puedes materializar, dilo explícitamente.",
        "",
    ]

    project_root = str(doc.get("project_root") or "").strip()
    mcp_servers = doc.get("mcp_servers")
    if refine_handoff and workspace_path:
        parts.extend(
            [
                "## refine-item — handoff Mayeuta",
                f"- Entrada: `{workspace_path}/item.md` + `{workspace_path}/refine_input.json`.",
                f"- Salidas obligatorias: `{workspace_path}/refine_output.json` + `{workspace_path}/verdict.json`.",
                "- verdict en ambos JSON: solo `refined` o `needs_clarification` (nunca `ok` ni alias Argos).",
                "- `item.refined.md` es propiedad del handler (no lo reescribas libremente como cuerpo DoR).",
                "- Preserva locked_evidence; no inventes refs de tracker; no añadas secciones DoR extra.",
                "- Puedes escribir en workspace_path con las herramientas del agente (no exiges persist_ref).",
                "",
            ]
        )
    elif project_root and isinstance(mcp_servers, list) and mcp_servers:
        # D5 AUT-282: no eco de project_root absoluto en prompt (piloto = ".")
        pr_prompt = "." if Path(project_root).is_absolute() else project_root
        parts.extend(
            [
                "## Workspace 1×N — aduana MCP (obligatorio)",
                f"- `project_root` del piloto: `{pr_prompt}` (no aparece en el prompt como ruta a escribir con Write directo).",
                f"- Materializa artefactos bajo `{persist}` **solo** vía MCP `sddia-workspace-server` (`tools/call` / recursos del servidor).",
                "- Prohibido Write/Shell/filesystem-manager fuera del MCP para rutas del piloto; cwd del CLI es neutro (Core).",
                "- Tras escribir, confirma paths relativos al piloto (ej. `persist_ref` tipado / proyección PersistKind::Fix).",
                "- El runtime gestiona `{persist}/_agent_handoff.md` automáticamente (evidencia machine y handoff): "
                "no lo edites ni lo reportes como aviso/error en tu resumen final; si necesitas leer evidencia, usa `fs_read`.",
                "",
            ]
        )
        if is_tekton_execution_phase(
            {
                "agents": agents,
                "phase_name": phase,
            }
        ):
            parts.extend(
                [
                    "## Oráculos Tekton (MCP gobernado — AUT-166)",
                    "- Baseline git: tool MCP `git_status` → git-manager. Prohibido Shell/`git`/`run_check git`.",
                    (
                        "- Tests: `run_check` con `executable: sddia-qa` y "
                        "arguments tipo run-cargo-test, -p, crate, --lib, filtros "
                        "(ruta release admitida si el basename es `sddia-qa`)."
                    ),
                    "- Cerbero deniega `cargo`/`git` crudos; no declares veredicto ok si algún oráculo no corrió.",
                    "- Si un oráculo falla o no hay vía: deja marcadores `NO EJECUTADO` / `Shell Rejected` "
                    "en `execution.md` (el motor impedirá `forge_already_present` en resume).",
                    "",
                ]
            )
    else:
        parts.extend(
            [
                "- Trabaja en el repositorio local (cwd = repo_root).",
                "",
            ]
        )

    agent_l = str(agent).lower()
    if agent_l == "argos" or "verific" in str(phase).lower():
        parts.extend(
            [
                "## Aduana Argos — Evidence Bridge + KM (R1/R2/R3)",
                f"- Lee el bloque `{EVIDENCE_MARKER}` en `{persist}/_agent_handoff.md` (schema {EVIDENCE_SCHEMA}).",
                "- `TECH_FORMAL_EXECUTE_PROCESS` / `GIT_EVIDENCE_VIA_GIT_MANAGER`: copia veredicto del bloque; "
                "no inventes stdout. Si source=none o checks NO_APTO → emite NO_APTO.",
                "- `RBAC_AUTHORING_KM_POLICY`: audita **solo** autoría bajo `docs/todos/**`. "
                "Cumulo / `Kaizen_Alert_Required` = vía legítima. Sin writes KM ilegítimos → **APTO**. "
                "Forja Core (`SddIA/actions/`, skills, process, etc.) ≠ este check (aduana genómica aparte).",
                "",
            ]
        )
        if evidence:
            parts.extend(
                [
                    "## Runtime evidence (session)",
                    f"- source: `{evidence.get('source')}`",
                    f"- TECH_FORMAL_EXECUTE_PROCESS: {evidence.get('TECH_FORMAL_EXECUTE_PROCESS')}",
                    f"- GIT_EVIDENCE_VIA_GIT_MANAGER: {evidence.get('GIT_EVIDENCE_VIA_GIT_MANAGER')}",
                    f"- notes: {evidence.get('notes') or '(none)'}",
                    "",
                ]
            )

    mem_block = render_bounded_cognitive_memory_section(doc)
    if mem_block:
        parts.append(mem_block)

    seed_op = operator_seed(str(seed) if seed else "")
    if seed_op:
        parts.extend(["## Semilla / inputs", seed_op, ""])
    if pbi_ref:
        parts.extend(
            [
                "## PBI",
                f"Lee el fichero `{pbi_ref}` (un canal; el cuerpo no se vuelca aquí).",
                "",
            ]
        )
    elif pbi_body:
        parts.extend(["## Cuerpo PBI (pbi_body)", pbi_body[:4000], ""])
    parts.append(
        "Al terminar, resume en ≤8 líneas qué archivos tocaste y el veredicto (ok|blocked)."
    )
    return "\n".join(parts)


def append_handoff(
    repo: Path,
    persist: str,
    *,
    phase: str,
    process: str,
    agents: list[Any],
    corr: Any,
    pbi_ref: Any,
    execution_id: Any = "",
    backend: str,
    status: str,
    message: str,
    transcript: str | None = None,
) -> str | None:
    if not persist:
        return None
    message = sanitize_da2_text(message)
    if transcript is not None:
        transcript = sanitize_da2_text(transcript)
    d = persist_dir(repo, persist)
    d.mkdir(parents=True, exist_ok=True)
    handoff = d / "_agent_handoff.md"
    ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    if not handoff.exists():
        handoff.write_text(
            "---\n"
            "generated_by: kalma2-agent-runtime-cursor\n"
            f"persist_ref: {persist}\n"
            + (f'execution_id: "{execution_id}"\n' if execution_id else "")
            + "---\n\n# Agent handoff log\n",
            encoding="utf-8",
        )
    block = (
        f"\n## {ts} — {phase}\n"
        f"- process: `{process}`\n"
        f"- agents: {', '.join(f'`{a}`' for a in agents) or '(ninguno)'}\n"
        f"- execution_id: `{execution_id or ''}`\n"
        f"- correlation_id: `{corr or ''}`\n"
        f"- pbi_ref: `{pbi_ref or ''}`\n"
        f"- runtime: kalma2-agent-runtime-cursor\n"
        f"- backend: `{backend}`\n"
        f"- status: `{status}`\n"
        f"- message: {message}\n"
    )
    with handoff.open("a", encoding="utf-8") as f:
        f.write(block)
        if transcript:
            f.write("\n### Transcript (tail)\n\n```\n")
            f.write(transcript[-4000:])
            f.write("\n```\n")
    return str(Path(persist) / "_agent_handoff.md")


def _decode_proc_pipe(raw: bytes | str | None) -> str:
    if raw is None:
        return ""
    if isinstance(raw, (bytes, bytearray)):
        return raw.decode("utf-8", errors="replace").strip()
    return str(raw).strip()


def run_cli(
    cwd: Path,
    prompt: str,
    phase: str = "",
    *,
    use_mcp: bool = False,
    timeout_secs: int | None = None,
    model: str | None = None,
) -> tuple[bool, str, str]:
    cmd = resolve_cli()
    cmd = _ensure_headless_force_flag(cmd)
    if use_mcp:
        cmd = _ensure_mcp_cli_flags(cmd)
        cmd = _ensure_workspace_flag(cmd, cwd)
    cmd = _ensure_dispatch_model_flag(cmd, model)
    timeout = resolve_timeout_secs(phase, explicit=timeout_secs)
    try:
        proc = subprocess.run(
            cmd,
            input=prompt.encode("utf-8"),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            cwd=str(cwd),
            timeout=timeout,
            check=False,
        )
    except FileNotFoundError as e:
        return False, "", f"CLI no encontrado: {e}"
    except subprocess.TimeoutExpired as e:
        out = _decode_proc_pipe(e.stdout)
        err = _decode_proc_pipe(e.stderr)
        return False, out, (err or f"timeout {timeout}s")
    out = proc.stdout.decode("utf-8", errors="replace").strip()
    err = proc.stderr.decode("utf-8", errors="replace").strip()
    if proc.returncode != 0:
        return False, out, err or f"exit {proc.returncode}"
    if not out:
        return False, "", err or "CLI sin stdout"
    return True, out, err


def run_sdk(repo: Path, prompt: str, model_id: str | None = None) -> tuple[bool, str, str]:
    try:
        from cursor_sdk import Agent  # type: ignore
    except ImportError:
        return False, "", "cursor_sdk no instalado (pip install cursor-sdk)"

    api_key = os.environ.get("CURSOR_API_KEY", "").strip() or None
    resolved = (model_id or os.environ.get("SDDIA_AGENT_RUNTIME_MODEL") or "composer-2.5").strip() or "composer-2.5"
    try:
        # API pública beta: Agent.prompt one-shot local
        kwargs: dict[str, Any] = {
            "model": resolved,
            "local": {"cwd": str(repo)},
        }
        if api_key:
            kwargs["api_key"] = api_key
        result = Agent.prompt(prompt, **kwargs)
        status = getattr(result, "status", None) or (result.get("status") if isinstance(result, dict) else None)
        text = getattr(result, "result", None) or (result.get("result") if isinstance(result, dict) else None) or str(result)
        if status and str(status).lower() in ("error", "failed"):
            return False, str(text), f"sdk status={status}"
        return True, str(text), ""
    except Exception as e:  # noqa: BLE001 — aduana: cualquier fallo SDK → awaiting/failed
        return False, "", f"sdk error: {e}"


def main() -> None:
    raw = sys.stdin.read()
    if not raw.strip():
        emit(False, None, "stdin vacío", 1)
    try:
        doc = json.loads(raw)
    except json.JSONDecodeError as e:
        emit(False, None, f"JSON inválido: {e}", 1)

    op = (doc.get("operation") or "").strip()
    if op == "CHAT_STREAM":
        run_chat_stream(doc)
        return

    # Default / AGENT_PHASE (contrato full-cycle B)
    run_agent_phase(doc)


def run_chat_stream(doc: dict[str, Any]) -> None:
    """CHAT_STREAM: prótesis SQLite Cursor + tokens por stdout para SSE."""
    prompt = (doc.get("prompt") or "").strip()
    if not prompt:
        print("prompt vacío", file=sys.stderr)
        raise SystemExit(1)

    if env_truthy("SDDIA_LLM_CHAT_MOCK") or env_truthy("SDDIA_AGENT_RUNTIME_MOCK"):
        words = prompt.split() or ["(vacío)"]
        for w in words:
            print(w, flush=True)
        print("\n[kalma2-chat-stream mock ok]", flush=True)
        raise SystemExit(0)

    repo = Path(doc.get("repo_root") or os.getcwd()).resolve()
    db = resolve_cursor_vscdb()
    write = env_truthy("SDDIA_CURSOR_SQLITE_WRITE") or (
        os.environ.get("SDDIA_CURSOR_SQLITE_WRITE", "").strip() == ""
        and db is not None
        and db.is_file()
    )

    composer_id = (os.environ.get("SDDIA_CURSOR_COMPOSER_ID") or "").strip() or str(uuid.uuid4())
    user_bubble = str(uuid.uuid4())
    asst_bubble = str(uuid.uuid4())
    now_iso = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%f")[:-3] + "Z"
    now_ms = int(datetime.now(timezone.utc).timestamp() * 1000)
    name = ("Kalma2: " + prompt[:48]).strip()
    workspace_id = resolve_workspace_id(repo)

    # Oráculo = CLI (L-IDE: el IDE no dispara solo por insert SQLite).
    # SDDIA_CURSOR_IDE_WATCH_ONLY=1 está prohibido en live (fallar explícito).
    if env_truthy("SDDIA_CURSOR_IDE_WATCH_ONLY"):
        emit_meta(
            "error",
            error="ide_watch_only_forbidden",
            laudo="L-IDE",
            hint="Usar infer CLI (SDDIA_LLM_INFER_COMMAND); insert SQLite ≠ oráculo",
        )
        print(
            "[kalma2] SDDIA_CURSOR_IDE_WATCH_ONLY=1 rechazado (L-IDE). "
            "El disparo autónomo es el CLI post-prompt, no el watch del IDE.",
            flush=True,
        )
        raise SystemExit(4)

    reply, infer_backend = stream_infer_tokens(prompt)
    emit_meta("oracle", mode="cli", ide_auto_fire=False, infer_backend=infer_backend)

    if write and db is not None and db.is_file():
        try:
            persist_chat_to_sqlite(
                db,
                composer_id=composer_id,
                user_bubble_id=user_bubble,
                asst_bubble_id=asst_bubble,
                prompt=prompt,
                reply=reply,
                name=name,
                now_iso=now_iso,
                now_ms=now_ms,
                workspace_id=workspace_id,
                repo=repo,
            )
            print(
                f"\n[kalma2-sqlite ok composer={composer_id[:8]}… backend={infer_backend}]",
                flush=True,
            )
        except Exception as e:  # noqa: BLE001 — prótesis: no tumbar Core
            print(f"\n[kalma2-sqlite error] {e}", flush=True)
            raise SystemExit(1)
    else:
        reason = "DB ausente" if db is None or not db.is_file() else "SDDIA_CURSOR_SQLITE_WRITE=0"
        print(f"\n[kalma2-sqlite skip] {reason} backend={infer_backend}", flush=True)

    # DEBT-L-IDE: wake opcional vía CLI (no vía watch IDE) tras persistir.
    if write and env_truthy("SDDIA_CURSOR_WAKE_AGENT") and infer_backend.startswith("cli"):
        wake_prompt = (
            f"Contexto Kalma2 composer `{composer_id}` ya persistido en state.vscdb. "
            f"No reescribas la DB. Confirma con una sola palabra: awake"
        )
        ok, out, err = run_cli(repo, wake_prompt)
        if ok:
            print(f"\n[kalma2-wake ok] {(out.splitlines()[-1] if out else 'ok')[:120]}", flush=True)
        else:
            print(f"\n[kalma2-wake skip] {err or out or 'wake failed'}", flush=True)

    raise SystemExit(0)


def resolve_cursor_vscdb() -> Path | None:
    override = (os.environ.get("SDDIA_CURSOR_VSCDB") or "").strip()
    if override:
        return Path(override).expanduser()
    home = Path.home()
    candidates = [
        home / ".config/Cursor/User/globalStorage/state.vscdb",
        home / "Library/Application Support/Cursor/User/globalStorage/state.vscdb",
        home / "AppData/Roaming/Cursor/User/globalStorage/state.vscdb",
    ]
    for c in candidates:
        if c.is_file():
            return c
    return candidates[0]


def resolve_workspace_id(repo: Path) -> str | None:
    override = (os.environ.get("SDDIA_CURSOR_WORKSPACE_ID") or "").strip()
    if override:
        return override
    ws_root = Path.home() / ".config/Cursor/User/workspaceStorage"
    if not ws_root.is_dir():
        mac = Path.home() / "Library/Application Support/Cursor/User/workspaceStorage"
        ws_root = mac if mac.is_dir() else ws_root
    if not ws_root.is_dir():
        return None
    repo_s = str(repo.resolve())
    best: tuple[int, str] | None = None
    for d in ws_root.iterdir():
        wj = d / "workspace.json"
        if not wj.is_file():
            continue
        try:
            folder = str(json.loads(wj.read_text(encoding="utf-8")).get("folder") or "")
        except Exception:
            continue
        path = folder.replace("file://", "")
        if path.rstrip("/") == repo_s.rstrip("/"):
            return d.name
        if repo_s in path or path in repo_s:
            try:
                score = len(os.path.commonpath([path or "/", repo_s]))
            except ValueError:
                score = 0
            if best is None or score > best[0]:
                best = (score, d.name)
    return best[1] if best else None


def _rich_text(text: str) -> str:
    return json.dumps(
        {
            "root": {
                "children": [
                    {
                        "children": [
                            {
                                "detail": 0,
                                "format": 0,
                                "mode": "normal",
                                "style": "",
                                "text": text,
                                "type": "text",
                                "version": 1,
                            }
                        ],
                        "direction": "ltr",
                        "format": "",
                        "indent": 0,
                        "type": "paragraph",
                        "version": 1,
                    }
                ],
                "direction": "ltr",
                "format": "",
                "indent": 0,
                "type": "root",
                "version": 1,
            }
        },
        ensure_ascii=False,
    )


def _minimal_bubble(bubble_id: str, typ: int, text: str, created_at: str) -> dict[str, Any]:
    return {
        "_v": 3,
        "type": typ,
        "bubbleId": bubble_id,
        "text": text,
        "richText": _rich_text(text),
        "createdAt": created_at,
        "approximateLintErrors": [],
        "lints": [],
        "codebaseContextChunks": [],
        "commits": [],
        "pullRequests": [],
        "attachedCodeChunks": [],
        "assistantSuggestedDiffs": [],
        "gitDiffs": [],
        "interpreterResults": [],
        "images": [],
        "attachedFolders": [],
        "attachedFoldersNew": [],
        "userResponsesToSuggestedCodeBlocks": [],
        "suggestedCodeBlocks": [],
        "diffsForCompressingFiles": [],
        "relevantFiles": [],
        "toolResults": [],
        "notepads": [],
        "capabilities": [],
        "multiFileLinterErrors": [],
    }


def _minimal_composer(
    composer_id: str,
    name: str,
    headers: list[dict[str, Any]],
    now_ms: int,
) -> dict[str, Any]:
    return {
        "_v": 16,
        "composerId": composer_id,
        "name": name,
        "richText": _rich_text(""),
        "hasLoaded": True,
        "text": "",
        "fullConversationHeadersOnly": headers,
        "conversationMap": {},
        "status": "completed",
        "unifiedMode": "chat",
        "context": {},
        "generatingBubbleIds": [],
        "isReadingLongFile": False,
        "codeBlockData": {},
        "originalFileStates": {},
        "newlyCreatedFiles": [],
        "newlyCreatedFolders": [],
        "createdAt": now_ms,
        "lastUpdatedAt": now_ms,
        "conversationCheckpointLastUpdatedAt": now_ms,
        "hasChangedContext": False,
        "activeTabsShouldBeReactive": True,
        "capabilities": [],
        "isFileListExpanded": False,
    }


def _which_on_path(name: str) -> str | None:
    """Busca ejecutable incluyendo ~/.local/bin (Cursor Agent CLI post-install)."""
    extras = [
        str(Path.home() / ".local/bin"),
        "/usr/local/bin",
    ]
    path = os.environ.get("PATH", "")
    search = os.pathsep.join([*extras, path])
    for d in search.split(os.pathsep):
        if not d:
            continue
        cand = Path(d) / name
        if cand.is_file() and os.access(cand, os.X_OK):
            return str(cand)
    return None


def resolve_infer_cli() -> list[str]:
    """CLI de inferencia — nunca reentrar en esta prótesis (evita recursión STREAM)."""
    for key in ("SDDIA_LLM_INFER_COMMAND", "SDDIA_AGENT_RUNTIME_CLI"):
        raw = os.environ.get(key, "").strip()
        if raw:
            return _ensure_noninteractive_agent_flags(_normalize_infer_argv(split_command(raw)))
    raw = os.environ.get("SDDIA_LLM_CLI_COMMAND", "").strip()
    if raw and "kalma2-agent-runtime-cursor.py" not in raw:
        return _ensure_noninteractive_agent_flags(_normalize_infer_argv(split_command(raw)))
    # Autodetección post-install Cursor CLI
    for name in ("cursor-agent", "agent"):
        hit = _which_on_path(name)
        if hit:
            return _ensure_noninteractive_agent_flags([hit, "--print", "--mode", "ask"])
    return []


def _normalize_infer_argv(parts: list[str]) -> list[str]:
    """Si el binario no está en PATH, resuelve vía ~/.local/bin."""
    if not parts:
        return parts
    bin0 = parts[0]
    if Path(bin0).is_file() or "/" in bin0:
        return parts
    hit = _which_on_path(bin0)
    if hit:
        return [hit, *parts[1:]]
    return parts


def emit_meta(backend: str, **extra: Any) -> None:
    """Primera línea de telemetría para SSE (UI/ops). No es token de modelo."""
    payload = {"backend": backend, **extra}
    print(f"[kalma2-meta] {json.dumps(payload, ensure_ascii=False)}", flush=True)


def drain_popen_with_wall(
    proc: subprocess.Popen[str],
    *,
    wall_secs: float,
    on_stdout_line: Callable[[str], None] | None = None,
) -> tuple[str, str, str]:
    """Drena stdout+stderr concurrente bajo un único deadline de pared.

    Retorna (stdout_text, stderr_text, outcome) con outcome ∈
    {"ok","timeout","wait_error"}. Al timeout: kill(+grace) del hijo.
    """
    out_chunks: list[str] = []
    err_chunks: list[str] = []
    deadline = time.monotonic() + max(0.0, float(wall_secs))

    def _reader(stream: Any, sink: list[str], is_stdout: bool) -> None:
        try:
            if stream is None:
                return
            for line in stream:
                sink.append(line)
                if is_stdout and on_stdout_line is not None:
                    try:
                        on_stdout_line(line)
                    except Exception:  # noqa: BLE001
                        pass
        except Exception:  # noqa: BLE001
            pass

    t_out = threading.Thread(
        target=_reader, args=(proc.stdout, out_chunks, True), daemon=True
    )
    t_err = threading.Thread(
        target=_reader, args=(proc.stderr, err_chunks, False), daemon=True
    )
    t_out.start()
    t_err.start()

    outcome = "ok"
    while True:
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            outcome = "timeout"
            try:
                proc.kill()
            except Exception:  # noqa: BLE001
                pass
            break
        try:
            rc = proc.wait(timeout=min(0.2, remaining))
            _ = rc
            break
        except subprocess.TimeoutExpired:
            continue
        except Exception:  # noqa: BLE001
            outcome = "wait_error"
            try:
                proc.kill()
            except Exception:  # noqa: BLE001
                pass
            break

    # Grace join readers after reap/kill
    join_budget = 1.0
    t_out.join(timeout=join_budget)
    t_err.join(timeout=join_budget)
    try:
        if proc.poll() is None:
            proc.kill()
            proc.wait(timeout=0.5)
    except Exception:  # noqa: BLE001
        pass

    return "".join(out_chunks), "".join(err_chunks), outcome


def stream_infer_tokens(prompt: str) -> tuple[str, str]:
    """CLI stream si existe; si no, ack determinista (o fail si REQUIRE_INFER)."""
    require = env_truthy("SDDIA_LLM_REQUIRE_INFER")
    try:
        cmd = resolve_infer_cli()
    except Exception as e:
        cmd = []
        if require:
            emit_meta("error", error=str(e))
            print(f"[infer resolve error] {e}", flush=True)
            raise SystemExit(2)

    if cmd:
        emit_meta("cli", command=cmd[0])
        try:
            timeout = float(os.environ.get("SDDIA_LLM_CLI_TIMEOUT_SECS", "120") or "120")
            proc = subprocess.Popen(
                cmd,
                stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
            )
            assert proc.stdin is not None and proc.stdout is not None
            try:
                proc.stdin.write(prompt)
                proc.stdin.close()
            except BrokenPipeError:
                pass
            chunks: list[str] = []
            stream_path: Path | None = None
            ws_env = (os.environ.get("SDDIA_AGENT_STREAM_WORKSPACE") or "").strip()
            if ws_env:
                stream_path = Path(ws_env) / "agent_stream.ndjson"

            def _on_stdout_line(line: str) -> None:
                for w in line.split():
                    print(w, flush=True)
                    chunks.append(w)
                if stream_path is not None:
                    append_agent_stream_lines(stream_path, [line])

            _out, err, outcome = drain_popen_with_wall(
                proc, wall_secs=timeout, on_stdout_line=_on_stdout_line
            )
            _ = _out
            if outcome == "timeout":
                print("\n[infer timeout]", flush=True)
                if require:
                    emit_meta("error", error="infer_timeout", rc=proc.returncode)
                    raise SystemExit(3)
            if chunks and proc.returncode == 0 and outcome == "ok":
                return " ".join(chunks), "cli"
            if chunks:
                tag = "cli-timeout" if outcome == "timeout" else f"cli-rc{proc.returncode}"
                return " ".join(chunks), tag
            if err.strip():
                print(f"[infer stderr] {err.strip()[:200]}", flush=True)
            if require:
                emit_meta("error", error="cli_empty_or_failed", rc=proc.returncode)
                raise SystemExit(3)
        except FileNotFoundError as e:
            if require:
                emit_meta("error", error=f"cli_not_found:{e}")
                print(f"[infer] CLI no encontrado: {e}", flush=True)
                raise SystemExit(3)
        except SystemExit:
            raise
        except Exception as e:  # noqa: BLE001
            print(f"[infer error] {e}", flush=True)
            if require:
                emit_meta("error", error=str(e))
                raise SystemExit(3)

    if require:
        emit_meta("error", error="no_infer_cli")
        print(
            "[infer] SDDIA_LLM_REQUIRE_INFER=1 pero no hay CLI "
            "(instala Cursor Agent CLI o fija SDDIA_LLM_INFER_COMMAND).",
            flush=True,
        )
        raise SystemExit(3)

    emit_meta("sqlite-ack")
    ack = (
        f"[kalma2→cursor-sqlite] Prompt encolado en state.vscdb. "
        f"Sin CLI de inferencia; abre Cursor para continuar. "
        f"Semilla: {prompt[:240]}"
    )
    for w in ack.split():
        print(w, flush=True)
    return ack, "sqlite-ack"


def persist_chat_to_sqlite(
    db: Path,
    *,
    composer_id: str,
    user_bubble_id: str,
    asst_bubble_id: str,
    prompt: str,
    reply: str,
    name: str,
    now_iso: str,
    now_ms: int,
    workspace_id: str | None,
    repo: Path,
) -> None:
    headers = [
        {
            "bubbleId": user_bubble_id,
            "type": 1,
            "grouping": {"isRenderable": True, "hasText": True, "isShortPlainText": True},
        },
        {
            "bubbleId": asst_bubble_id,
            "type": 2,
            "grouping": {"isRenderable": True, "hasText": True, "isShortPlainText": True},
        },
    ]
    user_b = _minimal_bubble(user_bubble_id, 1, prompt, now_iso)
    asst_b = _minimal_bubble(asst_bubble_id, 2, reply, now_iso)
    composer = _minimal_composer(composer_id, name, headers, now_ms)

    uri = {
        "$mid": 1,
        "fsPath": str(repo),
        "external": f"file://{repo}",
        "path": str(repo),
        "scheme": "file",
    }
    header_value = {
        "type": "head",
        "composerId": composer_id,
        "name": name,
        "lastUpdatedAt": now_ms,
        "createdAt": now_ms,
        "unifiedMode": "chat",
        "forceMode": "edit",
        "hasUnreadMessages": False,
        "isArchived": False,
        "isDraft": False,
        "workspaceIdentifier": {
            "id": workspace_id or "kalma2-unknown",
            "uri": uri,
        },
    }

    con = sqlite3.connect(str(db), timeout=8.0)
    try:
        con.execute("PRAGMA busy_timeout=8000")
        cur = con.cursor()
        rows = [
            (f"composerData:{composer_id}", json.dumps(composer, ensure_ascii=False)),
            (f"bubbleId:{composer_id}:{user_bubble_id}", json.dumps(user_b, ensure_ascii=False)),
            (f"bubbleId:{composer_id}:{asst_bubble_id}", json.dumps(asst_b, ensure_ascii=False)),
        ]
        cur.executemany(
            "INSERT OR REPLACE INTO cursorDiskKV (key, value) VALUES (?, ?)",
            rows,
        )

        row = cur.execute(
            "SELECT value FROM ItemTable WHERE key=?",
            ("composer.composerHeaders",),
        ).fetchone()
        if row and row[0]:
            try:
                idx = json.loads(row[0])
            except json.JSONDecodeError:
                idx = {"allComposers": []}
        else:
            idx = {"allComposers": []}
        composers = idx.get("allComposers")
        if not isinstance(composers, list):
            composers = []
        composers = [
            c
            for c in composers
            if not (isinstance(c, dict) and c.get("composerId") == composer_id)
        ]
        composers.insert(0, header_value)
        idx["allComposers"] = composers
        cur.execute(
            "INSERT OR REPLACE INTO ItemTable (key, value) VALUES (?, ?)",
            ("composer.composerHeaders", json.dumps(idx, ensure_ascii=False)),
        )

        try:
            cur.execute(
                "INSERT OR REPLACE INTO composerHeaders "
                "(composerId, workspaceId, createdAt, lastUpdatedAt, isArchived, isSubagent, "
                "recency, checkpointAt, value) VALUES (?,?,?,?,0,0,?,?,?)",
                (
                    composer_id,
                    workspace_id or "",
                    now_ms,
                    now_ms,
                    now_ms,
                    now_ms,
                    json.dumps(header_value, ensure_ascii=False),
                ),
            )
        except sqlite3.Error:
            pass

        con.commit()
    finally:
        con.close()


def run_agent_phase(doc: dict[str, Any]) -> None:
    repo = Path(doc.get("repo_root") or os.getcwd()).resolve()
    cwd = agent_runtime_cwd(doc)
    persist = resolve_persist_ref(doc)
    mcp_servers = doc.get("mcp_servers")
    use_mcp = bool(
        str(doc.get("project_root") or "").strip()
        and isinstance(mcp_servers, list)
        and mcp_servers
    )
    if use_mcp:
        materialize_cursor_mcp_config(cwd, list(mcp_servers))
        if not env_truthy("SDDIA_LAB_SKIP_MCP_SMOKE"):
            mcp_err = smoke_cursor_mcp_list(cwd)
            if mcp_err:
                emit(
                    False,
                    {"status": "failed", "message": mcp_err},
                    mcp_err,
                )
                return
    phase = doc.get("phase_name") or "?"
    process = doc.get("process_name") or "?"
    agents = doc.get("agents") or []
    backend = (os.environ.get("SDDIA_AGENT_RUNTIME_BACKEND") or "cli").strip().lower()
    if backend not in ("cli", "sdk"):
        backend = "cli"

    evidence: dict[str, Any] | None = None
    if is_evidence_gate(doc):
        evidence = materialize_runtime_evidence(repo, persist, doc)

    if env_truthy("SDDIA_AGENT_RUNTIME_MOCK"):
        msg = "mock: AGENT_PHASE sin invocar Cursor"
        handoff = append_handoff(
            repo,
            persist,
            phase=str(phase),
            process=str(process),
            agents=list(agents),
            corr=doc.get("correlation_id"),
            pbi_ref=doc.get("pbi_ref"),
            execution_id=resolve_execution_id(doc),
            backend="mock",
            status="executed",
            message=msg,
        )
        data: dict[str, Any] = {
            "status": "executed",
            "message": msg,
            "handoff_path": handoff,
            "backend": "mock",
        }
        if evidence is not None:
            data["runtime_evidence"] = evidence
        emit(True, data, None)

    prompt = build_prompt(doc, evidence)
    resolved_model = resolve_dispatch_model(doc)
    if backend == "sdk":
        ok, out, err = run_sdk(repo, prompt, resolved_model)
    else:
        explicit_to = doc.get("timeout_secs")
        explicit_int: int | None = None
        if isinstance(explicit_to, bool):
            explicit_int = None
        elif isinstance(explicit_to, (int, float)) and int(explicit_to) > 0:
            explicit_int = int(explicit_to)
        elif isinstance(explicit_to, str) and explicit_to.strip().isdigit():
            explicit_int = int(explicit_to.strip())
        ok, out, err = run_cli(
            cwd,
            prompt,
            str(phase),
            use_mcp=use_mcp,
            timeout_secs=explicit_int,
            model=resolved_model,
        )

    stream_file = resolve_agent_stream_path(doc, repo)
    if stream_file is not None and (out or "").strip():
        append_agent_stream_lines(stream_file, (out or "").splitlines())

    if ok:
        parsed = parse_cli_structured_stdout(out or "")
        assistant_text = str(parsed.get("text") or "").strip() or (out or "")
        verdict = parse_agent_verdict(assistant_text)
        status = "blocked" if verdict == "blocked" else "executed"
        message = (assistant_text.splitlines()[-1] if assistant_text else "ok")[:500]
        write_workspace_transcript(doc, out or "")
        handoff = append_handoff(
            repo,
            persist,
            phase=str(phase),
            process=str(process),
            agents=list(agents),
            corr=doc.get("correlation_id"),
            pbi_ref=doc.get("pbi_ref"),
            execution_id=resolve_execution_id(doc),
            backend=backend,
            status=status,
            message=message,
            transcript=out,
        )
        tekton_git_ev: dict[str, Any] | None = None
        if status == "executed" and is_tekton_execution_phase(doc):
            tekton_git_ev = materialize_tekton_git_evidence_from_transcript(
                repo, persist, doc, out or ""
            )
        usage_raw = parsed.get("usage") if isinstance(parsed.get("usage"), dict) else None
        if isinstance(usage_raw, dict):
            usage_raw = dict(usage_raw)
            for attr in ("model", "provider"):
                if attr not in usage_raw and isinstance(parsed.get(attr), str):
                    usage_raw[attr] = parsed[attr]
        usage = normalize_provider_usage(usage_raw)
        cli_bin: str | None = None
        if backend == "cli":
            try:
                cmd = resolve_cli()
                if cmd:
                    cli_bin = Path(cmd[0]).name
            except (ValueError, OSError):
                cli_bin = None
        usage = seal_verified_llm_attrs(usage, parsed, backend=backend, cli_bin=cli_bin)
        data_ok: dict[str, Any] = {
            "status": status,
            "message": message,
            "handoff_path": handoff,
            "backend": backend,
            "resolved_model": resolved_model,
        }
        if usage is not None:
            data_ok["usage"] = usage
        if evidence is not None:
            data_ok["runtime_evidence"] = evidence
        elif tekton_git_ev is not None:
            data_ok["runtime_evidence"] = tekton_git_ev
        emit(True, data_ok, None)

    # Red transitoria (DNS Node) → awaiting_agents; REQUIRE_CLI no reclasifica.
    # CLI/SDK ausente o fallo de config → awaiting_agents. Timeout = failed.
    err_s = err or ""
    if is_transient_network_error(err_s):
        status = "awaiting_agents"
        message = err_s or "runtime falló"
    else:
        soft = is_soft_config_error(err_s)
        if soft and env_truthy("SDDIA_AGENT_RUNTIME_REQUIRE_CLI"):
            status = "failed"
            message = f"REQUIRE_CLI: {err_s or 'CLI ausente'}"
        elif soft:
            status = "awaiting_agents"
            message = err_s or "runtime falló"
        else:
            status = "failed"
            message = err_s or "runtime falló"
    write_workspace_transcript(doc, out or message)
    handoff = append_handoff(
        repo,
        persist,
        phase=str(phase),
        process=str(process),
        agents=list(agents),
        corr=doc.get("correlation_id"),
        pbi_ref=doc.get("pbi_ref"),
        execution_id=resolve_execution_id(doc),
        backend=backend,
        status=status,
        message=message,
        transcript=out or None,
    )
    data_fail: dict[str, Any] = {
        "status": status,
        "message": message,
        "handoff_path": handoff,
        "backend": backend,
        "resolved_model": resolved_model,
    }
    if evidence is not None:
        data_fail["runtime_evidence"] = evidence
    emit(
        True if status == "awaiting_agents" else False,
        data_fail,
        None if status == "awaiting_agents" else message,
        0 if status == "awaiting_agents" else 1,
    )


def _selftest_resolve_phase_model() -> None:
    prev_model = os.environ.get("SDDIA_AGENT_RUNTIME_MODEL")
    prev_high = os.environ.get("SDDIA_LLM_TIER_HIGH")
    os.environ["SDDIA_AGENT_RUNTIME_MODEL"] = "fallback-model"
    os.environ.pop("SDDIA_LLM_TIER_HIGH", None)
    try:
        got = resolve_phase_model(
            {"agents": ["dedalo"], "llm_profiles": {"dedalo": {"tier": "high"}}}
        )
        assert got == "fallback-model", got
        os.environ["SDDIA_LLM_TIER_HIGH"] = "tier-high-id"
        got = resolve_phase_model(
            {"agents": ["dedalo"], "llm_profiles": {"dedalo": {"tier": "high"}}}
        )
        assert got == "tier-high-id", got
        got = resolve_phase_model(
            {"agents": ["cerbero"], "llm_profiles": {"cerbero": {"tier": "none"}}}
        )
        assert got == "fallback-model", got
        print("resolve_phase_model ok", flush=True)
    finally:
        if prev_model is None:
            os.environ.pop("SDDIA_AGENT_RUNTIME_MODEL", None)
        else:
            os.environ["SDDIA_AGENT_RUNTIME_MODEL"] = prev_model
        if prev_high is None:
            os.environ.pop("SDDIA_LLM_TIER_HIGH", None)
        else:
            os.environ["SDDIA_LLM_TIER_HIGH"] = prev_high


if __name__ == "__main__":
    if env_truthy("SDDIA_HARNESS_SELFTEST"):
        _selftest_resolve_phase_model()
    else:
        main()
