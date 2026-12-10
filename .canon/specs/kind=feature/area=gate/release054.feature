Feature: gate release054
  # canon: {"schema":1,"at":"2026-12-10T21:00:00Z","actor":{"agent_id":"impl054","role":"implementer","session_id":"impl054-s1"}}

  # canon: {"schema":1,"at":"2026-12-10T21:00:00Z","actor":{"agent_id":"impl054","role":"implementer","session_id":"impl054-s1"}}
  @subject:release-054
  @case:failure
  @flow:canon-0-54-openspec-end.F1
  @gate.release054.06
  Scenario: Retiring a scenario by deleting its lines leaves the gate clean, keeps its evidence and needs a failure case on every surface
    Given a repository with a scenario that has evidence and a review, and another surface whose only failure scenario is about to be retired
    When the scenario's lines are deleted and canon inventory sync runs, and the same without the sync
    Then the ledger gets a removed: true record for the scenario, its old evidence and review stay, and canon gate check is clean either way
    And retiring the last failure scenario of a surface makes canon gate check fail on that surface
