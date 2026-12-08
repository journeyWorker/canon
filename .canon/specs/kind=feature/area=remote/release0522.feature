Feature: remote release0522
  # canon: {"schema":1,"at":"2026-12-08T16:40:03Z","actor":{"agent_id":"canon-scaffold","role":"planner"}}

  # canon: {"schema":1,"at":"2026-12-08T16:40:03Z","actor":{"agent_id":"canon-scaffold","role":"planner"}}
  @subject:release-052
  @case:happy
  @flow:canon-0-52-2-server-ready.F2
  @remote.release0522.01
  Scenario: server.get answers with Forgejo's version when Forgejo requires sign-in to view
    Given a Forgejo with REQUIRE_SIGNIN_VIEW, which answers an anonymous GET /version with 403, and a prepared server
    When server.get is asked
    Then it answers 200 with Forgejo's non-empty version

  # canon: {"schema":1,"at":"2026-12-08T16:46:31Z","actor":{"agent_id":"canon-scaffold","role":"planner"}}
  @subject:release-052
  @case:happy
  @flow:canon-0-52-2-server-ready.F1
  @remote.release0522.02
  Scenario: The chart's readiness probe passes before prepare has written the token
    Given a Forgejo with REQUIRE_SIGNIN_VIEW, the server prepared, and then the admin token file removed
    When the path the chart's readinessProbe names is asked with no credential
    Then it answers 200, so the pod is ready before the prepare hook runs

  # canon: {"schema":1,"at":"2026-12-08T16:46:31Z","actor":{"agent_id":"canon-scaffold","role":"planner"}}
  @subject:release-052
  @case:failure
  @flow:canon-0-52-2-server-ready.F2
  @remote.release0522.03
  Scenario: Before prepare server.get names the missing token file
    Given a Forgejo with REQUIRE_SIGNIN_VIEW, the server prepared, and then the admin token file removed
    When server.get is asked, and prepare is run again, and server.get is asked again
    Then the first is 503 UPSTREAM_UNAVAILABLE naming the admin token file and prepare, and the second is 200

  # canon: {"schema":1,"at":"2026-12-08T16:46:31Z","actor":{"agent_id":"canon-scaffold","role":"planner"}}
  @subject:release-052
  @case:failure
  @flow:canon-0-52-2-server-ready.F1
  @remote.release0522.04
  Scenario: With Forgejo down the probe passes and server.get is unavailable
    Given a prepared server and a Forgejo that has been stopped
    When the path the chart's readinessProbe names and server.get are asked
    Then the probe path answers 200 and server.get is 503 UPSTREAM_UNAVAILABLE
