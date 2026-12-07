#!/usr/bin/env python3
"""Tests of scripts/start-cost.py: the verdict, the limits file, the reading of callgrind's output, and the binary CI names by a
relative path (stand-ins for canon and valgrind; no callgrind runs)."""

from __future__ import annotations

import contextlib
import importlib.util
import io
import os
import pathlib
import tempfile
import unittest
from unittest import mock

ROOT = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("start_cost", ROOT / "start-cost.py")
assert SPEC and SPEC.loader
COST = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(COST)

CALLGRIND = "==4242== Callgrind, a call-graph generating cache profiler\n==4242== Events    : Ir\n==4242== Collected : 412345678\n==4242==\n==4242== I   refs:      412,345,678\n"


class Verdict(unittest.TestCase):
    def test_a_measurement_over_the_limit_fails(self) -> None:
        with self.assertRaises(COST.CheckFailed):
            COST.verdict(500_000_001, 500_000_000)

    def test_a_measurement_at_the_limit_passes(self) -> None:
        self.assertIn("500,000,000 instructions", COST.verdict(500_000_000, 500_000_000))


class Limits(unittest.TestCase):
    def test_a_missing_file_fails(self) -> None:
        with tempfile.TemporaryDirectory() as scratch, self.assertRaises(COST.CheckFailed):
            COST.limit_of(pathlib.Path(scratch, "start-cost.json"), "dev")

    def test_a_file_without_the_build_fails(self) -> None:
        with tempfile.TemporaryDirectory() as scratch:
            path = pathlib.Path(scratch, "start-cost.json")
            for text in ('{"limits": {"release": 1}}', '{"limits": {"dev": "5e8"}}', '{"limits": {"dev": 0}}', "[]", "not json"):
                path.write_text(text, encoding="utf-8")
                with self.subTest(text=text), self.assertRaises(COST.CheckFailed):
                    COST.limit_of(path, "dev")


class Output(unittest.TestCase):
    def test_the_count_is_read_from_callgrinds_output(self) -> None:
        self.assertEqual(COST.instructions_of(CALLGRIND), 412_345_678)

    def test_output_without_a_count_fails(self) -> None:
        for text in ("", "==1== Callgrind\n==1== I   refs:      412,345,678\n", CALLGRIND + CALLGRIND):
            with self.subTest(text=text), self.assertRaises(COST.CheckFailed):
                COST.instructions_of(text)


class Main(unittest.TestCase):
    def test_a_binary_named_relative_to_the_caller_is_measured(self) -> None:
        # CI runs `start-cost.py --canon target/debug/canon` from the checkout; the calls run in a scratch repository
        with tempfile.TemporaryDirectory() as scratch:
            root = pathlib.Path(scratch)
            (root / "target/debug").mkdir(parents=True)
            (root / "bin").mkdir()
            canon = root / "target/debug/canon"
            canon.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
            valgrind = root / "bin/valgrind"
            # the stand-in runs the binary it is given, as callgrind does, and prints callgrind's count
            valgrind.write_text('#!/bin/sh\nshift 2\n"$@" || exit 9\necho "==1== Collected : 1000" >&2\n', encoding="utf-8")
            for path in (canon, valgrind):
                path.chmod(0o755)
            limits = root / "start-cost.json"
            limits.write_text('{"limits": {"dev": 2000}}', encoding="utf-8")
            printed = io.StringIO()
            with mock.patch.dict(os.environ, {"PATH": f"{root / 'bin'}{os.pathsep}{os.environ.get('PATH', '')}"}), contextlib.chdir(root), contextlib.redirect_stdout(printed):
                code = COST.main(["--canon", "target/debug/canon", "--build", "dev", "--limits", str(limits)])
            self.assertEqual((code, "1,000 instructions" in printed.getvalue()), (0, True), printed.getvalue())


if __name__ == "__main__":
    unittest.main()
