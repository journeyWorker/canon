Feature: migrate release054
  # canon: {"schema":1,"at":"2026-12-10T21:00:00Z","actor":{"agent_id":"impl054","role":"implementer","session_id":"impl054-s1"}}

  # canon: {"schema":1,"at":"2026-12-10T21:00:00Z","actor":{"agent_id":"impl054","role":"implementer","session_id":"impl054-s1"}}
  @subject:release-054
  @case:failure
  @flow:canon-0-54-openspec-end.F1
  @migrate.release054.04
  Scenario: Migrate takes the external-plan example lines and the sentence about the removed dialect out of every earlier scaffold
    Given a canon.yaml with the scaffold comments of canon init 0.52.1, 0.48.1 and 0.17.0, and a repository with an old change tree under the removed dialect's directory
    When canon migrate previews, commits, runs again and migrate-revert runs
    Then the preview gives each removed line's number and its old line without a new line, the commit leaves one sentence and no example, the second run has nothing to do, and migrate-revert gives the first bytes back
    And a line changed by hand or a pair split by another line stays, CRLF endings stay on every other line, and the old change tree is left where it is with nothing moved or refused
