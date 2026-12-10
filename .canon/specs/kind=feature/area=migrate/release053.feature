Feature: migrate release053
  # canon: {"schema":1,"at":"2026-12-08T19:33:34Z","actor":{"agent_id":"Impl053","role":"implementer","session_id":"s-0-53-impl"}}

  # canon: {"schema":1,"at":"2026-12-08T19:33:34Z","actor":{"agent_id":"Impl053","role":"implementer","session_id":"s-0-53-impl"}}
  @subject:release-053
  @case:failure
  @flow:canon-0-53.F3
  @migrate.release053.09
  Scenario: migrate plans and writes the two skills comment lines of 0.48.1 and 0.52.1 scaffolds, init and skills-install write them, hand-edited lines and line endings stay
    Given a step
