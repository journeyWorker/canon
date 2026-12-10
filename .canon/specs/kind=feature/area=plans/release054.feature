Feature: plans release054
  # canon: {"schema":1,"at":"2026-12-10T21:00:00Z","actor":{"agent_id":"impl054","role":"implementer","session_id":"impl054-s1"}}

  # canon: {"schema":1,"at":"2026-12-10T21:00:00Z","actor":{"agent_id":"impl054","role":"implementer","session_id":"impl054-s1"}}
  @subject:release-054
  @case:failure
  @flow:canon-0-54-openspec-end.F2
  @plans.release054.01
  Scenario: A plans entry that names the removed dialect is refused by every command that reads plans.sources, each with its own answer
    Given a canon.yaml whose plans.sources hold only a superpowers entry, and one whose entry names the removed openspec dialect
    When status, ingest-plans, tasks done on canon's own task and briefs get run on the first, and tasks done, runs create --task, evidence add --task, ingest-plans, init-check, status, search, query, migrate and briefs get run on the second
    Then the first answers as 0.52.1 did
    And tasks done, runs create --task, evidence add --task and ingest-plans exit 2 with CONFIG_INVALID, reason PLANS, refused, expected superpowers and neither field nor received, and write nothing
    And init-check exits 1 with CONFIG_CHECK_FAILED, status exits 0 with the warning REFERENCES_UNCHECKED and no CONFIG_UNREADABLE, search exits 0 with REFERENCES_UNCHECKED and query exits 0 with data.dangling.unchecked filled
    And migrate and briefs get do not read plans and go on, and an entry in second place is refused the same, naming its position

  # canon: {"schema":1,"at":"2026-12-10T21:00:00Z","actor":{"agent_id":"impl054","role":"implementer","session_id":"impl054-s1"}}
  @subject:release-054
  @case:failure
  @flow:canon-0-54-openspec-end.F3
  @plans.release054.02
  Scenario: The removed dialect is a value row of the removed-spellings table and the one-shot --dialect value is refused
    Given canon schema --json and the CHANGELOG's generated removed-054 block
    When the value row is read and ingest-plans --dialect openspec --plan-source <path> runs
    Then the row has the old value openspec, the new value none and since 0.54.0, and the CHANGELOG block is the generated table byte for byte
    And the run exits 2 with INPUT_INVALID, reason INVALID_VALUE, field --dialect, refused, expected superpowers and no received, and writes nothing

  # canon: {"schema":1,"at":"2026-12-10T21:00:00Z","actor":{"agent_id":"impl054","role":"implementer","session_id":"impl054-s1"}}
  @subject:release-054
  @case:failure
  @flow:canon-0-54-openspec-end.F1
  @plans.release054.03
  Scenario: No live file but the allowlist spells the removed dialect, and no registry holds it
    Given the repository's files, the plan adapter registry and the artifact adapter registry
    When the files that spell openspec are counted outside the allowlist and canon init writes a canon.yaml
    Then the count is zero, the written canon.yaml and AGENTS.md have no openspec, and neither registry has openspec or openspec_task
    And a file outside the allowlist that spells it again, or an allowlist entry that no longer does, fails the count with its path

  # canon: {"schema":1,"at":"2026-12-10T21:00:00Z","actor":{"agent_id":"impl054","role":"implementer","session_id":"impl054-s1"}}
  @subject:release-054
  @case:happy
  @flow:canon-0-54-openspec-end.F1
  @plans.release054.05
  Scenario: A brief's source is the canon brief's Source line only
    Given a change whose canon brief.md holds a Source line, and a change with no canon brief that has only a proposal.md under the removed dialect's directory
    When canon status runs
    Then briefs[].source carries the Source line of the first and the first reads as before
    And the second has briefExists false, no source and is not enforced, and its proposal's Approved line is never looked for
