Feature: migrate release052
  # canon: {"schema":1,"at":"2026-12-07T08:54:31Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}

  # canon: {"schema":1,"at":"2026-12-07T08:54:31Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}
  @subject:release-052
  @case:happy
  @flow:canon-0-52.F5
  @migrate.release052.15
  Scenario: Migrate brings the scaffold comments of an earlier init up to date, line by line, and keeps every other byte
    Given a canon.yaml from the 0.50 scaffold, one from the 0.48 scaffold and one with \r\n line endings
    When canon migrate previews, commits and runs again
    Then the preview names the progress.db line with its number and both spellings, the 0.48 file has every row brought to the current line, \r\n endings stay, no other byte changes, and the second run has nothing to do

  # canon: {"schema":1,"at":"2026-12-07T08:54:52Z","actor":{"agent_id":"Impl052","role":"implementer","session_id":"s-0-52-impl"}}
  @subject:release-052
  @case:failure
  @flow:canon-0-52.F5
  @migrate.release052.16
  Scenario: A comment line changed by hand or a two-line row split by another line stays and is not planned
    Given a canon.yaml whose old comment line has words added, one whose old line is indented otherwise, and one whose two-line row has another line between its lines
    When canon migrate previews and commits
    Then none of those lines is planned or changed, and every current line of the table is in the canon.yaml canon init writes and no old one is
