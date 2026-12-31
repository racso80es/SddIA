#!/usr/bin/env python3
"""Vacunas AUT-364: sella model desde system/init cuando result carece de model."""
from __future__ import annotations

import importlib.util
import inspect
import io
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[3]
MOD_PATH = ROOT / "SddIA" / "scripts" / "tools" / "kalma2-agent-runtime-cursor.py"


def load_runtime():
    spec = importlib.util.spec_from_file_location("kalma2_agent_runtime_cursor", MOD_PATH)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"no se pudo cargar {MOD_PATH}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def ndjson_cursor_stdout(
    init_model: str | None,
    *,
    result_model: str | None = None,
    include_init: bool = True,
    init_has_model_key: bool = True,
) -> str:
    lines: list[str] = []
    if include_init:
        init_rec: dict[str, object] = {
            "type": "system",
            "subtype": "init",
            "apiKeySource": "env",
            "session_id": "s",
            "permissionMode": "default",
        }
        if init_has_model_key and init_model is not None:
            init_rec["model"] = init_model
        lines.append(json.dumps(init_rec))
    lines.append(json.dumps({"type": "assistant", "message": {"content": "Veredicto: ok"}}))
    result: dict[str, object] = {
        "type": "result",
        "subtype": "success",
        "is_error": False,
        "result": "Veredicto: ok",
        "session_id": "s",
        "usage": {
            "inputTokens": 42,
            "outputTokens": 12074,
            "cacheReadTokens": 785561,
            "cacheWriteTokens": 55111,
        },
    }
    if result_model is not None:
        result["model"] = result_model
    lines.append(json.dumps(result))
    return "\n".join(lines)


class Aut364RuntimeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.rt = load_runtime()

    def _seal_from_stdout(self, stdout: str) -> dict[str, object] | None:
        parsed = self.rt.parse_cli_structured_stdout(stdout)
        usage_raw = parsed.get("usage") if isinstance(parsed.get("usage"), dict) else None
        if isinstance(usage_raw, dict):
            usage_raw = dict(usage_raw)
            for attr in ("model", "provider"):
                if attr not in usage_raw and isinstance(parsed.get(attr), str):
                    usage_raw[attr] = parsed[attr]
        usage = self.rt.normalize_provider_usage(usage_raw)
        return self.rt.seal_verified_llm_attrs(
            usage, parsed, backend="cli", cli_bin="cursor-agent"
        )

    def test_aut364_init_model_sealed_when_result_lacks_model(self) -> None:
        stdout = ndjson_cursor_stdout("Composer 2.5")
        parsed = self.rt.parse_cli_structured_stdout(stdout)
        self.assertEqual(parsed.get("model"), "Composer 2.5")
        sealed = self._seal_from_stdout(stdout)
        self.assertIsNotNone(sealed)
        assert sealed is not None
        self.assertEqual(sealed["model"], "Composer 2.5")
        self.assertEqual(sealed["provider"], "cursor")
        self.assertEqual(sealed["input_tokens"], 42)
        self.assertEqual(sealed["output_tokens"], 12074)
        self.assertEqual(sealed["cached_tokens"], 785561)
        self.assertNotIn("cacheWriteTokens", sealed)

    def test_aut364_result_model_wins_over_init(self) -> None:
        stdout = ndjson_cursor_stdout("Y", result_model="X")
        parsed = self.rt.parse_cli_structured_stdout(stdout)
        self.assertEqual(parsed.get("model"), "X")

    def test_aut364_blank_init_model_is_ignored(self) -> None:
        stdout = ndjson_cursor_stdout("   ")
        parsed = self.rt.parse_cli_structured_stdout(stdout)
        self.assertNotIn("model", parsed)
        sealed = self._seal_from_stdout(stdout)
        self.assertIsNotNone(sealed)
        assert sealed is not None
        self.assertNotIn("model", sealed)

        stdout_no_key = ndjson_cursor_stdout(None, init_has_model_key=False)
        parsed2 = self.rt.parse_cli_structured_stdout(stdout_no_key)
        self.assertNotIn("model", parsed2)

    def test_aut364_no_init_keeps_lseal_without_model(self) -> None:
        stdout = ndjson_cursor_stdout("Composer 2.5", include_init=False)
        parsed = self.rt.parse_cli_structured_stdout(stdout)
        self.assertNotIn("model", parsed)
        sealed = self._seal_from_stdout(stdout)
        self.assertIsNotNone(sealed)
        assert sealed is not None
        self.assertNotIn("model", sealed)
        self.assertEqual(sealed["provider"], "cursor")

    @staticmethod
    def _source_without_docstrings(src: str) -> str:
        out: list[str] = []
        in_doc = False
        for line in src.splitlines():
            if '"""' in line:
                if not in_doc:
                    if line.strip().startswith('"""') and line.strip().count('"""') >= 2:
                        continue
                    if line.strip().startswith('"""'):
                        in_doc = True
                        continue
                else:
                    in_doc = False
                    continue
            if not in_doc:
                out.append(line)
        return "\n".join(out)

    def test_aut364_seal_never_reads_dispatch_model(self) -> None:
        seal_src = Aut364RuntimeTests._source_without_docstrings(
            inspect.getsource(self.rt.seal_verified_llm_attrs)
        )
        parse_src = Aut364RuntimeTests._source_without_docstrings(
            inspect.getsource(self.rt.parse_cli_structured_stdout)
        )
        for needle in (
            "resolved_model",
            "resolve_dispatch_model",
            "resolve_phase_model",
            "SDDIA_AGENT_RUNTIME_MODEL",
            "llm_provider",
        ):
            self.assertNotIn(needle, seal_src)
            self.assertNotIn(needle, parse_src)

    def _run_phase_with_stdout(self, stdout: str) -> dict[str, object]:
        def fake_run_cli(cwd, prompt, phase="", *, use_mcp=False, timeout_secs=None, model=None):
            return True, stdout, ""

        prev_backend = os.environ.get("SDDIA_AGENT_RUNTIME_BACKEND")
        prev_mock = os.environ.get("SDDIA_AGENT_RUNTIME_MOCK")
        os.environ["SDDIA_AGENT_RUNTIME_BACKEND"] = "cli"
        os.environ.pop("SDDIA_AGENT_RUNTIME_MOCK", None)
        buf = io.StringIO()
        try:
            with tempfile.TemporaryDirectory() as td:
                repo = Path(td)
                persist = "docs/fixes/aut364-phase"
                (repo / persist).mkdir(parents=True)
                doc = {
                    "repo_root": str(repo),
                    "persist_ref": persist,
                    "phase_name": "Diseño del fix",
                    "process_name": "bug-fix",
                    "agents": ["dedalo"],
                    "resolved_model": "claude-opus-5-5",
                }
                with mock.patch.object(self.rt, "run_cli", side_effect=fake_run_cli):
                    with mock.patch.object(
                        self.rt, "resolve_cli", return_value=["cursor-agent", "--print"]
                    ):
                        with mock.patch.object(
                            self.rt, "resolve_agent_stream_path", return_value=None
                        ):
                            with mock.patch.object(self.rt, "append_handoff", return_value="h.md"):
                                with mock.patch.object(self.rt, "write_workspace_transcript"):
                                    with mock.patch.object(sys, "stdout", buf):
                                        with self.assertRaises(SystemExit):
                                            self.rt.run_agent_phase(doc)
                payload = json.loads(buf.getvalue().strip().splitlines()[-1])
        finally:
            if prev_backend is None:
                os.environ.pop("SDDIA_AGENT_RUNTIME_BACKEND", None)
            else:
                os.environ["SDDIA_AGENT_RUNTIME_BACKEND"] = prev_backend
            if prev_mock is None:
                os.environ.pop("SDDIA_AGENT_RUNTIME_MOCK", None)
            else:
                os.environ["SDDIA_AGENT_RUNTIME_MOCK"] = prev_mock
        data = payload.get("data") or {}
        self.assertIsInstance(data, dict)
        return data

    def test_aut364_run_agent_phase_emits_sealed_pair_from_init(self) -> None:
        stdout = ndjson_cursor_stdout("Composer 2.5")
        data = self._run_phase_with_stdout(stdout)
        usage = data.get("usage") or {}
        self.assertEqual(usage.get("model"), "Composer 2.5")
        self.assertEqual(usage.get("provider"), "cursor")
        self.assertEqual(data.get("resolved_model"), "claude-opus-5-5")

        stdout_no_init = ndjson_cursor_stdout("Composer 2.5", include_init=False)
        data2 = self._run_phase_with_stdout(stdout_no_init)
        usage2 = data2.get("usage") or {}
        self.assertNotIn("model", usage2)
        self.assertEqual(data2.get("resolved_model"), "claude-opus-5-5")


if __name__ == "__main__":
    sys.exit(0 if unittest.main(verbosity=2) else 1)
