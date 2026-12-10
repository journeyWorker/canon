# canon 0.53.0: 위임 항목의 범위(brief 종류와 선언한 영향, #197), skills 설정 주석의 명령 이름(#195), JUnit 이중 해독 시험(0.52.1 리뷰 R2-1)

Source: canon `origin/main` `fc4b78cfe`(0.52.1)의 `crates/canon-cli/src/delegation.rs`, `brief_approve.rs`, `brief_check.rs`, `run/brief.rs`, `cli_error.rs`, `status.rs`, `scaffold_comments.rs`, `skills.rs`, `evidence_attach.rs`, `crates/canon-ingest/src/brief.rs`(프론트매터), `crates/canon-policy/src`(CEL 방언), `crates/canon-gate/src/policy.rs`(`KNOWN_TOP_LEVEL_KEYS`). 이슈 journeyWorker/canon #197, #195. 0.52.1 코드 리뷰 라운드 2의 P3 R2-1(`nas:forca-storage/projects/canon/2026-12-08-0.52.1/code-review-round-2.json`). 0.46 위임 brief(`canon-0-46-approval-delegation`).

## Intent

세 가지를 0.53.0 한 릴리스로 낸다. 셋 다 더하기다. 0.52.1의 안정한 계약에서 깨지는 것은 없다.

- 위임(0.46)은 지금 저장소의 모든 brief에 걸린다. 항목의 키는 넷(`approver`, `to`, `acts`, `requires`)이고 모르는 키는 항목을 무효로 만든다. 그래서 "버그 수정과 동작을 바꾸지 않는 chore만 위임한다"(pelago, vivident-b2b/pelago#68)는 AGENTS.md 문장을 게이트가 보지 못한다. 오늘(2026-12-08) journey가 위임의 기본 규칙을 정했다. 삭제·폐기, 사람에게 연락하는 일, journey의 손이 드는 일, 돈이 드는 일만 빼고 모두 위임한다. effectrum과 pelago가 이 규칙을 정책에 적으려 한다. 이슈 #197은 `kinds`와 CEL 조건을 요구한다. 그 둘만으로는 이 규칙을 기계가 읽는 말로 적지 못한다(brief 모델에 "삭제한다"가 없다). 그래서 brief 모델에 선택 필드 하나를 더한다(아래 "모델 변경").
- `canon.yaml`의 `skills:` scaffold 주석은 `canon skills-install|check|doctor`라고 적는다. 독자는 `check`와 `doctor`를 반쯤 바뀐 트리의 하위 명령으로 읽는다(#195, atip-COL이 0.52 migrate 스레드에서 보고). 세 명령 이름을 모두 적는다. 0.52.x의 옛 줄을 `canon migrate`가 새 줄로 바꾼다.
- 0.52.1 리뷰의 P3 R2-1: JUnit 시험 `junit_entities_cdata_attributes_and_namespaces_decode_once`의 fixture에 이중 이스케이프(`&amp;lt;`)가 없어서, 속성 값을 한 번 더 풀되 실패하면 원문을 돌려주는 변이(`unescape(..).unwrap_or(v)`)가 시험을 통과한다. 리뷰의 변이 실험에서 이 변이 하나만 살아남았다.

## Desired outcome

- ==**`delegation:` 항목이 범위를 가질 수 있다.**== 선택 키 셋. `kinds: [feature|chore, ...]`(brief의 종류), `untouched: [deletion|contact|hands|money, ...]`(brief가 선언한 영향 가운데 이 종류가 하나도 없어야 한다), `when: {cel: "<식>"}`(canon-policy가 이미 평가하는 CEL 방언, 아래). 범위 키가 없는 항목은 0.52.1과 같은 뜻(모든 brief)이고 승인 줄의 바이트도 같다.
- `canon briefs approve --delegated`가 범위 밖의 brief를 `DELEGATION_REQUIRED`로 거절하고 아무것도 쓰지 않는다. `reason`이 맞지 않은 범위 키를 이름 붙인다: `SCOPE_KINDS`, `SCOPE_UNDECLARED`, `SCOPE_UNTOUCHED`, `SCOPE_WHEN`. 문구는 항목의 순번과 brief의 값과 범위의 값을 적는다.
- `canon briefs get`의 `data.delegation[]`와 `canon status`의 다음 단계가 같은 판정을 쓴다. 범위 밖의 brief는 위임 단계를 내지 않고 사람의 승인 단계를 낸다.
- 범위를 고치는 일은 정책을 고치는 일이다. 정책 digest가 바뀌므로 `canon policy approve`(사람)가 다시 있어야 효력이 생기고, `canon briefs approve`는 바뀐 `delegation:`을 승인하지 않는다(0.46의 `held_keys`가 키 전체의 값을 비교하므로 그대로 걸린다).
- 승인 줄의 계약은 그대로다. `(delegated to <role> <actor> under policy <digest> after review <id>)`. 범위는 줄에 적지 않는다. 정책 digest가 범위를 묶는다.
- `canon init`의 `skills:` 주석이 세 명령 이름을 모두 적고(`canon skills-install`, `canon skills-check`, `canon skills-doctor`), `canon migrate`가 0.17~0.52.1의 옛 줄을 새 줄로 바꾼다.
- JUnit 시험이 이중 이스케이프 둘(속성 하나, `<system-out>` 하나)을 한 번만 풀었는지 단언하고, 리뷰가 찾은 변이를 넣으면 실패한다.
- 호출이 이미 통과하던 것은 그대로 통과한다. 더해지는 것: 정책 항목의 선택 키 셋, 프론트매터의 선택 키 하나(`touches`), `DELEGATION_REQUIRED`의 새 `reason` 넷.

### journey의 네 제외를 정책 키로 옮긴 표

기준: journey가 2026-12-08에 정했다(MEM-VIV-2612-0857-3, MEM-VIV-2612-0851-2의 Claim. Buzz 1bab1669, 72d1abae). 삭제·폐기가 아닌 것은 승상을 기다리지 않고, 삭제나 폐기, 사람에게 연락, journey의 손이나 돈이 드는 일은 기다린다.

| journey의 제외 | brief가 선언하는 값(`touches`) | 정책 키 | 판정하는 자리 |
| --- | --- | --- | --- |
| 삭제·폐기(데이터를 지우는 일, 사용자가 쓰던 기능·명령·옵션·기록 종류를 없애거나 데이터를 지우는 일. 동작을 바꾸지 않는 chore가 내부 소스 파일을 지우는 일은 해당하지 않는다) | `deletion` | `untouched: [deletion]` | brief의 프론트매터. 계획 리뷰어가 대조한다 |
| 사람에게 연락(팀원이든 외부인이든 메시지, 메일, 공개 이슈나 글을 보내는 일) | `contact` | `untouched: [contact]` | 같음 |
| journey의 손(journey만 할 수 있는 단계: 장치 실행, 로그인, 승인 클릭) | `hands` | `untouched: [hands]` | 같음 |
| 돈(유료 서비스, 한도 구매, 결제 설정) | `money` | `untouched: [money]` | 같음 |

- 이 규칙의 정책 항목은 `untouched: [deletion, contact, hands, money]` 한 줄이다. 종류는 가르지 않는다(`kinds` 없음).
- 이 규칙에서 "버그 수정만"처럼 종류로 못 가르는 것은 `when`으로 적는다(아래 한계).
- ==**fail-closed**== 기본(질문 3): `untouched`가 있는 항목 아래에서 `touches` 키가 없는 brief는 범위 밖이다(`SCOPE_UNDECLARED`). `touches: []`가 "넷 모두 아니다"의 선언이다. 선언 없는 옛 brief는 위임으로 통과하지 못하고 brief를 고쳐(digest가 바뀐다) 새 계획 리뷰를 받는다.

## User flow

1. F1 오너가 정책에 범위를 가진 위임 항목을 적고 `canon policy approve`로 승인한다 → planner가 brief의 프론트매터에 `kind`와 `touches`를 적는다 → 독립 리뷰어가 `canon reviews brief`로 brief를 읽을 때 `touches`가 brief의 내용과 맞는지 대조한다.
2. F2 orchestrator가 `canon briefs approve <slug> --as orchestrator --actor <id> --delegated`를 부른다 → 범위 안이면 0.52.1과 같은 순서로 승인되고, 밖이면 `DELEGATION_REQUIRED`와 맞지 않은 범위 키를 `reason`으로 받고 아무것도 쓰이지 않는다 → 사람이 승인하거나 brief를 고친다.
3. F3 저장소의 담당자가 `canon init`으로 새 `canon.yaml`을 만들거나 0.53으로 올려 `canon migrate`를 돌린다 → 주석이 세 명령 이름을 모두 적는다.
4. F4 리뷰어가 JUnit fixture의 변이를 다시 돌린다 → 시험이 이중 해독을 잡아 실패한다.

## Step detail

### F1 정책 항목의 범위와 brief의 `touches`(#197)

- 정책 항목의 새 선택 키(`crates/canon-cli/src/delegation.rs`의 `ENTRY_KEYS`는 `approver, to, acts, requires`이고 모르는 키를 거절한다. 이 목록에 셋을 더한다):

  ```yaml
  delegation:
    - approver: Journey Hwang
      to: orchestrator
      acts: [brief-approve]
      requires: clean-plan-review
      untouched: [deletion, contact, hands, money]   # journey의 기본 규칙
      kinds: [feature, chore]                        # 선택
      when: {cel: '"pelago" in record.subject_ids'}  # 선택
  ```

- 한 역할에 항목은 하나다(0.46의 규칙, 바꾸지 않는다). 그래서 "맞는 항목"은 `to`가 선언한 역할인 항목 하나이고, "모든 맞는 항목의 범위 밖"은 그 항목의 범위 밖이다. 범위 키 셋은 AND다(질문 1).
- 값의 규칙: `kinds`는 비어 있지 않은 목록이고 값은 `feature`, `chore` 중에서만(`canon_ingest::brief::Kind`). `untouched`는 비어 있지 않은 목록이고 값은 `deletion`, `contact`, `hands`, `money`. `when`은 키가 `cel` 하나인 매핑이다(`policy.yaml`의 다른 CEL과 같은 모양). 틀리면 항목이 무효이고 경고 `DELEGATION_INVALID`가 나오고(필드는 항목의 순번) 권한이 없다. 0.46의 규칙과 같다. `when`은 읽을 때 `canon_policy::compile`로 검증한다(문법, 모르는 필드). 실패하면 그 항목이 무효다. 항목의 키는 필수 넷(`approver`, `to`, `acts`, `requires`)과 선택 셋(`kinds`, `untouched`, `when`)이다. `delegation.rs`의 `entry_of`가 지금 "all of ENTRY_KEYS are required"로 적는 필수 검사를 필수 키 목록으로 좁히고 모르는 키 거절은 두 목록의 합집합을 본다.
### F2 위임 승인의 판정(#197)

- 판정은 `delegation::check`가 한 곳에서 한다. 읽는 순서는 `NO_GRANT`, `SCOPE_KINDS`, `SCOPE_UNDECLARED`, `SCOPE_UNTOUCHED`, `SCOPE_WHEN`, `POLICY_UNAPPROVED`, `NO_REVIEW`, `REVIEW_REVISE`, `SAME_ACTOR`, `OPEN_BLOCKER`다(`REASONS`가 6개에서 10개). 범위를 정책 승인보다 앞에 둔 까닭: 범위 밖은 brief의 성질이어서 정책을 승인해도 풀리지 않으므로 먼저 알려야 사람이 헛걸음하지 않는다. 이 판정은 정책 파일이 지금 선언한 범위를 읽고 그 정책이 승인된 것인지는 `POLICY_UNAPPROVED`가 따로 말한다. 승인되지 않았거나 고친 정책의 범위는 권한을 주지 않고 사유를 고르는 데만 쓰인다.
- 새 `reason` 넷의 거절 계약(기계가 읽는 값). 모두 `DELEGATION_REQUIRED`, `refused: true`, 종료 코드 2, `retryable: false`, 아무것도 쓰지 않는다. `error.field`는 없다(0.46의 `NO_GRANT`의 `/as`와 `SAME_ACTOR`의 `/actor`만 필드를 가진다). `error.details`는 없다. `error.hint`는 글이다.

  | reason | 뜻 | hint(글) | `canon schema --error DELEGATION_REQUIRED`의 `fix` |
  | --- | --- | --- | --- |
  | `SCOPE_KINDS` | brief의 종류가 항목의 `kinds`에 없다 | 사람이 승인하거나, 종류가 맞는 brief로 나누거나, 오너가 항목의 `kinds`를 고쳐 정책을 다시 승인한다 | 위와 같은 세 길 |
  | `SCOPE_UNDECLARED` | `untouched`가 있는 항목인데 brief에 `touches`가 없다 | brief의 프론트매터에 `touches`를 적는다(brief가 바뀌므로 계획 리뷰를 다시 받는다) | 같음 |
  | `SCOPE_UNTOUCHED` | brief의 `touches`가 항목의 `untouched`에 든 값을 하나 이상 가진다 | 그 brief는 사람이 승인한다 | 사람의 승인 |
  | `SCOPE_WHEN` | `when`이 거짓이거나, 평가가 오류, bool이 아닌 값, 시간 제한이다. `Change` 레코드가 없을 때도 | 사람이 승인하거나 오너가 `when`을 고쳐 정책을 다시 승인한다 | 같음 |

  문구가 되풀이해도 되는 것: 항목의 순번, 브리프의 id(검증된 change id), brief의 종류와 `touches`의 값(닫힌 집합의 상수), 어긋난 범위의 키 이름. `when`의 식과 `Change` 레코드의 값(`title`, `summary`)은 되풀이하지 않는다. 시험은 문구를 고정하지 않는다. `canon-cli/tests/delegation.rs`의 `refused_with`에 네 사유가 모두 `field` 없음임을 단언하고, `tests/atip_reasons.rs`의 `(코드, reason, fix)` 행 넷을 더한다.

- brief의 값은 승인 시점에 brief 본문에서 읽는다(`check_one`이 이미 `text`를 갖고 있다). 종류는 `canon_ingest::brief::parse`의 `kind`(`kind: chore` 프론트매터, 없으면 `feature`), 선언한 영향은 프론트매터의 `touches`다. ledger의 `Change` 레코드에서 읽지 않는다. 그 레코드는 가져올 때의 글로 쓰여서 brief를 나중에 고치면 낡는다. 승인 판정이 낡은 사실을 읽으면 안 된다. 그래서 `when`이 읽는 `Change` 레코드의 값도 같은 한계를 가진다(아래 `SCOPE_WHEN`).
- `SCOPE_WHEN`의 CEL: 바인딩은 `RecordKind::Change`의 `canon_policy::bindings_for`다. `record`가 가장 최근 `Change` 레코드다(`change_id`, `title`, `summary`, `status`, `subject_ids`, `at`, `actor`). ==**`when`에는 `record.change_id`와 `record.subject_ids`만 쓴다고 문서화한다.**== `title`, `summary`, `status`는 change를 가져올 때의 값이어서 brief를 나중에 고치면 낡는다(위의 이유). 방언은 canon-policy가 평가하는 닫힌 방언이다. 변수는 `record`와 비교식의 지역 변수뿐이고 함수는 `age_days`와 `has` 둘뿐이다(`Context::empty()`, ambient 함수가 없다). 연산자와 비교, 산술, `!=`, 삼항, 목록과 맵 리터럴, 비교식 매크로는 `validate.rs`가 받아들인다. `size`, `contains`, `startsWith`, `matches` 같은 표준 함수는 없다. 새 함수를 더하지 않는다. `record.kind`는 레코드 종류(`change`)이고 brief의 종류가 아니다. brief의 종류는 `kinds`로만 가른다. `Change` 레코드가 없으면, 평가가 오류이거나 bool이 아닌 값이거나 `EvalBudget`(벽시계 시간 제한, 작업 스레드에서 돈다)을 넘기면 맞지 않은 것이다(`SCOPE_WHEN`, `evaluate`의 오류가 사유다). 평가의 `now`는 승인 호출 시점의 시계(`chrono::Utc::now()`)다.
- 한계(질문 4): CEL이 읽는 `Change` 레코드에는 brief의 종류도 `touches`도 없고 문자열 함수도 없다. "버그 수정만"은 종류로도 `touches`로도 가를 수 없다. `when`으로는 `record.change_id`나 `record.subject_ids`의 정확한 값만 가른다. pelago는 그 문장을 `kinds: [chore]`와 이름이 정해진 주제의 `when`으로 옮기거나, `touches`를 확장하는 다음 릴리스를 기다린다.
- 사람이 보는 곳: `canon briefs get`의 `data.delegation[]`(`to`, `ready`, `unmet`, `reviewId`)의 `unmet`에 새 `reason`이 들어간다. 멤버는 늘지 않는다. `canon status`의 단계(`delegation::steps`)는 범위 밖의 brief에 위임 단계를 내지 않는다. 지금 `steps`는 모든 항목을 첫 항목의 판정으로 본다(`standing.declared.grants.first()`). 범위가 항목마다 다르므로 항목마다 판정하도록 고친다. `denied_call`도 범위를 본다.
- 정책 승인 계약: 범위 키는 `delegation:`의 일부여서 정책 파일의 바이트(digest)가 바뀐다. `canon policy approve`를 사람이 다시 돌려야 한다(`held_keys`가 키 전체의 값을 비교하므로 범위를 넓히거나 좁혀도 `brief approve`는 승인하지 않고 `policyHeld`에 `delegation`을 담는다). 승인 줄의 형식, `approval-relay.json`, `Approved:` 줄의 digest 계산은 바뀌지 않는다.
- 시작 정책의 `delegation:` 주석 예시(`policy_level.rs`의 `DELEGATION_DOC`)에 선택 키 셋을 주석으로 더한다. 새 저장소의 정책 digest만 바뀐다.

**모델 변경: brief 프론트매터 `touches`**

- 지금 brief의 프론트매터 키는 `kind`와 `waive` 둘이고 모르는 키는 문제다(`canon-ingest/src/brief.rs`, "unknown frontmatter key"). 범위로 삼을 수 있는 brief의 필드는 `kind`(`feature`, `chore`)와 chore의 `Category`(`refactor`, `dependency`, `build`, `ci`, `infra`)뿐이고, 삭제·연락·손·돈을 말하는 필드는 없다(조사).
- 가장 작은 추가: 선택 프론트매터 키 `touches`, 값은 `deletion`, `contact`, `hands`, `money`의 목록. `touches: []`는 넷 모두 아니라는 선언이고, 키가 없으면 선언하지 않은 것이다. 값이 모르는 것이면 프론트매터 문제(규칙 id `brief.frontmatter-invalid`, `brief_check.rs`)이고 `canon briefs check`의 blocker다. 두 곳이 프론트매터 키를 `kind`와 `waive` 둘로 적는다: `canon-ingest/src/brief.rs`의 "the keys are `kind` and `waive`" 문구와 `brief_check.rs`의 같은 목록(804행 근처)이다. 둘에 `touches`를 더하고 `Frontmatter`에 `touches` 필드를 더한다. `brief_template.rs`의 scaffold는 `touches`를 쓰지 않는다(기본 `touches: []`는 선언을 상투문으로 만들어 fail-closed를 무너뜨린다). 새 brief는 키 없이 시작하고 planner가 brief의 내용을 보고 적는다.
- canon은 선언을 검증하지 못한다. 선언의 대조는 독립 계획 리뷰어의 일이다. `role-planner`와 `role-reviewer` 가이드에 "brief가 지우거나 없애는 것, 연락하는 사람, journey의 손, 돈을 `touches`에 적는다. 리뷰어는 `touches`를 brief의 내용과 대조해 맞지 않으면 blocker로 적는다"를 더한다. 지금의 `Category`는 chore 전용이고 닫힌 5개여서 쓰지 않는다.
- 옛 canon(0.52.1 이하)은 `touches`를 모르는 키로 거절한다. 이 키는 0.53 이상에서만 쓴다. 키가 없는 brief의 digest와 판정은 바뀌지 않는다.

### F3 skills 설정 주석(#195)

- 표 한 곳(`crates/canon-cli/src/scaffold_comments.rs`)에서 두 행의 `current`를 바꾸고 옛 줄을 더한다. 줄 수는 그대로 둔다(행의 `current`와 `old`의 줄 수가 같아야 한다는 표의 규칙). 새 줄(둘째 줄은 구현자가 길이를 정해 표에 적는다. 표의 글이 맞다):
  - ``# (`[]` for none). `canon skills-install`, `canon skills-check` and `canon skills-doctor` ``
  - ``# follow this list; `canon skills-install --harness <name>` (once per name) or `--no-harness` rewrites it.``
- 5행(`# (`[]` for none). `canon skills-install|check|doctor` follow this list;`)은 옛 줄 둘(0.17.0–0.48.1의 `skills install|check|doctor`, 0.49.0–0.52.1의 `skills-install|check|doctor`)이 새 줄로 바뀌고, 6행(`# `canon skills-install --harness <name>` (once per name) or `--no-harness` rewrites it.`, 0.49.0–0.52.1)은 새 둘째 줄로 바뀌도록 옛 줄을 더한다. 6행의 0.17.0–0.48.1 옛 줄들(`skills install --providers=<list>`, `skills install --harness`)도 새 둘째 줄로 바뀐다. `since`는 `0.53.0`이다.
- 같은 문자열의 자리: `crates/canon-cli/src/skills.rs`의 `SKILLS_CONFIG_COMMENT`(`canon init`과 `rewrite_skills_section`이 쓴다), `canon.yaml`(이 저장소 자신), `crates/canon-cli/tests/fixtures/v0_50/canon.yaml.fixture`, `crates/canon-cli/tests/migrate.rs`의 줄 하나, 문서 `canon/skills/reference/canon-storage.md`의 `canon skills-install|check|doctor`(같은 독자가 같은 오해를 한다).
- 일치 규칙과 미리보기는 0.52 F5와 같다: 줄 끝 문자를 뺀 바이트가 표의 옛 줄과 같을 때만 바꾸고, 손으로 고친 줄은 그대로다. 바꾼 줄마다 줄 번호, 옛 줄, 새 줄이 계획의 한 항목이다. 둘째 실행은 할 일이 없다. `migrate-revert`가 처음의 바이트로 돌린다.
- 이 저장소 자신: 0.53 릴리스 뒤 `canon migrate`로 `canon.yaml`의 이 줄을 고친다(0.52.1에서 한 것과 같다).

### F4 JUnit 시험(R2-1)

- 대상: `crates/canon-cli/src/evidence_attach.rs`의 `junit_entities_cdata_attributes_and_namespaces_decode_once`. fixture에 둘을 더한다. (1) 속성 값 하나에 `&amp;lt;b&amp;gt;`를 넣고 한 번 푼 글 `&lt;b&gt;`(글자 그대로)를 기대한다(리뷰의 제안 `name="a &amp;lt;b&amp;gt;"`). (2) `<system-out>`의 한 줄에 `[[ATTACHMENT|shots/x&amp;lt;y.png]]`를 넣고 경로 `shots/x&lt;y.png`를 기대한다.
- 같은 fixture의 뒤 단언(개수 `(2, 2, 1)`, 첨부가 없는 케이스)은 그대로 두고 새 케이스가 개수를 늘리면 숫자를 고친다. 새 단언은 한 번 푼 글의 바이트를 본다.
- 확인: 리뷰가 지목한 변이를 스크래치 복사본에 넣는다(속성 값을 푼 뒤 실패하면 원문을 돌려주는 두 번째 `unescape`: `unescape(..).unwrap_or(v)`). 시험이 실패해야 한다. 변이를 되돌리면 통과한다. 그 두 실행의 결과를 evidence에 묶는다.

## Acceptance

==**시나리오는 아래 표의 순서로 둔다.**== 주제는 `release-053`, 흐름 태그는 `canon-0-53.F1`~`F4`, 시나리오 id는 `<area>.release053.<nn>`(0.52의 `<area>.release052.<nn>`과 같다)이고 구현자가 `canon scenarios create`로 만든다. 모든 시나리오는 기계가 읽는 값(코드, `reason`, 종료 코드, 멤버의 유무, 파일의 바이트, 개수)만 단언하고 문구는 단언하지 않는다.

| id | 흐름 | 시나리오(성공) | 실패 경로 |
| --- | --- | --- | --- |
| `review.release053.01` | F2 | `kinds: [chore]`인 항목 아래에서 `kind: chore` brief가 깨끗한 계획 리뷰 뒤 `--delegated`로 승인되고 줄의 바이트가 범위 없는 항목의 줄과 같은 모양이다 | `kind: feature` brief는 `DELEGATION_REQUIRED`, `reason` `SCOPE_KINDS`, 종료 코드 2이고 brief와 정책 승인 파일의 바이트가 그대로다 |
| `review.release053.02` | F2 | `untouched: [deletion, contact, hands, money]` 아래에서 `touches: []`인 brief가 승인된다 | `touches` 키가 없으면 `SCOPE_UNDECLARED`, `touches: [deletion]`이면 `SCOPE_UNTOUCHED`, `touches: [money, contact]`도 `SCOPE_UNTOUCHED`이고 아무것도 쓰이지 않는다 |
| `review.release053.03` | F2 | `when: {cel: '"a" in record.subject_ids'}`와 `a` 주제에 채택된 change의 brief가 승인된다 | 다른 주제는 `SCOPE_WHEN`. `Change` 레코드가 없는 brief, bool이 아닌 값을 내는 식, 평가 오류도 `SCOPE_WHEN`이고 승인되지 않는다 |
| `review.release053.04` | F2 | 범위 키가 없는 항목은 0.52.1과 같다: 어떤 brief든 승인되고 `Approved:` 줄이 0.52.1의 줄과 바이트가 같다 | 범위 셋이 겹칠 때 첫 맞지 않은 키만 `reason`이다(`kinds`가 `untouched`보다 앞) |
| `review.release053.05` | F2 | `briefs get --json`의 `data.delegation[]`가 범위 안이면 `ready: true`, 범위 밖이면 `ready: false`와 `unmet`에 `reason`을 낸다. `canon status`가 범위 안의 brief에 위임 단계를, 범위 밖에는 사람의 단계를 낸다 | 항목이 둘 이상이어도(한 역할에 하나라 서로 다른 역할의 둘) 각자의 범위로 따로 판정한다 |
| `review.release053.06` | F1 | 범위 키를 고치면 정책 digest가 바뀌어 `canon policy approve`를 다시 돌리기 전까지 `POLICY_UNAPPROVED`이고, 사람이 승인하면 새 범위가 선다 | 범위를 바꾼 정책 아래서 `canon briefs approve`(사람)는 정책 승인을 기록하지 않고 `policyHeld`에 `delegation`을 담는다 |
| `review.release053.07` | F1 | 값이 올바른 `kinds`, `untouched`, `when` 항목이 유효하다 | 모르는 값(`kinds: [bug]`, `untouched: [tax]`), 빈 목록, `when`의 모르는 필드나 문법 오류, `when`이 `cel` 키 없는 매핑이면 경고 `DELEGATION_INVALID`(필드는 항목의 순번)이고 그 항목은 권한이 없다 |
| `authoring.release053.08` | F1 | 프론트매터 `touches: [deletion]`, `touches: []`가 `canon briefs check`를 통과한다 | `touches: [tax]`나 목록이 아닌 값은 프론트매터 blocker이고 `canon briefs approve`가 거절한다. 키가 없는 brief의 digest와 판정은 0.52.1과 같다 |
| `migrate.release053.09` | F3 | 0.52.1의 scaffold 주석을 가진 `canon.yaml`에서 migrate의 미리보기가 두 줄의 줄 번호, 옛 줄, 새 줄을 내고 commit 뒤 세 명령 이름이 모두 있다. `canon init`의 새 `canon.yaml`과 `canon skills-install --harness <name>`이 다시 쓰는 `skills:` 주석(`skills.rs`의 `rewrite_skills_section`, 세 번째 쓰는 곳)에도 같다. 0.48 이하의 옛 줄도 바뀐다. 둘째 실행은 할 일이 없다 | 손으로 고친 줄과 들여쓰기를 바꾼 줄은 바뀌지 않는다. `\r\n` 파일은 줄 끝이 그대로다. 옛 줄이 하나도 `canon init`에 남지 않는다 |
| `evidence.release053.10` | F4 | JUnit fixture의 이중 이스케이프 속성과 `<system-out>`이 한 번만 풀려 `&lt;b&gt;`와 `shots/x&lt;y.png`가 나온다 | 리뷰의 변이(`unescape(..).unwrap_or(v)`)를 넣은 스크래치 복사본에서 이 시험이 실패한다 |
| `authoring.release053.11` | F1 | `canon skills get role-planner`와 `canon skills get role-reviewer`가 `touches` 규칙(planner가 적고 리뷰어가 brief와 대조해 맞지 않으면 blocker로 적는다)을 싣는다. `canon changes create`가 쓰는 brief의 scaffold에 `touches` 키가 없다 | `touches: []`를 기본으로 쓰는 scaffold는 시험이 실패시킨다 |
| `review.release053.12` | F2 | `touches`가 없던 옛 brief에 `touches: []`를 더하면 brief의 digest가 바뀌고 앞서 기록한 계획 리뷰는 `NO_REVIEW`로 읽힌다. 새 digest에 계획 리뷰를 다시 받으면 승인된다(`SCOPE_UNDECLARED`가 옛 brief를 옮기는 길) | `SCOPE_UNDECLARED`로 거절된 뒤 brief를 고치지 않고 다시 부르면 같은 거절이다 |
| `review.release053.13` | F2 | `DELEGATION_REQUIRED`(범위 밖)로 거절된 brief를 사람이 `canon briefs approve --approver <이름> --note <말>`로 승인하면 승인된다. 거절이 아무것도 쓰지 않았으므로 승인 줄은 사람의 줄이다 | 같은 brief에 `--delegated`를 다시 부르면 여전히 범위 밖이다 |

- 모든 표면에 실패 사례가 있고 시나리오마다 evidence와 다른 행위자의 review가 있다. `canon gate check`가 깨끗하다.
- 절차: 이 변경은 feature이고 더하기만이다. `canon briefs check`가 종료 코드 0이다. 독립 플랜 리뷰가 `approve`이고 열린 P0, P1이 없으며 최신 digest에 묶여 있다. ==**승인의 길을 이름 붙인다.**== 이 저장소(canon)의 `.canon/policy.yaml`에는 지금 `delegation:` 항목이 없어서 `canon briefs approve --delegated`는 `NO_GRANT`다. 정책 승인은 사람의 것이다. journey의 2026-12-08 규칙(Buzz 72d1abae, 범위 1bab1669, 비서실이 d94a4807로 전달: "이제부터 삭제, 폐기가 아닌것들 승상기다린다고 기다리지마. 가승인제도가 왜있냐.")에 따라 비서실이 정한 길은 이렇다. 별도의 정책 변경이 `delegation:` 항목(`approver: journey`, `to: orchestrator`, `acts: [brief-approve]`, `requires: clean-plan-review`)을 더하고, 정책 승인은 owner가 journey의 그 말을 `--note`로, `--relayed-via buzz`로 기록한다. 그 뒤에 `canon briefs approve canon-0-53 --as orchestrator --actor <id> --delegated`로 승인한다. 이 brief는 정책 파일을 고치지 않는다. 범위는 삭제·폐기, 사람에게 연락, journey의 손, 돈을 뺀 모두다. 이 brief는 넷 어디에도 해당하지 않는다(`touches`는 0.53에 아직 없으므로 brief에 적지 않는다). 0.53이 나온 뒤 그 항목에 `untouched`를 더하는 정책 변경은 같은 길이다.

### 계획: 건드리는 파일

- 코드: `crates/canon-cli/src/delegation.rs`(항목 키, 읽기, `check`의 순서와 `Unmet` 문구와 hint, `entries`, `steps`, `denied_call`), `brief_approve.rs`(`check_one`이 brief 본문의 사실을 `check`에 넘긴다), `brief_check.rs`(`delegation_view`), `status.rs`(`delegation_steps`), `run/brief.rs`, `cli_error.rs`(`DELEGATION_REQUIRED_REASONS`에 `reason` 넷, `CodeInfo`의 설명과 `fix`), `policy_level.rs`(`DELEGATION_DOC`), `scaffold_comments.rs`, `skills.rs`(`SKILLS_CONFIG_COMMENT`), `crates/canon-ingest/src/brief.rs`(프론트매터 `touches`와 문제), `brief_template.rs`(프론트매터 안내), `evidence_attach.rs`(시험).
- 시험: `crates/canon-cli/tests/delegation.rs`(새 시험, 기존 `reasons` 단언 `["NO_GRANT", ...]`을 10개로), `tests/atip_reasons.rs`(새 `reason`의 `(코드, reason, fix)` 행 넷), `tests/migrate.rs`와 `tests/fixtures/v0_50/canon.yaml.fixture`와 `v0_48`(새 줄), `tests/init.rs`.
- 문서와 생성물: `canon/skills/reference/role-planner.md`, `role-reviewer.md`, `role-orchestrator.md`(`reason` 목록), `canon-storage.md`, `canon-gate.md`의 위임 절, `docs/cli/canon.cli.json`(생성), `README.md`의 위임 절, `CHANGELOG.md`의 `### Added`, `canon.yaml`(이 저장소, 릴리스 뒤 migrate).
- 시험 계획: 시나리오 열세 개를 위 순서로 시험 코드로 만들고 id를 시험 이름에 단다. 시험은 `reason`과 종료 코드와 파일의 바이트를 본다. 변이 확인: (a) 범위 판정을 건너뛰게 하면 01~03이 실패한다, (b) 승인 줄에 범위를 적게 하면 04가 실패한다, (c) F3은 리뷰의 변이다. 무거운 빌드와 시험은 샌드박스 `forca-canon-7a74ba34`에서 돌린다.
- CHANGELOG는 `### Added`(범위 키 셋, `touches`, 새 `reason` 넷, 주석 이름), `### Changed`(`canon init`의 주석), `### Upgrading`(정책에 범위를 쓰려면 `canon policy approve`를 다시, `touches`는 0.53 이상에서만. 0.52.1에서 `kinds`나 `untouched`나 `when`을 이미 적어 둔 승인된 정책은 0.52.1이 모르는 키로 그 항목을 무효로 보았다(`DELEGATION_INVALID`). 0.53은 같은 바이트를 유효한 항목으로 읽고 정책 digest가 그대로여서 승인이 다시 요구되지 않은 채 범위가 켜진다. 그런 저장소는 0.53으로 올리기 전에 항목을 확인한다). `### Breaking`은 없다.

## Questions and assumptions

### journey가 정할 것

- 질문 1: 한 역할에 항목 하나(0.46의 규칙 그대로)이고 범위 키는 AND로 둔다. 기본은 그렇다. 이슈의 "모든 맞는 항목의 범위 밖"은 이 규칙에서 항목 하나의 범위 밖이다. 대안은 한 역할에 범위가 다른 항목 여럿을 허락하고 목록 순서로 첫 맞는 항목이 승인하는 것이다. 그러면 `approver`가 항목마다 달라지고 CEL 범위의 겹침을 canon이 알 수 없다.
- 질문 2: 정책 키 셋의 이름과 모양(`kinds`, `untouched`, `when: {cel: ...}`)과 `reason` 넷의 이름. 기본은 위와 같다. `when`을 `{cel: ...}`로 감싼 것은 `policy.yaml`의 다른 CEL 필드와 같은 모양을 쓰기 위해서다.
- 질문 3: `untouched`가 있는 항목 아래에서 `touches`가 없는 brief를 범위 밖(`SCOPE_UNDECLARED`)으로 볼지. 기본은 그렇다(fail-closed). 승인 판정이 선언의 부재를 "해당 없음"으로 읽으면 선언을 빼먹은 brief가 통과한다. 대안은 없음을 `touches: []`와 같게 읽는 것이다. 옛 brief가 그대로 통과하지만 빼먹음을 잡지 못한다.
- 질문 4: 선언하지 못하는 "버그 수정만"(pelago)을 이번에 다룰지. 기본은 다루지 않는다. 종류는 `feature`, `chore` 둘뿐이고 `Change` 레코드에는 이름과 주제 말고 가를 것이 없다. 대안은 `touches`의 값에 `behaviour`를 더하는 것이나 brief의 종류를 `fix`로 늘리는 것이다. 둘 다 brief 모델을 더 넓힌다.
- 질문 5: `touches`의 값 넷의 정의(삭제·폐기, 연락, 손, 돈)가 journey의 말과 맞는지. 맞지 않으면 구현 전에 고친다. 값 하나를 더하는 것은 더하기이고, 뺀 값은 깨짐이다.
- 가정: `canon-policy`의 CEL 방언은 0.52.1의 것에서 바뀌지 않는다. 구현이 `Program::compile`을 정책을 읽을 때마다 부르므로 항목이 많아지면 비용이 는다(지금 항목은 역할마다 하나).
- 가정(검증하지 못함): 로컬 빌드와 시험은 이 계획에서 돌리지 않았다. 코드의 줄 번호가 아니라 이름으로 찾는다.

## Materials

찾은 것과 출처. 순서는 `forca memory search`, `forca lost-tech search`, journey의 말, NAS, wiki다.

- 메모리: MEM-VIV-2612-0857-3.v2(journey의 2026-12-08 규칙. 삭제·폐기, 사람에게 연락, journey의 손이나 돈은 기다린다. Claim: "이제부터 삭제, 폐기가 아닌것들 승상기다린다고 기다리지마. 가승인제도가 왜있냐." 다른 사람에게 연락하는 것은 "다른얘기야"), MEM-VIV-2612-0851-2(같은 말, "canon brief는 policy.yaml delegation 허가와 독립 리뷰로 진행한다. 승상 손이나 돈이 드는 일만 따로 올린다."), MEM-VIV-2612-0002-3(위임 아래 P0/P1은 고쳐 다시 리뷰받고 통과), MEM-VIV-2612-0008-0(2026-12-01의 잠잘 때 규칙: 삭제, 핵심 구조, 안정 계약 파기만 기다린다. 2026-12-08의 규칙이 이를 대신한다. 새 규칙은 핵심 구조와 계약 파기를 기다림에서 빼고 사람에게 연락, journey의 손, 돈을 더한다. 이 brief의 네 제외는 새 규칙이다. 옛 규칙은 근거로만 남긴다. 옛 규칙에서 잠잘 때,  핵심 구조, 안정 계약 파기만 기다린다), MEM-VIV-2612-0205-7(승인된 brief를 고치지 않는다), MEM-VIV-2612-0211-6(승인 digest는 승인 시점에 canon에서 읽는다), MEM-VIV-2612-0846-2(Materials 규칙), MEM-VIV-2612-0589-5(brief는 출처를 싣는다). 검색어: "canon delegation brief approve", "delegation kinds scope", "DELEGATION_REQUIRED", "canon delegated approval policy", "pelago delegation bug fix chore", "delegation rule except deletion contacting people money", "approval delegation 0.46".
- lost-tech: 검색어 "delegation", "approval delegation", "brief approve", "junit". 해당 없음. `delegation`은 C8(에이전트 하니스의 subagent 위임)과 R12(오케스트레이터는 코드를 쓰지 않는다)를 냈지만 canon의 정책 위임이 아니다. searched: none relevant.
- journey의 말: Buzz 1bab1669와 72d1abae는 이 세션의 채널에 없어서(`BUZZ_NOT_FOUND`) 직접 읽지 못했다. 위 두 메모리의 Claim이 그 말을 옮긴다(relayed). 턴 말뭉치(`nas:forca-storage/projects/bibliotheca/2026-12-05-journey-turns-corpus/turns.jsonl`, 마지막 턴 2026-12-03)에는 이 규칙이 없다. 그 말뭉치의 "위임" 검색은 2026-10-10 연구 브리핑과 2026-11-27 "다 고치고. 위임할테니 수정해"만 냈고 정책 위임과 무관하다. 위임의 시작은 2026-12-01 대화(0.46 brief의 Source: "그니까 위임 기능이 있는거 아닌가..", "나 잘때 바쁠때 위임하는거니까 p0 뜨면 알아서 리뷰반영해서 고쳐서 p0, p1 안뜨게 수정 후 위임통과하면 되잖아").
- NAS: `nas:forca-storage/projects/canon/2026-12-01-0.46-delegation/`(0.46 계획 리뷰 r1, r2와 코드 리뷰의 JSON만 있다. 설계는 brief), `2026-12-08-0.52.1/code-review-round-2.json`(R2-1의 원문. 변이 실험의 목록과 제안 fixture), `2026-12-07-0-52/`(0.52 brief의 시나리오 표와 `plan-review-*.json`). 설계 문서(`projects/canon/owner/`)는 없다.
- git: `git log --grep delegat -i`: `43ecd1603`(0.46 구현), `3b0f628a3`, `46dc701bb`(이후 수정), `974c64f16`(0.46 승인). 0.46 brief는 `.canon/changes/canon-0-46-approval-delegation/brief.md`: 한 역할에 같은 행위의 항목 둘은 무효, 모르는 키는 무효, 승인은 정책 승인 동안만, brief 승인이 위임을 승인하지 못하게 막는다.
- 이웃 저장소가 같은 문제를 푸는 방식(PR과 정책 파일을 읽었다): KantoRegion/agent-memory#130("canon: delegation grant names what it must not approve")과 KantoRegion/agent-catalog#166("delegate brief approval after a clean independent review")은 `delegation:` 항목(`approver: journey`, `to: orchestrator`, `acts: [brief-approve]`, `requires: clean-plan-review`)을 쓰고, 범위는 정책 파일 위의 주석으로 쓴다: "The orchestrator must NOT approve under this grant a brief that deletes or disposes of anything, contacts a person, or needs journey's hands or money ... The independent plan review states yes or no for each of these four, and any yes sends the brief to the human path. canon cannot express this limit yet." 정책 승인은 `--relayed-via chat`과 journey의 말을 `--note`로 기록한다(agent-memory#130은 그 말이 digest를 보지 않은 상시 지시임을 note에 적는다). vivident-b2b/pelago#68은 같은 항목을 쓰고 범위("bug and error fixes and chores that change no behaviour")를 AGENTS.md 36~38행의 문장으로 쓴다("canon cannot scope delegation by change kind yet"). 가져온 것: 이 brief의 `untouched`의 네 값은 두 저장소의 주석의 네 항목과 같고, 계획 리뷰어가 네 항목에 예와 아니오를 적는다는 방식을 `touches` 선언과 리뷰어의 대조로 기계가 읽는 자리로 옮긴다. 가져오지 않은 것: pelago의 "버그 수정만"은 종류로 가를 수 없어서 이번 범위 밖이다(질문 4).
- 이슈: journeyWorker/canon #197(pelago-owner, 단두대 #453 "그럼 canon 이 지원하게해."), #195.
- wiki와 inside: `forca wiki`는 검색 명령이 없다(`home`, `doc`, `recent`, ...). searched: none.
- 코드 조사: brief 모델의 필드는 프론트매터 `kind`와 `waive`, 섹션 `Category`(chore, 닫힌 5개)뿐이다. `Change` 레코드(`canon-model/src/records.rs`)에는 `change_id`, `title`, `summary`, `status`, `subject_ids`가 있고 brief의 종류는 없다.

## Out of scope

- 한 역할에 항목 여럿, 위임하는 행위(`acts`)를 늘리는 일, 정책 승인이나 `divergences accept`의 위임.
- CEL 방언에 문자열 함수를 더하는 일, `Change` 레코드에 brief의 사실을 더하는 일.
- canon이 `touches`의 진실을 검증하는 일(리뷰어의 일이다). `touches`는 계획이 예상한 것만 가린다. 구현 중에 나타난 삭제, 연락, 손, 돈은 승인 뒤의 일이어서 이 게이트가 막지 못한다. 그 때는 구현자가 brief를 고쳐 새 승인을 받는다(승인된 brief를 고치면 승인이 낡는다).
- `Category`를 feature까지 넓히는 일, brief의 종류를 늘리는 일.
- 다른 저장소의 정책을 쓰는 일(effectrum, pelago는 각자 0.53으로 올린 뒤 정책에 쓴다).

Approved: journey 2026-12-09T03:39:48Z — "journey approved in guillotine #553: option 승인" (relayed by orchestrator canon-PER via guillotine) (code tree 0ad214bcf5de4fff3fdbb1b957b34764ced8f78f) (brief sha256:9b7b47b2ff699fd3f15a5bfa54dfff9be5fda3b6119dbbc7b77f55f3acd22efc)
