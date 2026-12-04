Feature: atip check: the atip conformance checker and canon's fixture for it
  # canon: {"schema":1,"at":"2026-10-31T11:45:03Z","actor":{"agent_id":"impl-atip-check","role":"implementer","session_id":"s-0-33-atip-check"}}

  # canon: {"schema":1,"at":"2026-10-31T11:47:00Z","actor":{"agent_id":"impl-atip-check","role":"implementer","session_id":"s-0-33-atip-check"}}
  @subject:atip-contract
  @lane:behavior
  @case:happy
  @flow:canon-0-33-atip-check.F6
  @atip.check.39
  Scenario: The canon fixture is a fixture for canon's catalog and its registry is read from the schema
    Given canon built from this checkout
    When the fixture is held to the catalog
    Then its keys are only prepare, setup, timeoutSeconds, probe, notRun, registry and operations, its registry is from-schema with no warnings list, every request names an operation of the catalog and passes that operation's input schema, the probe is status, and a paging call, a next-step call, a missingValue and a preview of every destructive operation are there

  # canon: {"schema":1,"at":"2026-10-31T11:47:03Z","actor":{"agent_id":"impl-atip-check","role":"implementer","session_id":"s-0-33-atip-check"}}
  @subject:atip-contract
  @lane:behavior
  @case:failure
  @flow:canon-0-33-atip-check.F6
  @atip.check.40
  Scenario: A fixture that is not one for canon's catalog is found
    Given a canon fixture with an operation the catalog lacks, a request under another operation, an argument the operation does not take, an entry member the checker does not read, a key it does not use, a registry copied by hand, a domainRejects for a missing argument or a setup request for an operation the catalog lacks
    When the fixture is held to the catalog
    Then each difference is noticed
