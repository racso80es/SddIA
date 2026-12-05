#!/usr/bin/env python3
"""Unit: captura llm_usage desde stdout stream-json (AUT-169)."""
from __future__ import annotations

import importlib.util
import json
import sys
import unittest
from pathlib import Path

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


if __name__ == "__main__":
    sys.exit(0 if unittest.main(verbosity=2) else 1)
