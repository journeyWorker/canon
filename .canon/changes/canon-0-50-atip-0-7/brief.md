---
waive:
  - rule: "prose.length"
    section: "brief"
    reason: "측정 결과, 바뀌는 계약의 분류 표, 흐름 열 개의 시나리오 계획을 구현자와 리뷰어가 한 곳에서 대조한다"
  - rule: "prose.length"
    section: "intent"
    reason: "검사기 0.7.0이 0.49.0에 낸 실패와 옛 철자 41개의 측정은 이 변경의 범위를 정하는 근거여서 의도에 있어야 한다"
  - rule: "prose.length"
    section: "outcome"
    reason: "이슈 여섯 개의 결과와 추가와 깨짐의 분류 표를 승인자가 한 번에 본다"
  - rule: "prose.length"
    section: "flow"
    reason: "이슈 여섯 개가 열 흐름으로 나뉘고 흐름마다 호출자, 동작, 결과를 적는다"
  - rule: "prose.length"
    section: "detail"
    reason: "철자, 멤버, 오류 코드를 빠짐없이 열거해야 구현자가 다시 조사하지 않는다"
  - rule: "prose.length"
    section: "acceptance"
    reason: "흐름마다 성공 시나리오와 실패 경로가 한 줄에 있어야 한다"
  - rule: "prose.length"
    section: "questions"
    reason: "journey가 정할 항목과 추천을 한 곳에 둔다"
  - rule: "prose.code-citation"
    section: "intent"
    reason: "규칙 id, operation id, 오류 코드는 측정이 지목한 대상의 철자 자체다"
  - rule: "prose.code-citation"
    section: "outcome"
    reason: "결과는 명령, 멤버, 오류 코드의 철자로 적어야 한다"
  - rule: "prose.code-citation"
    section: "flow"
    reason: "흐름의 호출은 명령과 인자의 철자 그대로다"
  - rule: "prose.code-citation"
    section: "detail"
    reason: "명령, 옵션, operation id, 봉투 멤버, 오류 코드는 이 변경이 바꾸는 대상의 철자 자체다"
  - rule: "prose.code-citation"
    section: "acceptance"
    reason: "점검은 명령, 코드, 필드의 철자를 그대로 대조한다"
  - rule: "prose.code-citation"
    section: "questions"
    reason: "질문과 결정은 명령과 멤버의 이름으로 적어야 오너와 구현자가 같은 것을 본다"
  - rule: "prose.parenthetical"
    section: "detail"
    reason: "근거가 되는 명세의 절 번호와 이슈 번호를 괄호로 적어야 리뷰어가 문장과 대조한다"
  - rule: "prose.paragraph-length"
    section: "acceptance"
    reason: "절차의 점검 항목을 한 문단에 둔다"
  - rule: "prose.parenthetical"
    section: "intent"
    reason: "이슈 번호를 괄호로 적어야 측정 결과가 이슈 여섯 개 가운데 어느 것의 범위인지 대조된다"
---
# canon 0.50.0: atip 0.7 검사기 통과, 옛 철자 표 하나로 생성, status의 근거 합계와 승인 ref

Source: canon `origin/main` `4b38d1808`(0.49.0)의 `Cargo.toml`, `.cargo/config.toml`, `tools/atip-check/package.json`, `tools/atip-check/bun.lock`, `.github/workflows/test.yml`, `.github/workflows/publish.yml`, `.github/workflows/pr-guard.yml`, `.github/workflows/build-native.yml`, `scripts/check-release-workflow-safety.py`, `justfile`, `crates/canon-cli/tests/atip/canon.fixture.json`, `crates/canon-model/src/bin/xtask.rs`, `crates/canon-cli/src`(`input.rs`, `status.rs`, `relay.rs`, `brief_approve.rs`, `removed.rs`, `removed_028.rs`, `legacy.rs`, `run/entry.rs`, `spec.rs`), `crates/canon-cli/tests/docs_generated.rs`, `.canon/changes/canon-0-49-atip-2/command-table.md`. 이슈 journeyWorker/canon #167(항목 4 포함), #168, #169, #170, #171, #172. atip `CHANGELOG.md`의 크레이트 0.5.0, 0.6.0과 검사기 0.6.0, 0.7.0 항목. 단두대 #210(atip#91). 측정 원자료는 forca-storage `projects/canon/2026-12-05-0.50/`에 있다.

## Intent

canon 0.49.0은 `ATIP 2.0 CLI L2`를 선언하고 검사기 0.5.3, 크레이트 0.4.2로 `atip check --level L2 --deep`을 통과한다. atip은 크레이트 0.6.0과 검사기 0.7.0을 냈고 두 버전은 단두대 #210의 결정을 포함한다. canon이 그 위로 올라가기 전에 새 검사기가 0.49.0에 무엇을 요구하는지 재야 한다.

0.49.0에는 이슈 여섯 개가 남아 있다. 이슈 #169는 이슈를 연 시점의 크레이트 0.5와 검사기 0.6을 기준으로 썼고, 이슈를 연 사람이 댓글로 목표를 0.6.0과 0.7.0으로 고쳤다. 새 검사기가 실제로 내는 실패는 이 brief의 첫 측정에 있다.

- `--input` 배치에서 객체가 아닌 원소는 `NOT_OBJECT`의 `field`가 `""`다. 단두대 #210이 `/<index>`로 정했다(#170).
- 옛 철자를 부르면 `error.hint.operation`이 새 operation을 가리키는데, `error.expected`에는 그 operation이 없다. 0.49.0에서 옛 명령 50개를 직접 불러 보니 41개가 그렇다(#168).
- 옛 철자 표는 코드에 한 벌(`removed_028.rs`)이고 거절과 `canon migrate`가 그 표를 읽는다. CHANGELOG에서 이 표로 생성하는 블록은 0.28.0과 0.31.0의 행뿐이고, 0.49.0의 표는 CHANGELOG와 변경 디렉터리의 `command-table.md`에 손으로 옮겨 적었다(#171).
- `canon status --json`에 대시보드가 필요한 두 사실이 없다. 주제별 최근 시험 합계와 승인 티켓이다. 같은 명령이 canon 저장소에서 JSON을 내기까지 88.9초 걸렸다(#167).
- 안정판을 낸 뒤 npm의 `next` 태그가 옛 prerelease에 남을 수 있다(#171 댓글).
- `canon status --json`이 읽은 파일의 집합과 digest를 답하지 않아서 pelago와 effectrum의 대시보드가 파일 집합을 각자 추측한다(#167 항목 4).
- main의 ruleset이 필수 점검을 요구하지 않아 빨간 PR을 병합할 수 있다. `Test`는 `paths:` 필터가 있어서 문서만 바꾼 PR에는 보고되지 않으므로, 그 잡을 그대로 필수로 걸면 문서 PR이 영원히 막힌다(#172).

### 측정: 0.49.0에 검사기 0.7.0을 돌린 결과

측정은 샌드박스 `forca-canon-e77bf8d8`에서 `origin/main` `4b38d1808`(0.49.0)을 `cargo build --locked -p canon-cli`로 빌드한 바이너리로 했다. 검사기는 npm `@journeykit/atip-check@0.7.0`이고 인자는 CI와 같은 `atip check --level L2 --jobs 6 --deep --json --fixture crates/canon-cli/tests/atip/canon.fixture.json`이다. 픽스처는 0.49.0의 것 그대로다.

측정을 두 번 했다. 첫 실행(`atip-0.7.0-deep-L2.json`)에는 샌드박스에 `duckdb`가 없었다. 두 번째 실행(`atip-0.7.0-deep-L2-with-duckdb.json`)은 CI가 쓰는 DuckDB 1.5.6(체크섬 확인)을 PATH에 두었고, 이 실행이 기준이다. 점검 67개 가운데 통과 61개, 실패 2개, 지원하지 않음 4개다. 지원하지 않는 4개는 `L2.idempotency-key`, `L2.work`, `L2.stream`, `L1.search`이고 canon이 선언하지 않는 기능이다. 종료 코드는 1(`LEVEL_FAILED`)이다.

| 실패한 규칙 | 근거 | 지목한 operation | 원인 |
| --- | --- | --- | --- |
| `L0.error-field` | ATIP-0002 1.1, 4.3 | 45개: `artifacts.store`, `briefs.approve`, `changes.create`, `changes.defer`, `changes.drop`, `changes.reopen`, `context-packs.create`, `demo-init`, `demo-review`, `divergences.accept`, `divergences.add`, `divergences.defer`, `divergences.resolve`, `evidence.add`, `evidence.add-all`, `evidence.audit`, `export`, `features.create`, `findings.close`, `findings.create`, `gate.install-hooks`, `gate.promote`, `ingest-plans`, `ingest-records`, `init`, `inventory.sync`, `plugins.sync`, `policy.approve`, `prompts.create`, `report.build`, `report.snapshot`, `reviews.brief`, `reviews.change`, `reviews.scenario`, `runs.create`, `runs.end`, `scenarios.create`, `skills-install`, `strategies.promote`, `strategies.rollback`, `subjects.adopt`, `subjects.create`, `subjects.move`, `subjects.unadopt`, `tasks.done` | `--input '[{…}, 3]'`의 객체가 아닌 원소를 `field` `""`로 답한다. 검사기는 `/1`을 요구한다(#170) |
| `L2.batch` | ATIP-0047 1.2, 2 | 같은 45개. 45건 모두 `INPUT_INVALID`(`NOT_OBJECT`)가 `""`다 | #170과 같은 원인이다. 검사기는 `/1`을 요구한다 |

- 이슈 #169 댓글의 새 검사 결과: `L1.catalog`(`cat.list-without-paging`, `cat.atip-prefix-reserved`, item `id`의 `cat.verb-id`를 포함)와 `L1.paging`은 통과다. `oas.components`는 이 실행의 점검 목록에 없고 canon은 OpenAPI를 선언하지 않는다. 0.49.0에서 새 검사기가 canon에 요구하는 변경은 ==**`NOT_OBJECT`의 `field` 하나(#170)**==다.
- 첫 실행에서만 `L1.idempotency`(ATIP-0008 3.1)가 `report.build`와 `report.snapshot`을 지목했다. 성공해야 하는 호출이 `REPORT_FAILED`를 냈고 원인은 `duckdb`가 PATH에 없는 측정 환경이다. 두 번째 실행에서는 통과한다. canon의 결함이 아니다.
- 크레이트 0.6.0 쪽: `Cargo.toml`을 `atip = "0.6.0"`으로 올리고 소스를 고치지 않은 트리(같은 샌드박스, `Cargo.lock`만 갱신)가 컴파일되고, 검사기 0.7.0의 깊은 점검(`atip-0.7.0-deep-on-crate-0.6.0.json`)이 통과 61, 실패 2, 지원하지 않음 4로 0.49.0의 바이너리와 같은 두 규칙(`L0.error-field`, `L2.batch`)과 같은 45개 operation에서만 실패한다. 크레이트 0.6.0이 새로 거절하는 것(item `id`의 선택 여부 #81, 이름 `atip`)은 canon에서 나타나지 않았다.
- 이 측정의 픽스처는 0.49.0의 것이다. 새 규칙이 요구하는 픽스처 입력이 구현 중에 나타나면 구현자가 더한다.

## Desired outcome

- ==**canon 0.50.0이 검사기 0.7.0의 `atip check --level L2 --deep`을 통과한다.**== CI와 `just atip-deep`이 같은 검사기를 쓴다.
- 크레이트 `atip` 0.6.0, `@journeykit/atip-check` 0.7.0이 `Cargo.toml`, `Cargo.lock`, `tools/atip-check/package.json`, `bun.lock`, CI 주석, README에서 한 버전으로 적혀 있다.
- 배치의 객체가 아닌 원소는 `INPUT_INVALID`, 사유 `NOT_OBJECT`, `field` `/<index>`다. 배치가 아니거나 문서 전체가 객체도 배열도 아니면 `""`다.
- 0.49.0의 옛 명령 철자 50개는 `error.hint.operation`이 `error.expected`의 한 원소다. 이 값은 시험이 모든 행을 돌며 확인한다.
- 옛 철자 표는 코드의 한 곳이다. 거절, `canon migrate`의 재작성, CHANGELOG의 표, 문서 페이지가 모두 그 표를 읽고, 생성한 결과가 저장소의 파일과 다르면 점검이 실패한다.
- `canon status --json`의 `subjects[]`에 `evidence`(`tests`, `failures`, `runAt`)와 `approval`(`approvedBy`, `at`, `relay`)이 있다. `canon briefs approve --relay-ref <REF>`가 승인에 티켓을 남긴다.
- `canon status --json`이 느린 이유가 측정되어 있고, 새 멤버가 그 시간을 늘리지 않는다.
- 안정판 발행 뒤 `next`가 `latest`보다 낮은 버전을 가리키면 릴리스 단계가 `next`를 안정판으로 옮긴다.
- `canon status --json`의 `data.inputs`가 `{digest, files}`를 낸다. `files`는 status가 읽은 파일의 정렬된 저장소 상대 경로이고 `digest`는 정확히 그 파일들에 대한 sha256이다.
- 모든 PR에서 항상 실행되는 집계 점검 잡 하나가 `Test`와 `Build Native`의 결과를 모아 통과나 실패를 낸다. 필터로 실행되지 않은 `Test`는 통과로 읽고, main의 ruleset이 이 잡만 요구한다.
- 0.49.0의 계약에서 깨지는 것은 `NOT_OBJECT`의 `field` 하나이고 그 결정은 단두대 #210이다. 다른 깨짐이 생기면 구현 전에 journey가 정한다.

### 분류: 0.49.0의 안정한 계약 대비 추가인가 깨짐인가

0.49.0의 안정한 계약은 인자, 출력 멤버와 값, 오류 코드와 `field`다.

| # | 변경 | 분류 | 근거 |
| --- | --- | --- | --- |
| 1 | 배치의 객체 아닌 원소에서 `NOT_OBJECT`의 `field`가 `""`에서 `/<index>`로 | 깨짐(값 하나). 결정됨 | 단두대 #210. 0.48이 `/1`이었으므로 0.48의 호출자와는 같아진다 |
| 2 | 옛 명령 행의 `OPERATION_NOT_FOUND`에서 `expected`가 새 operation id를 더 가진다 | 추가(집합이 커진다) | 원소가 빠지지 않는다. `expected`를 집합으로 읽는 호출자는 영향이 없고 배열 전체를 동등 비교하는 호출자는 영향이 있다(질문 4) |
| 3 | 크레이트 0.6.0, 검사기 0.7.0으로 고정 | 추가(호출자가 보는 변화 없음) | 측정 절: 0.49.0에서 새 검사기가 요구하는 변경은 #170 하나다. 구현 중에 인자나 출력을 바꿔야 통과하는 규칙이 나타나면 깨짐이고 멈춰서 journey가 정한다 |
| 4 | `status`의 `subjects[].evidence`, `subjects[].approval`, 읽을 수 없는 artifact의 경고 코드 `EVIDENCE_ARTIFACT_UNREADABLE`(`status`의 경고 registry) | 추가 | 새 선택 멤버와 새 경고 코드 하나. `statusVersion`은 그대로다(질문 7) |
| 5 | `briefs approve --relay-ref`, 입력 키 `relayRef`. 답의 relay 멤버에 `ref`가 더해진다 | 추가 | 새 선택 인자와 새 선택 멤버. 안 주면 지금과 같다 |
| 6 | `--relay-ref`의 값을 변경 디렉터리의 새 파일 `approval-relay.json`에 저장한다. `Approved:` 줄의 형식은 그대로다 | 추가(새 파일) | canon-owner가 위임받아 정했다(질문 1). 0.49.0은 이 파일을 읽지 않아 ref만 보이지 않는다. 승인 기록의 형식과 brief의 digest는 바뀌지 않는다 |
| 7 | 옛 철자 표의 생성, `none`과 이유 칸, 생성물 바이트 비교 | 계약 변화 없음 | 개발용 점검과 문서. 거절과 migrate의 출력은 0.49.0과 같다(`expected`의 변화는 2번) |
| 8 | 안정판 뒤 `next` 태그 점검 | 계약 변화 없음 | 릴리스 절차. canon의 출력과 인자가 아니다 |
| 9 | `status`의 `data.inputs: {digest, files}` | 추가 | 새 선택 멤버. 안 읽는 호출자는 영향이 없다 |
| 10 | 항상 실행되는 집계 점검 잡, main ruleset의 필수 점검 | 계약 변화 없음 | CI 설정이고 canon의 인자, 출력, 오류 코드가 아니다. ruleset은 저장소 설정이어서 owner가 적용한다(질문 9) |

## User flow

1. F1 배치를 보내는 호출자가 `--input '[{}, 1]'`을 준다 → ==**객체가 아닌 첫 원소를 가리키는 `/1`을 받는다**== → 그 원소를 고쳐 다시 보낸다.
2. F2 릴리스 담당이 canon을 atip 0.6.0과 검사기 0.7.0으로 올린다 → CI의 `atip check --deep`이 통과한다 → 0.49.0이 새 검사기에서 낸 실패가 모두 없어진다.
3. F3 옛 철자를 부르는 호출자가 `canon skills install`이나 `canon brief approve`를 보낸다 → 종료 코드 2의 거절에서 새 operation이 `hint`와 `expected` 양쪽에 있다 → `expected`를 훑어 새 이름을 찾는다.
4. F4 canon 기여자가 옛 철자를 하나 더하거나 고친다 → 표 한 곳을 고치고 생성 명령을 돌린다 → 거절, migrate, CHANGELOG, 문서가 같이 바뀌고 표와 생성물이 어긋나면 점검이 실패한다.
5. F5 대시보드 운영자가 `canon status --json`을 읽는다 → 주제마다 최근 시험 합계와 승인 정보를 본다 → JUnit 파일과 `Approved:` 줄을 직접 읽지 않는다.
6. F6 승인을 기록하는 에이전트가 `canon briefs approve … --relayed-via <tool> --relay-ref <REF>`를 부른다 → 승인에 티켓이 남는다 → F5의 `approval.relay.ref`에서 같은 값을 읽는다.
7. F7 대시보드 운영자와 기여자가 `canon status --json`이 오래 걸리는 것을 본다 → 프로파일이 시간이 쓰이는 곳을 보여 준다 → 새 멤버를 더해도 시간이 늘지 않는다.
8. F8 릴리스 담당이 안정판을 발행한다 → 발행 단계가 `next` 태그를 읽는다 → `next`가 `latest`보다 낮으면 안정판으로 옮겨진다.
9. F9 대시보드 운영자가 `canon status --json`의 `data.inputs`를 읽는다 → 읽은 파일 목록과 digest를 본다 → 같은 저장소에서 `canon status`를 다시 불러 digest가 같음을 확인한다.
10. F10 기여자가 PR을 올린다 → 집계 점검이 `Test`와 `Build Native`의 결과를 모은다 → 실패한 PR은 집계 점검이 실패하고 문서만 바꾼 PR은 통과한다. 병합 차단은 owner가 ruleset을 적용한 뒤에 같은 두 PR로 확인한다.

## Step detail

### F1 배치 원소의 `NOT_OBJECT`

- ==**근거는 단두대 #210이다.**== journey가 정했다: CLI 배치 문서에서 객체가 아닌 원소는 `NOT_OBJECT`이고 `field`는 `/<index>`다. 문서 전체가 객체도 배열도 아니면 `""`로 남는다. 0.48은 `/1`로 답했고 0.49.0은 원소의 경우에도 `""`로 답한다.
- 객체가 아닌 원소가 여럿이면 가장 앞의 원소를 가리킨다. 원소의 인덱스는 0부터다. NDJSON 배치도 같은 규칙이다.
- 실패 경로: `--input 1`은 `field` `""`이고, `--input '[]'`는 지금처럼 `EMPTY`다. 원소가 모두 객체이고 한 원소의 값이 틀린 배치는, 그 원소의 포인터가 앞에 붙은 지금의 `field`가 그대로다.
- 객체가 아닌 원소가 있는 배치는 일을 시작하기 전에 거절되어야 하고, 앞 원소도 실행되지 않는다. 시험이 이를 확인한다.

### F2 크레이트 0.6.0과 검사기 0.7.0

- 새 검사기 규칙은 이슈 댓글의 셋이다. `oas.components`는 OpenAPI 문서를 내는 도구의 규칙이고 canon은 CLI만 선언하며 OpenAPI를 만드는 코드가 없다(`openapi`를 적은 소스가 없다). `cat.atip-prefix-reserved`는 컬렉션이나 root operation의 이름 `atip`를 막고 canon에는 그 이름이 없다. #81은 item operation의 `id`가 선택이면 크레이트 0.6.0의 투영이 `Problem::Table`로 거절한다. 위 측정이 세 항목의 결과를 적는다.
- 이슈 본문의 `cat.list-without-paging`은 크레이트 0.5.0에서 생겼다. 0.49.0의 `list` operation은 `divergences.list`, `findings.list`, `skills.list` 셋이고 모두 `limit`과 `cursor`를 선언한다. 이슈 본문이 우려한 `list`에 paging을 억지로 넣는 일은 없다.
- MCP: `atip::mcp::instructions_problem`의 시그니처가 바뀌었다. canon의 소스에 `atip::mcp`를 쓰는 곳이 없다. HTTP와 MCP는 canon이 선언하지 않는다.
- CI: 규칙 id로 결과를 판정하는 곳이 없다. 시험 주석 여섯 곳이 규칙 id를 적을 뿐이고, 워크플로와 `justfile`은 `atip check`의 종료 코드만 본다. 이동한 id(`L0.unknown-argument`에서 `L1.unknown-argument` 등)는 영향이 없다.
- 고정할 곳: `Cargo.toml`의 `atip = "0.4.2"`, `tools/atip-check/package.json`과 `bun.lock`, `.github/workflows/test.yml`의 주석 두 곳, `README.md`의 두 줄, `justfile`의 설명. 한 곳이라도 옛 버전이 남아 있으면 시험이 실패한다.
- 실패 경로: 검사기를 0.7.0으로 올리지 않고 크레이트만 올린 트리, 또는 반대인 트리는 점검이 실패한다. 측정에서 실패가 나온 규칙은 고치기 전의 바이너리로 재현하는 시험을 먼저 둔다.

### F3 옛 철자의 거절: `hint.operation`이 `expected`에 있다

- 측정: 옛 명령 50개를 0.49.0 바이너리로 불렀다. 50개 모두 `OPERATION_NOT_FOUND`이고 `hint.operation`이 있다. 그 값이 `error.expected`에 있는 것은 9개(`policy show`, `skills show`와 root operation으로 바뀐 7개 `adapter authorize` 등)이고, 41개는 없다. `skills install`의 `expected`는 `skills.get`, `skills.list` 둘이고, `brief approve`의 `expected`는 root 단어와 컬렉션 이름이고 `briefs.approve`가 없다. 표는 `removed-spelling-hint-vs-expected-0.49.0.tsv`에 있다.
- 바뀌는 것: 옛 명령 행(`kind: command`)의 `OPERATION_NOT_FOUND`에서 `expected`가 지금 값에 그 행의 새 operation id를 더한 집합이다. 다른 원소는 빠지지 않는다. 옛 옵션의 거절(`INPUT_INVALID`, `UNKNOWN_ARGUMENT`)은 `expected`가 그 operation의 인자 이름 전부이고 이 변경이 바꾸지 않는다(ATIP-0002 1.1). 이슈 #171의 인수 기준은 옛 옵션까지 "새 operation이 `expected`에 있다"고 쓰는데 이 규칙과 어긋난다. 인수 기준은 명령 행으로 한정한다(질문 4).
- 옛 컬렉션 단어를 그대로 부른 `canon brief`는 지금 `OPERATION_NOT_FOUND`이고 `hint`에 operation이 없다(`hint.text`만 있다). 표에 행이 없는 철자는 이 동작이 그대로다.
- 검사기의 `L1.unknown-operation`은 존재하지 않는 operation의 `expected`를 tree의 root 항목으로 판정한다. 옛 철자를 부르는 호출이 픽스처에 없으면 이 규칙은 `expected`에 더한 원소를 보지 않는다. 구현이 `expected`에 원소를 더한 뒤 같은 검사기를 다시 돌려 통과를 확인한다(실패 경로 아래).
- 실패 경로: 새 operation이 없는 행(`none`)은 없다. 0.49.0의 모든 행은 후계가 있고, 후계가 없는 철자가 생기면 표의 행이 `none`과 이유를 적고 거절은 `hint.operation` 없이 `hint.text`만 낸다.

### F4 옛 철자 표 한 곳, 생성 명령, 점검

- 지금 상태: 표는 `removed_028.rs`의 `ROWS` 한 벌이다. `removed.rs`가 거절을, `legacy.rs`가 `canon migrate`의 hook 재작성과 `spec.rs`의 `removed` 절을 이 표에서 만든다. `tests/docs_generated.rs`가 CHANGELOG의 `removed`(0.28.0 행)와 `removed-031`(0.31.0 행) 블록을 그 절에서 만든다. 0.49.0 행의 블록은 없고 CHANGELOG의 0.49.0 표는 손으로 쓴 것이다. 변경 디렉터리의 `command-table.md`는 0.49의 승인이 해시로 고정했으므로 고치지 않고, `atip_claim20.rs`가 그 표와 카탈로그를 대조한다.
- 이미 있는 것: `cargo xtask check-generated`와 `cargo xtask write`가 있다(`.cargo/config.toml`의 alias, `crates/canon-model/src/bin/xtask.rs`). 이 도구는 canon-model의 `JOIN_SPINE.md`와 `schemas/*.schema.json`만 만들고 비교한다. 같은 비교가 `cargo test --workspace`의 시험으로도 돈다. 옛 철자 표는 canon-cli에 있다. canon-model은 canon-cli에 의존하지 않아서 지금의 xtask가 그 표를 만들 수 없다.
- 지금의 비교: 문서 블록은 `just docs`(`CANON_BLESS_DOCS=1`로 `docs_generated`를 돌린다)가 다시 쓰고, 그 시험이 기계 내용(철자, 표의 칸)을 비교한다. 이슈 #171이 바라는 "생성한 표가 저장소의 파일과 바이트까지 같다"는 이 비교보다 엄격하다.
- 바뀌는 것: (1) 표의 행에 후계가 없을 때를 적는 칸(`none`과 이유)과 행이 비교하는 두 릴리스(`0.48.1`, `0.49.0`)를 둔다. (2) 0.49.0 행의 블록(`removed-049`)을 CHANGELOG와 문서 페이지에 더해 생성물로 만든다. 생성물이 저장소의 파일과 바이트까지 같지 않으면 `docs_generated`가 실패한다. (3) 생성기를 어디에 둘지는 질문 5다. (4) `canon migrate`의 재작성 결과는 0.49.0과 바이트까지 같다.
- 실패 경로: 표에서 행 하나를 빼고 생성하지 않으면 점검이 실패한다. 표의 `new`가 현재 트리에 없는 operation을 가리키면 시험이 실패한다. 옛 철자를 거절하는 코드가 표 밖에 하드코딩되어 있으면(예: `schema_words`, `task_operand`의 문구) 그 자리가 표 행을 읽는지 시험이 대조한다.

### F5 `status`의 근거 합계와 승인 정보

- `subjects[].evidence`는 `{tests, failures, runAt}`다. 주제가 채택한 change의 scenario에 묶인 evidence 가운데 JUnit 형식의 artifact를 합한다. `runAt`은 그 evidence 가운데 가장 늦은 `at`이다. JUnit evidence가 하나도 없는 주제는 세 멤버를 모두 싣지 않는다(`null`을 쓰지 않는다. ATIP-0001 1.4).
- `subjects[].approval`은 `{approvedBy, at, relay: {tool, ref}}`다. 대상은 주제가 채택한 change 가운데 가장 늦게 승인된 brief의 `Approved:` 줄이다. 사람이 직접 승인했으면 `relay`가 없다. relay는 있는데 ref가 없으면 `relay`가 `{tool}`만 가진다.
- 둘 다 `canon status --json`의 새 선택 멤버다. `canon schema status`가 선언한 출력 경로에 더하고 `--fields`로 고를 수 있어야 한다. 검사기의 `L1.fields`와 `L1.output-data`가 선언과 답을 대조하므로 선언을 같이 바꾼다.
- 실패 경로: 읽을 수 없거나 JUnit이 아닌 artifact가 묶여 있으면 그 evidence를 합계에서 빼고 `meta.warnings`에 경고 `EVIDENCE_ARTIFACT_UNREADABLE` 하나를 싣는다. 이 코드는 경고 registry와 `status`의 `warnings` 선언에 등록한다. status가 실패하지 않는다. 합계가 0건이면 멤버를 싣지 않는다.
- 이슈 #167 본문의 `canon brief approve`는 0.49의 철자 `canon briefs approve`다.

### F6 `briefs approve --relay-ref`

- `--relay-ref <REF>`는 새 선택 인자이고 `--relayed-via`와 함께만 받는다. `--relayed-via` 없이 주면 `INPUT_INVALID`, 사유 `CONSTRAINT`, `field` `/relayRef`다. `<REF>`는 공백, 괄호, 따옴표가 없는 한 단어이고 `guillotine#169`처럼 `#`을 허용한다. 입력 문서의 키는 `relayRef`다.
- 값은 `Approved:` 줄에 쓰지 않는다. 줄은 `--relay-ref` 없이 승인한 줄과 같은 모양이다. 값은 변경 디렉터리의 새 파일 `approval-relay.json`에 `{digest, ref}` 항목으로 더한다. `digest`는 승인한 brief의 digest이고, 이 파일은 brief의 digest 계산에 들지 않는다.
- `canon status`는 승인 줄의 `(brief sha256:…)`와 같은 `digest`의 항목에서 `approval.relay.ref`를 읽는다. brief를 고쳐 다시 승인하면 옛 항목은 무시된다. `--relay-ref` 없이 받은 승인은 `ref`가 없다.
- 승인 줄을 쓰는 모든 경로는 그 `digest`의 항목도 맞춰 쓴다. 경로는 승인자나 note가 다른 재승인, code tree가 달라진 승인, `changes reopen` 뒤의 승인, 대시보드의 승인, `--delegated` 승인이다. `--relay-ref`가 있으면 항목을 새 값으로 바꾸고 없으면 항목을 지운다. 이전 승인의 ref는 남지 않는다.
- "이미 승인됨" 판정은 승인 줄과 함께 그 `digest` 항목의 `ref`도 비교한다. 줄이 같아도 `ref`가 다르거나 없어졌으면 새 승인으로 보고 항목만 고쳐 쓴다. 이때 `Approved:` 줄은 바뀌지 않는다. `ref`도 같으면 아무것도 쓰지 않는다.
- 정책 승인이 함께 오는 호출은 같은 ref의 재승인에서 정책 기록을 새로 쓰지 않는다. 정책 기록은 ref를 받지 않으므로 그 기록을 비교할 때 ref를 뺀다.
- `--relay-ref`가 없고 그 `digest`의 항목도 없으면 `approval-relay.json`을 만들지도 쓰지도 않고 쓰기 전 점검에도 넣지 않는다. 이때 동작은 0.49.0과 같다.
- 쓰기 전 점검(`--relay-ref`가 있거나 지울 항목이 있을 때만): 임시 파일과 `approval-relay.json`의 쓰기 가능 여부를 `brief.md`와 같은 사전 점검에 넣는다. 이 점검은 여러 change를 한 번에 승인할 때 앞 change만 쓰이고 멈추는 일을 막는다. 쓸 수 없으면 `WRITE_DENIED`, 종료 코드 2이고 아무것도 쓰이지 않는다. 점검을 통과한 뒤 쓰기가 실패하면 `BRIEF_WRITE_FAILED`다.
- 쓰는 순서: (1) 새 항목을 담은 파일을 임시 이름으로 쓴다. (2) 줄이 바뀌면 `brief.md`의 줄을 쓴다. (3) 임시 파일을 `approval-relay.json`으로 바꾼다.
- (2)에서 실패하면 임시 파일을 지우고 `brief.md`와 `approval-relay.json`은 바뀌지 않는다. (3)에서 실패하면 줄을 이전 내용으로 되돌리고 임시 파일을 지운다. 어느 brief 승인과도 짝이 없는 항목은 `status`가 무시한다.
- 정책 승인이 함께 오는 호출에서 `.canon/policy.approval.json`은 지금처럼 brief보다 먼저 쓰이고 이 되돌리기에 들지 않는다. 그 파일의 relay 기록은 `ref`를 받지 않는다.
- 실패 경로: 사람이 직접 한 승인(`--relayed-via` 없음)에 `--relay-ref`를 주면 위의 거절이고 아무것도 쓰이지 않는다.

### F7 `status`가 느린 이유와 새 멤버의 비용

- 측정: 이 저장소(`.canon` 안의 파일 58,717개)에서 `canon status --json`은 실시간 88.9초, 사용자 시간 6.1초, 시스템 시간 11.4초였다. 외장 디스크의 저장소이고 시간의 대부분이 파일 읽기 대기다. 이슈의 9.5초는 effectrum에서 잰 값이고 이 저장소의 값과 자릿수가 다르다. 같은 저장소로 같은 상태에서 다시 잰 값이 기준이다.
- 계획: 새 멤버를 더하기 전에 프로파일을 한다. 대상은 canon과 effectrum이다. effectrum은 이슈 #167이 9.5초를 잰 저장소이고 같은 저장소의 값을 다시 잰다. 구현자가 접근할 수 없으면 요청자(effectrum-owner)에게 같은 측정을 부탁하고 결과를 evidence에 적는다.
- 프로파일은 읽은 파일 수, 해시한 바이트, 단계별 시간을 기록한다. JUnit 합계는 status가 이미 읽는 evidence 기록에서 얻을 수 있으면 artifact를 따로 열지 않는다. 열어야 하면 열 때 드는 비용을 프로파일 결과에 적는다.
- 기준: 새 멤버를 더한 뒤의 시간이 더하기 전의 시간보다 10퍼센트를 넘게 늘지 않는다(같은 저장소, 같은 상태, 세 번의 중앙값). 프로파일이 느린 원인을 이 변경의 범위에서 고칠 수 있다고 보이면 출력이 바뀌지 않는 범위에서만 고친다(질문 3).
- 목표: 이 저장소에서 새 멤버를 더하기 전의 시간(88.9초)의 절반 이하다. 프로파일이 출력을 바꾸지 않는 싼 고치기를 보이면 이 변경에서 한다. 그렇지 않으면 측정과 원인을 evidence에 남기고 후속 변경으로 올린다. 목표에 못 미쳐도 릴리스를 막지 않는다(질문 3).
- 실패 경로: 새 멤버가 기준을 넘으면 멤버를 `--fields`로 고른 경우에만 계산하는 안을 먼저 검토하고, 그것이 답을 바꾸면 journey에게 올린다.

### F8 안정판 뒤의 `next` 태그

- 측정: `@journeykit/canon`과 코어 패키지 네 개의 `npm view … dist-tags`는 `latest`가 `0.49.0`뿐이고 `next`가 없다. 이슈가 걱정하는 "옛 prerelease에 머무는 `next`"는 지금 생기지 않았다. canon은 prerelease를 `--tag next`로 내고(`publish.yml`) 안정판은 태그 없이 `latest`로 낸다.
- 바뀌는 것: `publish.yml`의 stable 경로에서 마지막 `npm publish` 단계 뒤에 단계 하나를 둔다. 이 단계는 다섯 패키지마다 `npm view <pkg> dist-tags --json`을 읽고, `next`가 있고 `latest`보다 낮으면 `npm dist-tag add <pkg>@<version> next`로 옮긴다(질문 6). `scripts/check-release-workflow-safety.py`는 npm을 부르지 않고 워크플로 파일을 읽어, 이 단계가 stable 경로의 발행 단계 뒤에 있고 `--tag latest`를 쓰지 않는지만 확인한다.
- 실패 경로: 단계의 판정은 `latest`와 `next`의 버전 문자열을 받는 함수 하나로 분리하고, 그 함수를 시험한다. `next`가 `0.48.0-rc.1`, `latest`가 `0.49.0`이면 판정이 "낮음"이고 단계가 `dist-tag add`를 부른다. npm 조회가 실패하면 단계가 실패하고 통과로 처리하지 않는다.
- 수동 실행(`workflow_dispatch`)의 dry run에서는 새 단계가 `npm dist-tag add`를 하지 않고 조회와 판정만 하며 결과를 단계 요약에 적는다. `publish.yml`은 다섯 발행 단계에만 `NPM_CONFIG_DRY_RUN`을 두므로, 새 단계가 레지스트리를 바꾸지 않도록 단계 안에서 dry run 여부를 직접 확인한다. 시험은 dry run에서 `dist-tag add`를 부르지 않음을 확인한다.

### F9 `status`의 `data.inputs`

- `data.inputs`는 `{digest, files}`다. `files`는 이번 status 실행이 읽은 파일의 저장소 상대 경로를 정렬한 배열이고, `digest`는 `sha256:<hex>`다. 계산은 정렬된 경로마다 한 줄 `<경로> <그 파일 바이트의 sha256>`을 줄바꿈으로 이은 바이트의 sha256이다. 해시는 status가 읽은 바이트에 대해 계산하고 파일을 다시 읽지 않는다(질문 8).
- 이 digest는 pelago와 effectrum의 대시보드가 복사한다. 검사기가 `canon status`를 다시 불러 값을 비교하므로 같은 저장소 상태에서 두 번 부르면 같은 값이다. 읽은 파일 하나가 바뀌면 값이 바뀌고, 읽지 않은 파일이 바뀌어도 값이 같다.
- `--fields`로 `inputs.digest`만 고를 수 있어야 한다. 선언은 F5와 같이 `canon schema status`의 출력 경로에 더한다.
- 목록의 크기: 이 저장소의 `.canon`에는 파일이 58,717개 있다. status가 그중 몇 개를 읽는지는 F7의 프로파일이 센다. 목록이 응답을 너무 크게 하면 `--fields`로 `files`를 빼고 `digest`만 받는다.
- 실패 경로: 읽을 수 없는 파일은 `files`에서 빠지고 digest는 읽은 파일만 덮는다. status는 지금처럼 경고를 내고 실패하지 않는다. 읽은 파일이 없으면 `files`는 빈 배열이고 `digest`는 빈 입력의 sha256이다.

### F10 PR의 집계 점검

- 지금: main의 ruleset에 필수 점검이 없다. `test.yml`은 `pull_request`에 `paths:` 필터가 있어서 문서만 바꾼 PR에는 `Test`의 잡이 보고되지 않는다. `pr-guard.yml`은 필터 없이 항상 돌지만 릴리스 워크플로와 man 생성기만 본다. `build-native.yml`은 `pull_request`에 필터가 없고 안의 `scope` 잡이 빌드를 건너뛴다. 건너뛴 실행은 초록이다.
- 바뀌는 것: 항상 실행되는 잡 하나를 둔다(위치와 방식은 질문 9). 이 잡은 PR의 head sha에서 `Test`와 `Build Native`의 결과를 읽는다. 모두 통과했거나 필터로 실행되지 않았으면 통과이고, 하나라도 실패나 취소면 실패이며, 끝나지 않았으면 끝날 때까지 기다린다.
- 바꾼 파일이 필터에 드는데 `Test` 실행이 아직 목록에 없으면 실행이 나타나거나 제한 시간이 될 때까지 기다린다. 이미 테스트한 tree를 다시 돌리지 않는 규칙(`tested` 잡과 artifact)은 그대로다. ruleset이 요구하는 점검은 이 잡 하나다.
- 판정은 실행 목록(워크플로 이름, 상태, 결론)과 PR이 바꾼 파일의 목록을 받는 함수 하나로 분리해 시험한다. "필터로 실행되지 않음"은 바꾼 파일이 `test.yml`의 `paths`에 하나도 없을 때만이다. 경로 목록을 두 곳에 적지 않고 `test.yml`에서 읽는다.
- 이 변경은 CI 설정이다. main의 ruleset은 저장소 설정이어서 코드로 바꿀 수 없고 owner(journey)가 병합 뒤에 적용한다(질문 9).
- 실패 경로: `Test`의 잡 하나가 실패한 PR은 집계 점검도 실패한다. 바꾼 파일이 필터에 드는데 `Test` 실행이 제한 시간까지 나타나지 않으면 실패이고, 나타나기 전에는 기다린다. 제한 시간까지 끝나지 않으면 실패다.

## Acceptance

==**시나리오는 아래 표의 순서로 둔다.**== id는 구현자가 `canon scenarios create`로 만든다. 모든 시나리오는 기계가 읽는 값(코드, 종료 코드, `field`, `id`, 개수)만 단언하고 문구는 단언하지 않는다.

| 흐름 | 시나리오(성공) | 실패 경로 |
| --- | --- | --- |
| F1 | `--input '[{}, 1]'`은 `INPUT_INVALID`, 사유 `NOT_OBJECT`, `field` `/1`이다. NDJSON도 같다 | `--input 1`은 `field` `""`이고, `[1, 2]`는 `/0`이며, `[]`는 `EMPTY`다. 거절된 배치는 아무 기록도 쓰지 않는다 |
| F2 | 검사기 0.7.0의 `atip check --level L2 --deep`이 0.50.0의 바이너리와 픽스처로 종료 코드 0이다. 측정 절의 실패 규칙마다 그 규칙이 통과한다 | 버전을 적은 곳(`Cargo.toml`, `Cargo.lock`, `package.json`, `bun.lock`)이 하나라도 다르면 시험이 실패한다 |
| F3 | 옛 명령 50개를 모두 불러 종료 코드 2이고 `error.hint.operation`이 표의 새 operation이며 `error.expected`의 원소다 | 옛 옵션 행은 `expected`가 operation의 인자 이름 전부다. 표에 행이 없는 철자는 `hint.operation`이 없다. 후계가 없는 행은 `hint.operation`이 없다 |
| F4 | 표를 고치고 생성하면 CHANGELOG 표와 문서 페이지가 같이 바뀐다. `canon migrate`의 결과가 0.49.0과 바이트까지 같다 | 행 하나를 빼고 생성하지 않으면 점검이 실패한다. `new`가 없는 operation이면 실패한다 |
| F5 | JUnit 합계를 아는 픽스처(시험 12, 실패 2)에서 `subjects[].evidence`가 `{tests: 12, failures: 2, runAt}`이고 `runAt`이 가장 늦은 evidence의 `at`이다. 승인된 주제의 `approval`이 `approvedBy`, `at`을 갖는다 | JUnit이 없는 주제는 `evidence`가 없다. 읽을 수 없는 artifact는 합계에서 빠지고 `meta.warnings`에 코드 `EVIDENCE_ARTIFACT_UNREADABLE`이 하나 있다. 사람이 승인한 주제는 `relay`가 없다 |
| F6 | `--relayed-via ask --relay-ref guillotine#169`로 승인한 뒤 `status`의 `approval.relay`가 `{tool: "ask", ref: "guillotine#169"}`이고 `briefs approve`의 답의 relay 멤버에도 같은 `ref`가 있다. 같은 승인 줄에 ref 문자열이 없다. 같은 승인을 다른 ref로 다시 하면 `status`와 답이 모두 새 ref다. 같은 승인을 같은 ref로 다시 하면 답의 `data.unchanged`가 `true`이고 `brief.md`와 `approval-relay.json`이 바이트까지 같다. ref 없이 승인한 change에는 `approval-relay.json`이 생기지 않는다 | `--relay-ref`만 주면 `INPUT_INVALID`, 사유 `CONSTRAINT`, `field` `/relayRef`이고 brief가 바뀌지 않는다. 공백이 든 ref는 `INVALID_VALUE`다. brief를 고쳐 ref 없이 다시 승인해도, 같은 승인을 ref 없이 다시 해도, 같은 digest를 다른 승인자나 note로 다시 해도 `approval.relay.ref`가 없다. `approval-relay.json`을 쓸 수 없으면 `WRITE_DENIED`, 종료 코드 2이고 줄이 이전 그대로다. 점검 뒤 쓰기가 실패하면 `BRIEF_WRITE_FAILED`이고 줄이 이전 그대로다 |
| F7 | 새 멤버를 더하기 전과 후의 `status` 시간이 기준 안이다. 프로파일 결과가 evidence로 묶여 있다 | 기준을 넘으면 점검이 실패한다 |
| F8 | `next`가 없거나 `latest` 이상이면 판정이 "낮음"이 아니고 단계가 `dist-tag add`를 부르지 않는다 | `next`가 `0.48.0-rc.1`, `latest`가 `0.49.0`인 모의 결과에서 판정이 "낮음"이고 단계가 `npm dist-tag add <pkg>@0.49.0 next`를 부른다. dry run에서는 부르지 않는다. npm 조회가 실패하면 단계가 실패한다 |
| F9 | 같은 저장소 상태에서 `canon status --json`을 두 번 불러 `data.inputs`의 `digest`와 `files`가 같다. `files`는 정렬된 저장소 상대 경로다. 읽은 파일 하나를 바꾸면 `digest`가 바뀐다 | 읽지 않는 파일을 바꾸면 `digest`가 같다. 읽을 수 없는 파일은 `files`에 없다 |
| F10 | 판정 함수가 (`Test` 통과, `Build Native` 통과)에서 통과, (`Test` 없음, 바꾼 파일이 필터 밖)에서 통과, (`Test` 실패)에서 실패, (진행 중)에서 기다림이다. 시험 PR 둘에서 집계 잡의 결론을 단언한다. 실패하는 `cargo test`를 가진 PR은 `failure`로, 문서만 바꾼 PR은 `success`로 끝난다. PR 주소가 evidence에 묶여 있다. 병합 차단은 owner가 ruleset을 적용한 뒤 같은 두 PR로 확인하며 이 변경의 시나리오가 아니다 | 바꾼 파일이 필터에 드는데 `Test` 실행이 아직 없으면 기다림이고, 제한 시간까지 없으면 실패다. 제한 시간 초과는 실패다 |

- 모든 표면에 실패 사례가 있고 시나리오마다 evidence와 다른 행위자의 review가 있다. `canon gate check`가 깨끗하다.
- 절차: 이 변경은 feature다. `canon briefs check`가 종료 코드 0이다. 독립 플랜 리뷰가 `approve`이고 열린 P0, P1이 없으며 최신 digest에 묶여 있다. 승인은 canon-owner가 위임에 따라 한다. 릴리스 전에 `just atip-deep`을 한 번 돌린다. 되돌리는 방법은 0.49.0 바이너리의 재설치이고, 0.49.0은 `approval-relay.json`을 읽지 않아서 ref만 보이지 않는다.

## Questions and assumptions

### 이미 정해진 것

- 질문 없음: 배치의 객체 아닌 원소는 `NOT_OBJECT`와 `field` `/<index>`다(F1). journey가 단두대 #210(atip#91)에서 정했다.
- canon-owner가 위임받아 정했다. 질문 1: `Approved:` 줄의 형식을 바꾸지 않고 `--relay-ref`를 줄 밖의 변경 디렉터리 파일 `approval-relay.json`에 둔다. brief 승인의 기록은 `brief.md`의 줄이다. 정책 승인이 함께 오면 `.canon/policy.approval.json`에도 relay가 남지만 그 기록은 정책의 것이고 change별 brief 승인이 아니다. `change_state` 기록은 defer, drop, reopen의 결정이다. `status`가 change별 brief 승인에서 읽을 기존 기록이 없어서 새 파일 하나를 둔다. 변경 디렉터리를 읽는 코드는 `brief.md`만 찾으므로 다른 파일은 이미 있는 것과 같이 놓인다.
- canon-owner가 질문 3부터 9까지를 추천대로 정했다. 질문 3은 아래처럼 바뀌었다.

### journey가 정할 것

단두대 #210과 canon-owner의 결정이 덮지 않는 깨짐과 저장 모델의 변경이다. 이 brief는 정하지 않는다.

1. 이슈 #169가 우려한 깨짐(`list`에 paging 강제, 선택이던 item `id`를 필수로)은 측정에서 필요하지 않았다. 0.49.0의 `list` 셋은 이미 `limit`과 `cursor`를 선언하고 새 검사기가 `L1.catalog`와 `L1.paging`을 통과시켰다. 이 항목은 비어 있고, 구현 중에 필요해지면 구현자가 멈추고 이 항목에 올린다.
2. 승인 기록을 새 record 종류로 옮기는 일(`change_state`에 결정 `approve`를 더하는 등)은 저장 모델의 변경이다. 이 변경은 하지 않고, 필요해지면 구현자가 멈추고 이 항목에 올린다.

### 질문과 가정

- 질문 3(canon-owner 결정): `status`가 88.9초 걸리는 것은 결함이다. 프로파일과 목표 측정은 이 변경의 범위이고 목표는 F7에 적었다. 프로파일이 싼 고치기를 보인 만큼만 고치고, 목표에 못 미쳐도 릴리스를 막지 않는다. 새 멤버의 비용 기준(10퍼센트)은 그대로 필수다.
- 질문 4: 이슈 #171의 인수 기준 "행마다 `hint.operation`이 `expected`에 있다"를 명령 행으로 한정할까? 옛 옵션의 거절은 `expected`가 operation의 인자 이름 전부여야 한다는 ATIP-0002 1.1과 부딪친다. 추천은 한정한다.
- 질문 5: 이슈 #171의 생성기를 어디에 둘까? 가) 지금의 `just docs`와 `docs_generated`를 바이트 비교로 엄격하게 한다. 나) canon-cli에 생성 전용 bin을 더하고 `cargo xtask`의 alias가 `check-generated`와 `write`에서 이 bin도 부르게 한다. 추천은 가다. 생성 입력(명세)이 canon-cli에 있고 같은 비교가 이미 `cargo test`로 CI에서 돈다. 나)는 이슈의 명령 이름을 그대로 쓰지만 bin 하나와 CI의 점검 한 줄이 늘어난다.
- 질문 6: `next`가 `latest`보다 낮을 때 발행이 `next`를 안정판으로 옮길까, 실패로 멈출까? 추천은 옮긴다. 옮기면 사람이 할 일이 없다. 현재 `next` 태그는 없다.
- 질문 7: `status`의 새 멤버에 `statusVersion`(지금 4)을 올릴까? 추천은 올리지 않는다. 선택 멤버의 추가이고 읽는 쪽이 모르는 멤버를 무시한다.
- 질문 8: `data.inputs.digest`의 계산식을 "경로와 파일 해시의 줄"로 정할까? 이슈는 "읽은 파일에 대한 sha256"까지만 적었다. 대시보드는 값을 복사하고 재현하지 않으므로 식은 canon이 정한다. 추천은 경로를 식에 넣는 것이다. 이름만 바뀐 파일도 값이 바뀐다. 요청자(pelago-owner)가 다른 식을 바라면 구현 전에 바꾼다.
- 질문 9: #172를 어떻게 구현할까? 가) 이슈대로 `pr-guard.yml`의 새 잡이 `Test`와 `Build Native`의 결과를 읽는다. 나) `test.yml`의 `paths:` 필터를 없애고 `Build Native`의 `scope`처럼 안에서 범위를 정해 집계 잡이 `needs`로 모은다. 추천은 가다. `Test`의 트리거와 `tested` 규칙을 건드리지 않는다. 가)는 "필터로 실행되지 않음"을 파일 목록으로 판정하는 부분이 틀릴 위험이 있고, 나)는 문서만 바꾼 PR에서도 `tested` 잡을 돌린다. 어느 쪽이든 main의 ruleset 변경은 owner가 적용하고, 적용 전에는 이 잡이 있어도 병합이 막히지 않는다.
- 가정: 이 brief의 측정은 0.49.0의 바이너리를 샌드박스에서 빌드해서 얻었고 구현은 하지 않았다. 측정의 픽스처는 0.49.0의 것이어서 새 규칙이 요구하는 픽스처 입력은 구현 중에 더해질 수 있다.
- 가정: 0.50.0은 `next/0.50`에서 `origin/main`(0.49.0) 위에 만들고 주제 `atip-contract`에 채택한다.
- 위험: atip 명세는 아직 `draft`이고 `atip/2`의 minor `2.0`이 호환되지 않게 바뀌면 canon도 다시 깨져야 한다. canon은 규칙 id를 참조하지 않고 `atip check`의 종료 코드만 확인한다.

## Out of scope

- HTTP와 MCP binding, OpenAPI 문서 생성.
- main ruleset 자체를 코드로 바꾸는 일. 저장소 설정이고 owner가 적용한다.
- 옛 철자의 별칭, 두 철자를 함께 받는 동작, 단계별 전환.
- `list`가 아닌 operation에 paging을 더하는 일. 측정이 요구하지 않았고, 요구하게 되면 journey가 정하는 항목(위 1번)이다.
- 프로파일이 싼 고치기로 보이지 않는 `canon status`의 구조 개선. 후속 변경이다(질문 3).
- 다른 저장소의 파일을 찾거나 고치는 일.

Approved: journey 2026-12-05T05:42:47Z — "Delegated: journey's standing delegation (2026-12-01: clean plan review -> agents approve) and his 2026-12-05 order to proceed alone except data deletion, core architecture and stable-contract breaks. journey did not read this brief. Its one break, NOT_OBJECT field /<index> (#170), is journey's own ruling in 단두대 #210. Plan review round 7 approve, plan-reviewer-050, no open P0/P1." (relayed by orchestrator canon-BEA via chat) (code tree b1618f87ba3790620b7088ef82e3ae01be6fd615) (brief sha256:f27f48323e62b9e799d0e49690c8d33216c2405cc1e956b1fd3d3a440e0a9665)
