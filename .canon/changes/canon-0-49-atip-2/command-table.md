# canon 0.49 명령 표: 0.48의 명령 80개와 새 operation 4개

change `canon-0-49-atip-2`의 brief가 이 파일을 SHA-256으로 가리킨다. 0.48 쪽은 canon `9e44e898`의 `docs/cli/canon.cli.json`에서 스크립트로 만들었다. "같다"는 명령 단어와 operand가 0.48과 같다는 뜻이다. effect와 idempotency는 0.48의 선언 그대로다.

## 명령 80개

| # | 0.48 | 0.49 | operation | 자리 | 동사 | effect | 비고 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `canon adapter authorize` | `canon adapter-authorize` | `adapter-authorize` | root | - | read | canon이 보관하는 adapter가 없다 |
| 2 | `canon adapter validate` | `canon adapter-validate` | `adapter-validate` | root | - | read | 위와 같다 |
| 3 | `canon artifacts prune` | 같다 | `artifacts.prune` | collection | action, collection | destructive, replay-safe |  |
| 4 | `canon artifacts store` | 같다 | `artifacts.store` | collection | action, collection | write, replay-safe |  |
| 5 | `canon artifacts verify` | 같다 | `artifacts.verify` | collection | action, collection | read | `--full`이 없어진다. 언제나 다시 해시한다 |
| 6 | `canon brief approve [<CHANGE_ID>…]` | `canon briefs approve [<CHANGE_ID>…]` | `briefs.approve` | collection | action, collection | write, replay-safe | 여러 brief를 한 답으로 승인하므로 item action이 아니다 |
| 7 | `canon brief check [<CHANGE_ID>]` | `canon briefs check <ID>` | `briefs.check` | collection | action, item | read | 기본값(유일한 live change)이 없어진다 |
| 8 | `canon brief show [<CHANGE_ID>]` | `canon briefs get <ID>` | `briefs.get` | collection | get | read | 기본값이 없어진다 |
| 9 | `canon change defer <CHANGE_ID>` | `canon changes defer <ID>` | `changes.defer` | collection | action, item | write, replay-safe |  |
| 10 | `canon change drop <CHANGE_ID>` | `canon changes drop <ID>` | `changes.drop` | collection | action, item | write, replay-safe |  |
| 11 | `canon change new <CHANGE_ID>` | `canon changes create --id <ID>` | `changes.create` | collection | create | write, once |  |
| 12 | `canon change reopen <CHANGE_ID>` | `canon changes reopen <ID>` | `changes.reopen` | collection | action, item | write, once |  |
| 13 | `canon completion <SHELL>` | 같다 | `completion` | root | - | read |  |
| 14 | `canon context` | 같다 | `context` | root | - | read |  |
| 15 | `canon context-pack add` | `canon context-packs create` | `context-packs.create` | collection | create | write, content-keyed | id는 canon이 정한다(`sha256:<hex>`) |
| 16 | `canon context-pack show <PACK_ID>` | `canon context-packs get <ID>` | `context-packs.get` | collection | get | read | id 철자는 그대로다 |
| 17 | `canon context-pack verify <PACK_ID>` | `canon context-packs verify <ID>` | `context-packs.verify` | collection | action, item | read | id 철자는 그대로다 |
| 18 | `canon dashboard` | 같다 | `dashboard` | root | - | write, replay-safe |  |
| 19 | `canon demo init` | `canon demo-init` | `demo-init` | root | - | write, once |  |
| 20 | `canon demo review` | `canon demo-review` | `demo-review` | root | - | write, appends |  |
| 21 | `canon dispatch begin` | `canon runs create` | `runs.create` | collection | create | write, appends | `run` 기록을 만든다. id는 canon이 정한다 |
| 22 | `canon dispatch diff` | `canon runs diff` | `runs.diff` | collection | action, collection | read |  |
| 23 | `canon dispatch end <RUN_ID>` | `canon runs end <ID>` | `runs.end` | collection | action, item | write, once |  |
| 24 | `canon divergence accept <SCENARIO_ID>…` | `canon divergences accept <SCENARIO_ID>…` | `divergences.accept` | collection | action, collection | write, appends |  |
| 25 | `canon divergence add <SCENARIO_ID>` | `canon divergences add <SCENARIO_ID>` | `divergences.add` | collection | action, collection | write, content-keyed | `create`가 아니다. 답이 id를 가진 item이 아니다 |
| 26 | `canon divergence defer <SCENARIO_ID>` | `canon divergences defer <SCENARIO_ID>` | `divergences.defer` | collection | action, collection | write, appends |  |
| 27 | `canon divergence list` | `canon divergences list` | `divergences.list` | collection | list | read | `data.scenarios`가 `data.items`가 된다. item의 `id`는 `<project>:<scenario>`다 |
| 28 | `canon divergence resolve <SCENARIO_ID>` | `canon divergences resolve <SCENARIO_ID>` | `divergences.resolve` | collection | action, collection | write, appends |  |
| 29 | `canon evidence add` | 같다 | `evidence.add` | collection | action, collection | write, content-keyed | `create`가 아니다. 답이 id를 가진 item이 아니다. `--all-scenarios`는 `evidence.add-all`이다 |
| 30 | `canon evidence approval-payload` | 같다 | `evidence.approval-payload` | collection | action, collection | read |  |
| 31 | `canon evidence audit <SCENARIO_ID>` | 같다 | `evidence.audit` | collection | action, collection | write, content-keyed |  |
| 32 | `canon export` | 같다 | `export` | root | - | write, replay-safe | manifest 답을 report 출력으로 선언한다. `--fields`와 `-o`는 그대로다 |
| 33 | `canon feature new <SURFACE>` | `canon features create --id <ID>` | `features.create` | collection | create | write, once |  |
| 34 | `canon finding add` | `canon findings create` | `findings.create` | collection | create | write, content-keyed | id는 `<change>_<round>_<seq>` |
| 35 | `canon finding close <CHANGE_ID>` | `canon findings close <ID>` | `findings.close` | collection | action, item | write, replay-safe | `<CHANGE> --round --seq`가 id 하나가 된다 |
| 36 | `canon finding list` | `canon findings list` | `findings.list` | collection | list | read | `data.findings`가 `data.items`가 된다 |
| 37 | `canon format [<DIR>]` | 같다 | `format` | root | - | read |  |
| 38 | `canon gate check` | 같다 | `gate.check` | singleton | action, collection | read |  |
| 39 | `canon gate install-hooks` | 같다 | `gate.install-hooks` | singleton | action, collection | write, replay-safe | `--timeout`이 `--hook-timeout`이 된다 |
| 40 | `canon gate promote` | 같다 | `gate.promote` | singleton | action, collection | write, replay-safe |  |
| 41 | `canon ingest plans` | `canon ingest-plans` | `ingest-plans` | root | - | write, replay-safe |  |
| 42 | `canon ingest records` | `canon ingest-records` | `ingest-records` | root | - | write, replay-safe |  |
| 43 | `canon init` | 같다 | `init` | root | - | write, replay-safe | `--check`는 `init-check` |
| 44 | `canon inventory sync` | 같다 | `inventory.sync` | singleton | action, collection | write, replay-safe |  |
| 45 | `canon ledger compact` | 같다 | `ledger.compact` | singleton | action, collection | destructive, replay-safe |  |
| 46 | `canon migrate` | 같다 | `migrate` | root | - | destructive, replay-safe | `--revert`는 `migrate-revert` |
| 47 | `canon plugin sync <PLUGIN_ID>` | `canon plugins sync <ID>` | `plugins.sync` | collection | action, item | write, replay-safe |  |
| 48 | `canon policy approve` | 같다 | `policy.approve` | singleton | action, collection | write, replay-safe |  |
| 49 | `canon policy show` | `canon policy get` | `policy.get` | singleton | get | read |  |
| 50 | `canon prompt add <NAME@VERSION>` | `canon prompts create --id <ID>` | `prompts.create` | collection | create | write, content-keyed | id 철자는 그대로다(`NAME@VERSION`) |
| 51 | `canon prompt show <NAME@VERSION>` | `canon prompts get <ID>` | `prompts.get` | collection | get | read | id 철자는 그대로다 |
| 52 | `canon purge` | 같다 | `purge` | root | - | destructive, replay-safe | `--kind`의 `session`과 `event`가 없어진다 |
| 53 | `canon query` | 같다 | `query` | root | - | read |  |
| 54 | `canon regime show` | `canon regime-show` | `regime-show` | root | - | read | 보관하는 것이 없고 인자로 키를 계산한다 |
| 55 | `canon report build` | 같다 | `report.build` | singleton | action, collection | write, replay-safe |  |
| 56 | `canon report check` | 같다 | `report.check` | singleton | action, collection | read |  |
| 57 | `canon report snapshot <DIR>` | 같다 | `report.snapshot` | singleton | action, collection | write, replay-safe |  |
| 58 | `canon retrieve` | 같다 | `retrieve` | root | - | read | `--limit`이 `--top`이 된다 |
| 59 | `canon review brief <CHANGE_ID>` | `canon reviews brief <CHANGE_ID>` | `reviews.brief` | collection | action, collection | write, content-keyed |  |
| 60 | `canon review change <CHANGE_ID>` | `canon reviews change <CHANGE_ID>` | `reviews.change` | collection | action, collection | write, content-keyed |  |
| 61 | `canon review scenario <SCENARIO_ID>…` | `canon reviews scenario <SCENARIO_ID>…` | `reviews.scenario` | collection | action, collection | write, content-keyed |  |
| 62 | `canon scenario new <SCENARIO_ID>` | `canon scenarios create --id <ID>` | `scenarios.create` | collection | create | write, once | 앞의 `@`는 지금처럼 받는다 |
| 63 | `canon schema [<PATH>…]` | `canon schema [<OPERATION_OR_COLLECTION>]` | `schema` | root | - | read | 단어 나열이 점 붙은 id 하나가 된다 |
| 64 | `canon search <TEXT>` | 같다 | `search` | root | - | read | `--limit`이 `--top`이 된다. `--kind`가 `--node-kind`가 된다 |
| 65 | `canon selftest` | 같다 | `selftest` | root | - | read |  |
| 66 | `canon skills check` | `canon skills-check` | `skills-check` | root | - | read |  |
| 67 | `canon skills doctor` | `canon skills-doctor` | `skills-doctor` | root | - | read |  |
| 68 | `canon skills install` | `canon skills-install` | `skills-install` | root | - | write, replay-safe |  |
| 69 | `canon skills show [<NAME>]` | `canon skills get <ID>` | `skills.get` | collection | get | read | 기본 가이드가 없어진다 |
| 70 | `canon status` | 같다 | `status` | root | - | read |  |
| 71 | `canon strategy approval-payload <STRATEGY_ID>` | `canon strategies approval-payload <ID>` | `strategies.approval-payload` | collection | action, item | read |  |
| 72 | `canon strategy promote <STRATEGY_ID>` | `canon strategies promote <ID>` | `strategies.promote` | collection | action, item | write, replay-safe |  |
| 73 | `canon strategy rollback <STRATEGY_ID>` | `canon strategies rollback <ID>` | `strategies.rollback` | collection | action, item | write, replay-safe |  |
| 74 | `canon subject adopt <SUBJECT_ID>` | `canon subjects adopt <ID>` | `subjects.adopt` | collection | action, item | write, replay-safe |  |
| 75 | `canon subject move <SUBJECT_ID>` | `canon subjects move <ID>` | `subjects.move` | collection | action, item | write, once |  |
| 76 | `canon subject new <SUBJECT_ID>` | `canon subjects create --id <ID>` | `subjects.create` | collection | create | write, once |  |
| 77 | `canon subject show <SUBJECT_ID>` | `canon subjects get <ID>` | `subjects.get` | collection | get | read |  |
| 78 | `canon subject unadopt <SUBJECT_ID>` | `canon subjects unadopt <ID>` | `subjects.unadopt` | collection | action, item | write, replay-safe |  |
| 79 | `canon task done <TASK_ID>` | `canon tasks done <ID> --parent <ID>` | `tasks.done` | collection | action, item | write, replay-safe | `<change>#<n>`이 `<n>`과 `--parent <change>`가 된다 |
| 80 | `canon trace <TRACE_ID>` | 같다 | `trace` | root | - | read |  |

명령 단어가 바뀌는 명령은 50개이고 그대로인 명령은 30개다. operand까지 같은 명령 줄은 29개다.

## 새 operation 4개

| 명령 줄 | operation | 자리 | 동사 | effect | 비고 |
| --- | --- | --- | --- | --- | --- |
| `canon skills list` | `skills.list` | collection | list | read | L2의 필수 operation이다. `--limit`, `--cursor`, `--all`, `--fields`를 받는다 |
| `canon init-check` | `init-check` | root | - | read | 0.48의 `init --check`다 |
| `canon migrate-revert [--backup <DIR>]` | `migrate-revert` | root | - | destructive, replay-safe | 0.48의 `migrate --revert`다 |
| `canon evidence add-all --report <FORMAT:PATH>` | `evidence.add-all` | collection | action, collection | write, content-keyed | 0.48의 `evidence add --all-scenarios [--from-ci]`다 |

## operation 84개의 수

| 자리 | 수 | 동사 | 수 |
| --- | --- | --- | --- |
| collection | 47 | `get` | 6 |
| singleton | 10 | `create` | 8 |
| root | 27 | `list` | 3 |
| | | item action | 15 |
| | | collection action | 25 |
| | | root operation | 27 |
