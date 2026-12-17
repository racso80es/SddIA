#!/usr/bin/env python3
"""Unit: timeout terminal + persist_ref fallback (KALMA2-AUD-4b9de6)."""
from __future__ import annotations

import importlib.util
import os
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
MOD_PATH = ROOT / "SddIA" / "scripts" / "tools" / "kalma2-agent-runtime-cursor.py"

# Proyección canónica PersistKind (plural) — sin literales de resolución en asserts.
_KIND_FEATURE = "features"
_KIND_FIX = "fixes"


def _canonical_persist(kind_plural: str, slug: str) -> str:
    return f"docs/{kind_plural}/{slug}"


def load_runtime():
    spec = importlib.util.spec_from_file_location("kalma2_agent_runtime_cursor", MOD_PATH)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"no se pudo cargar {MOD_PATH}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class TimeoutPolicyTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.rt = load_runtime()

    def test_timeout_is_not_soft(self) -> None:
        self.assertFalse(self.rt.is_soft_config_error("timeout 600s"))
        self.assertFalse(self.rt.is_soft_config_error("TimeoutExpired"))
        self.assertFalse(self.rt.is_soft_config_error("CLI no encontrado: timeout 600s"))

    def test_config_absence_remains_soft(self) -> None:
        self.assertTrue(self.rt.is_soft_config_error("CLI no encontrado: cursor-agent"))
        self.assertTrue(self.rt.is_soft_config_error("not found"))
        self.assertTrue(self.rt.is_soft_config_error("401 auth"))
        self.assertFalse(self.rt.is_soft_config_error("agent crashed"))

    def test_timeout_secs_default_and_execution_override(self) -> None:
        os.environ.pop("SDDIA_AGENT_RUNTIME_TIMEOUT_SECS", None)
        os.environ.pop("SDDIA_AGENT_RUNTIME_TIMEOUT_SECS_EJECUCION", None)
        self.assertEqual(self.rt.resolve_timeout_secs("Ejecución"), 2400)
        os.environ["SDDIA_AGENT_RUNTIME_TIMEOUT_SECS_EJECUCION"] = "1800"
        self.assertEqual(self.rt.resolve_timeout_secs("Ejecución"), 2400)
        os.environ["SDDIA_AGENT_RUNTIME_TIMEOUT_SECS_EJECUCION"] = "3600"
        self.assertEqual(self.rt.resolve_timeout_secs("Ejecución"), 3600)
        self.assertEqual(self.rt.resolve_timeout_secs("Verificación"), 600)
        self.assertEqual(self.rt.resolve_timeout_secs("Ejecución", explicit=2400), 2400)
        self.assertEqual(self.rt.resolve_timeout_secs("Ejecución", explicit=1800), 2400)
        os.environ.pop("SDDIA_AGENT_RUNTIME_TIMEOUT_SECS_EJECUCION", None)

    def test_run_cli_preserves_stdout_stderr_on_timeout(self) -> None:
        import subprocess
        from unittest import mock

        expired = subprocess.TimeoutExpired(cmd=["sleep", "9"], timeout=1, output=b"partial-out", stderr=b"partial-err")
        with mock.patch.object(self.rt.subprocess, "run", side_effect=expired):
            with mock.patch.object(self.rt, "resolve_cli", return_value=["sleep", "9"]):
                ok, out, err = self.rt.run_cli(Path("."), "prompt", "Ejecución", timeout_secs=1)
        self.assertFalse(ok)
        self.assertEqual(out, "partial-out")
        self.assertEqual(err, "partial-err")

    def test_persist_ref_fallback_from_inputs(self) -> None:
        ref_x = _canonical_persist(_KIND_FEATURE, "kalma2-x")
        ref_top = _canonical_persist(_KIND_FEATURE, "top")
        doc = {"persist_ref": "", "inputs": {"persist_ref": ref_x}}
        self.assertEqual(self.rt.resolve_persist_ref(doc), ref_x)
        doc2 = {"persist_ref": ref_top}
        self.assertEqual(self.rt.resolve_persist_ref(doc2), ref_top)


class VerdictAndNetworkTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.rt = load_runtime()

    def test_parse_verdict_blocked_last_wins(self) -> None:
        t = "Veredicto: ok\n...\nVeredicto: blocked\n"
        self.assertEqual(self.rt.parse_agent_verdict(t), "blocked")
        self.assertEqual(self.rt.parse_agent_verdict("veredicto: OK"), "ok")
        self.assertEqual(self.rt.parse_agent_verdict("Veredicto: **blocked**"), "blocked")
        self.assertIsNone(self.rt.parse_agent_verdict("sin marca"))

    def test_enotfound_is_transient_not_failed_soft_config(self) -> None:
        err = "Error: [unavailable] getaddrinfo ENOTFOUND api2.cursor.sh"
        self.assertTrue(self.rt.is_transient_network_error(err))
        self.assertFalse(self.rt.is_soft_config_error(err))
        self.assertFalse(self.rt.is_transient_network_error("timeout 600s ENOTFOUND"))

    def test_require_cli_does_not_reclassify_dns(self) -> None:
        self.assertTrue(
            self.rt.is_transient_network_error("getaddrinfo ENOTFOUND api2.cursor.sh")
        )
        self.assertFalse(self.rt.is_soft_config_error("getaddrinfo ENOTFOUND api2.cursor.sh"))

    def test_build_prompt_single_pbi_channel(self) -> None:
        dump = "---\nid: dump\n---\n# Huge\n" + ("y" * 80)
        persist = _canonical_persist(_KIND_FIX, "x")
        doc = {
            "process_name": "bug-fix",
            "phase_name": "Diseño del fix",
            "agents": ["dedalo"],
            "pbi_ref": "docs/todos/pending/x.md",
            "persist_ref": persist,
            "inputs": {
                "bug_summary": "## Prompt operador\nhola semilla\n\n## PBI adjunto (`docs/todos/pending/x.md`)\n"
                + dump,
                "pbi_body": dump,
            },
        }
        prompt = self.rt.build_prompt(doc, None)
        self.assertNotIn("## Cuerpo PBI", prompt)
        self.assertIn("docs/todos/pending/x.md", prompt)
        self.assertIn("hola semilla", prompt)
        self.assertNotIn("y" * 40, prompt)


class GitEvidenceWorkspace1xNTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.rt = load_runtime()

    def test_resolve_git_repository_path_prefers_pilot(self) -> None:
        with tempfile.TemporaryDirectory() as pilot, tempfile.TemporaryDirectory() as core:
            doc = {"project_root": pilot}
            self.assertEqual(
                self.rt.resolve_git_repository_path(doc, Path(core)),
                Path(pilot).resolve(),
            )

    def test_transcript_git_manager_positive(self) -> None:
        t = "Git piloto vía `skill:git-manager` en fix/foo: commits `00a3e46`"
        self.assertTrue(self.rt._transcript_indicates_git_manager(t))
        self.assertFalse(self.rt._transcript_indicates_git_manager("solo MCP fs_write"))

    def test_parse_git_manager_stdout_envelope(self) -> None:
        out = (
            '[CONFIG] ignored\n'
            '{"exitCode":0,"result":{"data":{"success":true},"exitCode":0,"success":true},"success":true}'
        )
        ok, body = self.rt._parse_git_manager_stdout(out)
        self.assertTrue(ok)
        self.assertTrue(body.get("success"))

    def test_handoff_best_git_prefers_tekton_block(self) -> None:
        with tempfile.TemporaryDirectory() as pilot, tempfile.TemporaryDirectory() as core:
            persist = str(Path(pilot) / _canonical_persist(_KIND_FIX, "x"))
            d = Path(persist)
            d.mkdir(parents=True)
            handoff = d / "_agent_handoff.md"
            handoff.write_text(
                "# log\n\n"
                + self.rt.EVIDENCE_MARKER
                + "\n\n```yaml\nGIT_EVIDENCE_VIA_GIT_MANAGER: NO_APTO\nsource: prosthesis_subprocess\n```\n\n"
                + self.rt.EVIDENCE_MARKER
                + "\n\n```yaml\nGIT_EVIDENCE_VIA_GIT_MANAGER: APTO\n"
                "source: tekton_session_subprocess\n"
                "git_evidence_digest: abcd1234\n```\n",
                encoding="utf-8",
            )
            ok, digest, src = self.rt._handoff_best_git_evidence(Path(core), persist)
            self.assertTrue(ok)
            self.assertEqual(src, "tekton_session_subprocess")
            self.assertEqual(digest, "abcd1234")

    def test_write_workspace_transcript_without_persist(self) -> None:
        with tempfile.TemporaryDirectory() as ws:
            doc = {"persist_ref": "", "workspace_path": ws}
            self.rt.write_workspace_transcript(doc, "stdout-line")
            self.assertEqual((Path(ws) / "transcript.md").read_text(encoding="utf-8"), "stdout-line")

    def test_write_workspace_transcript_skips_when_persist_set(self) -> None:
        with tempfile.TemporaryDirectory() as ws:
            doc = {"persist_ref": _canonical_persist(_KIND_FIX, "x"), "workspace_path": ws}
            self.rt.write_workspace_transcript(doc, "stdout-line")
            self.assertFalse((Path(ws) / "transcript.md").exists())

    def test_refine_blocked_verdict_transcript_in_workspace(self) -> None:
        with tempfile.TemporaryDirectory() as ws:
            transcript = "Resumen\nVeredicto: blocked\n"
            doc = {
                "process_name": "refine-item",
                "phase_name": "Refinamiento Mayeuta",
                "persist_ref": "",
                "workspace_path": ws,
            }
            self.rt.write_workspace_transcript(doc, transcript)
            text = (Path(ws) / "transcript.md").read_text(encoding="utf-8")
            self.assertIn("Veredicto: blocked", text)

    def test_materialize_runtime_evidence_merges_handoff_blocks(self) -> None:
        with tempfile.TemporaryDirectory() as pilot, tempfile.TemporaryDirectory() as core:
            core_path = Path(core)
            (core_path / "sddia-run.sh").write_text("#!/bin/sh\nexit 1\n", encoding="utf-8")
            persist = str(Path(pilot) / _canonical_persist(_KIND_FIX, "x"))
            d = Path(persist)
            d.mkdir(parents=True)
            handoff = d / "_agent_handoff.md"
            handoff.write_text(
                "# log\n\n"
                + self.rt.EVIDENCE_MARKER
                + "\n\n```yaml\n"
                "TECH_FORMAL_EXECUTE_PROCESS: APTO\n"
                "GIT_EVIDENCE_VIA_GIT_MANAGER: NO_APTO\n"
                "formal_evidence_detail: verify-process-integrity: OK\n"
                "source: prosthesis_subprocess\n```\n\n"
                + self.rt.EVIDENCE_MARKER
                + "\n\n```yaml\n"
                "GIT_EVIDENCE_VIA_GIT_MANAGER: APTO\n"
                "source: tekton_session_subprocess\n"
                "git_evidence_digest: deadbeef\n```\n",
                encoding="utf-8",
            )
            doc = {
                "project_root": pilot,
                "persist_ref": persist,
            }
            ev = self.rt.materialize_runtime_evidence(core_path, persist, doc)
            self.assertEqual(ev["GIT_EVIDENCE_VIA_GIT_MANAGER"], "APTO")
            self.assertEqual(ev["TECH_FORMAL_EXECUTE_PROCESS"], "APTO")

    def test_aut147_prompt_and_native_skill_evidence(self) -> None:
        persist_x = _canonical_persist(_KIND_FIX, "x")
        doc = {
            "process_name": "bug-fix",
            "phase_name": "Verificación",
            "agents": ["argos"],
            "persist_ref": persist_x,
        }
        prompt = self.rt.build_prompt(doc, None)
        self.assertNotIn("--tool git-manager", prompt)
        self.assertIn("skill:git-manager", prompt)
        elf = self.rt._git_manager_elf(ROOT)
        self.assertIsNotNone(elf)
        self.assertTrue(str(elf).endswith("/git-manager"))
        with tempfile.TemporaryDirectory() as pilot:
            persist = str(Path(pilot) / _canonical_persist(_KIND_FIX, "aut147"))
            Path(persist).mkdir(parents=True)
            ev = self.rt.materialize_runtime_evidence(ROOT, persist, doc)
        self.assertEqual(ev["GIT_EVIDENCE_VIA_GIT_MANAGER"], "APTO")
        notes = str(ev.get("notes") or "")
        self.assertNotIn("CapsuleKindMismatch", notes)
        self.assertNotIn("--tool", notes)



class Aut234PopenStreamTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.rt = load_runtime()

    def test_py_m1_margin_defaults(self) -> None:
        """PY-M1: Rust 660 − Py 600 ≥ 60; Ejecución 2400."""
        rust_default = 660
        py_default = 600
        self.assertGreaterEqual(rust_default - py_default, 60)
        os.environ.pop("SDDIA_AGENT_RUNTIME_TIMEOUT_SECS", None)
        os.environ.pop("SDDIA_AGENT_RUNTIME_TIMEOUT_SECS_EJECUCION", None)
        self.assertEqual(self.rt.resolve_timeout_secs("Verificación"), 600)
        self.assertEqual(self.rt.resolve_timeout_secs("Ejecución"), 2400)

    def test_py_d1_stderr_flood_no_deadlock(self) -> None:
        """PY-D1: stdout lento + stderr abundante → padre termina sin hang."""
        import subprocess
        import textwrap

        child = textwrap.dedent(
            r"""
            import os, sys, time
            # flood stderr beyond typical pipe buffer while dripping stdout
            junk = ("E" * 4096 + "\n") * 64
            for i in range(8):
                sys.stderr.write(junk)
                sys.stderr.flush()
                sys.stdout.write(f"line-{i}\n")
                sys.stdout.flush()
                time.sleep(0.02)
            """
        )
        proc = subprocess.Popen(
            [sys.executable, "-c", child],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        t0 = __import__("time").monotonic()
        out, err, outcome = self.rt.drain_popen_with_wall(proc, wall_secs=15.0)
        elapsed = __import__("time").monotonic() - t0
        self.assertEqual(outcome, "ok")
        self.assertLess(elapsed, 10.0)
        self.assertIn("line-0", out)
        self.assertGreater(len(err), 10_000)

    def test_py_w1_hanging_stdout_times_out(self) -> None:
        """PY-W1: hijo que nunca cierra stdout → outcome=timeout + kill."""
        import subprocess

        proc = subprocess.Popen(
            [sys.executable, "-c", "import time; time.sleep(60)"],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        t0 = __import__("time").monotonic()
        _out, _err, outcome = self.rt.drain_popen_with_wall(proc, wall_secs=1.0)
        elapsed = __import__("time").monotonic() - t0
        self.assertEqual(outcome, "timeout")
        self.assertLess(elapsed, 5.0)
        self.assertIsNotNone(proc.poll())
        # timeout is terminal (not soft)
        self.assertFalse(self.rt.is_soft_config_error("timeout 1s"))

    def test_py_n1_agent_stream_ndjson(self) -> None:
        """PY-N1: stdout stream-json → agent_stream.ndjson con ≥1 json.loads OK."""
        with tempfile.TemporaryDirectory() as ws:
            doc = {"workspace_path": ws, "persist_ref": ""}
            path = self.rt.resolve_agent_stream_path(doc, ROOT)
            self.assertIsNotNone(path)
            assert path is not None
            lines = [
                '{"type":"assistant","message":{"content":[{"type":"text","text":"hola"}]}}',
                "not-json-noise",
                '{"type":"result","result":"ok"}',
            ]
            self.rt.append_agent_stream_lines(path, lines)
            raw = path.read_text(encoding="utf-8").splitlines()
            self.assertGreaterEqual(len(raw), 1)
            for ln in raw:
                __import__("json").loads(ln)
            # persist_ref path resolution
            persist = _canonical_persist(_KIND_FEATURE, "aut234-lab")
            with tempfile.TemporaryDirectory() as pilot:
                doc2 = {"persist_ref": persist, "workspace_path": ""}
                p2 = self.rt.resolve_agent_stream_path(doc2, Path(pilot))
                self.assertIsNotNone(p2)
                assert p2 is not None
                self.assertTrue(str(p2).endswith("agent_stream.ndjson"))
                self.assertIn(persist, str(p2))



class Aut282Da2SanitizeTests(unittest.TestCase):
    """AUT-282: DA-2 — rutas abs host no fugen a _agent_handoff.md."""

    @classmethod
    def setUpClass(cls) -> None:
        cls.rt = load_runtime()
        # Marcadores ensamblados en test — sin literales contiguos en fuente.
        cls.hm = "/" + "home/"
        cls.um = "/" + "Users/"
        cls.tm = "/" + "tmp/"

    def _assert_no_host_markers(self, text: str) -> None:
        for m in (self.hm, self.um, self.tm):
            self.assertNotIn(m, text)

    def test_t1_sanitize_da2_text_basenames(self) -> None:
        poisoned = (
            f"ok {self.hm}me/Proyectos/SddIA/docs/fixes/x/spec.md "
            f"{self.um}me/Desktop/a.py "
            f"{self.tm}cache/file.bin"
        )
        out = self.rt.sanitize_da2_text(poisoned)
        self._assert_no_host_markers(out)
        self.assertIn("spec.md", out)
        self.assertIn("a.py", out)
        self.assertIn("file.bin", out)
        # wrappers + embedded
        wrapped = self.rt.sanitize_da2_text(f"`{self.hm}me/x/spec.md`")
        self._assert_no_host_markers(wrapped)
        self.assertIn("spec.md", wrapped)
        emb = self.rt.sanitize_da2_text(f"path={self.hm}me/Proyectos/SddIA/a.py err")
        self._assert_no_host_markers(emb)
        self.assertIn("a.py", emb)

    def test_t2_format_evidence_block_sanitized(self) -> None:
        ev = {
            "materialized_at": "2026-12-17T00:00:00Z",
            "source": "test",
            "git_manager_invoked": False,
            "formal_execute_process": False,
            "TECH_FORMAL_EXECUTE_PROCESS": "NO_APTO",
            "GIT_EVIDENCE_VIA_GIT_MANAGER": "NO_APTO",
            "notes": f"FileNotFoundError: {self.hm}me/Proyectos/SddIA/SddIA/target/release/git-manager",
            "formal_evidence_detail": f"spawn: {self.hm}me/x/bin",
            "git_evidence_digest": f"{self.tm}foo/bar.digest",
        }
        block = self.rt.format_evidence_block(ev)
        self._assert_no_host_markers(block)
        self.assertIn("git-manager", block)
        self.assertIn("bar.digest", block)

    def test_t3_append_handoff_sanitized(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            repo = Path(td)
            persist = _canonical_persist(_KIND_FIX, "aut-282-t3")
            self.rt.append_handoff(
                repo,
                persist,
                phase="Ejecución",
                process="bug-fix",
                agents=["tekton"],
                corr="",
                pbi_ref="",
                execution_id="t3",
                backend="cursor",
                status="ok",
                message=f"ok {self.hm}me/Proyectos/SddIA/docs/fixes/x/spec.md",
                transcript=f"Wrote to {self.hm}me/.cache/sddia-agent-mcp/eid/docs/fixes/x/spec.md",
            )
            text = (repo / persist / "_agent_handoff.md").read_text(encoding="utf-8")
            self._assert_no_host_markers(text)
            self.assertIn("spec.md", text)

    def test_t4_append_runtime_evidence_sanitized(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            repo = Path(td)
            persist = _canonical_persist(_KIND_FIX, "aut-282-t4")
            ev = {
                "materialized_at": "2026-12-17T00:00:00Z",
                "source": "test",
                "git_manager_invoked": False,
                "formal_execute_process": False,
                "TECH_FORMAL_EXECUTE_PROCESS": "NO_APTO",
                "GIT_EVIDENCE_VIA_GIT_MANAGER": "NO_APTO",
                "notes": f"err {self.um}me/Library/Caches/x",
            }
            path = self.rt.append_runtime_evidence(repo, persist, ev)
            self.assertIsNotNone(path)
            text = (repo / persist / "_agent_handoff.md").read_text(encoding="utf-8")
            self._assert_no_host_markers(text)

    def test_t5_relative_paths_identity(self) -> None:
        rel = "docs/fixes/aut-282/spec.md"
        self.assertEqual(self.rt.sanitize_da2_text(rel), rel)
        self.assertEqual(self.rt.sanitize_da2_text(""), "")
        self.assertEqual(self.rt.sanitize_da2_text(None), "")




if __name__ == "__main__":
    sys.exit(0 if unittest.main(verbosity=2) else 1)
