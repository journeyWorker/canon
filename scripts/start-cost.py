#!/usr/bin/env python3
"""The start cost of one canon call (0.52, #180), held to a limit.

Runs `canon status --json` once under callgrind in a repository the same binary `init`ed, and fails when the instructions
callgrind counts exceed the limit `scripts/start-cost.json` gives the build. An instruction count does not depend on the speed of
the runner, so the limit holds on every runner; it caught what wall clocks did not: from 0.49 every call built the whole catalog,
and the offline job's tests went from 8 minutes to 98.

    python3 scripts/start-cost.py --canon target/debug/canon --build dev
    python3 scripts/start-cost.py --canon target/release/canon --build release

`dev` is the binary the offline job's tests run (`cargo build -p canon-cli`), `release` the one `bench-shape` measures. Needs
`valgrind` on PATH. Exit 0 within the limit, 1 over it or when the measurement cannot be read.
"""

from __future__ import annotations

import argparse
import json
import os
import pathlib
import re
import resource
import subprocess
import sys
import tempfile

LIMITS = pathlib.Path(__file__).resolve().parent / "start-cost.json"
COLLECTED = re.compile(r"^==\d+== Collected : (\d+)\s*$", re.MULTILINE)
# valgrind refuses to start under a file-descriptor limit near 2^30 (container runtimes set one); the call needs a handful.
MAX_OPEN_FILES = 4096


def bounded_open_files() -> None:
    """Lowers the child's soft limit of open files to MAX_OPEN_FILES, where it is higher."""
    soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
    if soft == resource.RLIM_INFINITY or soft > MAX_OPEN_FILES:
        resource.setrlimit(resource.RLIMIT_NOFILE, (MAX_OPEN_FILES, hard))


class CheckFailed(Exception):
    """The check cannot pass: what it says is the reason."""


def limit_of(path: pathlib.Path, build: str) -> int:
    """The instruction limit `path` gives `build`."""
    try:
        limits = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise CheckFailed(f"cannot read the limits {path}: {error}") from error
    value = limits.get("limits", {}).get(build) if isinstance(limits, dict) else None
    if not isinstance(value, int) or isinstance(value, bool) or value <= 0:
        raise CheckFailed(f"{path} gives the build `{build}` no limit (a positive integer under `limits`)")
    return value


def instructions_of(callgrind_stderr: str) -> int:
    """The instructions callgrind counted, from what it printed (`==<pid>== Collected : <n>`)."""
    found = COLLECTED.findall(callgrind_stderr)
    if len(found) != 1:
        raise CheckFailed(f"callgrind's output holds {len(found)} `Collected :` lines, not one:\n{callgrind_stderr}")
    return int(found[0])


def verdict(measured: int, limit: int) -> str:
    """The line the check prints for `measured` against `limit`; over the limit is a failure."""
    line = f"{measured:,} instructions, limit {limit:,} ({measured / limit:.0%})"
    if measured > limit:
        raise CheckFailed(f"over the limit: {line}")
    return line


def measure(canon: pathlib.Path) -> int:
    """The instructions of one `canon status --json` in a repository `canon` initialised, under callgrind."""
    with tempfile.TemporaryDirectory() as scratch:
        repo = pathlib.Path(scratch, "repo")
        home = pathlib.Path(scratch, "home")
        repo.mkdir()
        home.mkdir()
        env = {"PATH": os.environ.get("PATH", ""), "HOME": str(home), "LC_ALL": "C", "TZ": "UTC"}
        subprocess.run(["git", "init", "-q"], cwd=repo, env=env, check=True)
        init = subprocess.run([str(canon), "init", "--repo", ".", "--no-harness", "--no-agents-md", "--no-policy"], cwd=repo, env=env, capture_output=True, text=True)
        if init.returncode != 0:
            raise CheckFailed(f"`canon init` exited {init.returncode}:\n{init.stdout}{init.stderr}")
        out = pathlib.Path(scratch, "callgrind.out")
        run = subprocess.run(["valgrind", "--tool=callgrind", f"--callgrind-out-file={out}", str(canon), "status", "--json"], cwd=repo, env=env, capture_output=True, text=True, preexec_fn=bounded_open_files)
        if run.returncode != 0:
            raise CheckFailed(f"`canon status --json` under callgrind exited {run.returncode}:\n{run.stdout}{run.stderr}")
        return instructions_of(run.stderr)


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    # resolved here: the calls run in a scratch repository, where a path relative to the caller names nothing
    parser.add_argument("--canon", required=True, type=lambda value: pathlib.Path(value).resolve(), help="the canon binary")
    parser.add_argument("--build", required=True, choices=["dev", "release"], help="which limit holds: the profile the binary was built with")
    parser.add_argument("--limits", type=pathlib.Path, default=LIMITS, help="the limits file (default: scripts/start-cost.json)")
    args = parser.parse_args(argv)
    try:
        limit = limit_of(args.limits, args.build)
        print(f"canon status --json ({args.build}): {verdict(measure(args.canon), limit)}")
    except CheckFailed as failure:
        print(f"start-cost: {failure}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
