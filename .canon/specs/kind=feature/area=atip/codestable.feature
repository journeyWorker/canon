Feature: atip: the replacement table and the upgrade note of the 0.36 error codes
  # canon: {"schema":1,"at":"2026-11-04T13:52:00Z","actor":{"agent_id":"impl-codes-table","role":"implementer","session_id":"s-0-36-codes-table"}}

  # canon: {"schema":1,"at":"2026-11-04T13:52:05Z","actor":{"agent_id":"impl-codes-table","role":"implementer","session_id":"s-0-36-codes-table"}}
  @subject:atip-contract
  @case:happy
  @flow:canon-0-36-codes-table.F2
  @atip.codestable.05
  Scenario: Every code of the registry follows the name rule and no list of codes still to rename exists
    Given the registry and the sources of the tests
    When the contract's name rule runs on every code, with its exit and retryable
    Then every code passes, and no test names a list of codes that do not follow the rule yet

  # canon: {"schema":1,"at":"2026-11-04T13:52:06Z","actor":{"agent_id":"impl-codes-table","role":"implementer","session_id":"s-0-36-codes-table"}}
  @subject:atip-contract
  @case:failure
  @flow:canon-0-36-codes-table.F2
  @atip.codestable.06
  Scenario: The shipped registry identifies Canon verdicts separately from write and execution failures
    Given the current Canon CLI
    When schema --errors answers in JSON
    Then the 229 registered codes have no exit member, and the eleven negative verdicts are marked verdict
