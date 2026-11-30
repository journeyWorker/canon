# canon

Harness knowledge substrate: systematic spec planning, machine-enforced task
completion, and accumulation-driven harness
improvement — one Rust core, distributed as `bunx @journeykit/canon` (installed bin:
`canon`), usable from any repo.

Named for the musical **canon**: one subject, taken up by many voices, each
developing it in its own register — the same shared backbone on which every
specialist agent role (planning / design / dev / test / review) evolves its own
strategy memory.

## Quick start

```bash
bunx @journeykit/canon --help    # or: cargo install --path crates/canon-cli
canon init                       # write a starter canon.yaml in your repo
canon demo init --repo /tmp/canon-demo   # or try the evidence loop in a sandbox
canon format spec                # validate a spec corpus
canon gate check                 # run the evidence gate
```

Run `canon <command> --help` for any explicit CLI command. `canon init` never
asks: it installs the provider-neutral companion skill for the detected
harnesses (or the `--harness` names, or `--no-harness`), records the choice in `canon.yaml`, and
installs it. Afterwards:

```bash
canon skills install                         # follows canon.yaml skills.providers
canon skills install --harness claude --harness codex --harness omp --harness pi   # any subset; rewrites skills.providers
canon skills check                           # read-only drift check
canon skills doctor                          # diagnostics, never deletes
```

The canonical projection is one directory-shaped `canon` skill per selected
harness: Claude uses `.claude/skills/canon/SKILL.md`, Codex uses
`.agents/skills/canon/SKILL.md` (the directory Codex scans for skills), and
OMP/Pi use `.omp/skills/canon/SKILL.md` and `.pi/skills/canon/SKILL.md`. Every
selected harness receives lazy `reference/**` and `scripts/**` sidecars.
Without `--harness` or `--no-harness`, the commands serve `canon.yaml`'s
`skills: { providers: [...] }`; a repo without that key (set up before 0.17)
uses the harnesses its install lock records; with neither, the harnesses
whose `.claude`, `.codex`, `.omp` or `.pi` directory exists. Nothing
undetected is ever added: with nothing detected, nothing is installed and
the command says how to choose. OMP/Pi are project-local passive bundles; the
retrieve pre-dispatch script is a sidecar, not a native hook.

Canon 0.13.0 and earlier wrote Codex to `.codex/skills/canon.md` and
`.codex/skills/canon/**`, which Codex never reads. `canon skills install`
removes the legacy files whose bytes still match the hash in
`.canon/skills/.install-lock.json`, keeps everything else (including your own
files under `.codex/skills`), and drops `.codex/skills` only if it ends up
empty. `skills check` and `skills doctor` report any leftover legacy Codex
projection as a remnant with the command that migrates it.

`canon/skills-dev/` is contributor-only legacy tooling. It is not part of the
user-facing install; maintainers may materialize it explicitly when developing
Canon with `canon skills install --source canon/skills-dev`.

Contributors: run `just` to list the recipes for the build, the tests, the lint,
canon's own gate and the other CI checks (`just ci` runs every check that needs
no docker). The atip/1 contract crate and its checker are the
[atip repository](https://github.com/journeyWorker/atip)'s, not this workspace's: `canon-cli` links the
`atip` crate at the tag `atip-crate-v0.3.2` (a git dependency, pinned by `Cargo.lock`), and the
tests of the crate and the checker run there. Canon proves its own conformance by running the
checker once, on the canon binary: `just atip-install` installs the pre-built `@journeykit/atip-check` from the lockfile in `tools/atip-check/` (`bun install --frozen-lockfile`)
and `just atip-deep` runs `atip check --level L2 --deep --jobs 4` (the CI job `atip`); `just atip` runs the same check without `--deep`, in seconds.

## Safety boundaries

Canon records and verifies intent, evidence, policy, approvals, and run
lineage; it does not execute agent actions or enforce provider capabilities.
Adapter v1 validation is strict and read-only. Filesystem, network, and secret
capabilities require enforcement by the external provider sandbox. ContextPack
and prompt-registry inputs are captured as immutable selected bytes, while Run
lineage records the pack, provider, model, skill, and policy used.

Risk tiers require current effect/path binding and policy-pinned SSH approval.
Learning is quarantined until paired evaluation and signed approval, and can be
rolled back. Capability authorization defaults to deny (`execution=false`).
Quality and cost outcomes are currently unknown/null; Canon does not claim that
retrieved guidance improves outcomes.

Approvals are a human's answer, an agent's record of that answer (`--relayed-via`), or, since 0.46, a delegation:
the owner writes a `delegation:` entry in `.canon/policy.yaml` (valid only while a human has approved the policy), an
independent reviewer records a plan review of the brief (`canon review brief`), and the agent role the entry names approves
with `canon brief approve --delegated` once the latest review is an `approve` with no open blocker finding. The `Approved:`
line says it was delegated, to which role and actor, under which policy and after which review; canon cannot tell that the
reviewer was a separate session, only that the actor ids differ.

Knowledge-map and check scripts govern canonical-source/projection ownership;
they are not substitutes for implementation or runtime enforcement.

## Status

Public pre-alpha. Core workflows are implemented and dogfooded; interfaces
and storage formats may change. See [`ARCHITECTURE.md`](ARCHITECTURE.md) for
the current architecture contract and [`canon/knowledge-index.json`](canon/knowledge-index.json)
for the machine-readable source/projection/memory map.

Since 0.30 canon plans its own work as canon changes in
[`.canon/changes/`](.canon/changes/).

## Changelog

What changed in each release, and what to do when upgrading, is in
[`CHANGELOG.md`](CHANGELOG.md).

## Layout

```
crates/            Rust workspace (canon-model, canon-store, canon-ingest,
                   canon-gate, canon-learn, canon-report, canon-cli)
packages/          Bun workspace (cli launcher + prebuilt native binaries)
docs/              Design docs and specs
openspec/          Imported plan dialect (openspec change dirs) — scaffolded at plan time
```

## Live tiers: env contract

`crates/canon-store`'s hot (Postgres) and cold (S3-compatible) tiers
resolve their credentials from these env vars — never hardcoded, never
committed to `canon.yaml` (which only names WHICH var to read, e.g.
`tiers.hot.dsn_env: CANON_PG_DSN`, keeping the config file itself
commit-safe).

| Var | Purpose |
|---|---|
| `CANON_PG_DSN` | Full Postgres DSN URL (`postgres://user:pass@host:port/db`) for the hot tier. A URL, not split user/pass/host fields: one atomic secret to rotate, and the env-name indirection (`canon.yaml`'s `dsn_env` names this var, never the DSN itself) is what keeps `canon.yaml` safe to commit. |
| `CANON_R2_BUCKET` | Cold-tier bucket name (`canon.yaml`'s `tiers.cold.bucket_env` default). |
| `CANON_S3_ENDPOINT` | S3-compatible endpoint URL (MinIO, Cloudflare R2, real S3, …). |
| `CANON_S3_ACCESS_KEY` | S3-compatible access key. |
| `CANON_S3_SECRET_KEY` | S3-compatible secret key. |
| `CANON_S3_REGION` | S3 region; defaults to `us-east-1` in every build (a wrong region is not the silent-misdirection risk a defaulted endpoint/credential pair is). |

**Debug builds** default every `CANON_S3_*` var to the local
`docker-compose.yml` MinIO stack (`http://127.0.0.1:59000`,
`canon`/`canoncanon`) when unset — zero exported env vars needed for
local dev/CI. **Release builds** (`cargo build --release`) REQUIRE
`CANON_S3_ENDPOINT`, `CANON_S3_ACCESS_KEY`, and `CANON_S3_SECRET_KEY`
to be set explicitly (s29 `store-hardening` D1); a missing one fails
attachment loud, naming every unset var, rather than silently
attaching to the loopback dev stack.

`docker compose up -d --wait postgres minio` starts the local stack:
Postgres on `127.0.0.1:55432` (`canon`/`canon`, database `canon_v1`),
MinIO on `127.0.0.1:59000` (`canon`/`canoncanon`). See
`docker-compose.yml`'s own header comment for the full quick-start
(including `docker compose up minio-init` to create the bucket).
