Feature: perf release052
  # canon: {"schema":1,"at":"2026-12-07T08:46:47Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}

  # canon: {"schema":1,"at":"2026-12-07T08:46:47Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}
  @subject:release-052
  @case:happy
  @flow:canon-0-52.F1
  @perf.release052.01
  Scenario: A status call in an empty repository runs under the instruction limits of the dev build and the release build
    Given an empty canon repository and the dev and release builds of canon
    When scripts/start-cost.py runs `canon status --json` once under callgrind for each build
    Then the dev build runs at most 500,000,000 instructions and the release build at most 250,000,000, the limits scripts/start-cost.json holds

  # canon: {"schema":1,"at":"2026-12-07T08:47:13Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}
  @subject:release-052
  @case:happy
  @flow:canon-0-52.F1
  @perf.release052.02
  Scenario: The structure stage holds the whole catalog's tree, collection and operation documents and both registries
    Given the whole catalog and the structure-only stage built from the same table
    When the two are compared
    Then the tree, the collection documents, the operation documents and the error and warning registries are equal, and only the report schemas the structure stage leaves out differ

  # canon: {"schema":1,"at":"2026-12-07T08:47:33Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}
  @subject:release-052
  @case:happy
  @flow:canon-0-52.F1
  @perf.release052.03
  Scenario: At the F1 commit every compared answer, an unknown command and an unknown option included, is byte for byte that of 0.51.0
    Given the 0.51.0 debug binary and the dev build of the F1 commit in the same empty repository
    When 19 calls run on each: canon schema answers, status, an unknown command, an unknown verb, an unknown option, a spare operand, a bad value, skills list, context, gate check and --fields
    Then every exit code, stdout and stderr is byte for byte equal

  # canon: {"schema":1,"at":"2026-12-07T08:48:00Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}
  @subject:release-052
  @case:failure
  @flow:canon-0-52.F1
  @perf.release052.04
  Scenario: The start-cost check fails a count over its limit, a missing limit file and callgrind output it cannot read
    Given the judging function of scripts/start-cost.py
    When it is given a count over the limit, a limit file that is missing or lacks the build, or callgrind output without a count
    Then each fails, and a count at the limit passes

  # canon: {"schema":1,"at":"2026-12-07T08:48:34Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}
  @subject:release-052
  @case:happy
  @flow:canon-0-52.F1
  @perf.release052.05
  Scenario: The offline job of the release pull request finishes within 70 minutes and the callgrind check passes on the GitHub runner
    Given the release pull request of 0.52.0 on GitHub
    When the Test workflow runs
    Then the offline job finishes within 70 minutes and its start-cost step passes under valgrind on the runner
