#!/usr/bin/env python3
"""Tests of scripts/pr-aggregate.py: the verdict on the runs of a pull request (no call is made)."""

from __future__ import annotations

import importlib.util
import pathlib
import unittest

ROOT = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("pr_aggregate", ROOT / "pr-aggregate.py")
assert SPEC and SPEC.loader
AGG = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(AGG)

PATHS = AGG.filter_paths((ROOT.parent / ".github" / "workflows" / "test.yml").read_text(encoding="utf-8"))


def run(name: str, status: str = "completed", conclusion: str | None = "success", id: int = 1) -> dict:
    return {"name": name, "status": status, "conclusion": conclusion, "id": id}


class FilterTests(unittest.TestCase):
    def test_the_paths_come_from_test_yml(self) -> None:
        self.assertIn("crates/**", PATHS)
        self.assertIn("Cargo.lock", PATHS)

    def test_a_rust_file_is_in_the_filter_and_a_doc_is_not(self) -> None:
        self.assertTrue(AGG.touches_filter(["crates/canon-cli/src/main.rs"], PATHS))
        self.assertFalse(AGG.touches_filter(["README.md", "docs/page.md"], PATHS))


class VerdictTests(unittest.TestCase):
    RUST = ["crates/canon-cli/src/main.rs"]
    DOCS = ["README.md"]

    def test_both_green_passes(self) -> None:
        self.assertEqual(AGG.verdict([run("Test"), run("Build Native")], self.RUST, PATHS)[0], "pass")

    def test_no_test_run_outside_the_filter_passes(self) -> None:
        self.assertEqual(AGG.verdict([run("Build Native")], self.DOCS, PATHS)[0], "pass")

    def test_a_skipped_build_is_green(self) -> None:
        self.assertEqual(AGG.verdict([run("Build Native", conclusion="skipped")], self.DOCS, PATHS)[0], "pass")

    def test_a_failed_test_fails(self) -> None:
        self.assertEqual(AGG.verdict([run("Test", conclusion="failure"), run("Build Native")], self.RUST, PATHS)[0], "fail")

    def test_a_cancelled_build_fails(self) -> None:
        self.assertEqual(AGG.verdict([run("Test"), run("Build Native", conclusion="cancelled")], self.RUST, PATHS)[0], "fail")

    def test_a_failure_wins_over_a_run_still_going(self) -> None:
        runs = [run("Test", status="in_progress", conclusion=None), run("Build Native", conclusion="failure")]
        self.assertEqual(AGG.verdict(runs, self.RUST, PATHS)[0], "fail")

    def test_a_run_in_progress_waits(self) -> None:
        runs = [run("Test", status="in_progress", conclusion=None), run("Build Native")]
        self.assertEqual(AGG.verdict(runs, self.RUST, PATHS), ("wait", "running:Test"))

    def test_a_filtered_in_change_with_no_test_run_yet_waits(self) -> None:
        self.assertEqual(AGG.verdict([run("Build Native")], self.RUST, PATHS), ("wait", "missing:Test"))

    def test_a_missing_build_waits(self) -> None:
        self.assertEqual(AGG.verdict([], self.DOCS, PATHS), ("wait", "missing:Build Native"))

    def test_a_rerun_replaces_the_failed_run_it_follows(self) -> None:
        runs = [run("Test", conclusion="failure", id=1), run("Test", id=2), run("Build Native")]
        self.assertEqual(AGG.verdict(runs, self.RUST, PATHS)[0], "pass")

    def test_a_test_run_outside_the_filter_still_counts_when_it_exists(self) -> None:
        runs = [run("Test", conclusion="failure"), run("Build Native")]
        self.assertEqual(AGG.verdict(runs, self.DOCS, PATHS)[0], "fail")


if __name__ == "__main__":
    unittest.main()
