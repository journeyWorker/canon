Feature: plans release052
  # canon: {"schema":1,"at":"2026-12-07T08:51:55Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}

  # canon: {"schema":1,"at":"2026-12-07T08:52:27Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}
  @subject:release-052
  @case:failure
  @flow:canon-0-52.F3
  @plans.release052.11
  Scenario: Without a plans key tasks done reads no external plan and is TASK_NOT_FOUND
    Given a repository with no plans key and a change directory with a tasks.md under a directory no source names
    When tasks done 1 --parent <change> runs
    Then tasks done is TASK_NOT_FOUND with exit 2 and the tasks.md is unchanged

