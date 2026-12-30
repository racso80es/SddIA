#!/usr/bin/env python3
"""Vacunas AUT-361: -f headless sin MCP y --model de despacho en run_cli."""
from __future__ import annotations

import importlib.util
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


def _ok_proc(cmd):
    class Proc:
        returncode = 0
        stdout = json.dumps(
            {"type": "result", "result": "Veredicto: ok", "usage": {"input_tokens": 1, "output_tokens": 1}}
        ).encode("utf-8")
        stderr = b""

    captured = {"cmd": list(cmd)}
    return captured, Proc()


class Aut361RuntimeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.rt = load_runtime()

    def _run_cli_argv(self, argv0: list[str], **kwargs) -> list[str]:
        captured: dict[str, list[str]] = {}

        def fake_run(cmd, **_kw):
            cap, proc = _ok_proc(cmd)
            captured.update(cap)
            return proc

        with mock.patch.object(self.rt, "resolve_cli", return_value=list(argv0)):
            with mock.patch.object(self.rt.subprocess, "run", side_effect=fake_run):
                ok, _out, _err = self.rt.run_cli(Path("."), "prompt", "Ejecución", **kwargs)
        self.assertTrue(ok)
        return captured["cmd"]

    def test_aut361_run_cli_use_mcp_false_adds_force(self) -> None:
        argv = self._run_cli_argv(["cursor-agent", "--print", "--trust"], use_mcp=False)
        self.assertTrue("-f" in argv or "--force" in argv)
        self.assertNotIn("--approve-mcps", argv)

    def test_aut361_run_cli_use_mcp_true_keeps_approve_and_force(self) -> None:
        argv = self._run_cli_argv(["cursor-agent", "--print", "--trust"], use_mcp=True)
        self.assertTrue("-f" in argv or "--force" in argv)
        self.assertIn("--approve-mcps", argv)

    def test_aut361_run_cli_passes_model_flag(self) -> None:
        argv = self._run_cli_argv(
            ["cursor-agent", "--print", "--trust"],
            use_mcp=False,
            model="claude-opus-5-5",
        )
        self.assertIn("--model", argv)
        self.assertIn("claude-opus-5-5", argv)

    def test_aut361_run_cli_does_not_override_existing_model(self) -> None:
        argv = self._run_cli_argv(
            ["cursor-agent", "--print", "--trust", "--model", "already-set"],
            use_mcp=False,
            model="claude-opus-5-5",
        )
        self.assertEqual(argv.count("--model"), 1)
        self.assertIn("already-set", argv)
        self.assertNotIn("claude-opus-5-5", argv)

    def test_aut361_dispatch_prefers_payload_resolved_model(self) -> None:
        prev = os.environ.get("SDDIA_AGENT_RUNTIME_MODEL")
        os.environ["SDDIA_AGENT_RUNTIME_MODEL"] = "composer-2.5"
        try:
            got = self.rt.resolve_dispatch_model(
                {
                    "resolved_model": "claude-opus-5-5",
                    "agents": ["dedalo"],
                    "llm_profiles": {"dedalo": {"tier": "high"}},
                }
            )
        finally:
            if prev is None:
                os.environ.pop("SDDIA_AGENT_RUNTIME_MODEL", None)
            else:
                os.environ["SDDIA_AGENT_RUNTIME_MODEL"] = prev
        self.assertEqual(got, "claude-opus-5-5")
        self.assertNotEqual(got, "composer-2.5")

    def test_aut361_envelope_does_not_overwrite_payload_model(self) -> None:
        captured: dict[str, object] = {}

        def fake_run_cli(cwd, prompt, phase="", *, use_mcp=False, timeout_secs=None, model=None):
            captured["model"] = model
            stdout = json.dumps(
                {
                    "type": "result",
                    "result": "Veredicto: ok",
                    "usage": {"input_tokens": 2, "output_tokens": 1},
                }
            )
            return True, stdout, ""

        prev_backend = os.environ.get("SDDIA_AGENT_RUNTIME_BACKEND")
        prev_mock = os.environ.get("SDDIA_AGENT_RUNTIME_MOCK")
        os.environ["SDDIA_AGENT_RUNTIME_BACKEND"] = "cli"
        os.environ.pop("SDDIA_AGENT_RUNTIME_MOCK", None)
        try:
            with tempfile.TemporaryDirectory() as td:
                repo = Path(td)
                persist = "docs/fixes/aut361-envelope"
                (repo / persist).mkdir(parents=True)
                doc = {
                    "repo_root": str(repo),
                    "persist_ref": persist,
                    "phase_name": "Diseño del fix",
                    "process_name": "bug-fix",
                    "agents": ["dedalo"],
                    "resolved_model": "claude-opus-5-5",
                }
                buf = io.StringIO()
                with mock.patch.object(self.rt, "run_cli", side_effect=fake_run_cli):
                    with mock.patch.object(
                        self.rt, "resolve_cli", return_value=["cursor-agent", "--print"]
                    ):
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

        self.assertEqual(captured.get("model"), "claude-opus-5-5")
        data = payload.get("data") or {}
        self.assertEqual(data.get("resolved_model"), "claude-opus-5-5")
        self.assertNotEqual(data.get("resolved_model"), "composer-2.5")
        usage = data.get("usage") or {}
        self.assertNotIn("model", usage)

    def test_aut361_custom_cli_skips_force_and_model(self) -> None:
        argv = self._run_cli_argv(
            ["my-custom-cli", "--print"],
            use_mcp=False,
            model="claude-opus-5-5",
        )
        self.assertNotIn("-f", argv)
        self.assertNotIn("--force", argv)
        self.assertNotIn("--model", argv)
        self.assertNotIn("claude-opus-5-5", argv)

    def test_aut361_force_flag_idempotent_when_already_present(self) -> None:
        argv = self._run_cli_argv(
            ["cursor-agent", "--print", "-f"],
            use_mcp=False,
        )
        self.assertEqual(argv.count("-f"), 1)


if __name__ == "__main__":
    sys.exit(0 if unittest.main(verbosity=2) else 1)
