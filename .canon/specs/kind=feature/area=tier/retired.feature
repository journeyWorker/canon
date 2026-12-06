Feature: retired record kinds
  # canon: {"schema":1,"at":"2026-11-08T06:20:00Z","actor":{"agent_id":"spec-ingest","role":"planner"}}

  # canon: {"schema":1,"at":"2026-11-08T06:20:00Z","actor":{"agent_id":"spec-ingest","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:edge
  @flow:canon-0-39-session-kinds-removal.F2
  @tier.retired.06
  Scenario: A 0.29-named file under kind=session does not make migrate refuse
    Given a repo whose ledger holds `kind=session/legacy-session__0123456789ab.json` with a body that is no JSON
    When canon migrate runs
    Then it does not refuse on that file and does not rename it, and the step for the retired kinds deletes it with the rest

  # canon: {"schema":1,"at":"2026-11-08T06:20:00Z","actor":{"agent_id":"spec-ingest","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:failure
  @flow:canon-0-39-session-kinds-removal.F3
  @tier.retired.08
  Scenario: purge refuses every kind but the two it takes and a stale plan digest
    Given the stored retired rows
    When canon purge --kind change is run, and a commit carries the digest of a removal set that changed since the preview
    Then the kind is a closed-value refusal that lists run and trajectory, and the rows stay
    And the stale digest is PLAN_STALE and nothing is deleted

  # canon: {"schema":1,"at":"2026-11-08T06:20:00Z","actor":{"agent_id":"spec-ingest","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:failure
  @flow:canon-0-39-session-kinds-removal.F5
  @tier.retired.12
  Scenario: The schema registry has one schema per record kind so a leftover session schema fails it
    Given the closed record kinds of the model
    When the schemas are exported
    Then there are exactly twelve, one per kind, and a leftover one fails the registry test

  # canon: {"schema":1,"at":"2026-11-08T06:20:00Z","actor":{"agent_id":"spec-ingest","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:happy
  @flow:canon-0-39-session-kinds-removal.F6
  @tier.retired.13
  Scenario: The report snapshot has nine tables and a manifest listing exactly those
    Given a repo and canon report snapshot
    When it writes its Parquet files
    Then it writes one Parquet file per mart, nine in all, none for the session costs
    And the manifest lists exactly those nine tables

  # canon: {"schema":1,"at":"2026-11-08T06:20:00Z","actor":{"agent_id":"spec-ingest","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:failure
  @flow:canon-0-39-session-kinds-removal.F6
  @tier.retired.14
  Scenario: A report built by 0.38 is drift until it is rebuilt
    Given a built report, then the same report with the `## Session costs` section 0.38 wrote
    When canon report check runs, then canon report build, then check again
    Then the new report does not name `mart_session_costs` and its Run observability names only Run columns
    And the first check exits 1 naming DRIFT and after the build the check exits 0

  # canon: {"schema":1,"at":"2026-11-08T06:20:00Z","actor":{"agent_id":"spec-ingest","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:happy
  @flow:canon-0-39-session-kinds-removal.F7
  @tier.retired.15
  Scenario: A kind=session directory in the ledger breaks no command and is left alone
    Given a ledger holding `kind=session` and `kind=event` files, one with a body that does not parse
    When canon status, canon gate check and canon ledger compact run
    Then each succeeds and every file is as it was

  # canon: {"schema":1,"at":"2026-11-08T08:36:14Z","actor":{"agent_id":"impl-0-39","role":"implementer","session_id":"s-0-39-impl"}}
  @subject:tier-storage
  @lane:behavior
  @case:failure
  @flow:canon-0-39-session-kinds-removal.F7
  @tier.retired.20
  Scenario: Files in kind=session and kind=event whose bodies cannot be read add no violation, warning or error, while the same body under a live kind is named
    Given a ledger holding, in kind=session and kind=event, a file that is not UTF-8, an empty one, a truncated JSON one and a JSON array
    When canon status, canon gate check, canon inventory sync and canon ledger compact run in the repo with those files and in the same repo without them
    Then each exits as it does without the files, with the same violations and warnings and no mention of the retired directories, and every retired file is as it was
    And the same truncated body put under kind=evidence makes canon gate check exit 1 naming that row, and names no retired file

  # canon: {"schema":1,"at":"2026-12-04T09:00:00Z","actor":{"agent_id":"impl-0-49","role":"implementer","session_id":"s-0-49-impl"}}
  @subject:tier-storage
  @lane:behavior
  @case:happy
  @flow:canon-0-49-atip-2.F6
  @tier.retired.21
  Scenario: canon migrate deletes the files and rows of the retired session and event kinds, and a second run has nothing to do for them
    Given a repo holding kind=session and kind=event files in the ledger, the archive and the staging area, in the 0.29 layout with an area level and in the 0.30 one, and a .canon/progress.db holding rows of both kinds and a run row
    When canon migrate runs bare, then with --commit and the plan digest, then a second time
    Then the preview lists every file and the number of rows of each kind, says the rows come back only from the backup, and writes nothing
    And the commit deletes those files and rows, and the run row and every other file are byte for byte as they were
    And canon migrate-revert restores the files and the rows from the backup, and the second migrate says there is nothing to migrate

  # canon: {"schema":1,"at":"2026-12-04T09:00:00Z","actor":{"agent_id":"impl-0-49","role":"implementer","session_id":"s-0-49-impl"}}
  @subject:tier-storage
  @lane:behavior
  @case:failure
  @flow:canon-0-49-atip-2.F6
  @tier.retired.22
  Scenario: A change after the preview makes the commit PLAN_STALE and nothing of the retired kinds is deleted
    Given the preview of canon migrate on a repo holding retired kind files and rows, and then a new kind=session file, a changed kind=event file or a new session row in .canon/progress.db
    When canon migrate --commit runs with the digest of that preview
    Then it exits 2 with PLAN_STALE, and every file and every row is as it was
    And the same commit without --plan-digest is refused and deletes nothing
