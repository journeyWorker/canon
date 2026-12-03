# canon-fmt

`canon format` is canon's read-only format validator over a
consumer-repo artifact corpus: ledger records (run/drill/review/clear/
code-review/design-review), divergence events (manifest/review/
remediation), `kind=feature/` spec files, `inventory/`, and `policy.yaml`. It never
rewrites or mutates the corpus — it only validates and reports.

## Running

```bash
# e.g. a consumer repo's spec/
canon format spec
```

With no operand, `canon format` validates every `specs.roots[]` entry of
`canon.yaml`; a relative `<dir>` resolves under the repo root when `--repo`
is given, else under the current directory. The old `fmt` spelling
and the no-op `--check` are gone.

Read-only, always. Exits nonzero if any violation is found, and prints
a report grouped by failure class in this fixed order:

| Failure class | Meaning | Fix |
|---|---|---|
| `layout-grammar` | Wrong Hive path shape — a spec or `inventory/` file not under a `kind=<kind>/area=<area>/` prefix, a wrong leaf filename, or `assets.lock`'s ad-hoc format. A spec root still on the pre-0.17 layout (any `.feature` file under `<root>/features/`) is refused with one violation at path `features`. | Move the file under the correct `kind=…/area=…/` prefix with the expected leaf name. For a pre-0.17 root, run `canon migrate`, which moves `features/kind=feature/` to `<root>/kind=feature/`. |
| `missing-envelope` | A YAML file (`inventory/`, `policy.yaml`) has no top-level `schema`/`kind`/`at`/`actor` keys. | Add the four envelope keys at the top level. |
| `missing-provenance` | A `.feature` file's `Feature:`/`Scenario:` header has no `# canon: {...}` comment either directly above it (with its tags, no blank line) or directly below it. | Use `canon scenarios create` / `canon features create`, which stamp it; never hand-type the line. See `canon-authoring`. |
| `missing-actor` | No structured `actor` object — a bare `by` string, or absent. | Replace `by: <name>` with a structured `actor` object. |
| `unspecified-evidence` | A ledger `run`/`drill` record's `evidence` field is absent or an empty, untyped array. | Add a typed `evidence` array. |
| `free-text-ref` | `upstream_ref`/`port_ref` has a segment not matching `<file>#<symbol>[:<a>-<b>]`. | Rewrite the ref into the `<file>#<symbol>[:<a>-<b>]` grammar. |
| `joined-ref` | `upstream_ref`/`port_ref` is `;`- or `,`-joined but not split into a structured `refs` array. | Split into a `refs:` array, one entry per ref. |
| `abbreviated-sha` | `app_sha`/`harness_sha` is present but shorter than the full 40-hex form. | Use the full 40-character SHA. |
| `one-way-backref` | A divergence review event's `ledger_ref` has no reciprocal `divergence_refs` entry on the ledger record it names. | Add the matching `divergence_refs` entry to that ledger record. |
| `missing-join-identity` | Corpus-wide, one line: no ledger record carries `change_id`/`task_id`. | Standing note only — new records carry these going forward; historical backfill is out of scope. |

Every class is a stable string, safe to grep/diff across runs.

**Done when:** `canon format` exits `0` and prints no violation; a
violation names its class and file in the report.

## What it does NOT do

- **Rewrite anything.** It only validates and reports; a one-shot
  migration of an existing corpus is a separate, per-repo concern.
- **Backfill `change_id`/`task_id` on historical records.** Both stay
  absent on records that predate the schema; `missing-join-identity` is
  a standing corpus-level note, not a per-record defect it fixes.
- **Guess a `{file, symbol}` from free prose.** A non-conforming ref is
  reported as `free-text-ref` exactly as found, never fabricated.
- **Touch a consumer repo's CI gates.** Conforming a corpus and
  reconciling its own tooling is that repo's own operational step.