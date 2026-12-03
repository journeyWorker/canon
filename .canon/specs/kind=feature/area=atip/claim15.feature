Feature: atip claim 1.5: canon declares atip/1 1.5 and writes the white space of its domain patterns as the Unicode property
  # canon: {"schema":1,"at":"2026-11-05T12:08:10Z","actor":{"agent_id":"impl-claim-1-5","role":"implementer","session_id":"s-0-37-claim-1-5"}}

  # canon: {"schema":1,"at":"2026-11-05T12:08:43Z","actor":{"agent_id":"impl-claim-1-5","role":"implementer","session_id":"s-0-37-claim-1-5"}}
  @subject:atip-schema
  @lane:behavior
  @case:happy
  @flow:canon-0-37-claim-1-5.F2
  @atip.claim15.03
  Scenario: No declared pattern lists white space by hand, each of the 59 declarations says it as the property, and none uses a shorthand or an alias
    Given every pattern of the tree and of every command document of canon schema, and the 59 places the 0.36.0 build declared a list of white space
    When each pattern is read for a class that lists three or more white-space members, for a shorthand and for a property that is not named
    Then no pattern lists white space by hand, none has a shorthand or an alias, the crate finds none outside the 1.5 form, the 29 places that kept their values say the property now, the 17 places of the six name and sentence options and the places that had no pattern say the one text pattern of 0.37 (`atip.optionvalues.03`), the 11 places of the time options say the RFC 3339 patterns of 0.37, which name no white space (`atip.optionforms.11`), and the 2 places of `--providers` are no declaration any more (`canon-0-38-provider-option` removed the option)

  # canon: {"schema":1,"at":"2026-11-05T12:08:49Z","actor":{"agent_id":"impl-claim-1-5","role":"implementer","session_id":"s-0-37-claim-1-5"}}
  @subject:atip-schema
  @lane:behavior
  @case:happy
  @flow:canon-0-37-claim-1-5.F2
  @atip.claim15.04
  Scenario: Each new pattern of a place that kept its values takes and refuses the values its pattern of 0.36.0 did, over every scalar value and the near misses of the bases
    Given the 17 patterns of 0.36.0 as canon schema printed them, the new pattern of each of the 29 places that kept their values (the 17 places of the six name and sentence options are held to the text rule of `atip.optionvalues`, the 11 places of the time options to `atip.optionforms`, and the 2 places of `--providers` are not declared in 0.38), every scalar value up to U+3100 with a sample of the rest, and the near misses of the bases built from the controls and the white space and their neighbours
    When each old and new pattern decides each value, and the one-word token pattern that --relayed-via declared decides every scalar value against the white space of the standard library
    Then no value changes sides, each pattern takes some values and refuses some, the property is exactly the 25 code points of White_Space, and the pattern each of those places declares now names the property White_Space

  # canon: {"schema":1,"at":"2026-11-05T12:08:54Z","actor":{"agent_id":"impl-claim-1-5","role":"implementer","session_id":"s-0-37-claim-1-5"}}
  @subject:atip-schema
  @lane:behavior
  @case:failure
  @flow:canon-0-37-claim-1-5.F2
  @atip.claim15.05
  Scenario: The checks find a listed class, a shorthand, an alias and a value that changed sides
    Given the 17 patterns of 0.36.0, the shorthands and aliases of white space, and a class that lost one member, a pattern that gained one and a pattern that was narrowed to the separators
    When the checks read each
    Then the check for a list finds every pattern of 0.36.0 and none of the 1.5 spellings, the crate and the check find each shorthand and alias, and the value check finds the no-break space and the bell as values that changed sides and finds a difference in the pattern narrowed to the separators

  # canon: {"schema":1,"at":"2026-11-05T12:09:01Z","actor":{"agent_id":"impl-claim-1-5","role":"implementer","session_id":"s-0-37-claim-1-5"}}
  @subject:atip-schema
  @lane:behavior
  @case:happy
  @flow:canon-0-37-claim-1-5.F3
  @atip.claim15.06
  Scenario: The rules of 1.4 hold at 1.5: compact documents, USAGE for --help --json, no member at its default, commit and plan-digest on the destructive commands
    Given every document of canon schema for the tree and each command, canon --help --json, canon finding close --help --json, canon --version --json and the six destructive command documents
    When each document is read for whitespace outside a string, for a member at its default and for a member of the 1.3 form, and each call is made
    Then no document has whitespace outside a string or a member at its default, path or schemas, each call is refused with USAGE at exit 2 naming the declared contractVersion, and each destructive document lists commit and plan-digest

  # canon: {"schema":1,"at":"2026-11-05T12:09:06Z","actor":{"agent_id":"impl-claim-1-5","role":"implementer","session_id":"s-0-37-claim-1-5"}}
  @subject:atip-schema
  @lane:behavior
  @case:failure
  @flow:canon-0-37-claim-1-5.F3
  @atip.claim15.07
  Scenario: A formatted document and a member at its default fail the checks
    Given a pretty-printed document, a document with a space after a colon, and command documents seeded with path, schemas, input.schemaRef and members at their defaults
    When the whitespace check and the form check read them
    Then each fault is found by name, and a compact document and a document of the 1.4 form are not

  # canon: {"schema":1,"at":"2026-11-05T12:09:24Z","actor":{"agent_id":"impl-claim-1-5","role":"implementer","session_id":"s-0-37-claim-1-5"}}
  @subject:atip-contract
  @lane:behavior
  @case:happy
  @flow:canon-0-37-claim-1-5.F5
  @atip.claim15.10
  Scenario: The fixture and the tree say the minor canon declares
    Given the fixture of the checker, the schema tree and the declared minor
    When each is read
    Then the fixture's contractVersion and the tree's meta.contractVersion are the declared contract version, 2.0
