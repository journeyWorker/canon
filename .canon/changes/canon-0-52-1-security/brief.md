---
kind: chore
---

# Patch RUSTSEC-2026-0194, RUSTSEC-2026-0195, and RUSTSEC-2026-0459

## Intent

Bump quick-xml to 0.42 and rusqlite to 0.43 (pulling libsqlite3-sys 0.40) to remediate RUSTSEC-2026-0194, RUSTSEC-2026-0195, and RUSTSEC-2026-0459 with no contract or user-visible output changes.

## Category

dependency

## Invariants

- JUnit report parsing, evidence ingest, the SQLite progress store, migrations, and the derived search index behave identically. ==**No contract or user-visible output changes.**==

## Checks

- Targeted JUnit, evidence ingest, progress store, migration, and search index tests, the full workspace test suite, clippy with warnings denied, and atip check L2 deep pass cleanly. ==**All unit, integration, clippy, and ATIP L2 deep checks pass.**==

## Out of scope

- Moving shared dependencies into workspace dependencies (tracked in PR 191).
- Any CLI, schema, or storage contract changes.

Approved: journey 2026-12-07T22:24:51Z — "Delegated approval by canon owner under journey's standing order (autonomous during sleep; security dependency bump, no contract change). journey has not read this brief." (relayed by orchestrator canon-PER via chat) (code tree 4cfd8246634622c092244759ac67ace8849e6f36) (brief sha256:f3506a8ad1d0c856dbe470bc8c6a10161d2896fdfbf7566e481347de3bd073a4)
