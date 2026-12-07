Feature: plans release052
  # canon: {"schema":1,"at":"2026-12-07T08:51:55Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}

  # canon: {"schema":1,"at":"2026-12-07T08:51:55Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}
  @subject:release-052
  @case:happy
  @flow:canon-0-52.F3
  @plans.release052.10
  Scenario: Migrate writes the openspec source a repository without a plans key reads, once, and migrate-revert gives the bytes back
    Given a repository with no plans key and two external changes under openspec/changes/, one under archive/
    When canon migrate previews, commits, runs again and migrate-revert runs
    Then the preview plans plans.sources [{dialect: openspec, root: .}] and writes nothing, the commit appends it and changes no other byte, tasks done finds the change's task, the second run has nothing to do, and migrate-revert gives canon.yaml its first bytes

  # canon: {"schema":1,"at":"2026-12-07T08:52:27Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}
  @subject:release-052
  @case:failure
  @flow:canon-0-52.F3
  @plans.release052.11
  Scenario: Without a plans key tasks done is TASK_NOT_FOUND and an external proposal holds no evidence until migrate names its source
    Given the same repository before migrate, and a subject that adopted the external change
    When tasks done 1 --parent <change> runs and evidence is added to the subject's scenario
    Then tasks done is TASK_NOT_FOUND with exit 2 and tasks.md is unchanged, the proposal is not found and the evidence is recorded with no hold, and after migrate commits the source the hold is back as in 0.51

  # canon: {"schema":1,"at":"2026-12-07T08:52:58Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}
  @subject:release-052
  @case:edge
  @flow:canon-0-52.F3
  @plans.release052.12
  Scenario: A plans key, an empty openspec directory or only canon's own openspec changes get no source
    Given a repository whose plans key is sources: [], one whose openspec/changes/ holds no change material, and one whose only openspec changes canon wrote
    When canon migrate runs on each
    Then the first and second get no source, and in the third the changes move to .canon/changes/ and no source is written
