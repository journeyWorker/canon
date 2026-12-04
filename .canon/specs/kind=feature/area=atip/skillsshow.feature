Feature: ATIP: skills show, the guides and their command lines
  # canon: {"schema":1,"at":"2026-11-02T10:15:13Z","actor":{"agent_id":"impl-canon-misc","role":"implementer","session_id":"s-0-35-canon-misc"}}

  # canon: {"schema":1,"at":"2026-11-02T10:15:14Z","actor":{"agent_id":"impl-canon-misc","role":"implementer","session_id":"s-0-35-canon-misc"}}
  @subject:atip-schema
  @case:happy
  @flow:canon-0-35-skills-show.F1
  @atip.skillsshow.01
  Scenario: skills list names every guide with its description in an empty directory, the default guide names each of them, and skills get without an id is refused
    Given a built canon and an empty directory
    When canon skills list --json runs, and skills get runs without an id
    Then skills list exits 0 and data.items lists every guide id in order with its description, the text of the canon guide names each of them, and skills get exits 2 with INPUT_INVALID, reason MISSING_ARGUMENT and field /id

  # canon: {"schema":1,"at":"2026-11-02T10:15:48Z","actor":{"agent_id":"impl-canon-misc","role":"implementer","session_id":"s-0-35-canon-misc"}}
  @subject:atip-schema
  @case:failure
  @flow:canon-0-35-skills-show.F1
  @atip.skillsshow.02
  Scenario: skills get prints the guide's bytes in text mode and no call of skills writes anything, with or without a repository
    Given a directory with a canon.yaml and state, and an empty one
    When skills list and skills get run, with --full, with an id, without an id and with an unknown id
    Then the text of skills get canon equals the guide's bytes, and the directory is byte for byte as it was

  # canon: {"schema":1,"at":"2026-11-02T10:16:13Z","actor":{"agent_id":"impl-canon-misc","role":"implementer","session_id":"s-0-35-canon-misc"}}
  @subject:atip-schema
  @case:happy
  @flow:canon-0-35-skills-show.F2
  @atip.skillsshow.03
  Scenario: Every guide's --json is id, description, text and x-canon, passes the operation's guide schema, and --full adds the material a guide has more of
    Given a built canon and every guide id
    When skills get runs with --json for each, and with --full on canon and on another guide
    Then data passes the guide schema and the envelope rules, id is the one asked for, x-canon.version is canon's, and the text with --full is longer for canon and the same for a guide that is complete

  # canon: {"schema":1,"at":"2026-11-02T10:16:40Z","actor":{"agent_id":"impl-canon-misc","role":"implementer","session_id":"s-0-35-canon-misc"}}
  @subject:atip-schema
  @case:failure
  @flow:canon-0-35-skills-show.F2
  @atip.skillsshow.04
  Scenario: The old members markdown, version, name and guides are gone and a changed document fails the guide schema
    Given the output of skills get --json and documents of the old and changed shape
    When the members are listed and the documents are checked against the guide schema
    Then only id, description, text and x-canon exist, the old shape and each changed document fail the schema, and the operation refers to the schema by its id

  # canon: {"schema":1,"at":"2026-11-02T10:16:57Z","actor":{"agent_id":"impl-canon-misc","role":"implementer","session_id":"s-0-35-canon-misc"}}
  @subject:atip-schema
  @case:failure
  @flow:canon-0-35-skills-show.F3
  @atip.skillsshow.05
  Scenario: An unknown id refuses with SKILL_NOT_FOUND, field /id and the guide ids as expected, and an id with a space or none is an invalid value
    Given a built canon and values nosuch-xyz, Canon, an underscored name, a name with a space and an empty one
    When skills get runs with each
    Then the first three exit 2 with SKILL_NOT_FOUND, field /id and expected the guide ids, the last two with INPUT_INVALID, reason INVALID_VALUE and field /id, and a known id is not refused

  # canon: {"schema":1,"at":"2026-11-02T10:17:32Z","actor":{"agent_id":"impl-canon-misc","role":"implementer","session_id":"s-0-35-canon-misc"}}
  @subject:atip-schema
  @case:happy
  @flow:canon-0-35-skills-show.F4
  @atip.skillsshow.06
  Scenario: The first line of every help names schema, skills list and skills get
    Given a built canon
    When the first line of the root, a group and a command help is read
    Then each names schema, skills list and skills get, and the introduction stays below it

  # canon: {"schema":1,"at":"2026-11-03T05:10:07Z","actor":{"agent_id":"impl-flow-failures","role":"implementer","session_id":"s-0-35-flow-failures"}}
  @subject:atip-schema
  @case:failure
  @flow:canon-0-35-skills-show.F4
  @atip.skillsshow.10
  Scenario: The first line of every help is the pointer to both entrances and the line below it is not
    Given the first line of every real help and the line below it
    When each is judged as the pointer to both entrances
    Then every real help has the pointer on its first line, and the line below it is the introduction and not a second pointer

  # canon: {"schema":1,"at":"2026-12-04T07:05:57Z","actor":{"agent_id":"impl-0-49","role":"implementer","session_id":"s-0-49-impl"}}
  @subject:atip-schema
  @case:failure
  @flow:canon-0-49-atip-2.F5
  @atip.skillsshow.11
  Scenario: skills list refuses an invalid cursor
    Given an empty directory
    When canon skills list --cursor not-a-cursor --json runs
    Then it exits 2 with CURSOR_INVALID at /cursor
