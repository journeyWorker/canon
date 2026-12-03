Feature: atip crate 1.2, seen from canon: the minor canon declares, the reserved codes, the flag-only set, the reasons made from other rows and the field rules
  # canon: {"schema":1,"at":"2026-11-04T19:17:36Z","actor":{"agent_id":"impl-flowfix-036","role":"implementer","session_id":"s-0-36-flowfix-3"}}

  # canon: {"schema":1,"at":"2026-11-04T19:17:46Z","actor":{"agent_id":"impl-flowfix-036","role":"implementer","session_id":"s-0-36-flowfix-3"}}
  @subject:atip-contract
  @case:happy
  @flow:canon-0-35-crate-1-2.F2
  @atip.crate12.14
  Scenario: The core codes canon registers have the refused and retryable of the crate's core table, and every universal code is registered
    Given the core code table of the crate and canon schema --errors
    When each core code of the table is looked up in the registry canon prints
    Then every universal code is registered, each core code canon registers has the table's refused and retryable, and the one core code canon does not register is IDEMPOTENCY_KEY_CONFLICT, because canon takes no idempotency key

  # canon: {"schema":1,"at":"2026-11-04T19:17:55Z","actor":{"agent_id":"impl-flowfix-036","role":"implementer","session_id":"s-0-36-flowfix-3"}}
  @subject:atip-contract
  @case:happy
  @flow:canon-0-35-crate-1-2.F4
  @atip.crate12.16
  Scenario: A row made for a code whose reasons are all the refusal rows of canon's code table has each row's own name, meaning and fix, whatever the order of the table
    Given canon's code table without a row for the probe code, and the same table in another order
    When a row is made whose reasons come from every refusal row (refused true), and put into the table
    Then the reasons are the refusal codes sorted by name, each with the meaning and the fix of its own row, the result is the same for both orders, and the table stays sorted for find_code

  # canon: {"schema":1,"at":"2026-11-04T19:18:00Z","actor":{"agent_id":"impl-flowfix-036","role":"implementer","session_id":"s-0-36-flowfix-3"}}
  @subject:atip-contract
  @case:failure
  @flow:canon-0-35-crate-1-2.F4
  @atip.crate12.17
  Scenario: A reason made from a code the table does not hold, or in a table of the wrong length, stops the evaluation and is no reason
    Given canon's code table, a code it does not hold and a reasons list one row long
    When a reason is made from each, the way the table's own constants are
    Then the code that is held makes its reason from its own row, and each of the others stops the evaluation (a constant of the table would not compile)
