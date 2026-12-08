---
kind: feature
waive:
  - rule: "prose.code-citation"
    section: "acceptance"
    reason: "operation names, error codes and settings are the spelling of what this fix changes"
  - rule: "prose.code-citation"
    section: "detail"
    reason: "operation names, error codes and settings are the spelling of what this fix changes"
  - rule: "prose.code-citation"
    section: "flow"
    reason: "operation names, error codes and settings are the spelling of what this fix changes"
  - rule: "prose.code-citation"
    section: "intent"
    reason: "operation names, error codes and settings are the spelling of what this fix changes"
  - rule: "prose.code-citation"
    section: "outcome"
    reason: "operation names, error codes and settings are the spelling of what this fix changes"
  - rule: "prose.key-sentence"
    section: "acceptance"
    reason: "the items are independent; no single one is the key"
  - rule: "prose.key-sentence"
    section: "detail"
    reason: "the items are independent; no single one is the key"
  - rule: "prose.key-sentence"
    section: "flow"
    reason: "the items are independent; no single one is the key"
  - rule: "prose.key-sentence"
    section: "outcome"
    reason: "the items are independent; no single one is the key"
  - rule: "prose.length"
    section: "intent"
    reason: "the cause, the Helm ordering consequence and the probe move are read in one place"
  - rule: "prose.length"
    section: "outcome"
    reason: "the cause, the Helm ordering consequence and the probe move are read in one place"
  - rule: "prose.sentence-length"
    section: "detail"
    reason: "one sentence states one ordering with its conditions"
  - rule: "prose.sentence-length"
    section: "outcome"
    reason: "one sentence states one ordering with its conditions"
---
# canon-server answers `server.get` under REQUIRE_SIGNIN_VIEW, and the chart's pod is ready before `prepare`

Source: INC-1634 (intranet deployment), canon `v0.52.1` `crates/canon-server/src/forgejo.rs` (`version()`), `deploy/chart/canon-remote/values.yaml`, `deploy/chart/canon-remote/templates/deployment.yaml`, `docs/remote/install.md`, intranet#1428 (prepare as an Argo Sync hook, waves 1-2, server at wave 3)

## Intent

canon's chart and compose file run Forgejo with `REQUIRE_SIGNIN_VIEW: true`. canon-server 0.52.1 asks Forgejo for its version (`server.get`, `GET /v1/server`) without a credential. Forgejo answers an anonymous call with 403, so `server.get` answers 503 `UPSTREAM_UNAVAILABLE` forever. The chart's readiness probe is `GET /v1/server`, so the pod never becomes ready. The intranet deployment shows exactly this (INC-1634). The remote tests never saw it: their Forgejo does not set `REQUIRE_SIGNIN_VIEW`.

The obvious fix has a second consequence. If `server.get` is asked with the admin token, it answers 503 until `prepare` has written the token. `prepare` is a Helm post-install hook, and Helm runs post-install hooks only after `--wait` has seen the pod ready (an Argo CD health gate and Flux's wait are the same). With the probe on `/v1/server`, `helm install --wait` on a fresh install would wait for a pod that is not ready until a hook that does not run. This brief fixes both.

## Desired outcome

- `server.get` asks Forgejo with the admin token. It answers 200 with Forgejo's version when Forgejo requires sign-in to view. There is no anonymous call and no fallback to one.
- Before `prepare` has written the token, `server.get` answers 503 `UPSTREAM_UNAVAILABLE` and the message names the missing admin token file and `prepare`. The server stays up.
- The chart's readiness probe is `GET /v1/openapi.json`: a discovery route that is open by contract (ATIP's `schema` class), serves no records and no Forgejo data, and needs no credential. A fresh install reports the pod ready before `prepare`, so `helm --wait`, Flux and Argo CD go on to run `prepare`. This changes when a fresh install reports ready: before 0.52.2 it was never ready under `REQUIRE_SIGNIN_VIEW`; now it is ready as soon as the process listens, and "Forgejo and the token work" is what `GET /v1/server` answers.
- The remote tests run Forgejo with `REQUIRE_SIGNIN_VIEW = true`, as the chart does.

## User flow

1. F1 An operator installs the chart with Forgejo's `REQUIRE_SIGNIN_VIEW` on → the pod's probe passes before `prepare` → `--wait`, Flux and Argo CD run the `prepare` hook.
2. F2 A client or an operator asks `server.get` → after `prepare` it answers with Forgejo's version; before it, it answers `UPSTREAM_UNAVAILABLE` naming the missing token file.

## Step detail

### F1 The install

The probe route is `GET /v1/openapi.json`. It answers 200 with no credential and without calling Forgejo. No data route and not `/v1/server` is opened. Under the intranet's order (prepare as a Sync hook in waves 1-2, the server at wave 3) the server comes up after the token exists, so the probe passes at once and `server.get` answers 200; under Helm's order (post-install hook) the probe passes before the token exists and `server.get` answers 503 until the hook has run.

### F2 `server.get`

The call carries `Authorization: token <admin token>` read from `adminTokenFile` at each call. A missing or empty file is `UPSTREAM_UNAVAILABLE` with the file's path and the word `prepare` in the message; a token `prepare` replaces is taken up with no restart. Every other Forgejo call of the server already carried the admin token or the caller's token; no call of canon-server is anonymous any more, and the anonymous credential is gone from the code.

## Acceptance

- F1 The remote test run starts Forgejo with `REQUIRE_SIGNIN_VIEW = true`. An anonymous `GET /api/v1/version` on that Forgejo is 403. With the token file removed, `GET /v1/openapi.json` is 200. `helm template` of the chart shows the probe path `/v1/openapi.json`.
- F2 `server.get` is 200 with a non-empty `forgejoVersion` on that Forgejo (it was 503 at 0.52.1). With the token file removed it is 503 `UPSTREAM_UNAVAILABLE` naming the file; after `prepare` it is 200 again with no restart. Failure path: a Forgejo that is down is still `UPSTREAM_UNAVAILABLE` (the 0.51 test stays green).

## Questions and assumptions

- Assumption: `GET /v1/openapi.json` is the existing open discovery route, so no new route is added.

## Out of scope

- Relaxing `REQUIRE_SIGNIN_VIEW`; any anonymous call to Forgejo; changing which operations are open.
- The `prepare` hook's order in any deployment.

## Materials

- Searched `forca memory search "REQUIRE_SIGNIN_VIEW"`: no entry about canon-server or Forgejo settings (one unrelated guideline). `forca lost-tech search "canon-server readiness"`: no technique.
- Read: `.canon/changes/canon-0-52-1-security/brief.md`, `skill://canon`, atip 0.8.0 `http.rs` (discovery routes admitted by `schema`).
