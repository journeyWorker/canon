Feature: evidence release053
  # canon: {"schema":1,"at":"2026-12-08T19:34:23Z","actor":{"agent_id":"Impl053","role":"implementer","session_id":"s-0-53-impl"}}

  # canon: {"schema":1,"at":"2026-12-08T19:34:23Z","actor":{"agent_id":"Impl053","role":"implementer","session_id":"s-0-53-impl"}}
  @subject:release-053
  @case:failure
  @flow:canon-0-53.F4
  @evidence.release053.10
  Scenario: The JUnit fixture decodes a doubled-escape attribute and system-out once, and a second unescape of the attribute fails the test
    Given a step
