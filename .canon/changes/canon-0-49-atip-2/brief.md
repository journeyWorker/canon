---
waive:
  - rule: "prose.length"
    section: "brief"
    reason: "바뀌는 명령 50개의 표, 인자와 봉투와 오류의 대응표, 커밋 계획을 구현자와 리뷰어가 대조한다"
  - rule: "prose.length"
    section: "detail"
    reason: "바뀌는 철자와 멤버를 빠짐없이 열거해야 구현자가 다시 조사하지 않는다"
  - rule: "prose.length"
    section: "acceptance"
    reason: "단계마다 점검과 실패 경로가 있어야 한다"
  - rule: "prose.length"
    section: "questions"
    reason: "질문, 위험, canon 오너의 결정 열 가지를 한 곳에 두어야 승인자가 빠짐없이 본다"
  - rule: "prose.code-citation"
    section: "detail"
    reason: "명령, 옵션, operation id, 봉투 멤버, 오류 코드는 이 변경이 바꾸는 대상의 철자 자체다"
  - rule: "prose.code-citation"
    section: "acceptance"
    reason: "점검은 명령, 코드, 필드의 철자를 그대로 대조한다"
  - rule: "prose.code-citation"
    section: "questions"
    reason: "질문과 결정은 명령과 멤버의 이름으로 적어야 오너와 구현자가 같은 것을 본다"
  - rule: "prose.paragraph-length"
    section: "acceptance"
    reason: "한 단계의 성공 점검과 실패 점검을 한 항목에 둔다"
  - rule: "prose.parenthetical"
    section: "detail"
    reason: "근거가 되는 명세의 절 번호를 문장마다 괄호로 적어야 리뷰어가 규칙과 문장을 대조한다"
---
# canon이 atip/2 2.0 CLI L2로 옮긴다: 명령 철자, 인자, 답 봉투, 오류를 새 계약에 맞추고 옛 철자는 거절한다

Source: canon `origin/main` `95749ec03`(0.48.1)의 `docs/cli/canon.cli.json`, `Cargo.toml`, `tools/atip-check/package.json`, `.github/workflows/test.yml`, `justfile`, `.canon/policy.yaml`, `canon/skills/scripts/canon-retrieve-pre-dispatch.sh`, `crates/canon-cli/src`(`json_out.rs`, `cli_error.rs`, `input.rs`, `next.rs`, `legacy.rs`, `removed_028.rs`, `skills.rs`, `artifacts.rs`, `init.rs`, `cli/mod.rs`, `run/entry.rs`), `crates/canon-cli/tests/atip/canon.fixture.src.json`, `CHANGELOG.md`의 0.47.0 항목. atip `origin/main` `db22199`(태그 `atip-crate-v0.4.1`, `atip-check-v0.5.1`)의 `spec/ATIP-0001`, `0002`, `0003`, `0004`, `0010`, `0011`, `0018`, `0019`, `0021`, `0022`, `0023`, `0027`, `0028`, `0033`, `0034`, `0035`, `0046`, `0047`, `schema/batch-report.schema.json`, `schema/error.schema.json`, `schema/catalog.schema.json`, `crates/atip-check/src/checks/exchange.rs`, `crates/atip/src/catalog.rs`, `crates/atip/src/check/catalog_rules.rs`, `decisions/D61`, `D63`, `D64`, `CHANGELOG.md`. 같은 디렉터리의 `command-table.md`. 조사 문서 `/Volumes/versitygw/forca-storage/projects/atip/2026-12-03-canon-atip-2/`의 `map.md`, `proposals.md`, `plan-review-1.json`. canon 오너(canon-BEA)의 결정: buzz `74cbda67`, `7f253057`, `115a57bc`, `26855d41`. 모델로 삼은 brief: `canon-0-47-storage-local-mode`, `canon-0-41-atip-1-6`.

## Intent

canon 0.48은 `atip/1` 1.6 L2를 선언한다. atip은 `atip/2`를 냈고 크레이트 0.4.1과 검사기 0.5.1은 `atip/2`만 다룬다. 검사기 0.5.1은 `atip/1`을 지원하지 않으며 0.4 픽스처로 실행하면 오류가 난다. canon이 `atip/1`에 머무는 한 크레이트와 검사기를 올릴 수 없다. `atip/2`는 `atip/1`과 호환되지 않으므로 canon의 CLI 계약도 호환되지 않게 바뀐다.

0.48의 명령은 80개, 오류 코드는 232개, 공유 옵션은 38개다. canon 저장소 안에서 명령을 적은 줄은 1,287개 파일의 13,490줄이다. 저장소 밖의 호출자는 canon이 써 둔 지침 블록, 스킬 stub, hook 줄과 각 저장소의 스크립트다.

## Desired outcome

- canon이 `ATIP 2.0 CLI L2`를 선언하고, CI에서 검사기 0.5.1의 L2 `--deep` 검사를 통과한다.
- ==**명령 80개 가운데 50개는 명령 단어가 바뀌고 30개는 그대로다.**== operation은 84개, 컬렉션은 17개, singleton은 5개다.
- 옛 철자는 하나도 실행되지 않는다. 옛 철자를 부르면 종료 코드 2로 거절되고 답에 새 철자가 있다. 별칭은 없다.
- 모든 operation이 `--input`을 받는다. 입력 문서에는 operand 배열이 없고 숫자는 JSON 숫자다.
- 답 봉투와 오류의 멤버는 `atip/2`의 모양이다. 종료 코드 0, 1, 2의 뜻은 그대로다.
- 0.48 저장소는 `canon migrate`로 옮긴다. canon이 써 둔 파일은 새 철자가 되고, 자동으로 바꿀 수 없는 줄은 미리보기에 나온다.
- 계약과 결정이 요구하지 않는 동작은 그대로다. 바뀌는 출력 멤버는 F2부터 F5까지에 적은 것이 전부다.

## User flow

1. F1 호출자가 명령을 부른다 → 새 철자로 부르면 0.48의 같은 명령이 하던 일이 된다 → ==**옛 철자로 부르면 종료 코드 2의 거절과 새 철자를 받는다.**==
2. F2 호출자가 대상과 옵션을 argv로 주거나 JSON 문서 하나로 준다 → 모든 operation이 문서를 받는다 → 두 방법의 답이 같다.
3. F3 호출자가 성공한 답을 읽는다 → operation id, step으로 된 다음 단계, item의 id를 본다 → 다음 호출을 답에서 만든다.
4. F4 호출자가 실패한 답을 읽는다 → 거절인지 실행 뒤의 실패인지, 어느 인자가 문제인지를 본다 → 상태가 바뀌었는지 판단하고 요청을 고친다.
5. F5 에이전트가 canon의 자기 기술, 도움말, 가이드를 읽는다 → operation id로 문서를 찾고 가이드 목록에서 가이드를 고른다 → 필요한 문서만 읽는다.
6. F6 0.48 저장소의 사용자가 0.49를 설치한다 → 상태 명령의 답에 `canon migrate`를 먼저 하라는 안내가 나온다 → 미리보기를 보고 적용하면 canon이 써 둔 파일이 새 철자가 된다.
7. F7 기여자와 릴리스 담당이 이 변경을 리뷰한다 → 커밋이 영역별로 나뉘어 있고 커밋마다 확인 방법이 있다 → 스위트가 통과하지 못하는 구간을 알고 리뷰하며, 끝에서 CI의 검사로 선언을 확인한다.

## Step detail

### F1 명령 철자와 옛 철자의 거절

컬렉션 이름은 복수 명사다: "plural kebab-case noun"(ATIP-0018 1.2). item 하나를 읽는 동사는 `get`이다: "`get` (never `show`)"(ATIP-0027 1.1). action은 표준 동사 다섯이 맞지 않을 때만 쓴다(ATIP-0018 1.5). 보관하는 컬렉션이 없는 일은 한 단어의 root operation이고 `skills`에는 `list`와 `get`만 둔다(ATIP-0018 1.2, 1.3 R5). 이 규칙이 요구하지 않는 단어는 바꾸지 않는다.

| 0.48 | 0.49 | 비고 |
| --- | --- | --- |
| `brief approve [<CHANGE_ID>…]`, `brief check [<CHANGE_ID>]`, `brief show [<CHANGE_ID>]` | `briefs approve [<CHANGE_ID>…]`, `briefs check <ID>`, `briefs get <ID>` | `check`와 `get`은 기본 대상이 없어진다 |
| `change defer <CHANGE_ID>`, `change drop <CHANGE_ID>`, `change new <CHANGE_ID>`, `change reopen <CHANGE_ID>` | `changes defer <ID>`, `changes drop <ID>`, `changes create --id <ID>`, `changes reopen <ID>` | `new`의 operand는 `--id`가 된다 |
| `context-pack add`, `context-pack show <PACK_ID>`, `context-pack verify <PACK_ID>` | `context-packs create`, `context-packs get <ID>`, `context-packs verify <ID>` | id는 지금의 `sha256:<hex>`다 |
| `dispatch begin`, `dispatch diff`, `dispatch end <RUN_ID>` | `runs create`, `runs diff`, `runs end <ID>` | 컬렉션 이름이 `runs`가 된다 |
| `divergence accept <SCENARIO_ID>…`, `divergence add <SCENARIO_ID>`, `divergence defer <SCENARIO_ID>`, `divergence list`, `divergence resolve <SCENARIO_ID>` | `divergences accept <SCENARIO_ID>…`, `divergences add <SCENARIO_ID>`, `divergences defer <SCENARIO_ID>`, `divergences list`, `divergences resolve <SCENARIO_ID>` | `add`는 action으로 남는다 |
| `feature new <SURFACE>` | `features create --id <ID>` |  |
| `finding add`, `finding close <CHANGE_ID>`, `finding list` | `findings create`, `findings close <ID>`, `findings list` | `close`의 `<CHANGE_ID> --round --seq`가 id 하나가 된다 |
| `plugin sync <PLUGIN_ID>` | `plugins sync <ID>` |  |
| `policy show` | `policy get` | singleton이다 |
| `prompt add <NAME@VERSION>`, `prompt show <NAME@VERSION>` | `prompts create --id <ID>`, `prompts get <ID>` | id는 지금의 `NAME@VERSION`이다 |
| `review brief <CHANGE_ID>`, `review change <CHANGE_ID>`, `review scenario <SCENARIO_ID>…` | `reviews brief <CHANGE_ID>`, `reviews change <CHANGE_ID>`, `reviews scenario <SCENARIO_ID>…` |  |
| `scenario new <SCENARIO_ID>` | `scenarios create --id <ID>` | 맨 앞의 `@`는 지금처럼 받는다 |
| `skills show [<NAME>]` | `skills get <ID>` | 기본 가이드가 없어진다 |
| `strategy approval-payload <STRATEGY_ID>`, `strategy promote <STRATEGY_ID>`, `strategy rollback <STRATEGY_ID>` | `strategies approval-payload <ID>`, `strategies promote <ID>`, `strategies rollback <ID>` |  |
| `subject adopt <SUBJECT_ID>`, `subject move <SUBJECT_ID>`, `subject new <SUBJECT_ID>`, `subject show <SUBJECT_ID>`, `subject unadopt <SUBJECT_ID>` | `subjects adopt <ID>`, `subjects move <ID>`, `subjects create --id <ID>`, `subjects get <ID>`, `subjects unadopt <ID>` |  |
| `task done <TASK_ID>` | `tasks done <ID> --parent <ID>` | `<change>#<n>`이 `<n>`과 `--parent <change>`가 된다 |
| `adapter authorize`, `adapter validate`, `demo init`, `demo review`, `ingest plans`, `ingest records`, `regime show`, `skills check`, `skills doctor`, `skills install` | `adapter-authorize`, `adapter-validate`, `demo-init`, `demo-review`, `ingest-plans`, `ingest-records`, `regime-show`, `skills-check`, `skills-doctor`, `skills-install` | 보관하는 것이 없는 이름이다. 두 단어를 하이픈으로 잇는다 |
| 없다 | `skills list` | 새 operation. L2의 필수 operation이다. `--limit`, `--cursor`, `--all`, `--fields`를 받는다 |
| 없다 | `init-check` | 새 operation. 0.48의 `init --check`다 |
| 없다 | `migrate-revert [--backup <DIR>]` | 새 operation. 0.48의 `migrate --revert`다 |
| 없다 | `evidence add-all --report <FORMAT:PATH>` | 새 operation. 0.48의 `evidence add --all-scenarios [--from-ci]`다 |

- 그대로인 30개는 `artifacts`와 `evidence`의 6개, singleton `gate`, `inventory`, `ledger`, `report`와 `policy approve`의 9개, root 15개다. 80개 전체의 행은 같은 디렉터리의 `command-table.md`에 있다. 그 파일의 SHA-256은 `5982e5eae0b9bfacbb5040cd78a65a2b3fc0c1668ddabceb92fce6a61ccdcc2d`다. 이 brief의 승인은 이 값으로 그 표도 함께 고정한다.
- 80개 가운데 operand까지 같은 것은 29개이고 `schema`는 단어만 같다. operation 84개는 컬렉션 47개, singleton 10개, root 27개다. 동사로 세면 `get` 6, `create` 8, `list` 3, item action 15, collection action 25, root operation 27이다. 부모가 있는 컬렉션은 `tasks`뿐이고 부모는 `changes`다.
- 새 operation 가운데 셋은 0.48에서 옵션 하나가 effect나 동작을 바꾸던 자리다. 근거는 "such a mode is its own operation"이다(ATIP-0027 1.1). `brief approve --delegated`와 `query`, `export`, `purge`의 `--kind`는 나누지 않는다.
- collection action 이름과 같은 `id`로 item을 가리키면 거절된다(ATIP-0018 1.3 R2). 해당하는 요청은 `briefs get approve`, `briefs check approve`, `runs end diff`다. 답은 `INPUT_INVALID`, 사유 `INVALID_VALUE`, 필드 `/id`다. run id는 canon이 만드는 ULID여서 `diff`인 run은 없다(결정 8).
- `changes create`는 `briefs`와 `changes`의 action 이름(`approve`, `check`, `defer`, `drop`, `reopen`)을 slug로 받지 않는다. 이것은 R2가 아니고 canon의 validator다(결정 8). brief의 id가 change의 slug여서 둔다.
- 옛 명령 철자 50개, 새 operation이 된 옵션 셋, F2의 옛 옵션은 알아보기만 하고 실행하지 않는다(ATIP-0004 4.1). 옛 명령은 `OPERATION_NOT_FOUND`, 옛 옵션은 `INPUT_INVALID`의 `UNKNOWN_ARGUMENT`다. `hint`는 새 operation과 인자를 담은 step이고, 채우지 못한 필수 인자는 `missing`에 이름으로 있다(ATIP-0021 2.1). 옛 철자 표(89행)에 이 변경의 행을 더하고, 거절 문구와 생성 명세의 `removed`와 CHANGELOG의 표를 그 표에서 만든다.
- 컬렉션 단어만 부르면 `OPERATION_REQUIRED`이고 없는 단어는 `OPERATION_NOT_FOUND`다. 둘 다 `expected`에 그 자리의 operation id가 있다. `--json`은 지금처럼 컬렉션 단어 바로 뒤에서도 받는다.
- 실패 경로: 새 단어에 옛 operand를 붙여도 거절된다. `canon tasks done add-login#2`는 `INPUT_INVALID`, 필드 `/id`이고 `hint`가 `tasks.done`의 `id` `2`와 `parent` `add-login`을 준다. `canon schema evidence add`는 `INPUT_INVALID`이고 `hint`가 `evidence.add`를 준다.

### F2 operand, 옵션, `--input`, batch

- operand가 있는 명령은 40개다. item operation 20개는 필수 `id`를 첫 operand로 받는다(ATIP-0033 1.1). 호출자가 id를 정하는 `create` 5개는 `--id`로 받는다(ATIP-0033 4). 14개는 그대로이고 `schema`는 점 붙은 id 하나를 받는다(ATIP-0035 2). `id`가 필수여서 `brief show`, `brief check`, `skills show`는 기본 대상이 없어지고, collection action인 `briefs approve`는 기본 대상이 남는다.
- `id`와 `parent`는 `^[A-Za-z0-9._~:@-]+$`에 맞는다(ATIP-0018 1.4, atip 결정 D64). `sha256:<hex>`와 `NAME@VERSION`은 지금 철자 그대로 `id`다. `#`은 받지 않아서 task만 `--parent`로 나뉜다. 이 도메인은 모든 도구에서 같아서(ATIP-0019 4.1) canon의 id 형식은 validator로 선언한다. 틀린 모양의 id는 지금처럼 거절된다.

| 0.48 | 0.49 | 근거 |
| --- | --- | --- |
| `search --limit`, `retrieve --limit` | `--top <N>`. 기본값은 지금의 20과 5다. 페이지는 없다(결정 2) | `limit`은 예약 인자이고 뜻이 "Maximum number of items to return in one page"로 고정이다(ATIP-0019 4.1). 페이지를 내는 operation은 `limit`과 `cursor`를 함께 선언한다(ATIP-0028 1.1). 두 명령은 순위의 앞부분만 내고 다음 페이지가 없다 |
| `gate install-hooks --timeout <N>` | `--hook-timeout <N>` | `timeout`은 기간 문자열을 받는 예약 인자다(ATIP-0019 4.1) |
| `search --kind` | `--node-kind` | root operation 사이에서 한 이름은 한 모양이다(ATIP-0027 1.3). `export`, `purge`, `query`의 `kind`는 값 하나이고 `search`만 반복 옵션이다 |
| `artifacts verify --full` | 없어진다. 지금처럼 언제나 다시 해시한다(결정 5). 답의 `data`에서도 `full`이 없어진다 | boolean 이름은 도구 전체에서 한 뜻이고 `full`은 `skills.get`의 것이다(ATIP-0027 1.3). 0.48에서 이 스위치는 보고서의 `full` 멤버만 바꾼다 |
| `purge --kind session\|event` | 두 값이 없어진다 | 0.39에서 퇴역했고 도움말이 다음 릴리스에 없어진다고 적은 값이다 |
| `export -o`, `export --fields`, `schema --as` | 그대로다(결정 4, 6, 10) | `-o`는 `cli.short`로 선언한다. 짧은 옵션은 SHOULD NOT이어서 강제가 아니다(ATIP-0033 5.1). manifest 답은 report 출력으로 선언해야 `fields`를 가진다(ATIP-0022 5.3). `as`는 canon의 인자이고 `schema`는 지금처럼 환경 변수를 읽지 않는다 |

- 공유 옵션 이름 38개 가운데 21개는 어떤 명령이 전체 정의로 다시 적는다. 전체 정의는 `valueType`, `repeatable`, `domain`, `cli.valueName`을 공유 정의와 같게 둔다(ATIP-0027 1.3). 20개는 지킨다. `ref`는 공유 정의가 반복 옵션인데 `evidence add`와 `evidence audit`에서 값 하나다. `ref`는 공유 인자에서 빠지고 `changes`와 `evidence`가 따로 정의한다(결정 7).
- 여러 값을 받는 operand는 입력 문서에서 복수 이름을 쓴다: `briefs.approve`의 `changes`, `divergences.accept`와 `reviews.scenario`의 `scenarios`. 반복 옵션 `briefs approve --digest`와 `findings create --scenario`는 값 하나인 같은 이름과 `cli.valueName`을 달리 적는다. 명령 줄은 바뀌지 않는다.
- `limit`, `cursor`, `all`, `dry-run`은 예약 인자가 되고 공유 인자 33개가 남는다. constraint와 validator의 코드는 그 operation의 `errors`에 싣는다. 0.48은 9개 명령에서 23건이 빠져 있다.
- 모든 operation이 `--input <JSON|FILE|->`을 받는다(ATIP-0034 1.1). 0.48에서 받지 않던 read 31개와 새 operation 4개가 받게 된다. 문서의 키는 인자의 camelCase 이름이다. operand도 이름으로 적고 `operands` 배열은 없다(ATIP-0034 2.1). 0.48의 입력 예시 49개 가운데 27개가 `operands`를 쓴다.
- 숫자는 JSON 숫자다. `{"round": "1"}`은 `INPUT_INVALID`, 사유 `INVALID_VALUE`, 필드 `/round`다(ATIP-0019 1.1). 0.48은 인자 schema 17곳에서 숫자 문자열을 받는다. argv와 `cli.env`의 정수 단어는 `-?(0|[1-9][0-9]*)`이고 ±(2^53−1) 안이다(ATIP-0033 2.3). 0.48이 1로 읽던 `--round +1`과 `--round 01`은 `INPUT_INVALID`, 사유 `INVALID_VALUE`, 필드 `/round`로 거절된다. `-0`은 0이다. 문서에서는 정수 값의 JSON 숫자 `1.0`과 `1e3`을 받는다. 0.48은 이것을 거절했다. 이 동작을 고정하던 시나리오 `atip.inputorder.08`, `atip.inputorder.09`, `atip.input13.01`은 같은 id로 다시 쓴다.
- 문서에 올 수 없는 키는 control 인자 여섯(`commit`, `planDigest`, `limit`, `cursor`, `all`, `fields`)과 전송 플래그 넷뿐이다(ATIP-0034 3.1). 사유는 `CONTROL_IN_DOCUMENT`다. 0.48이 문서에서 거절하던 `repo`와 `as`는 문서와 batch 항목에 올 수 있다. `top`도 문서에 올 수 있다.
- batch는 0.48이 받던 write operation 44개가 그대로 받는다. batch 답의 `data`는 `items`만 가진다. `schema/batch-report.schema.json`이 다른 멤버를 막는다(`additionalProperties: false`). item마다의 결과는 지금처럼 `items[].status`의 `written`, `unchanged`, `failed`, `skipped`다(ATIP-0047 2.2).
- 0.48은 44개 batch 답 모두의 `data`에 `unchanged`, `waitingOn`, `nextOmitted`를 싣는다. 0.49에서 이 셋은 `meta.x-canon`으로 간다. `meta`는 `x-`로 시작하는 도구의 멤버를 받는다(ATIP-0001 1.5, ATIP-0004 3.1). 한 건짜리 답의 `data`에 있는 같은 세 멤버는 그대로다.
- 실패 경로: 문서가 JSON이 아니거나 객체가 아니거나 비었거나 읽을 수 없으면 `INPUT_INVALID`의 `NOT_JSON`, `NOT_OBJECT`, `EMPTY`, `UNREADABLE`이다. argv와 문서가 같은 인자에 다른 값을 주면 지금처럼 `INPUT_CONFLICT`다.

### F3 성공한 답

| 멤버 | 0.48 | 0.49 |
| --- | --- | --- |
| `meta.contract`, `meta.contractVersion` | `atip/1`, `1.6` | `atip/2`, `2.0` |
| `meta.command` | `evidence add` | `meta.operation`: `evidence.add`(ATIP-0001 1.5) |
| `meta.context` | `repo` | `repo`와 `as`. 인자, 환경 변수, 발견 가운데 실제로 쓰인 값이다(ATIP-0001 1.6) |
| `meta.next[]` | `{command, argv, reason}` | step `{operation, arguments, reason?}`. 셸 명령 줄이 없다(ATIP-0021 3.1). 호출자가 ATIP-0034 4의 규칙으로 명령 줄을 만든다 |
| `meta.warnings[].field` | 옵션 이름(`--surface-ref`)이나 설정 키 | 입력 문서의 JSON Pointer(`/surfaceRef`)만 싣는다(ATIP-0003 1.1). 설정 키를 가리키던 경고는 `field`가 없어지고 키는 `message`에 남는다 |
| `meta.x-canon` | 상태를 담지 못하는 report의 `unchanged`, `waitingOn`, `nextOmitted` | batch 답의 같은 셋도 싣는다(F2) |
| `meta.output` | 출력이 둘 이상인 명령에 있다 | 규칙은 같다. 출력이 하나인 `init-check`의 답에는 없다 |
| `list`의 `data` | `findings`, `scenarios` | `items`와 `meta.page`(ATIP-0028 1.1). `changeId`, `asOf`, `summary`는 옆에 남는다 |
| `get`, `list`, `create`의 item | `id`가 없는 것이 있다 | 문자열 `id`가 있다(ATIP-0018 1.2, 1.5). 기존 멤버(`changeId`, `runId`, `scenarioId`)는 남는다 |
| `skills show`의 `data` | `{name, text, guides, full?}` | `skills.get`: `{id, description, text, full?}`. `skills.list`: `{items: [{id, description}]}`(ATIP-0046 1.1) |

- `meta.schemaVersion`, `meta.tool`, `meta.toolVersion`, `meta.coverage`, `meta.page`, `meta.fields`와 step과 catalog의 `x-canon`은 그대로다. 멤버가 없어지거나 이름이 바뀐 report는 schema version의 major를 올리고, 멤버가 더해진 report는 minor를 올린다. `create` 8개의 답에 `id`가 생긴다: change의 slug, pack의 `sha256:<hex>`, run id, `<area>.<surface>`, `<change>_<round>_<seq>`, `NAME@VERSION`, scenario id, subject id다. finding의 id는 `findings close`와 `trace`가 받는 키와 같다.
- `evidence add`와 `divergence add`는 `create`가 되지 않는다(결정 1). `create`의 답은 "The created item object (carrying `id`)"다(ATIP-0018 1.5). evidence의 답은 기록 여러 개와 기록 밖의 결과이고 divergence의 답은 기록이 놓인 자리다. 둘 다 id를 가진 item이 아니다. action `evidence.add`, `evidence.add-all`, `divergences.add`로 남고 canon이 새 id를 만들지 않는다.
- `divergences.list`의 item `id`는 `<project>:<scenario>`다(결정 3). spec root가 여럿이어도 한 줄을 가리킨다. `export`의 manifest 답은 report 출력이 되고 `data`는 그대로다(결정 4). `data` 안에서 canon 명령을 적는 문자열은 모양을 그대로 두고 명령 철자만 0.49 형식으로 바꾼다. `context`의 `commands[].command`, `briefs.get`과 `features.create`의 `next`, `evidence.add`의 `records[].next`가 그렇다.
- 실패 경로: 다른 인자로 받은 cursor를 넘기면 지금처럼 `CURSOR_INVALID`이고 필드는 `/cursor`다.

### F4 실패한 답과 종료 코드

| 항목 | 0.48 | 0.49 |
| --- | --- | --- |
| `error.refused` | 없다 | 필수다. 일을 시작하기 전의 거절이면 `true`다(ATIP-0002 1.2) |
| `error.field` | 옵션 이름(`--round`)이나 포인터 | 언제나 입력 문서의 JSON Pointer다(`/round`, 문서 전체는 `""`). 값이 argv에서 왔어도 같다(ATIP-0034 3.2). `PLAN_STALE`은 `/planDigest`, `CURSOR_INVALID`는 `/cursor`다. `CONFIG_INVALID`의 사유 `STORAGE`는 `field`가 없고 canon.yaml의 키를 `message`에 적는다. 0.48은 그 키(`tiers.hot.path`)를 `field`에 실었는데, 입력 문서에서 가리키는 것이 없다(ATIP-0002 1.1). registry의 `STORAGE` 사유와 `CONFIG_INVALID`의 `fix` 문구, 그 키를 `field`로 내는 두 곳(`read_cause.rs`, `migrate_storage.rs`), 키가 `field`라고 적은 `tier/local.feature`의 시나리오도 이에 맞춰 바꾼다. 입력 밖의 것을 `field`나 `error.details[].field`에 싣던 다른 자리도 같다. 아래 "입력을 가리키지 않던 `field`"의 목록대로 고친다 |
| `error.hint` | 문자열 | 객체 `{text}` 또는 `{operation, arguments?, missing?, text?}`(ATIP-0021 2.1) |
| `error.expected` | 닫힌 집합의 값 | 그 밖에 `UNKNOWN_ARGUMENT`와 `MISSING_ARGUMENT`에서는 그 operation의 인자 이름 전부다(ATIP-0002 1.1). `OPERATION_NOT_FOUND`와 `OPERATION_REQUIRED`에서는 operation id와 컬렉션 이름이다 |
| `error.received` | 문자열 | 받은 JSON 값 그대로다. 숫자, boolean, 배열, 객체일 수 있다(ATIP-0002 1.1) |
| 실패한 답의 `meta.operation` | `meta.command`가 해석된 데까지의 단어다 | `OPERATION_REQUIRED`에서는 컬렉션 이름이고 단어 없이 부르면 없다. `OPERATION_NOT_FOUND`에서는 없다. `schema`가 모르는 operation을 거절할 때만 `schema`다(ATIP-0001 1.5) |
| registry 항목 | `exit` | `refused`. `_FAILED` 코드 11개에 `verdict: true` |
| 없어지는 코드와 사유 | `USAGE`, `UNKNOWN_COMMAND`, `COMMAND_REQUIRED`, 사유 `UNKNOWN_KEY`, `FLAG_ONLY_KEY` | `INPUT_INVALID`와 사유, `OPERATION_NOT_FOUND`, `OPERATION_REQUIRED`, 사유 `UNKNOWN_ARGUMENT`, `CONTROL_IN_DOCUMENT` |
| 종료 코드 | 0 성공, 1 실행 뒤의 실패, 2 거절 | 같다. `refused: false`가 1, `refused: true`가 2다(ATIP-0011 1.1) |

- 오류 코드 232개 가운데 228개는 이미 `atip/2`의 조건 단어로 끝나고 종료 코드와 `retryable`이 그 조건에 맞는다. 종료 코드가 바뀌는 코드는 없다. registry는 셋이 빠지고 `OPERATION_NOT_FOUND`, `OPERATION_REQUIRED`, `AUTHENTICATION_REQUIRED`, `SKILL_NOT_FOUND`가 더해진다. 다음 항목의 코드 다섯도 빠지고, 아래 목록의 `BRIEF_APPROVAL_INCOMPLETE`가 더해져서 229개가 된다. 0.48과 같은 코드는 224개다. `AUTHENTICATION_REQUIRED`는 canon이 내지 않지만 모든 도구가 싣는 core 코드다(ATIP-0002 5.1).
- `USAGE`가 나던 경우는 `INPUT_INVALID`의 사유로 나뉜다. 도메인을 벗어난 값은 `INVALID_VALUE`, 모르는 옵션은 `UNKNOWN_ARGUMENT`, 빠진 필수 인자는 `MISSING_ARGUMENT`다. 선언된 constraint를 어기면 `CONSTRAINT`, argv 문법 오류와 `--input`을 두 번 준 경우는 `SYNTAX`다. 고를 수 없는 `--fields` 경로는 필드 `/fields`다. canon 소스에서 `USAGE`를 적은 줄은 23개 파일의 207줄이다.
- `code: "USAGE"`인 validator 48개는 `INPUT_INVALID`가 된다. 단일 인자를 검증하는 21개는 사유를 `INVALID_VALUE`로, 복수 인자를 검증하는 27개는 canon이 등록하는 `VALIDATOR`로 바꾼다. 인자 값의 범위를 canon의 세부 코드로 거절하던 `arg_rules`의 도메인 행은 `domain`으로 선언되어 `INPUT_INVALID`의 `INVALID_VALUE`가 된다. 도메인은 인자 값의 제한을 모두 적고 코드를 갖지 않으며(ATIP-0020 1.1), 도메인을 벗어난 값의 사유는 `INVALID_VALUE`다(ATIP-0002 4.3). 그 뒤 아무도 내지 않는 `TASK_ID_INVALID`, `TRACE_OPERAND_INVALID`, `SEARCH_QUERY_REQUIRED`, `INIT_ARGUMENT_INVALID`, `REGIME_KEY_INVALID`는 registry에서 빠진다. handler나 validator가 내는 canon의 세부 인자 코드(`CHANGE_ARGUMENT_INVALID`, `EVIDENCE_ARGUMENT_CONFLICT`, `ROLE_INVALID` 등)는 남고(ATIP-0002 4.2) 지금처럼 그 operation의 `errors`에 싣는다. implied인 코드는 core 코드 일곱, 그 operation이 선언한 예약 인자의 코드, batch의 `BATCH_INCOMPLETE`뿐이다(atip `crates/atip/src/catalog.rs`의 `implied_codes`).
- `verdict: true`는 일을 끝까지 했고 판정이 부정적이라는 뜻이다(ATIP-0002 5.1). 11개는 `ADAPTER_AUTHORIZATION_FAILED`, `ADAPTER_VALIDATION_FAILED`, `ARTIFACTS_VERIFY_FAILED`, `BRIEF_CHECK_FAILED`, `CONFIG_CHECK_FAILED`, `CONTEXT_PACK_VERIFY_FAILED`, `FORMAT_CHECK_FAILED`, `GATE_CHECK_FAILED`, `REPORT_CHECK_FAILED`, `SELFTEST_FAILED`, `SKILLS_CHECK_FAILED`다. 나머지 17개는 쓰기나 실행의 실패다. CLI에서는 두 경우 모두 종료 코드가 1이며, 차이는 registry 항목의 `verdict` 멤버뿐이다.
- `code`, `message`, `retryable`, `reason`, `suggestions`, `details`는 그대로다. `error.retryAfter`는 새 선택 멤버이고 canon은 쓰지 않는다. 실패 경로: 거절에는 `data`가 없다. 일을 시작한 뒤의 실패만 `data`에 부분 보고를 실을 수 있다(ATIP-0002 1.3).
- 입력을 가리키지 않던 `field`. 모두 0.48에서 물려받은 동작이다. `1984956a2`의 소스에서 `CliError`, `details`, 경고의 `field`를 모두 훑어 찾은 것이 아래가 전부다. `field`가 없어지는 자리에서는 가리키던 것이 `message`에 남는다.
  - `CI_ENV_REQUIRED`의 `field`는 GitHub Actions 환경 변수 이름(`GITHUB_ACTIONS` 등)이었다. `field`가 없어진다. 빠진 변수는 지금처럼 `message`에 모두 적힌다. registry의 의미 문구에서 `field`를 뺀다.
  - `DELEGATION_REQUIRED`의 사유 `POLICY_UNAPPROVED`는 정책 설정(`delegation`)을, `NO_REVIEW`와 `REVIEW_REVISE`는 review 기록(`review`)을, `OPEN_BLOCKER`는 finding 기록(`finding`)을 `field`에 실었다. 넷 다 `field`가 없어진다. `NO_GRANT`의 `/as`와 `SAME_ACTOR`의 `/actor`는 입력 인자를 가리키므로 남는다.
  - `OPEN_BLOCKER`의 `error.details[]`는 항목마다 finding id(`<change>#<round>.<seq>`)를 `field`에 실었다. registry의 사유 문구가 이를 약속한다. 항목의 `field`가 없어지고, 각 항목의 `message`가 finding id를 0.49의 철자(`<change>_<round>_<seq>`)로 적는다. 이 id는 `findings close`가 그대로 받는다. registry 문구는 id가 `error.details[].message`에 있다고 적는다.
  - `evidence add-all`의 미리 판정이 기록을 거절한 `PROMOTION_INVALID`는 report에서 만든 기록의 순번을 `field`(`/1`)에 실었다. 입력 batch의 항목이 아니므로 `field`가 없어지고, 순번과 scenario는 `message`에 남는다. `atip/codeexit.feature`의 해당 시나리오도 바꾼다.
  - `BATCH_INCOMPLETE`는 `--input` batch의 항목이 멈춘 경우에만 나고, `field`가 그 항목의 `/<index>`다(ATIP-0047 2). 0.48은 다른 두 멈춤에도 이 코드를 썼고 `field`에 입력 밖의 순번을 실었다. `evidence add-all`이 기록을 승격하다 멈추면 `EVIDENCE_INCOMPLETE`(사유 `PROMOTION_INVALID`)가 된다. `briefs approve`가 여러 change 가운데 하나에서 멈추면 새 코드 `BRIEF_APPROVAL_INCOMPLETE`가 된다. 이 코드는 `refused: false`, 종료 코드 1이고 `data.approvals`는 그대로다. 둘 다 `field`가 없다.
  - 두 멈춤의 `reason`은 멈춘 change나 기록의 거절 코드이고, `meta.next`의 첫 step은 한 일을 읽는 step이다(ATIP-0002 3.2). registry는 `BRIEF_APPROVAL_INCOMPLETE` 아래에 approve가 멈출 수 있는 거절 코드를 사유로 싣는다(ATIP-0002 6). `BRIEF_APPROVAL_INCOMPLETE`는 `briefs.approve`의 `errors`에 싣는다(ATIP-0022 5.2). `EVIDENCE_INCOMPLETE`의 의미와 `fix` 문구는 `add-all`의 부분 승격을 적고, `BATCH_INCOMPLETE`의 문구는 `--input` batch만 적는다.
  - 실제 인자와 이름이 다른 포인터 둘은 고친다. `divergences accept`에서 색인에 없는 scenario는 `/scenario`에서 `/scenarios`가 되고, `findings close`의 0인 round나 seq는 `/round`와 `/seq`에서 `/id`가 된다. 그 hint는 id 철자로 적는다.
  - `canon dashboard`의 `/api/*`는 선언 밖이어서 그대로다. 정책 설정을 적는 `DELEGATION_INVALID`와 `STORAGE_ROWS_NOT_CARRIED`는 경고이고 F3의 `meta.warnings[].field` 행대로 `field`가 없다.

### F5 `schema`, 도움말, 버전, 가이드

- `canon schema --json`은 tree 문서다: `binding`(`cli`), `level`(`L2`), `surface`(`v1`), `arguments`, `collections`, `operations`. 0.48의 `commands`, `options`, `kind: group`은 없다. 문서의 종류는 `group`이 `collection`으로, `command`가 `operation`으로 바뀐다. 고르는 인자는 `canon schema <OPERATION_OR_COLLECTION>`, `--collection`, `--schemas`, `--errors`, `--error <CODE>`, `--warnings`, `--warning <CODE>`다(ATIP-0035 2). `--as <ROLE>`은 canon의 인자로 남는다(결정 10).
- operation 문서는 `operands`와 `options` 대신 `arguments` 하나를 가진다. `valueName`, `short`, `env`는 `cli` 아래로 가고 `flagOnly`는 없어진다. `switch`는 `boolean`이다. `input`은 모든 operation에 있고 `examples`는 명령 줄이 아닌 입력 문서다. 기본값과 같은 멤버는 싣지 않는다(ATIP-0022 5.2).
- `canon --help`의 첫 줄은 `canon schema --json`, `canon skills list`, `canon skills get <ID>`를 적는다(ATIP-0035 1.3). `--help`나 `--version`을 `--json`과 함께 주면 지금처럼 명령 단어를 먼저 해석한 뒤 거절한다. 코드는 `USAGE`에서 `INPUT_INVALID`로, 필드는 `--help`와 `--version`에서 `""`로, `hint`는 문자열에서 객체로 바뀐다(ATIP-0035 1.2). `canon --version`의 출력은 그대로다.
- 가이드는 `canon skills list`와 `canon skills get <ID> [--full]`이다. 가이드 이름 26개가 id이고 가이드마다 `description`이 생긴다. 가이드 26개의 본문에서 fence로 적은 canon 명령도 0.49 철자로 바꾼다. `skills list`는 `--limit`, `--cursor`, `--all`, `--fields`를 받고 `meta.page`를 싣는다(ATIP-0046 1.1, ATIP-0035 3). 두 operation은 저장소 없이 답한다.
- `skills get`의 `id`는 닫힌 enum이 아니고 예약 인자다. 없는 가이드는 `SKILL_NOT_FOUND`, 필드 `/id`이고 `expected`에 가이드 id가 있다(결정 9). 0.48은 `USAGE`, 필드 `NAME`으로 거절한다.
- 생성 명세(`docs/cli/canon.cli.json`)는 `specVersion`을 `"4"`로 올리고 `tree`, `collections`, `operations`, `schemas`, `errors`, `warnings`를 `canon schema`의 답 그대로 싣는다. `exitTable`은 없어진다. 실패 경로: 없는 operation이나 컬렉션은 `OPERATION_NOT_FOUND`(`/operation`, `/collection`)다. 컬렉션에 `--schemas`를 주면 `INPUT_INVALID`(`/schemas`)다. 없는 코드는 `INPUT_INVALID`(`/error`, `/warning`)다(ATIP-0022 1.2~1.4).

### F6 0.48 저장소의 이동

`canon migrate`의 규칙은 지금과 같다. 인자 없이 부르면 미리보기와 `planDigest`만 나온다. `--commit --plan-digest`로 적용하고, 바뀌는 파일은 먼저 `.canon/migrate-backup/`에 복사된다. 되돌리는 명령은 `canon migrate-revert`다. 0.49 단계가 읽는 곳은 0.28 단계와 같은 아래 네 곳이고 그 밖의 파일은 읽지 않는다.

| migrate가 읽는 곳 | 0.49 단계가 하는 일 |
| --- | --- |
| `AGENTS.md`의 canon 블록 | 마커 사이를 0.49의 블록으로 바꾼다. 마커 밖의 글은 그대로다 |
| 스킬 stub과 설치 잠금 | 잠금에 적힌 canon이 0.49보다 옛것이면 다시 설치한다. 지금 코드의 기준은 0.28이어서 0.49로 올려야 한다 |
| `.claude/settings.json`, `.codex/hooks.json`의 hook 명령 | 단어만 바뀐 43개 철자는 명령 단어를 새 철자로 바꾸고 뒤의 인자는 그대로 둔다 |
| pre-commit 스크립트, hook이 가리키는 retrieve hook 스크립트 | 배포본과 다르고 옛 철자를 부르면 배포본으로 바꾼다 |

- 두 hook 파일에서 명령 단어만 바꿔서는 안 되는 줄은 미리보기에 나열하고 고치지 않는다. 0.28 단계에는 없던 일이다. 해당하는 줄은 `--id`가 되는 `create` 다섯, `task done`, `finding close`, operand 없이 부른 `brief show`, `brief check`, `skills show`, 그리고 `init --check`, `migrate --revert`, `evidence add --all-scenarios`와 F2의 옛 옵션을 쓴 줄이다.
- canon의 것이 아닌 파일(워크플로, justfile, 셸 스크립트, 다른 도구의 스킬, 마커 밖의 글)은 찾지 않는다. 릴리스 노트에 옛 철자와 새 철자의 표를 싣는다. 답을 읽는 프로그램과 `operands`, 숫자 문자열, `<change>#<n>`, argv의 정수 `+1`이나 `01`을 보내는 호출자에게도 릴리스 노트로만 알린다.
- 0.49를 설치한 뒤 migrate하기 전까지 retrieve hook이 guidance를 넣지 않는다. 설치된 스크립트는 `canon regime show`를 부르는데, 그 호출이 거절되면 실패를 무시하고 아무 알림 없이 종료 코드 0으로 끝난다. 0.49는 옛 철자를 부르는 이 스크립트를 찾아 `status`, `gate check`, `context`의 경고에 적고 `meta.next`의 첫 step으로 `migrate`를 둔다. hook이 dispatch를 막지 않는다는 규칙은 바꾸지 않는다. 이 문제는 migrate를 해야 없어진다.
- 이 세 명령과 `canon gate check`를 부르는 hook은 철자가 같아서 migrate 전에도 실행된다. 다만 그 답의 봉투는 0.49를 설치한 때부터 F3과 F4의 모양이다. migrate 전의 `AGENTS.md` 블록이 적은 `canon skills show`, `canon subject new`, `canon change new`, `canon scenario new`, `canon review scenario`, `canon finding add`, `canon subject move`는 F1대로 거절된다.
- 릴리스 노트는 `### Breaking`으로 시작하고 0.47처럼 "`canon migrate`로 올린다"를 첫 줄에 둔다. 선언, 별칭이 없다는 사실, 옛 철자와 새 철자의 표, F3과 F4의 멤버 표를 싣는다. batch 답의 세 멤버가 옮겨 간 자리와 `--input`의 변화를 싣는다. argv의 정수 단어가 `-?(0|[1-9][0-9]*)`이어서 `+1`과 `01`이 거절된다는 줄과, 문서에서 정수 값의 JSON 숫자 `1.0`과 `1e3`을 받게 된다는 줄을 싣는다. `CONFIG_INVALID`의 사유 `STORAGE`에서 `error.field`가 없어지고 키가 `message`로 간다는 줄, F4의 "입력을 가리키지 않던 `field`" 목록과 두 멈춤의 새 코드, 도메인 행의 세부 코드가 `INVALID_VALUE`가 되는 옛 코드와 인자의 목록, registry에서 빠지는 코드 다섯도 싣는다. migrate가 고치는 것과 나열만 하는 것, migrate 전의 retrieve hook 동작도 싣는다.
- 실패 경로: 미리보기 뒤에 대상 파일이 바뀌면 `PLAN_STALE`이고 쓰이는 것이 없다. `AGENTS.md`의 마커가 한 쌍이 아니면 블록을 고치지 않고 이유를 낸다.

### F7 선언, CI, 커밋 계획

- 의존은 git 태그에서 crates.io의 `atip = "0.4.1"`로 바뀌고 검사기는 `@journeykit/atip-check` 0.5.1이다. CI의 실행 줄은 `atip check --bin target/debug/canon --level L2 --jobs 4 --deep --fixture …` 그대로이고 픽스처는 0.5의 형식으로 다시 쓴다. 선언은 `ATIP 2.0 CLI L2` 하나이고 `canon dashboard`의 `/api/*`는 어느 선언에도 들지 않는다. 실패 경로: 선언 상수, 픽스처, CI의 실행 줄이 같은 계약과 level을 가리키는지 대조하는 시험을 둔다. 하나라도 `atip/1`로 남아 있으면 시험이 실패한다.
- 한 바이너리는 계약 하나를 선언하고(ATIP-0004 2.4) 크레이트 0.4는 `atip/2` 봉투만 낸다. ==**스위트는 커밋 3부터 커밋 8 전까지 통과하지 못한다.**== 시험 파일 199개가 명령 줄이나 계약 토큰을 갖고 있다. 커밋마다 워크스페이스는 컴파일되고, 리뷰는 아래의 확인으로 한다.

| # | 커밋 | 크기(상한) | 확인 |
| --- | --- | --- | --- |
| 1 | plan: brief, `command-table.md`, 플랜 리뷰, 승인 | 이 디렉터리 | Acceptance의 절차 |
| 2 | spec: 이 변경의 시나리오 | `.canon/specs` 78개 파일까지 | `canon format`, `canon inventory sync`. 스위트가 통과한다 |
| 3 | build: 크레이트 0.4.1, 검사기 0.5.1, 같은 커밋에서 타입 전환(registry의 `exit`를 `refused`와 `verdict`로, `hint`를 객체로, `field`를 포인터로, `USAGE`의 대체, 0.4에 없는 65개 항목) | 소스 29개 파일의 `atip::` 478곳, `USAGE` 207줄, `hint` 441곳 | 워크스페이스가 컴파일된다. `canon schema --errors --json`이 registry schema에 맞는다 |
| 4 | operations: 명령 트리, 84개 operation, 옛 철자 표, 문구 속 명령 단어 | 명령 트리 2,933줄, 명령 줄이 있는 소스 파일 153개 | `canon schema --json`의 operation id 84개가 `command-table.md`와 같다. tree와 operation 문서가 catalog schema에 맞는다 |
| 5 | input과 answers: 모든 operation의 `--input`, 이름으로 적는 operand, 숫자, batch 답, step, `list`의 `items`, `skills list` | 입력 처리 1,311줄, step을 만드는 15개 파일 | 검사기의 catalog 규칙 전부. 답의 step을 명령 줄로 바꿔 실행한다 |
| 6 | guides: 가이드, `AGENTS.md` 블록, stub, retrieve hook 스크립트 | 가이드 28개 파일, stub 12개 | `canon skills-check` |
| 7 | migrate: 0.49 단계와 알림 | migrate 소스 | Acceptance의 F6 |
| 8 | tests: argv 배열, 단언, 0.5 형식의 픽스처, conformance 말뭉치 | 시험 파일 199개, argv 배열 4,604개, 말뭉치 555개 파일 | 스위트 전체와 `atip check`. 처음으로 통과하는 커밋이다 |
| 9 | docs와 release: 웹사이트, 설계 문서, CI 작업, 버전, CHANGELOG | 문서 31개 파일 | 문서 빌드, 릴리스 PR의 CI |

## Acceptance

- F1 ==**옛 철자 표의 바뀐 명령 50개와 옛 옵션을 하나씩 부르는 시험이 있다.**== 각 호출은 종료 코드 2이고 `error.hint.operation`이 표의 새 operation이며 작업 트리가 그대로다. `canon schema --json`의 operation id 84개, 컬렉션 17개, singleton 5개가 `command-table.md`와 같다. 84개 operation은 각각 canon의 시험이 만든 임시 저장소에서 한 번 이상 실행된다. destructive 5개는 그 저장소에서 미리보기와 적용을 차례로 한다. `canon briefs`는 `OPERATION_REQUIRED`다. 실패 경로: `canon briefs get approve`와 `canon changes create --id approve`는 종료 코드 2, 필드 `/id`이고 쓰이는 것이 없다.
- F2 operation 84개가 모두 `--input`을 받고, argv로 준 호출과 문서로 준 호출의 `data`가 같다. `{"repo": "…", "as": "planner"}`가 든 문서가 통과한다. `canon search x --top 3`은 hit를 3개까지 내고 `meta.page`가 없다. 모든 batch 답의 `data`에 `items`만 있고 `unchanged`, `waitingOn`, `nextOmitted`는 `meta.x-canon`에 있다. 문서의 `{"round": 1.0}`은 `{"round": 1}`과 같은 `data`를 낸다. 실패 경로: `{"operands": ["a"]}`는 `UNKNOWN_ARGUMENT`(`/operands`), `{"round": "1"}`은 `INVALID_VALUE`(`/round`), argv의 `--round +1`과 `--round 01`은 `INVALID_VALUE`(`/round`), `{"limit": 5}`는 `CONTROL_IN_DOCUMENT`(`/limit`)다. `canon search x --limit 3`, `canon gate install-hooks --timeout 30`, `canon artifacts verify --full`은 `UNKNOWN_ARGUMENT`다.
- F3 모든 성공 봉투에 `meta.operation`이 있고 `meta.command`가 없다. `--as planner`를 준 답의 `meta.context.as`가 `planner`다. `meta.next`의 모든 항목이 step schema에 맞고 명령 줄로 바꿔 실행된다. `findings.list`와 `divergences.list`의 item마다 `id`가 있고 `--limit 1`의 답에 `meta.page.nextCursor`가 있다. `create` 8개의 답에 `id`가 있다. `canon prompts get reviewer@v1`의 `data`는 0.48의 `show`의 `data`에 `id`가 더해진 것이다. 실패 경로: 다른 인자로 받은 cursor는 `CURSOR_INVALID`다.
- F4 모든 실패 봉투의 `error.refused`가 registry의 값과 같고 종료 코드가 그에 맞는다. `error.field`와 `error.details[].field`가 있으면 `/`로 시작하거나 빈 문자열이고, 그 operation이 선언한 인자 안을 가리킨다. batch에서는 앞에 항목의 `/<index>`가 붙고, `BATCH_INCOMPLETE`의 `field`는 `/<index>`만이다(ATIP-0047 2.2). F4의 "입력을 가리키지 않던 `field`" 목록의 자리마다 `field`가 없거나 고친 포인터인지 단언하는 시험이 있다. 모르는 옵션과 빠진 필수 인자의 `expected`가 그 operation의 인자 이름 전부다. `canon briefs --json`의 `meta.operation`은 `briefs`이고 `canon nosuch --json`에는 `meta.operation`이 없다. registry에 `USAGE`, `UNKNOWN_COMMAND`, `COMMAND_REQUIRED`와 `exit` 멤버가 없고 `verdict: true`가 11개에만 있다. 0.48과 같은 코드 224개의 종료 코드가 0.48과 같다. 실패 경로: 거절 봉투에 `data`가 있으면 봉투 시험이 실패한다.
- F5 `canon schema`의 모든 답이 catalog schema에 맞는다. `canon skills list --json`의 item은 26개이고 `--limit 1`의 답에 `meta.page.nextCursor`가 있으며 각 `id`로 `canon skills get`이 성공한다. `canon schema --as reviewer --json`은 reviewer의 operation만 낸다. 다시 만든 생성 명세의 `tree`, `operations`, `errors`가 바이너리의 답과 같은지 대조하는 시험이 있다. 실패 경로: `canon briefs get --help --json`과 `canon --version --json`은 `INPUT_INVALID`이고 필드가 `""`다. `canon skills get nosuch`는 `SKILL_NOT_FOUND`(`/id`)다. `canon schema evidence add`는 종료 코드 2다.
- F6 저장소 사본 둘로 확인한다. 하나는 0.48로 `init`, `gate install-hooks`, `skills install`을 한 새 저장소이고 하나는 canon 저장소의 0.48 시점이다. migrate 전에 `canon status --json`의 `meta.next[0].operation`이 `migrate`이고 경고가 retrieve hook을 적는다. 그때 설치된 retrieve hook 스크립트는 종료 코드 0으로 끝나고 아무것도 내지 않는다. 적용 뒤에는 같은 입력에서 guidance를 낸다. 적용 뒤 `AGENTS.md`의 마커 밖 줄이 바이트 그대로이고 둘째 `migrate`는 바꿀 것이 없다고 답한다. `canon migrate-revert` 뒤 모든 파일이 migrate 전과 바이트가 같다. 실패 경로: `canon task done add-login#2`와 operand 없는 `canon brief show`를 hook 줄로 심으면 migrate는 그 줄을 고치지 않고 미리보기에 싣는다.
- F7 CI의 `atip check --level L2 --deep`이 검사기 0.5.1과 새 픽스처로 통과한다. `Cargo.lock`에 git 원천의 `atip`이 없다. 커밋 2의 트리와 커밋 8의 트리에서 스위트가 통과하고 커밋 3~7은 표의 확인이 통과한다. 실패 경로: 0.4 형식의 픽스처를 주면 검사기가 `FIXTURE_INVALID`를 내고 실패한다. `atip check --deep`으로 확인되는 것은 픽스처가 부른 호출의 계약 적합성뿐이다. canon의 시험이 따로 확인하는 것은 다섯이다. 게이트와 기록의 동작은 0.48의 시나리오로, 옛 철자 표의 모든 행은 F1로, migrate는 F6으로, 생성 명세는 F5로 확인한다. 픽스처가 `notRun`에 둔 operation은 canon의 시험이 직접 부른다. 0.48의 픽스처에서는 `dashboard` 하나다.
- 절차: 이 변경은 feature다. `canon brief check`가 종료 코드 0이다. 독립 세션의 플랜 리뷰가 `approve`이고 P0, P1 지적이 없다. 승인은 사람의 답이다. 흐름 단계마다 시나리오가 있고 표면마다 실패 사례가 있으며, 시나리오마다 evidence와 다른 행위자의 review가 있다. 릴리스 전에 `just atip-deep`과 `just rule-calls-check`를 한 번 돌린다. 되돌리는 방법은 `canon migrate-revert`와 0.48 바이너리의 재설치다. 이 변경은 기록의 형식을 바꾸지 않는다.

## Questions and assumptions

- 질문 1: canon 명령 80개 가운데 50개의 철자를 F1의 표대로, 별칭 없이 바꿀지? 기본은 바꾼다. 복수 컬렉션과 `get`, `create`는 계약이 요구하고 표는 그 밖의 단어를 바꾸지 않는다. 옛 철자를 부른 호출자는 거절과 새 철자를 받는다.
- 질문 2: `--input` 문서의 `operands`와 숫자 문자열, 오류 코드 `USAGE`를 같은 릴리스에서 한 번에 없앨지? 기본은 없앤다. 계약이 다른 답을 남기지 않는다. 그런 문서를 보내는 스크립트는 고칠 때까지 거절되고 `USAGE`로 분기하던 스크립트는 그 가지에 들어가지 않는다. argv의 정수 `+1`과 `01`도 같은 날부터 거절된다(ATIP-0033 2.3).
- 질문 3: canon을 쓰는 다른 저장소는 0.49를 설치하는 날 각자 `canon migrate`를 하고 `--json` 출력을 읽는 CI와 hook을 고칠지? 기본은 그렇게 한다. `gate check`, `status`, `context`는 철자가 같지만 답의 봉투가 설치한 때부터 바뀐다. `meta.command`, `meta.next[].argv`, 문자열 `error.hint`, `USAGE`, `CONFIG_INVALID`(`STORAGE`)의 `error.field`, F4 목록의 `field`와 두 멈춤의 `BATCH_INCOMPLETE`, 그리고 도메인 행의 세부 코드(`FINDING_ARGUMENT_INVALID`의 값 범위, registry에서 빠지는 다섯 코드 등)를 읽는 프로그램은 migrate와 상관없이 그날부터 동작하지 않는다. migrate 전에는 retrieve hook이 오류를 내지 않고 guidance 없이 끝난다(F6).
- 위험: `atip/2`의 minor `2.0`은 아직 열려 있고 계약의 명세 55개가 모두 `draft`다(atip 결정 D61, ATIP-0004 5.3). `candidate`가 되기 전에 명세가 호환되지 않게 개정되면 canon도 breaking 변경을 다시 내야 한다. D64가 그런 개정이었다. atip 결정 D63(티켓 99)이 적용되면 다음 검사기 릴리스에서 규칙 id가 바뀔 수 있다. canon은 규칙 id를 참조하지 않고 `atip check`의 통과 여부만 확인한다.
- 결정: 하나의 breaking 변경으로 `next/0.49`에서 하고 단계 전환과 별칭은 없다. CLI만 L2로 선언한다. `gate`는 singleton이고 `dispatch`는 `runs`다(buzz `74cbda67`, `7f253057`). 표면의 선택 열 가지도 canon 오너가 정했고(buzz `26855d41`) 본문은 각각을 "결정 N"으로 가리킨다. 오너(journey)에게 남은 것은 위의 질문 셋이다.

| # | 결정 | 채택하지 않은 안 |
| --- | --- | --- |
| 1 | `evidence.add`, `evidence.add-all`, `divergences.add`는 action으로 남는다 | `create`로 바꾸고 새 id를 만든다 |
| 2 | `search`와 `retrieve`는 `--top <N>`이고 페이지가 없다 | `--limit`에 `--cursor`와 `meta.page`를 더한다 |
| 3 | `divergences.list`의 item `id`는 `<project>:<scenario>`다 | scenario id만 쓴다 |
| 4 | `export`는 `--fields`를 지키고 manifest를 report 출력으로 선언한다 | artifact 출력으로 두고 `fields`를 뺀다 |
| 5 | `artifacts verify --full`을 없앤다. 지금도 언제나 다시 해시한다 | `--rehash`로 이름을 바꾼다 |
| 6 | `export -o`는 `cli.short`로 남는다 | 없앤다 |
| 7 | `ref`는 공유 옵션에서 빠지고 여러 값을 받는 operand는 문서에서 복수 이름을 쓴다 | 한쪽의 옵션 이름을 바꾼다 |
| 8 | run id는 canon이 만든다. `changes create`는 action 이름인 slug를 canon의 validator로 거절한다 | R2에 맡긴다 |
| 9 | `scenarios create --id`는 맨 앞의 `@`를 받는다. `SKILL_NOT_FOUND`, `init-check`, `migrate-revert`, `--hook-timeout`, `--node-kind`, 사유 `VALIDATOR`를 쓴다 | `@`를 거절한다 |
| 10 | `canon schema --as <ROLE>`은 canon의 인자로 남는다 | 없앤다 |

- 가정: 이 brief는 canon 0.49를 빌드하지 않았다. 표와 수치는 `9e44e898`의 생성 명세에서 스크립트로 만들었고 플랜 리뷰가 80행을 다시 만들어 대조했다. 파일 수와 줄 수는 `map.md`의 측정값이고 상한이다. 크레이트 0.4.1의 투영이 F1의 명령 트리를 받는다고 본다.
- 가정: 1차 초안의 catalog를 `schema`만 답하는 임시 프로그램에 싣고 검사기 0.5.1의 catalog 규칙에 돌렸다. 위반은 `export`의 artifact 출력이 `fields`를 선언한 1건이었고 결정 4로 해결된다. 결정 2, 4, 6이 바꾼 `search`, `retrieve`, `export`는 다시 돌리지 않았다. canon 바이너리에 대한 검사가 아니다.
- 가정: 0.48.1은 `main`에 들어갔고 명령, 옵션, 코드를 바꾸지 않았다. `next/0.49`는 0.48.1(`95749ec03`) 위에서 만든다. 이 변경은 주제 `atip-contract`에 채택하고, 다른 주제에 함께 채택할지는 canon 오너가 정한다. atip 명세에 남은 발견 F2~F5, F7~F11은 이 변경을 막지 않는다. 발견마다 canon이 그동안 하는 일은 `proposals.md` 10절에 있다.

## Out of scope

- HTTP와 MCP binding. `canon dashboard`의 `/api/*`를 `atip/2`의 HTTP 모양으로 바꾸는 일. 기록 종류마다 `list`를 두는 읽기 재설계, `where`, `sort`, `include`, 컬렉션의 `query` registry. 비동기 작업, stream, `idempotencyKey`.
- 계약과 위의 결정이 요구하지 않는 동작 변경. 옛 철자의 별칭, 두 계약을 함께 내는 바이너리, 단계별 전환. 다른 저장소의 파일을 찾거나 고치는 일. canon의 오류 코드 이름 정리와 `data` 멤버 이름 정리.

Approved: journey 2026-12-04T01:53:59Z — "단두대 #169: journey chose '3판을 이 digest로 승인' (https://lots.k8s.intranet.moelive.tech/guillotine/169/); edition 3 adds argv integers per ATIP-0033 2.3, STORAGE error without field, five retired codes; full body at forca-storage/projects/canon/2026-12-03-0.49-atip2/brief-body-ed3.md" (relayed by orchestrator canon-BEA via guillotine) (code tree 6fef7b9fe6f892ba971a4ac0c71a57d35eb6a514) (brief sha256:44263923f13a1aaf79e14c039f3511c0afcefb179c791642574f9ed5a738d2d4)
