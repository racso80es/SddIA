#!/usr/bin/env python3
"""Unit: captura llm_usage desde stdout stream-json (AUT-169) + sello L-SEAL (AUT-346)."""
from __future__ import annotations

import importlib.util
import inspect
import json
import os
import sys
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


class LlmUsageCaptureTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.rt = load_runtime()

    def test_stream_json_with_usage_camel_case(self) -> None:
        stdout = "\n".join(
            [
                json.dumps({"type": "assistant", "message": {"content": "Veredicto: ok"}}),
                json.dumps(
                    {
                        "type": "result",
                        "result": "Veredicto: ok",
                        "usage": {
                            "inputTokens": 11,
                            "outputTokens": 3,
                            "cacheReadTokens": 2,
                            "cost": 0.01,
                        },
                        "model": "composer-2.5",
                        "provider": "cursor",
                    }
                ),
            ]
        )
        parsed = self.rt.parse_cli_structured_stdout(stdout)
        usage = self.rt.normalize_provider_usage(
            {**(parsed.get("usage") or {}), **{k: parsed[k] for k in ("model", "provider") if k in parsed}}
        )
        usage = self.rt.seal_verified_llm_attrs(
            usage, parsed, backend="cli", cli_bin="cursor-agent"
        )
        self.assertIsNotNone(usage)
        assert usage is not None
        self.assertEqual(usage["input_tokens"], 11)
        self.assertEqual(usage["output_tokens"], 3)
        self.assertEqual(usage["cached_tokens"], 2)
        self.assertEqual(usage["cost_usd"], 0.01)
        self.assertEqual(usage["model"], "composer-2.5")
        self.assertEqual(usage["provider"], "cursor")
        self.assertNotIn("cacheWriteTokens", usage)

    def test_plain_stdout_omits_usage(self) -> None:
        parsed = self.rt.parse_cli_structured_stdout("solo texto\nVeredicto: ok\n")
        self.assertNotIn("usage", parsed)
        self.assertIsNone(self.rt.normalize_provider_usage(None))
        self.assertIsNone(self.rt.normalize_provider_usage({}))
        self.assertIsNone(
            self.rt.seal_verified_llm_attrs(None, parsed, backend="cli", cli_bin="cursor-agent")
        )

    def test_garbage_line_then_valid_result(self) -> None:
        stdout = "\n".join(
            [
                "not-json",
                json.dumps({"type": "result", "result": "done", "usage": {"input_tokens": 4}}),
            ]
        )
        parsed = self.rt.parse_cli_structured_stdout(stdout)
        usage = self.rt.normalize_provider_usage(parsed.get("usage"))
        self.assertEqual(usage, {"input_tokens": 4})

    def test_normalize_never_invents_zero(self) -> None:
        usage = self.rt.normalize_provider_usage({"outputTokens": 7})
        self.assertEqual(usage, {"output_tokens": 7})
        self.assertNotIn("input_tokens", usage)
        self.assertNotIn("cached_tokens", usage)

    def test_structured_output_flag_idempotent(self) -> None:
        base = ["cursor-agent", "--print", "--trust"]
        once = self.rt._ensure_structured_output_flags(base)
        self.assertEqual(once[-2:], ["--output-format", "stream-json"])
        twice = self.rt._ensure_structured_output_flags(once)
        self.assertEqual(twice.count("--output-format"), 1)

    def test_tokens_without_pair_do_not_copy_local_resolved_model(self) -> None:
        stdout = json.dumps(
            {
                "type": "result",
                "result": "ok",
                "usage": {"input_tokens": 9, "output_tokens": 1},
            }
        )
        parsed = self.rt.parse_cli_structured_stdout(stdout)
        usage = self.rt.normalize_provider_usage(parsed.get("usage"))
        sealed = self.rt.seal_verified_llm_attrs(
            usage, parsed, backend="cli", cli_bin="cursor-agent"
        )
        self.assertIsNotNone(sealed)
        assert sealed is not None
        self.assertNotIn("model", sealed)
        self.assertEqual(sealed["provider"], "cursor")
        self.assertNotEqual(sealed.get("model"), "composer-2.5")
        envelope = {"resolved_model": "composer-2.5", "usage": sealed}
        self.assertNotIn("model", envelope["usage"])
        self.assertEqual(envelope["resolved_model"], "composer-2.5")

    def test_run_cli_and_resolve_cli_argv_have_no_model_flag(self) -> None:
        sig = inspect.signature(self.rt.run_cli)
        self.assertNotIn("resolved_model", sig.parameters)
        self.assertIn("model", sig.parameters)
        resolve_src = inspect.getsource(self.rt.resolve_cli)
        self.assertNotIn("--model", resolve_src)
        flags_src = inspect.getsource(self.rt._ensure_structured_output_flags)
        self.assertNotIn("--model", flags_src)
        prev = os.environ.get("SDDIA_AGENT_RUNTIME_CLI")
        os.environ["SDDIA_AGENT_RUNTIME_CLI"] = "cursor-agent --print"
        try:
            argv = self.rt.resolve_cli()
        finally:
            if prev is None:
                os.environ.pop("SDDIA_AGENT_RUNTIME_CLI", None)
            else:
                os.environ["SDDIA_AGENT_RUNTIME_CLI"] = prev
        self.assertNotIn("--model", argv)

        captured: dict[str, list[str]] = {}

        def fake_run(cmd, **_kw):
            captured["cmd"] = list(cmd)

            class Proc:
                returncode = 0
                stdout = b'{"type":"result","result":"Veredicto: ok"}'
                stderr = b""

            return Proc()

        with mock.patch.object(
            self.rt, "resolve_cli", return_value=["cursor-agent", "--print", "--trust"]
        ):
            with mock.patch.object(self.rt.subprocess, "run", side_effect=fake_run):
                ok, _out, _err = self.rt.run_cli(
                    Path("."), "prompt", "Ejecución", model="claude-opus-5-5"
                )
        self.assertTrue(ok)
        spawned = captured["cmd"]
        self.assertIn("--model", spawned)
        self.assertIn("claude-opus-5-5", spawned)

    def test_sdk_requested_model_is_not_sealed(self) -> None:
        parsed = {"text": "ok"}
        usage = {"input_tokens": 3}
        sealed = self.rt.seal_verified_llm_attrs(
            usage, parsed, backend="sdk", cli_bin=None
        )
        self.assertIsNotNone(sealed)
        assert sealed is not None
        self.assertNotIn("model", sealed)
        self.assertEqual(sealed["provider"], "cursor")
        requested = "composer-2.5"
        self.assertNotEqual(sealed.get("model"), requested)

    def test_custom_cli_omits_invented_cursor_provider(self) -> None:
        parsed = {"text": "ok", "usage": {"input_tokens": 2}}
        usage = self.rt.normalize_provider_usage(parsed.get("usage"))
        sealed = self.rt.seal_verified_llm_attrs(
            usage, parsed, backend="cli", cli_bin="my-custom-cli"
        )
        self.assertIsNotNone(sealed)
        assert sealed is not None
        self.assertNotIn("model", sealed)
        self.assertNotIn("provider", sealed)

    def test_mock_does_not_invent_usage_or_seal(self) -> None:
        src = inspect.getsource(self.rt.run_agent_phase)
        mock_idx = src.find("SDDIA_AGENT_RUNTIME_MOCK")
        self.assertGreaterEqual(mock_idx, 0)
        mock_block = src[mock_idx : src.find("prompt = build_prompt", mock_idx)]
        self.assertNotIn("usage", mock_block)
        self.assertNotIn("seal_verified_llm_attrs", mock_block)


if __name__ == "__main__":
    sys.exit(0 if unittest.main(verbosity=2) else 1)
