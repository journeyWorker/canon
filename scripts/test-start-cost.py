#!/usr/bin/env python3
"""Tests of scripts/start-cost.py: the verdict, the limits file and the reading of callgrind's output (no callgrind runs)."""

from __future__ import annotations

import importlib.util
import pathlib
import tempfile
import unittest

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


if __name__ == "__main__":
    unittest.main()
