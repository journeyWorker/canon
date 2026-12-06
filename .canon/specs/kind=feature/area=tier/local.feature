Feature: local storage mode: one place per record kind, a storage block, old settings refused and migrated
  # canon: {"schema":1,"at":"2026-11-23T07:01:47Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}

  # canon: {"schema":1,"at":"2026-11-23T07:10:00Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:happy
  @flow:canon-0-47-storage-local-mode.F1
  @tier.local.01
  Scenario: canon migrate replaces the four old storage blocks with a storage block, writes nothing on the preview and can be reverted
    Given a repository whose canon.yaml holds tiers, routing, aging and artifact_store blocks with comments above them, among other keys
    When canon migrate runs bare, then with --commit and the planDigest it printed, then bare again, then canon migrate-revert runs
    Then the preview exits 0, prints a planDigest and writes nothing
    And the commit removes the four blocks and their comments, writes storage with mode local and attachments git where tiers was, and leaves every other byte of canon.yaml as it was
    And status, query --kind evidence, gate check and init-check run again, and the second migrate reports nothing to do
    And migrate-revert returns canon.yaml byte for byte

  # canon: {"schema":1,"at":"2026-11-23T07:10:10Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:failure
  @flow:canon-0-47-storage-local-mode.F1
  @tier.local.02
  Scenario: A command that opens the record store refuses each old key with one CONFIG_INVALID, and canon migrate refuses a stale plan
    Given a default canon.yaml with one of tiers, routing, aging or artifact_store added, and a plan previewed by canon migrate and a canon.yaml edited after it
    When status, query --kind evidence, gate check and init-check run on each repository, and the committed plan is run on the edited file
    Then each command exits 2 with CONFIG_INVALID, the reason STORAGE, no field and the found key named in the message, not retryable, and the directory hash is unchanged
    And format, briefs check and schema do not refuse the same file
    And the stale plan exits 2 with PLAN_STALE, and a canon.yaml that cannot be edited safely exits 2 and stays as it was

  # canon: {"schema":1,"at":"2026-11-23T07:10:20Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:happy
  @flow:canon-0-47-storage-local-mode.F2
  @tier.local.03
  Scenario: A remote setting is migrated with a warning that its rows are not carried, and a trajectory entry is dropped without one
    Given one repository each with a Postgres hot tier, an s3 cold tier, routing.evidence on cold, aging.handoff to cold, routing.trajectory on any backend, and an artifact_store of backend local
    When canon migrate runs bare and then with --commit and its planDigest on each
    Then each applies, and the preview and the commit of every repository but the trajectory and artifact_store ones carry meta.warnings STORAGE_ROWS_NOT_CARRIED naming the schema, bucket or entry, in one warning per entry
    And a trajectory entry adds no warning of its own, whatever rung it names: the one warning of those repositories is their s3 rung's, and the artifact_store repository carries none
    And the resulting canon.yaml has the storage block and .canon/progress.db starts empty

  # canon: {"schema":1,"at":"2026-11-23T07:10:30Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:failure
  @flow:canon-0-47-storage-local-mode.F2
  @tier.local.04
  Scenario: A setting that would strand local rows or bytes is refused by canon migrate with the entry named, and canon.yaml is unchanged
    Given repositories with tiers.local.root other than .canon/ledger, tiers.hot.path other than .canon/hot.db, routing.evidence on a sqlite hot tier, aging.evidence to a sqlite hot tier, task routed to local, and an artifact_store on an object store
    When canon migrate runs bare and with --commit on each
    Then each exits 2 with CONFIG_INVALID, the reason STORAGE, no field and the entry named in the message
    And canon.yaml has the same hash afterwards and nothing is written

  # canon: {"schema":1,"at":"2026-11-23T07:10:40Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:happy
  @flow:canon-0-47-storage-local-mode.F3
  @tier.local.05
  Scenario: canon init writes the storage block and records land in the ledger or in .canon/progress.db by kind, with no environment variable or service
    Given an empty git repository
    When canon init runs, then subjects create, runs create and runs end, init-check, and evidence add
    Then canon.yaml parses with storage.mode local and storage.attachments git and holds none of tiers, routing, aging and artifact_store, and the gitignore has no .canon/r2 line
    And the evidence file is under .canon/ledger/kind=evidence and query --kind run --json counts one run whose row is in .canon/progress.db
    And init-check exits 0 and lists a storage line

  # canon: {"schema":1,"at":"2026-11-23T07:10:50Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:failure
  @flow:canon-0-47-storage-local-mode.F3
  @tier.local.06
  Scenario: A storage value outside the closed set, an unknown storage key and an unopenable progress database are refused naming their key
    Given canon.yaml files with storage mode hosted, with attachments s3 and with an unknown storage key, a repository with a directory where .canon/progress.db belongs, and an attachments lfs repository without the .gitattributes line
    When canon status and canon init-check run on each
    Then the first three exit 2 with CONFIG_INVALID, the reason STORAGE, no field and the key named in the message
    And init --check on the directory exits 1, and on the lfs repository exits 1 with canon migrate as the fix
    And canon migrate --commit writes the line and init --check then exits 0

  # canon: {"schema":1,"at":"2026-11-23T07:11:00Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:happy
  @flow:canon-0-47-storage-local-mode.F4
  @tier.local.07
  Scenario: Local mode keeps each record in the store of its kind, and a read of one kind opens only the store of that kind
    Given a repository in local mode with one evidence record in the ledger
    When query --kind evidence runs, then runs create, and query --kind run, gate check, search, report snapshot, export, runs diff, and purge --kind run bare and with --commit
    Then query --kind evidence opens no progress database, and the run is a row of .canon/progress.db that query, export and the report read
    And the report's records by kind give evidence the source_tier git and run the source_tier progress
    And purge reports stores with store progress, matched and deleted, and deletes the run rows before the cutoff and no evidence

  # canon: {"schema":1,"at":"2026-11-23T07:11:10Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:failure
  @flow:canon-0-47-storage-local-mode.F4
  @tier.local.08
  Scenario: A damaged .canon/progress.db stops only the reads that need it
    Given a repository whose .canon/progress.db is damaged
    When query --kind evidence runs, then query --kind task
    Then the first exits 0 with the evidence records
    And the second exits 1 naming the progress store, and no file is written

  # canon: {"schema":1,"at":"2026-11-23T07:11:20Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:happy
  @flow:canon-0-47-storage-local-mode.F5
  @tier.local.09
  Scenario: With attachments lfs the filter file is written first and the bytes become an LFS pointer on git add
    Given a repository with storage.attachments lfs, git-lfs installed and its filter configured, and a scenario to attest
    When canon evidence add binds an artifact, then git add runs
    Then .canon/artifacts/.gitattributes holds the sha256 filter line before the bytes are written, and the blob under .canon/artifacts/sha256 holds the real bytes
    And the index blob starts with the LFS pointer version line and artifacts verify exits 0

  # canon: {"schema":1,"at":"2026-11-23T07:11:30Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:failure
  @flow:canon-0-47-storage-local-mode.F5
  @tier.local.10
  Scenario: Without git-lfs the three attachment writers refuse, and a pointer file is bytes not received
    Given a repository with storage.attachments lfs and git-lfs hidden from the path, and another whose blob is replaced by an LFS pointer text
    When evidence add, review scenario --artifact and artifacts store run on the first, and artifacts verify and gate check on the second
    Then each writer exits 2 with ARTIFACTS_STORE_REQUIRED and .canon/artifacts is unchanged
    And artifacts verify exits 1 with the state lfs_pointer and gate check names a violation
    And with the real bytes restored both are clean

  # canon: {"schema":1,"at":"2026-11-23T07:11:40Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:happy
  @flow:canon-0-47-storage-local-mode.F6
  @tier.local.11
  Scenario: The removed commands are unknown, and the schema lists none of them
    Given a repository in local mode
    When canon tier age, canon artifacts move --tier cold, query --tier and purge --tier run, then canon schema --json
    Then each removed command exits 2 with OPERATION_NOT_FOUND, the unknown-operation code, each removed option with INPUT_INVALID, and nothing is written
    And the schema's operation list, which names runs.create and the artifacts operations, has no tier operation and no artifacts.move, and canon schema tier.age and canon schema artifacts.move are refused while canon schema runs.create answers

  # canon: {"schema":1,"at":"2026-11-23T07:11:50Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:failure
  @flow:canon-0-47-storage-local-mode.F6
  @tier.local.12
  Scenario: A removed option is a usage error and a removed environment variable changes nothing
    Given a repository in local mode, and CANON_PG_DSN, CANON_R2_BUCKET, CANON_S3_ENDPOINT and CANON_REQUIRE_LIVE set
    When canon query --kind evidence --tier cold is run, and status, query, gate check and export run with and without the variables
    Then --tier exits 2 with INPUT_INVALID
    And every other command gives the same exit value and data in both runs

  # canon: {"schema":1,"at":"2026-11-23T07:12:00Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:happy
  @flow:canon-0-47-storage-local-mode.F7
  @tier.local.13
  Scenario: The build and CI carry no Postgres or S3 client, container job or live feature
    Given the tree of this release
    When the lock file, the canon-store dependency tree, the workflows, the justfile and the repository root are read
    Then Cargo.lock has no object_store or sqlx-postgres and canon-store has no arrow or parquet
    And no workflow has live-tier or smoke-network, and docker-compose.yml and docker/ do not exist
    And the release workflow check and its tests pass

  # canon: {"schema":1,"at":"2026-11-23T07:12:10Z","actor":{"agent_id":"Impl46_storage.ImplDocsScenariosCI","role":"planner"}}
  @subject:tier-storage
  @lane:behavior
  @case:failure
  @flow:canon-0-47-storage-local-mode.F7
  @tier.local.14
  Scenario: The release workflow check no longer requires smoke-network and still refuses a workflow that lacks a job it requires
    Given a publish workflow without a smoke-network job, and copies of it with another required job or step removed
    When the release workflow check runs on each
    Then the first passes
    And each copy fails naming the job or step it lacks
