---
waive:
  - rule: "prose.length"
    section: "brief"
    reason: "거절 규칙, 보고 필드, 사유 코드, status 현황, 질문 셋이 구현자가 지켜야 하는 조건이다"
  - rule: "prose.length"
    section: "intent"
    reason: "사건의 사실(출구 셋과 원인)이 변경의 근거다"
  - rule: "prose.length"
    section: "outcome"
    reason: "건너뛰기의 보고 필드와 바뀌지 않는 호출을 한 곳에서 말해야 구현자가 범위를 다시 묻지 않는다"
  - rule: "prose.length"
    section: "flow"
    reason: "여섯 흐름이 각각 사용자 흐름 한 줄이다"
  - rule: "prose.length"
    section: "detail"
    reason: "건너뛰기 규칙, 보고, 거절, status의 현재 동작을 열거해야 구현자가 다시 조사하지 않는다"
  - rule: "prose.length"
    section: "acceptance"
    reason: "점검마다 코드, 필드, 개수와 실패 경로를 말해야 같은 것을 돌린다"
  - rule: "prose.length"
    section: "questions"
    reason: "질문 셋의 근거와 추천이 한 곳에 있어야 리드가 한 번에 답한다"
  - rule: "prose.code-citation"
    section: "intent"
    reason: "오류 코드와 함수 이름이 사건의 원인을 가리키는 철자다"
  - rule: "prose.code-citation"
    section: "outcome"
    reason: "경고 코드와 보고 필드는 소비자가 대조하는 철자 자체다"
  - rule: "prose.code-citation"
    section: "flow"
    reason: "오류 코드와 필드는 사용자와 스크립트가 보는 철자 자체다"
  - rule: "prose.code-citation"
    section: "detail"
    reason: "오류 코드, 필드, 함수는 구현자와 스크립트가 대조하는 철자 자체다"
  - rule: "prose.code-citation"
    section: "acceptance"
    reason: "점검은 코드와 필드의 철자를 그대로 말해야 같은 것을 돌린다"
  - rule: "prose.code-citation"
    section: "questions"
    reason: "결정은 코드와 필드의 철자로 적어야 구현자가 같은 것을 본다"
  - rule: "prose.parenthetical"
    section: "intent"
    reason: "괄호는 규모와 수치의 보충이다"
  - rule: "prose.parenthetical"
    section: "outcome"
    reason: "괄호는 필드 이름과 코드의 목록이다"
  - rule: "prose.parenthetical"
    section: "flow"
    reason: "괄호는 slug와 코드의 보충이다"
  - rule: "prose.parenthetical"
    section: "detail"
    reason: "괄호는 코드와 필드의 목록이다"
  - rule: "prose.parenthetical"
    section: "acceptance"
    reason: "괄호는 고정할 코드와 필드의 목록이다"
  - rule: "prose.parenthetical"
    section: "questions"
    reason: "괄호는 코드와 명세 위치의 목록이다"
  - rule: "prose.sentence-length"
    section: "outcome"
    reason: "필드 항목을 열거한 문장은 나누면 대응이 끊긴다"
  - rule: "prose.sentence-length"
    section: "detail"
    reason: "코드와 필드를 한 문장에 열거해야 대응이 끊기지 않는다"
  - rule: "prose.sentence-length"
    section: "acceptance"
    reason: "점검마다 조건, 코드, 필드를 한 문장에 열거해야 한다"
  - rule: "prose.paragraph-length"
    section: "detail"
    reason: "한 규칙의 조건과 예외가 한 항목에 묶여야 대응이 끊기지 않는다"
  - rule: "prose.paragraph-length"
    section: "acceptance"
    reason: "한 흐름의 성공과 실패 점검이 한 항목이다"
---

# 배치 증거 기록은 자기 brief가 승인되지 않은 시나리오만 건너뛰고 나머지를 기록한다

Source: 이슈 journeyWorker/canon#162(KantoRegion/oshiz-qa, canon 0.46.0)와 오너 분류 댓글("0.47 다음 릴리스로 계획"), 오너 방향(리드, 2026-12-03), 관련 이슈 #96(닫힘)과 #130(열림), `crates/canon-cli/src/evidence.rs:297`(`brief_refusals`), `:1348`(`report_brief_refusals`), `:1369`(`overrides_of`), `:1512-1586`(`run_add_all`과 시나리오별 brief 판정), `:808`(`SkippedCase`), `:826`(`EvidenceAddReport`), `crates/canon-cli/src/brief.rs:704`(`old_format_governing`), `:747`(`untagged_scope`), `:772`(`attested_briefs`), `crates/canon-cli/src/old_briefs.rs:83`(`refusal`), `crates/canon-cli/src/brief_approve.rs:277`(blocker가 있는 brief의 승인 거절), `crates/canon-cli/src/status.rs:137-147`(`STATUS_VERSION`, `NEXT_LIMIT`, `NEXT_ORDER`), `:299`(`SubjectSummary::briefs`), `:541`(`split_by_role`), `:1250`(`blocking`), `:1295-1376`(`subject_steps`의 brief 단계), `crates/canon-cli/src/input.rs:23-27,1161-1184`(`--input` 배열 배치), `crates/canon-cli/src/json_out.rs:242`(`warn_at`), `crates/canon-cli/src/cli_error.rs:635`(경고 목록), `crates/canon-cli/src/cli/evidence.rs:14`(`--all-scenarios` 도움말), `crates/canon-cli/tests/evidence_batch.rs:195`, `.canon/specs/kind=feature/area=evidence/add.feature:458`(evidence.add.83), ATIP 명세 `spec/binding-cli.md:409`(배치 항목 상태)

## Intent

oshiz-qa(subject `oqa`, 시나리오 약 1,240개)에서 chore `oqa-nas-direct`(파일 22개, 동작 변경 없음)가 증거 단계에서 막혔다. chore의 증거는 스위트를 다시 도는 `canon evidence add --all-scenarios`인데, 이 호출이 `BRIEF_APPROVAL_REQUIRED`로 거절되었다. `telemetry.*` 시나리오 11개가 0.31 이전 형식의 옛 brief `qa-telemetry-otel`에 속하고, 그 brief에 `Approved:` 줄이 없기 때문이다. 이 brief는 chore와 관계가 없고 main도 같은 상태다.

에이전트에게 남은 출구는 셋이었고 모두 나빴다.

| 출구 | 문제 |
| --- | --- |
| `--override-reason` | 구현자 역할 지침이 사람의 결정으로 정해 두었으므로 에이전트가 멈추고 묻는다. 묻는 내용도 chore와 무관한 질문이다 |
| 옛 brief 승인 | 사람이 다시 읽지 않은 문서를 승인한다. 관련 없는 chore를 풀려고 한 승인이다(실제로 이렇게 풀었다) |
| 나머지 1,228개를 시나리오별 `--input`으로 기록 | 30분에 약 100건이라 몇 시간이 걸린다. 에이전트가 중단했고 일부 기록한 원장을 되돌렸다 |

원인은 `run_add_all`이 시나리오마다 brief를 판정한 뒤 거절이 하나라도 있으면 배치 전체를 거절하는 데 있다(`evidence.rs:1576-1586`). 시나리오 하나의 brief 문제가 같은 subject에서 돌아가는 모든 chore의 증거를 막는다.

이 변경은 배치가 자기 brief에 거절 사유가 있는 시나리오만 건너뛰게 하고, 건너뛴 시나리오와 그 brief를 보고하게 한다. `canon status`는 승인을 기다리는 brief가 붙잡는 시나리오의 수를 보여, 그 승인이 chore 바깥에서 한 번 처리되게 한다.

## Desired outcome

- ==**`--all-scenarios` 배치는 자기 brief에 거절 사유가 없는 시나리오를 모두 기록하고, 사유가 있는 시나리오는 건너뛴 뒤 보고한다.**== 종료 코드는 0이다. 건너뛴 시나리오는 증거가 없는 채로 남고, `canon gate check`는 그것을 지금처럼 증거 없음으로 보고한다. 이 변경으로 초록이 되는 것은 없다.
- 건너뛴 시나리오마다 `meta.warnings`에 새 경고 `BRIEF_SCENARIO_SKIPPED`가 하나씩 있고, `data.briefSkipped[]`에 같은 시나리오가 항목 하나로 있다. 항목은 시나리오 id와 그 시나리오가 답해야 하는 거절 brief의 목록이고, brief마다 slug(`change`), 소속 `subject`, 단건 호출이었다면 냈을 오류 코드(`code`)를 가진다.
- 기록할 시나리오가 하나도 남지 않으면(모든 시나리오가 건너뛰기 대상이면) 오늘과 같은 코드와 종료 코드로 거절하고 아무것도 쓰지 않는다.
- 단건 `evidence add`(`--scenario`, `--task`), `--override-reason`, 게이트, 배열 `--input` 배치의 동작은 지금과 같다.
- `canon status`의 `briefs[]` 항목은 그 brief가 붙잡는 시나리오의 수 `heldScenarios`를 가진다. 사람이 읽는 출력의 brief 단계도 그 수와 slug, 승인 호출을 말한다.
- 깨지는 변경이 아니다. 필드, 코드, 옵션을 지우거나 바꾸지 않고 추가만 한다. 호출자에게 보이는 차이는 지금 거절되던 배치(일부 시나리오의 brief만 문제인 경우)가 종료 코드 0으로 일부를 기록한다는 것 하나다.

## User flow

1. F1 ==**chore를 맡은 에이전트가 스위트를 다시 돌린 뒤 `canon evidence add --all-scenarios`를 실행한다 → 일부 시나리오의 brief가 승인되지 않은 상태다 → 나머지 시나리오의 기록과, 건너뛴 시나리오 목록(brief slug와 사유 포함)을 받고 종료 코드 0을 본다 → chore는 사람에게 관련 없는 질문을 하지 않고 증거 단계를 끝낸다.**==
2. F2 같은 에이전트가 실행했는데 기록할 수 있는 시나리오가 하나도 없다 → 오늘과 같은 거절(`BRIEF_APPROVAL_REQUIRED` 또는 `BRIEF_APPROVAL_STALE`)을 본다 → 사람의 답을 받으라는 안내를 따른다.
3. F3 에이전트나 리뷰어가 건너뛴 시나리오 하나에 `--scenario`로 증거를 기록한다 → 오늘과 같은 거절을 본다 → 그 시나리오는 brief 승인 뒤에 기록한다.
4. F4 사람이 `--override-reason`을 주고 배치를 실행한다 → 오늘처럼 모든 시나리오가 기록되고 면제가 각 기록에 남는다 → 건너뛰는 시나리오는 없다(`BRIEF_MIGRATION_REQUIRED` 제외).
5. F5 사람(또는 오케스트레이터)이 `canon status`를 읽는다 → 승인을 기다리는 brief의 단계에서 slug, 붙잡힌 시나리오 수, 승인 호출을 본다 → chore와 별개로 그 brief를 한 번 처리한다.
6. F6 brief가 승인된 뒤 에이전트가 같은 배치를 다시 실행한다 → 이미 기록된 시나리오는 `unchanged`이고 건너뛰었던 시나리오가 기록된다 → `data.briefSkipped`가 비어 있다.

## Step detail

### F1 배치가 건너뛰는 시나리오와 보고

- ==**건너뛰는 단위는 시나리오이고, 판정은 단건 호출이 지금 하는 판정과 같은 함수다.**== 배치는 시나리오마다 그 시나리오가 답하는 brief(`attested_briefs`, `brief.rs:772`: 태그한 `@flow:<change>.*`의 brief, 태그 없는 시나리오는 `untagged_scope`의 brief)를 판정하고, 거절이 하나라도 있는 시나리오(거절하는 brief가 여럿이어도)를 건너뛴다. 단건 호출과 승인·변경됨·재개 판정은 같고, 옛 형식 판정만 다르다. 단건과 `--task`의 `brief_refusals`(`evidence.rs:297`)는 `old_format_governing`(`brief.rs:704`)으로 그 subject가 따르는 모든 변경의 옛 형식 brief를 보고 `Err`를 돌려주며, evidence.add.131이 이를 지킨다. 배치는 `old_format_governing`을 쓰지 않고, 시나리오 자신의 `attested_briefs` 항목의 `old_format`만 본다. 판정 결과는 `(change, subject, code)` 구조 항목의 목록이다. 그래서 `current`가 승인된 subject에서 `old`가 0.30 형식이어도 태그 없는 시나리오는 기록되고 `old`를 태그한 시나리오만 `BRIEF_MIGRATION_REQUIRED`로 건너뛴다.
- 사유 `code`는 세 가지다. brief에 `Approved:` 줄이 없거나 변경 재개로 무효가 되었으면 `BRIEF_APPROVAL_REQUIRED`, 승인 뒤 brief가 바뀌었으면 `BRIEF_APPROVAL_STALE`, 0.30 형식의 brief이면 `BRIEF_MIGRATION_REQUIRED`다(결정: 질문 절). 경고의 메시지와 고치는 법은 `code`가 `BRIEF_MIGRATION_REQUIRED`일 때 `canon migrate`를 말한다. 단건이 내는 코드와 철자가 같으므로 소비자는 같은 처리표를 쓴다.
- 배치 전체를 거절하는 점검은 그대로이고 시나리오를 나누기 전에 돈다. 플래그 충돌, `EVIDENCE_REPORT_CONFLICT`(`--verdict faithful`인데 실패한 케이스), 날조 표지(`EVIDENCE_NOTE_INVALID`), `--from-ci`의 환경과 작업 트리 점검은 지금처럼 배치 전체를 거절한다. 건너뛸 시나리오가 있어도 이 거절은 아무것도 쓰지 않는다.
- 기록할 시나리오 안에는 같은 내용의 기록이 이미 있어 쓰지 않는 시나리오(`unchanged`)가 들어간다. "기록할 시나리오가 하나도 없다"는 판정은 건너뛰기 대상이 아닌 시나리오가 하나도 없다는 뜻이다. 모두 `unchanged`인 배치는 지금처럼 종료 코드 0이고 `land_batch` 앞에서 일찍 돌아오는 그 경로(`evidence.rs:1633-1639`)에서도 `BRIEF_SCENARIO_SKIPPED` 경고와 `data.briefSkipped`를 낸다(승인 전에 배치를 다시 돌리는 경우).
- 건너뛴 시나리오는 쓰기, 보고서 첨부 저장, 리뷰 stale 판정(`stale_review_notices`), `meta.next` 계산에서 빠진다. 단 `Scope::Scenarios`에는 건너뛴 시나리오를 넣어, 사람이 읽는 `next:`가 소속 subject의 brief 단계를 남긴다(JSON `meta.next`는 자리 표시자가 있는 사람 단계를 싣지 않는다). 공유하는 보고서 블롭은 기록되는 시나리오가 있을 때만 저장된다. 읽을 수 없는 `plans:`는 지금처럼 거절 사유가 아니고(`evidence.rs:304-306`) 배치도 그대로 둔다.

- `data.briefSkipped`는 `--all-scenarios` 보고에서 항상 있고 건너뛴 것이 없으면 빈 배열이다(`skipped`와 같다). 단건 보고에는 없다. 항목은 배치 안의 시나리오 순서를 따른다.

  ```json
  { "scenarioId": "telemetry.otlp.03",
    "briefs": [ { "change": "qa-telemetry-otel", "subject": "oqa", "code": "BRIEF_APPROVAL_REQUIRED" } ] }
  ```

- 기존 `data.skipped`(색인에 없는 케이스)와 `casesWithoutScenarioId`, `reports`, `overrides`, `records`는 뜻과 값이 같다. `data.records`에는 기록한 시나리오(`unchanged` 포함)만 든다. `EvidenceAddReport::SCHEMA_VERSION`은 `1.1`에서 `1.2`로 오른다(필드 추가, 이전 버전이 `reports`를 더했을 때와 같은 규칙). 쓰기 명령은 `schema_version_of`(`json_out.rs:369-375`)가 부 버전에 1을 더해 내보내므로 `canon schema evidence add --json`과 `meta.schemaVersion`의 값은 지금의 `1.2`에서 `1.3`이 된다(`docs/cli/canon.cli.json`, `tests/ci_evidence.rs:458`).
- 경고는 건너뛴 시나리오마다 하나다. 메시지는 시나리오 id, brief slug, 사유, 그 brief를 승인하는 호출(`canon brief approve <slug>`)을 말한다. `field`는 쓰지 않는다. 사람이 읽는 출력에서는 같은 문장이 stderr에 한 줄씩 나온다. 별도의 stdout 줄은 더하지 않는다.
- 경고 코드 `BRIEF_SCENARIO_SKIPPED`는 경고 목록(`cli_error.rs`의 `all_warnings`)에 등록하고, `canon schema --warnings`와 `canon schema --warning BRIEF_SCENARIO_SKIPPED`, `docs/cli/canon.cli.json`, `tests/atip/canon.fixture.json`이 같은 항목을 가진다. 뜻은 "배치가 brief가 승인되지 않았거나 승인 뒤 바뀐 시나리오를 기록하지 않았고, 게이트는 그 시나리오를 증거 없음으로 센다"이고, 고치는 법은 "사람이 brief를 답한 뒤 같은 배치를 다시 실행한다"이다.
- 종료 코드는 기록이 하나라도 있으면 0이다. 부분 기록을 구별하는 별도 종료 코드는 만들지 않는다. 구별은 `data.briefSkipped`와 경고로 한다.

### F2 모든 시나리오가 건너뛰기 대상일 때

- 거절은 오늘과 같다. 사유가 섞여 있을 때의 코드 우선순위는 `BRIEF_MIGRATION_REQUIRED`, `BRIEF_APPROVAL_STALE`, `BRIEF_APPROVAL_REQUIRED` 순이다. 옛 형식 오류를 먼저 돌려주는 지금의 `brief_refusals`와 같고(`evidence.rs:320`), 승인 쪽은 하나라도 변경됨이면 STALE이다(`evidence.rs:1357`). 고른 코드의 오류 본문은 그 코드를 가진 항목만으로 만든다(옛 형식이면 `old_briefs::refusal`, 승인이면 시나리오별 위반 줄). 종료 코드, 힌트의 "no record of the batch is written" 문장, 본문의 위반 줄(시나리오별 한 줄)은 그대로이고 아무것도 쓰거나 저장하지 않는다. 이 경우 `data.briefSkipped`는 없다(오류 봉투에는 `data`가 없다).

### F3 단건과 배열 `--input`

- `canon evidence add --scenario`와 `--task`, `canon evidence audit`는 바뀌지 않는다(`evidence.rs:1093-1099`). evidence.add.68이 이미 이 거절을 지킨다.
- `--input`에 객체 하나를 주면 ATIP의 한 번 실행이고 `allScenarios: true`를 가진 객체는 `--all-scenarios` 플래그와 같은 호출로 펼쳐진다(`input.rs:23`). 배치 동작이 그대로 적용된다.
- `--input`에 배열이나 NDJSON을 주는 배치는 ATIP 명세의 배치다. 첫 실패가 멈추고(`BATCH_INCOMPLETE`, 이후 항목 `skipped`) 항목 상태는 `written`, `unchanged`, `failed`, `skipped` 넷뿐이다(`spec/binding-cli.md:409`, `input.rs:1161-1184`). 이 변경은 그것을 바꾸지 않는다(결정: 질문 절). 시나리오별 항목 가운데 brief가 거절되는 시나리오는 지금처럼 그 항목이 `failed`로 멈춘다.

### F4 `--override-reason`

- `--override-reason`이 있으면 면제되는 거절(`BRIEF_APPROVAL_REQUIRED`, `BRIEF_APPROVAL_STALE`)은 지금처럼 면제되어 모든 기록에 `brief_override`가 남고 건너뛰지 않는다. 면제되지 않는 `BRIEF_MIGRATION_REQUIRED`(`evidence.rs:313`)는 면제가 있어도 그 시나리오를 건너뛴다.
- 면제된 배치의 `data.overrides`와 각 기록의 `brief_override`는 지금과 같다. 건너뛴 시나리오가 없으면 `data.briefSkipped`는 빈 배열이다.

### F5 status가 붙잡는 시나리오를 보인다

- 오늘의 동작(canon 0.47.0, 시나리오 4개 가운데 둘이 `@flow:<change>.F1` 태그를 단 building subject와 승인 줄 없는 brief를 둔 임시 저장소에서 실행해 확인했다).
  - 사람이 읽는 출력에서는 subject 아래에 `brief: not approved (<경로> has no Approved: line)`가 있고 slug는 경로 안에만 있다.
  - `canon brief check`에 blocker가 있으면 `next:`의 단계는 planner의 `canon brief check <slug>`("brief를 고친 뒤에야 사람이 답한다")이고 승인 호출은 없다. `canon brief approve`가 blocker가 있는 brief를 거절하기 때문이다(`brief_approve.rs:277`).
  - blocker가 없으면 사람의 단계가 나온다. 그 안에 brief 경로, `canon brief approve <slug> --approver …` 호출, "`canon evidence add`가 `@flow:<slug>.*`가 붙은 시나리오를 거절한다"는 설명이 있다.
  - `--as implementer`처럼 역할을 주면 사람 단계는 `waiting on human: 1`이라는 개수로만 남고 slug가 보이지 않는다(`status.rs:541`). 역할을 주지 않거나 orchestrator이면 단계가 보인다.
  - 몇 개의 시나리오를 붙잡는지, 배치가 어떻게 되는지는 어디에도 없다. JSON에서는 사람 단계가 자리 표시자를 가져 `meta.next`에 들지 않으므로, 이 정보는 `data.subjects[].briefs[]`의 `change`, `status`, `enforced`, `brief`가 전부다.
- 이 변경이 바꾸는 것은 둘이다(추가만).
  - `briefs[]` 항목에 정수 필드 `heldScenarios`를 더한다. 값은 그 subject의 시나리오 가운데 `evidence add`가 이 brief 때문에 거절할 시나리오의 수다. 배치가 건너뛰는 시나리오와 같은 함수(`attested_briefs`)로 센다. 붙잡는 시나리오가 하나라도 있는 항목에만 값이 있고(승인된 0.30 형식 brief도 `enforced`가 아니어도 시나리오를 붙잡으면 값이 있다), 0이면(붙잡는 것이 없는 승인 안 된 chore 포함) 필드를 생략한다. 승인되지 않은 brief가 없는 subject는 추가 계산을 하지 않는다. `statusVersion`은 필드 추가라 4로 남는다(`status.rs:128`).
  - 사람 단계(`subject_steps`의 brief 단계)의 설명과 `brief:` 줄이 `heldScenarios`가 있을 때 그 수와 "`canon evidence add --all-scenarios`는 이 시나리오를 건너뛴다"는 말을 더한다. 문구는 시험이 고정하지 않는다.
- 바꾸지 않는 것: 사람 단계가 역할 필터에서 개수로만 남는 동작, 단계의 순서(`NEXT_ORDER`, shipped가 마지막이고 `NEXT_LIMIT`는 5), blocker가 있는 brief에서 planner 단계가 먼저 나오는 규칙. 이것들은 이 변경의 범위 밖이다. 배치 보고의 경고와 `data.briefSkipped`가 역할과 무관하게 slug를 말하므로 chore를 맡은 에이전트는 어느 brief가 문제인지 본다.

### F6 재실행과 게이트

- 건너뛴 시나리오는 증거 기록이 생기지 않으므로 `canon gate check`의 위반 목록, `canon status`의 `evidenced` 수, 리뷰 상태가 배치 전후로 건너뛴 시나리오에 대해 같다.
- brief 승인 뒤 같은 배치를 다시 실행하면 이미 기록된 시나리오는 `unchanged`(`crate::retry`)이고 건너뛰었던 시나리오만 새로 기록된다. 이때 `briefSkipped`는 비어 있다.
- `--from-ci` 배치도 같은 경로이므로 CI의 증거 단계는 건너뛴 시나리오가 있어도 0으로 끝나고 경고가 남는다. 게이트가 그 시나리오를 증거 없음으로 계속 세므로 CI가 초록이 되는 것은 아니다.
- chore의 재검증 공백(`reverify::gaps`)은 brief 승인을 보지 않는다. 이미 증거가 있던 시나리오의 brief가 승인 뒤 바뀌었다면 chore의 증거 요구는 그 시나리오 때문에 열린 채로 남고, 배치는 그 시나리오를 건너뛴 이유를 보고한다(결정: 질문 절).

## Acceptance

- F1 ==**`--all-scenarios`는 거절 없는 시나리오를 기록하고 나머지를 건너뛴다.**== 시나리오 6개, `@flow:old.F1` 태그를 단 둘(brief `old`에 `Approved:` 줄 없음), 태그가 없는 넷(subject가 `old`와 함께 채택한 변경 `current`가 승인되어 있어 이 넷은 `current`에 답한다)인 저장소에서, 여섯이 모두 든 보고서로 `--all-scenarios`를 돌리면 종료 코드 0이다. `data.records[].subject`가 넷이고, 원장에 새 증거 파일이 넷이며, 태그를 단 둘의 증거 파일은 없다. `data.briefSkipped`는 정확히 둘이고 각 항목이 `{ scenarioId, briefs: [{ change: "old", subject, code: "BRIEF_APPROVAL_REQUIRED" }] }`이다. `meta.warnings`에 코드 `BRIEF_SCENARIO_SKIPPED`가 둘이다. 보고서 블롭은 한 번 저장된다. `canon gate check`의 위반 목록에서 태그를 단 둘이 배치 전과 같다.
- F1 사유 코드: 같은 저장소에서 `old`를 승인한 뒤 brief를 고치면 항목의 `code`가 `BRIEF_APPROVAL_STALE`이다. 변경을 재개해 승인이 무효가 되면 `BRIEF_APPROVAL_REQUIRED`이다. 0.30 형식 brief를 가진 변경이면 `BRIEF_MIGRATION_REQUIRED`이고 `--override-reason`을 주어도 건너뛴다. 이때도 `current`가 승인되어 있으면 태그 없는 시나리오는 기록된다(단건 `evidence add`의 evidence.add.131은 그대로 거절한다). 같은 subject의 다른 변경이 승인되어 있으면 태그 없는 시나리오는 기록되고 태그 단 시나리오만 건너뛴다.
- F1 배치 전체 거절은 그대로: 건너뛸 시나리오가 있는 같은 저장소에서 `--verdict faithful`과 실패한 케이스는 종료 코드 2, `EVIDENCE_REPORT_CONFLICT`이고 원장과 블롭이 그대로이다. `--summary`에 날조 표지가 있으면 `EVIDENCE_NOTE_INVALID`이고 아무것도 쓰지 않는다. `--scenario`와 `--all-scenarios`를 함께 주면 `EVIDENCE_ARGUMENT_CONFLICT`이다.
- F2 모든 시나리오가 건너뛰기 대상인 보고서(태그를 단 둘만 든 보고서)는 종료 코드 2, 코드 `BRIEF_APPROVAL_REQUIRED`이고 원장, 스테이징, 블롭이 그대로이다. 사유가 섞인 보고서는 `BRIEF_MIGRATION_REQUIRED`, `BRIEF_APPROVAL_STALE`, `BRIEF_APPROVAL_REQUIRED` 순으로 코드를 고른다. 시나리오가 모두 `unchanged`이거나 일부가 건너뛰기 대상인 배치를 다시 돌려도 `briefSkipped`와 경고가 나온다. 오류 봉투에 `data.briefSkipped`가 없다.
- F3 같은 저장소에서 `evidence add --scenario <태그를 단 시나리오>`는 종료 코드 2, `BRIEF_APPROVAL_REQUIRED`이다. `--override-reason`을 주면 기록되고 `data.overrides[0].code`가 있다. `--input '{"allScenarios":true,…}'`는 플래그 호출과 같은 `data.briefSkipped`를 낸다. 배열 `--input`의 첫 항목이 태그를 단 시나리오이면 종료 코드 1, `BATCH_INCOMPLETE`, `field`가 `/0`이고 `items[0].status`가 `failed`, 이후 항목은 `skipped`이다(오늘과 같다).
- F4 override: `--override-reason`을 준 배치는 여섯 시나리오를 모두 기록하고 각 기록에 `brief_override`가 있으며 `data.overrides`가 비어 있지 않고 `data.briefSkipped`가 빈 배열이다.
- F5 status 점검: 위 저장소에서 `canon status --json`의 해당 subject의 `briefs[]`에 `change: "old"`, `status: "unapproved"`, `enforced: true`, `heldScenarios`가 있고, 그 값이 같은 저장소에서 배치가 낸 `data.briefSkipped`의 길이와 같다. 사람이 읽는 출력(역할 없음)에는 `canon brief approve old`와 `heldScenarios`의 수가 있다. brief가 승인되면 항목에 `heldScenarios` 필드가 없다. 승인된 0.30 형식 brief가 시나리오를 붙잡으면 값이 있고, 시나리오를 붙잡지 않는 승인 안 된 chore는 필드가 없다. `statusVersion`은 4이다.
- F6 재실행: `old`를 승인한 뒤 같은 배치를 다시 돌리면 이미 기록된 넷은 `unchanged: true`이고 둘이 새로 기록되며 `briefSkipped`가 빈 배열이다. `--from-ci`로 돌린 배치도 같은 `briefSkipped`를 내고 종료 코드 0이다.
- 계약: `canon schema --warnings --json`과 `--warning BRIEF_SCENARIO_SKIPPED --json`이 같은 항목을 낸다. `canon schema evidence add --json`의 보고서 스키마에 `briefSkipped`가 있고 `meta.schemaVersion`과 스키마 버전이 `1.3`이다(`EvidenceAddReport::SCHEMA_VERSION`은 `1.2`). 경고 레지스트리와 `canon.fixture.json`이 같다는 기존 시나리오(atip.check)가 그대로 통과한다.
- 시험은 문구를 단언하지 않는다. 종료 코드, 오류·경고 코드, 필드 이름, 시나리오 id와 slug, 개수, 파일 존재만 본다. 고칠 기존 시험은 `tests/evidence_batch.rs`의 evidence_add_83(brief 거절을 전체 거절로 단언하는 앞부분)과 보고서 버전 `1.2`를 단언하는 `tests/ci_evidence.rs:458`이고, 날조 표지와 플래그 충돌 부분은 그대로 둔다.
- 시나리오: 주제 `evidence-attestation`에 `evidence.add.126`(기록과 보고), `.127`(모두 건너뛰면 거절), `.128`(override와 배치 전체 점검이 그대로), `.129`(승인 뒤 바뀐 brief와 옛 형식 brief의 사유, 승인 뒤 재실행)를 더하고 `evidence.add.83`에서 brief 거절 문장을 고쳐 쓴다(날조 표지와 플래그 충돌 문장은 남긴다). 주제 `context-capability`에 `context.status.88`(`heldScenarios`와 승인 호출)을 더한다. 출시된 두 주제를 다시 여는 것이므로 변경 수준 검토 하나와 증거가 필요하다.
- 문서: CHANGELOG의 Unreleased에 "Changed" 한 구역(배치의 동작, 새 경고 코드, `data.briefSkipped`와 `heldScenarios`, 단건·override·게이트·배열 `--input`은 그대로, 깨지는 변경이 아님)을 싣는다. `--all-scenarios` 도움말(`cli/evidence.rs:14`의 "All or nothing"), `canon-gate` 가이드의 배치 절, 구현자 역할 가이드의 chore 증거 절을 고친다. `docs/cli/canon.cli.json`과 적합성 말뭉치는 다시 만든다.

## Questions and assumptions

- 결정(리드, 2026-12-03): 배열·NDJSON `--input` 배치는 지금 그대로다. 첫 실패에서 멈추고 항목 상태가 넷뿐인 것은 ATIP 명세(`spec/binding-cli.md:409`)가 정한 의미이고, canon이 혼자 바꾸면 독자 규격이 된다. 객체 하나를 주는 `--input`(`allScenarios: true`)은 `--all-scenarios`와 같은 호출이어서 이 변경에 든다.
- 결정(리드, 2026-12-03): 0.30 형식 brief(`BRIEF_MIGRATION_REQUIRED`)의 시나리오도 배치가 건너뛰고, 같은 방식으로 `data.briefSkipped`와 `BRIEF_SCENARIO_SKIPPED`에 그 코드로 보고한다.
- 결정(리드, 2026-12-03): 이미 증거가 있던 시나리오의 brief가 승인 뒤 바뀐 경우 chore의 재검증 공백(`reverify::gaps`)은 이 변경에서 건드리지 않고 #130에 맡긴다.
- 가정: 경고는 건너뛴 시나리오마다 하나다(오너의 분류 댓글이 "각 시나리오"를 말했다). brief 하나가 시나리오 수백 개를 붙잡으면 stderr 줄이 그만큼 나온다. 이 명령의 stdout도 이미 기록마다 한 줄이므로 같은 크기이고, `data.briefSkipped`가 기계가 읽는 본체다.
- 가정: 부분 기록의 종료 코드는 0이다. 구별은 `data.briefSkipped`와 경고로 한다. 별도 종료 코드는 ATIP의 종료 코드 표를 건드린다.
- 가정: `heldScenarios`는 배치가 건너뛸 시나리오와 같은 함수로 센다. 그래서 태그를 단 시나리오뿐 아니라 "첫 변경 채택 전에 증거가 없던 태그 없는 시나리오"도 센다(`untagged_scope`의 규칙). 시나리오 수가 큰 subject에서도 승인되지 않은 brief가 있는 subject에만 계산한다. 구현자가 시나리오 1,200개 규모의 저장소에서 `canon status` 시간을 변경 전과 비교한다.
- 가정: `canon status`는 임시 저장소(canon 0.47.0)에서 확인했다. oshiz-qa의 로컬 복제본은 `AGENTS.md`의 canon 블록이 0.27 시대 것이어서 `canon status`가 `canon migrate`를 먼저 요구하므로 brief 단계를 거기서 읽지 못했다. 이슈의 에이전트가 사람 단계를 보지 못한 이유(역할 필터의 `waiting on human`, `NEXT_LIMIT`, blocker가 있는 옛 brief의 planner 단계) 가운데 어느 것인지는 확인하지 못했다.
- 가정: 이 계획은 cargo를 돌리지 않았다. 줄 번호는 canon 0.47.0(`89b677ca4`) 기준이고 구현자가 이름으로 다시 찾는다.

## Out of scope

- 시나리오별 `--input` 기록이 느린 것(약 100건에 30분). 원인은 프로파일링이 필요하고 다른 변경이다. 이 변경은 속도를 바꾸지 않는다.
- #130: chore가 건드리지 않은 시나리오에도 새 증거를 요구하는 것, 시나리오별 코드 범위. 둘이 만나는 한 곳(이미 증거가 있던 시나리오의 brief가 승인 뒤 바뀐 경우의 재검증 공백)도 #130의 몫이다.
- 배열·NDJSON `--input` 배치의 항목 상태와 멈춤 규칙. ATIP 명세(`spec/binding-cli.md:409`)가 정한 의미이고 canon이 혼자 바꾸면 독자 규격이 되므로 이 변경은 건드리지 않는다.
- 옛 brief를 사람이 승인할 수 있게 하는 일. `brief check`의 blocker를 지울 수 없는 옛 brief의 처리(`canon brief approve`는 blocker가 있으면 거절한다)와 `canon migrate`의 brief 변환.
- `canon status`의 단계 순서(`NEXT_ORDER`), `NEXT_LIMIT`, 역할 필터가 사람 단계를 개수로만 남기는 방식.
- 단건 `evidence add`, `evidence audit`, `review scenario`, `canon gate check`, 승인 위임의 규칙.

Approved: journey 2026-12-02T17:01:06Z — "Owner's sleep delegation (2026-12-03: 데이터 삭제·핵심 아키텍처·stable 계약 파기만 아침 보고, 나머지는 자율) and standing rule (2026-12-01: P0/P1은 고쳐서 없어지면 위임 통과). Not breaking. Independent plan review r2 approve, no P0/P1. The owner did not read the brief." (relayed by orchestrator canon-BEA via chat) (code tree 65090dbdab91e40aa6ee9cce113f5ac99b0e68c9) (brief sha256:aaebfcdbe7a43702d27f8f3fd22861b31023bf1462ef361c6e2aa4ecdaeb0592)
