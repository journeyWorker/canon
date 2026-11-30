---
waive:
  - rule: "prose.length"
    section: "brief"
    reason: "저장소 조사, 정책 항목 표, 기록 종류 근거, 조건 표가 구현자가 지켜야 하는 조건이다"
  - rule: "prose.length"
    section: "intent"
    reason: "0.45.0에서 센 값과 오너의 조건이 이 변경의 근거다"
  - rule: "prose.length"
    section: "outcome"
    reason: "정책 항목의 모양과 위임 승인의 조건이 결과의 본체다"
  - rule: "prose.length"
    section: "detail"
    reason: "여섯 조건의 표, 기록 종류의 근거와 세 곳의 충돌, 승인 줄의 모양을 열거해야 구현자가 다시 조사하지 않는다"
  - rule: "prose.length"
    section: "acceptance"
    reason: "흐름마다 성공과 실패 점검이 있어야 한다"
  - rule: "prose.length"
    section: "questions"
    reason: "리드와 오너가 답할 실제 상충과 가정이 한 곳에 있어야 한다"
  - rule: "prose.code-citation"
    section: "intent"
    reason: "옵션과 파일 이름이 이 변경이 바꾸는 대상의 철자다"
  - rule: "prose.code-citation"
    section: "outcome"
    reason: "정책 키, 명령, 오류 코드는 사용자와 스크립트가 대조하는 철자 자체다"
  - rule: "prose.code-citation"
    section: "flow"
    reason: "명령은 사용자가 치는 철자 자체다"
  - rule: "prose.code-citation"
    section: "detail"
    reason: "옵션, 오류 코드, reason, 필드, 줄 번호는 사용자와 스크립트와 구현자가 대조하는 철자 자체다"
  - rule: "prose.code-citation"
    section: "acceptance"
    reason: "점검은 코드, reason, 필드, 명령의 철자를 그대로 말해야 같은 것을 돌린다"
  - rule: "prose.code-citation"
    section: "questions"
    reason: "질문은 옵션과 코드 이름으로 물어야 리드와 오너가 같은 것을 본다"
  - rule: "prose.key-sentence"
    section: "detail"
    reason: "F1과 F2에 각각 놓치면 안 되는 규칙이 있어 굵은 문장이 여럿이다"
  - rule: "prose.paragraph-length"
    section: "acceptance"
    reason: "한 흐름의 성공과 실패 점검이 한 항목이다"
  - rule: "prose.sentence-length"
    section: "acceptance"
    reason: "점검마다 코드, reason, 필드를 한 문장에 열거해야 한다"
  - rule: "prose.parenthetical"
    section: "detail"
    reason: "괄호는 줄 번호와 코드, 필드의 출처다"
  - rule: "prose.parenthetical"
    section: "questions"
    reason: "괄호는 질문을 받을 사람과 코드의 출처다"
---

# 승인 위임: 정책이 허락한 역할은 독립 계획 리뷰가 깨끗한 brief를 사람 없이 승인한다

Source: 오너 지시(2026-12-01, 대화: "그니까 위임 기능이 있는거 아닌가.. 에이전트들이 자꾸 못찾으면 쓰기 편하게 해주든가", "나 잘때 바쁠때 위임하는거니까 p0 뜨면 알아서 리뷰반영해사 고쳐서 p0, p1 안뜨게 수정 후 위임통과하면 되잖아"), canon 0.45.0(`996293df4`), `crates/canon-cli/src/relay.rs:25-30,65-87,183-220`(대리 기록), `brief_approve.rs:59-91,293-302,333-347,431-436,460-479`, `cli/brief.rs:50-76`, `run/brief.rs:14-28`, `schema.rs:35,97,106,165`, `cli_error.rs:339-343,400`, `crates/canon-model/src/records.rs:799-853,921-948,1708-1728,1924-1929`, `crates/canon-store/src/archive.rs:140-149,745-761`, `crates/canon-gate/src/review_gate.rs:44-70,538-544,593-600,766-775`, `derived.rs:165-168`, `policy.rs:77-92`, `crates/canon-cli/src/code_scopes.rs:18-24,46,123-159`, `policy_approval.rs:40-51,75-94`, `brief.rs:118-121,151-190,369-379`, `brief_check.rs:2035-2042`, `status.rs:1332-1380`, `guide.rs:93,104`, `policy_level.rs:91-119`, `canon/skills/SKILL.src.md:22-60`, `canon/skills/reference/role-orchestrator.md:5-11,513-550,598`, `canon schema --json`와 `canon brief approve --help`를 0.45.0 바이너리로 돌려 확인한 값(cargo 실행 없음)

## Intent

오너는 자고 있거나 바쁠 때 brief 승인을 에이전트에게 맡긴다. canon에는 사람의 답을 대신 기록하는 relay만 있다. 0.32의 `canon-0-32-relay-approval`이 만들었고, 에이전트는 이 길도 찾지 못한다.

- relay 호출 하나에 `--approver --note --relayed-via --actor --digest` 다섯이 필요하다. 이름과 답은 사람이 그 자리에서 말해야 채울 수 있으므로, 오너가 자는 동안에는 이 길을 쓸 수 없다.
- `canon schema --json` 전체에 "delegation"이 한 번도 나오지 않고 `canon brief approve --help`에도 없다(0.45.0에서 센 값 0). `brief approve`의 역할 칸이 비어 있어(`schema.rs:97,106`) `canon schema --as orchestrator`에 이 명령이 없고, 네 역할 가이드의 명령 목록에도 없다. 에이전트가 사용법을 찾는 곳에는 이 명령이 없다.
- 계획 리뷰는 canon 밖에서 이루어진다. 0.46 `storage-local-mode`의 승인 줄은 "independent plan review r2"를 note 글자로 적었을 뿐이다. canon은 그 리뷰가 있었는지, brief의 어느 판을 봤는지, P0·P1이 남았는지 읽지 못한다.

오너가 정한 조건은 이렇다. 위임은 오너가 미리 적어 둔다. 독립 계획 리뷰에서 P0나 P1이 나오면 에이전트가 스스로 brief를 고치고 다시 리뷰받는다. 가장 최근 리뷰에 P0·P1이 없으면 오너 없이 위임 승인이 통과한다. 사람의 답을 옮기는 relay와 정책에 적어 둔 지속 위임은 다른 행위이므로 relay는 그대로 둔다.

이 변경은 네 가지를 더한다. 정책의 `delegation:` 항목, 계획 리뷰 기록(`canon review brief`), `canon brief approve --delegated`, 에이전트가 이 길을 찾게 하는 안내다.

## Desired outcome

- ==**위임은 `.canon/policy.yaml`에 적고, 정책이 승인된 동안에만 효력이 있다.**==

  ```yaml
  delegation:
    - approver: Journey Hwang     # 위임하는 사람
      to: orchestrator            # canon 역할 하나
      acts: [brief-approve]       # 이 릴리스의 유일한 값
      requires: clean-plan-review # 이 릴리스의 유일한 값
  ```

- 계획 리뷰는 canon 기록이다. `canon review brief`가 brief의 그 순간의 digest를 묶어 기록하고, 리뷰의 발견은 기존 `canon finding add --review`로 남긴다. P0·P1은 `blocker`, P2는 `should-fix`, P3는 `note`다.
- 위임 승인은 호출 하나다. `canon brief approve <change> --as orchestrator --actor <id> --delegated`. 이름, 답, relay 도구, 보여 준 digest는 없다.
- canon이 조건을 확인한다. 항목이 있고 정책이 승인되어 있어야 한다. 현재 brief 판에 대한 가장 최근 계획 리뷰가 `approve`이고 그 리뷰어가 승인하는 actor와 달라야 한다. 그 리뷰의 `blocker` finding이 열려 있지 않아야 한다. 어긋나면 새 코드 `DELEGATION_UNMET`와 어긋난 조건의 `reason`으로 거절하고 아무것도 쓰지 않는다.
- 통과하면 `Approved:` 줄에 위임 표지가 digest 앞에 남아, 사람의 승인과 relay 승인과 구분된다.
- 에이전트가 이 길을 찾는다. `canon schema`와 `--help`, `canon status`와 `brief show`의 다음 단계, `ACTOR_DENIED`의 안내, 역할 가이드가 위임을 말한다.
- relay와 `canon policy approve`는 그대로다. 정책 승인은 위임할 수 없다.
- 호출이 이미 통과하던 것은 그대로 통과한다. 더해지는 것은 명령 하나, 옵션 하나, 정책 키 하나, 레코드의 선택 필드 하나, 오류 코드 하나, 경고 코드 하나다.

## User flow

1. F1 오너가 위임 항목을 정책에 적고 보고 승인한다 → `canon policy approve`로 정책을 승인한다 → 항목이 효력을 얻는다. 정책을 고치면 승인이 풀리고 위임이 멈춘다.
2. F2 planner가 `brief check`를 통과한 brief를 낸다 → 독립 리뷰어가 `canon review brief`로 계획 리뷰를 기록하고 발견을 `finding add`로 남긴다 → 리뷰가 brief의 그 판에 묶여 남는다.
3. F3 리뷰가 `revise`이다 → planner가 brief를 고치고 finding을 닫고 리뷰어가 다음 회차를 기록한다 → `blocker` 없는 `approve`가 나올 때까지 반복한다.
4. F4 ==**orchestrator가 `canon brief approve --delegated`를 부른다 → canon이 조건을 확인한다 → `Approved:` 줄에 위임 표지가 남고 brief가 승인된다.**==
5. F5 조건이 어긋난 채로 위임 승인을 부른다 → `DELEGATION_UNMET`와 `reason`을 본다 → 아무것도 쓰이지 않고 어긋난 조건을 고친다.
6. F6 위임을 모르는 에이전트가 사용법을 찾는다 → `canon schema`, `--help`, `status`, `brief show`, 거절의 안내에서 위임 명령을 만난다 → 사람을 기다리지 않고 순서를 따른다.
7. F7 사람이 나중에 읽는다 → `status`, `brief show`, 대시보드에서 위임 승인이 relay 승인과 따로 보인다 → 누가 어떤 리뷰를 근거로 승인했는지 안다.

## Step detail

### F1 위임은 정책에 적고 정책 승인이 켠다

- 위치와 모양은 `.canon/policy.yaml`의 최상위 키 `delegation:`(목록)이다. 항목의 키 넷은 모두 필수이고 모르는 키는 거절한다.

  | 키 | 값 |
  | --- | --- |
  | `approver` | 위임하는 사람의 이름(한 줄). 위임 승인 줄의 `<who>` 자리에 적힌다 |
  | `to` | canon 역할 하나(`planner`, `implementer`, `reviewer`, `orchestrator`) |
  | `acts` | 위임하는 행위의 목록. 이 릴리스는 `brief-approve` 하나 |
  | `requires` | 조건 하나. 이 릴리스는 `clean-plan-review` 하나. 키가 없으면 무조건 위임이 되므로 항목이 유효하지 않다 |

- 키는 canon-cli가 읽는다. `code_scopes`와 같은 자리다. `policy.rs:77-92`의 `KNOWN_TOP_LEVEL_KEYS`에 `delegation`을 더하고 읽는 모듈을 새로 둔다. 목록은 정렬되어 있다.
- ==**효력은 정책이 승인된 동안만이다.**== `approval_state`가 `Approved`일 때만 항목이 선다. 이 상태는 `policy_approval.rs:75-94`가 읽는다. `policy.yaml`을 고치면 상태가 `Changed`이고 항목은 아무 권한도 주지 않는다. `code_scopes`가 쓰는 규칙이다(`code_scopes.rs:18-24,46`).
- 정책 승인은 위임하지 못한다. `acts`에 `brief-approve` 밖의 값이 있으면 모르는 값이다. `canon policy approve`는 지금처럼 사람의 것이고 relay로만 에이전트가 대신 기록한다.
- 유효하지 않은 항목은 권한을 주지 않는다. 키가 빠짐, 모르는 키나 값, `to`가 canon 역할이 아님, `approver`가 비었거나 여러 줄, `to`와 행위가 같은 항목이 둘이면 그 항목들이 그렇다. `canon status`와 `canon init --check`에 경고 `DELEGATION_INVALID`가 나오고 필드는 항목의 순번이다. `delegation` 자체가 목록이 아니어도 같다.
- ==**brief 승인이 위임을 승인하지 못하게 막는다.**== `brief approve`는 같은 호출에서 정책 승인도 기록한다(`brief_approve.rs:297-299,431-436`). 0.38은 `code_scopes`가 바뀐 정책을 이 길로 승인하지 못하게 했다(`code_scopes.rs:123-159`). 같은 막음을 `delegation`에 건다.
  - `policy.yaml`이 비어 있지 않거나 유효하지 않은 `delegation:`을 선언한다고 하자. 정책이 `Unapproved`이거나, `Changed`이면서 마지막으로 승인된 정책의 `delegation`과 다르면, 사람의 승인이든 relay든 `brief approve`는 정책 승인을 기록하지 않는다. `policyHeld`에 `delegation`을 담고 `.canon/policy.approval.json`을 쓰지 않는다.
  - 사람이 항목을 읽고 `canon policy approve`를 따로 돌려야 효력이 생긴다.
  - 막지 않으면 에이전트가 정책에 자기 항목을 적고 사람이 brief 하나를 승인하는 순간 위임까지 함께 승인된다.
- `canon init`은 항목을 쓰지 않는다. 시작 정책의 세 수준 모두 끝에 `delegation:` 주석 예시를 붙인다(`policy_level.rs:91-119`). 수준을 읽는 `detect`는 섹션만 보므로 주석은 영향이 없다[INFERENCE: 코드를 읽었고 실행하지 않았다].

### F2 계획 리뷰는 canon 기록이다

- 명령은 `canon review brief <CHANGE_ID> --actor <id> --round <N> --verdict approve|revise --digest <change>=sha256:<hex>`다. 나머지 옵션은 `review change`의 공통 옵션에서 가져온다: `--project`, `--session`, `--reviewer-provider`, `--reviewer-model`, `--reviewer-harness`, `--repo`, `--json`, `--input`(`cli/review.rs:39-85`). 증거 파일(`--artifact`), 출처(`--upstream-ref`, `--original-spec-ref`), `--rev`, `--review-outcome`은 받지 않는다. 역할 칸은 `review change`처럼 reviewer다(`schema.rs:165`).
- ==**`--digest`는 필수이고 리뷰어가 읽은 brief의 digest다.**== `canon brief show <id> --body --json`이 `digest`로 보이는 값이다(`brief_approve.rs:89-91`). 리뷰가 묶는 값은 이 digest이므로 리뷰어가 읽지 않은 판은 묶이지 않는다.
  - 지금 brief의 digest와 다르면 relayed `brief approve`의 digest 불일치와 같은 거절(`RELAY_DIGEST_STALE`, 종료 2)이고 아무것도 쓰지 않는다. 이 코드의 뜻은 계획 리뷰까지 넓힌다.
  - 빠졌거나 `<change>=sha256:<hex>` 모양이 아니면 `USAGE`다(`brief_approve.rs:460-494`의 규칙과 같다).
  - brief가 없으면 `BRIEF_NOT_FOUND`, 닫힌 change면 `CHANGE_CONFLICT`(reason `CLOSED`)다. 둘 다 `brief approve`가 이미 내는 거절이다.
- ==**기록 종류는 기존 `Review`를 확장한다. 새 종류를 만들지 않는다.**== 근거는 셋이다.
  - change 수준 리뷰가 이미 있다. `change_id`를 가진 `Review`(`records.rs:811`, `for_change` 921-948)이고 finding은 `review_id`로 리뷰에 이어진다(`records.rs:852,1924-1929`, `cli/finding.rs:53`). `finding add --review`는 ledger와 archive의 리뷰를 찾는다.
  - 새 종류는 `RecordKind`의 닫힌 집합을 늘린다. `canon-model`의 `state-model` 지침은 기존 종류의 확장을 먼저 고르게 한다.
  - `Review`는 있는 그대로는 못 쓴다. 지금 change 수준 `Review`는 chore의 서명이다.
- 그대로 쓰면 세 곳에서 계획 리뷰가 chore 서명과 섞인다.
  - `change_review_gap`은 change의 모든 `Review`를 읽어 chore 서명으로 센다(`review_gate.rs:766-775`). 계획 리뷰가 chore를 서명한 것으로 읽힌다.
  - 게이트의 최신 접기(`derived.rs:165-168`)와 ledger의 보관(`archive.rs:140-149`, 시험 745-761)은 `(프로젝트, change, 리뷰어)`당 하나만 남긴다. 같은 리뷰어의 계획 리뷰와 chore 서명이 서로를 밀어낸다.
  - 반복 판정의 키(`review.rs:370`)는 같은 리뷰어의 두 리뷰를 같은 것으로 볼 수 있다.
- 그래서 선택 필드 `plan`을 하나 더한다: `{ round, verdict(approve|revise), digest(sha256:<hex>) }`. `plan`이 있는 `Review`는 계획 리뷰이고 `pins`가 없다. 계획 리뷰는 brief만 보므로 `code_tree`와 `worktree_dirty`도 비워 둔다. `outcome`은 기본값 `signed`이며, chore 서명이 아니다.
  - 필드는 `skip_serializing_if`로 비어 있으면 쓰지 않아 옛 기록이 같은 바이트로 다시 직렬화된다(`records.rs:783-785`의 0.15 방식). `Review`의 `at`은 기록 시각이라 `schema`를 올리지 않는다[INFERENCE: `state-model` 지침의 byte-stable 규칙은 plan에서 파생되는 `Task`, `Change`의 것으로 읽었다].
  - `canon-model`의 `schemas/*.schema.json`과 `fixtures/well-formed/review.json`은 `cargo xtask write`로 다시 만들고 값이 든 예를 하나 더한다.
  - 읽는 곳이 `plan`을 구분한다. `change_review_gap`은 `plan`이 있는 리뷰를 건너뛰고, 접기·보관·반복 판정의 키는 `plan` 여부를 더한다. 조사 시점에 `change_id`를 읽는 곳은 `review_gate.rs:767`, `derived.rs:167`, `archive.rs:144`, `review.rs:370`, `migrate_briefs.rs:544,611`, `change_state.rs:718`이다. 구현자가 다시 찾아 곳마다 계획 리뷰가 답을 바꾸지 못한다는 시험을 둔다.
- `provenance_ref`는 필수 필드이고 리뷰어가 대는 값을 지어내지 않는다는 규칙이 있다(`review.rs:12-21`). 계획 리뷰는 옵션을 받지 않고 리뷰 대상인 brief의 저장소 상대 경로(`.canon/changes/<id>/brief.md`)를 `original_spec_ref`로 적는다. 이 값은 리뷰 대상의 경로이므로 규칙을 지킨다. `pin`은 `review change`처럼 HEAD의 커밋이다. 커밋이 없는 저장소는 `COMMIT_REQUIRED`다[INFERENCE: `review change`가 같은 거절을 내는 것으로 읽었다].
- finding은 기존 명령 그대로다: `canon finding add --change <id> --review <review-id> --round <N> --seq <k> --severity blocker|should-fix|note`. `review-id`는 `review brief`의 출력이 준다. 새 blocker와 should-fix는 `--introduced-rev`나 `--introduced-unknown`이 필요하다(`cli/finding.rs:50-52`). 심각도는 리뷰어의 우선순위에서 온다.

  | 리뷰의 우선순위 | `--severity` |
  | --- | --- |
  | P0, P1 | `blocker` |
  | P2 | `should-fix` |
  | P3 | `note` |

- `review brief --json`의 `data`는 `review change`의 보고(`ReviewReport`)에 `round`, `verdict`, `digest`를 더한다.

### F3 `revise`면 에이전트가 고치고 다시 리뷰받는다

- 이 순환은 에이전트의 일이다. canon은 기록하고 확인한다. 가이드가 순서를 적는다.
  1. 독립 리뷰어가 `review brief --round 1 --verdict revise`를 기록하고, 발견마다 `finding add --review <id> --severity ...`를 남긴다.
  2. planner가 brief를 고쳐 `brief check`를 통과시키고, 고친 finding은 `canon finding close <change> --round 1 --seq <k> --disposition fixed`로, 받아들이지 않을 finding은 `--disposition rejected --reason "<이유>"`로 닫는다.
  3. 새 독립 세션의 리뷰어가 `review brief --round 2`를 기록한다. brief가 바뀌어 digest가 새 값이므로 1회차 리뷰는 더 세지 않는다.
  4. `blocker`가 없는 `approve`가 나올 때까지 3과 2를 반복한다.
- canon은 회차 상한을 두지 않고 회차를 세지 않는다. 팀의 리뷰 규칙은 한 단계에 3회차까지이므로 가이드는 3회차에도 P0·P1이 남으면 멈추고 오너에게 보고하라고 적는다.
- 리뷰어는 독립이어야 한다. 별도 프로세스와 세션이고 `--session`을 적는다. canon이 확인하는 것은 리뷰어의 actor id가 승인하는 actor와 다르다는 것뿐이다. `--actor`는 스스로 선언하는 값이고 승인 호출은 세션을 받지 않으므로 세션은 비교하지 않는다. relay도 사람이 답했는지 확인하지 못하는 같은 한계에 있다(`relay.rs:7-11`).
- `fixed`로 닫은 blocker는 게이트가 구현의 증거로 재검증을 요구한다(`review_gate.rs:56-70,593-600`). 계획 단계의 finding은 구현 증거보다 먼저 닫히므로 이 변경은 그 규칙을 바꾸지 않는다.
  - [INFERENCE] 규칙이 gate 범위의 주제에만 걸린다는 `review_gate.rs:50-54`의 문장으로 읽었다. 구현자가 확인한다.

### F4 위임 승인은 조건을 확인하고 표지를 남긴다

- 명령은 `canon brief approve <CHANGE_ID>... --as <role> --actor <id> --delegated`이다.
  - `--approver`, `--note`, `--relayed-via`, `--digest`와 함께 주면 `USAGE`다. `--approver`와 `--note`는 `--delegated`일 때만 없어도 된다.
  - 역할 선언(`--as`나 `CANON_ROLE`)이 없어도 `USAGE`다(`relay.rs:145-158`과 같은 이유).
  - `--actor`는 relay처럼 `CANON_ACTOR`로 대신한다(`relay.rs:25-30`).
- 조건은 평가 함수 하나가 읽는다. 승인 명령과 `brief show`, `status`가 같은 함수를 불러 서로 다른 답을 하지 못한다(`review_gate.rs`의 `FixedBlocker::unmet`가 쓰는 방식). 아래 순서로 확인하고 처음 어긋난 것으로 거절한다.

  | `reason` | 어긋난 조건 | `error.field` |
  | --- | --- | --- |
  | `NO_GRANT` | 선언한 역할에 `brief-approve`를 주는 유효한 항목이 없다 | `--as` |
  | `POLICY_UNAPPROVED` | 정책이 승인되지 않았거나 승인 뒤 바뀌었다 | `delegation` |
  | `NO_REVIEW` | 현재 digest에 묶인 계획 리뷰가 없다. brief를 고쳤으면 옛 리뷰는 세지 않는다 | `review` |
  | `REVIEW_REVISE` | 현재 digest의 가장 최근 계획 리뷰(회차, 같으면 기록 시각 순)가 `revise`다 | `review` |
  | `SAME_ACTOR` | 그 리뷰의 리뷰어(`reviewer`와 envelope의 actor)가 승인하는 `--actor`와 같다 | `--actor` |
  | `OPEN_BLOCKER` | 그 리뷰의 finding 가운데 가장 최근 판이 `blocker`이고 `fixed`도 `rejected`도 아닌 것이 있다. `deferred`는 문제가 남았으므로 열린 것으로 센다. 이전 회차 리뷰의 finding은 이 조건이 보지 않는다. 범위 안의 주제에서는 게이트의 `open-blocker`가 계속 본다 | `finding` |

  `OPEN_BLOCKER`는 열린 finding마다 `error.details[]` 한 항목을 내고 그 `field`는 `<change>#<round>.<seq>`다(게이트가 쓰는 표기와 같다, `review_gate.rs:550`).
- 이미 있는 거절이 앞선다. brief 검사의 blocker(`BRIEF_INVALID`), `BRIEF_NOT_FOUND`, `CHANGE_CONFLICT`는 위임 조건보다 먼저 거절한다(`brief_approve.rs:213-217`). id가 여럿이면 id마다 따로 평가하고 하나라도 어긋나면 모두 쓰지 않는다. 첫 거절의 코드와 `details`는 지금의 `refused_many`가 낸다(`brief_approve.rs:333-347`).
- 통과하면 `Approved:` 줄을 쓴다.

  `Approved: <approver> <when> — "<canon이 쓴 말>" (delegated to <role> <actor> under policy sha256:<정책 digest> after review <review-id>) (code tree <id>) (brief sha256:<digest>)`

  - `<approver>`는 항목의 `approver`다. 표지는 relay 표지(`relay.rs:65-68`)와 같은 자리, 곧 code tree 표지와 digest 앞이고 digest의 바깥이다(`brief.rs:151-190`). 그래서 같은 brief의 digest는 위임으로 승인해도 달라지지 않는다.
  - `<role>`과 `<actor>`는 한 단어여야 한다(`relay::is_token`, `relay.rs:61-63`). 아니면 `USAGE`다.
  - `<canon이 쓴 말>`은 canon이 정한다(리뷰와 회차). 사람의 말이 아니다.
  - 표지를 읽는 함수는 relay 표지를 읽는 `parse_marker`(`relay.rs:72-87`)와 쌍이고, 두 표지는 한 줄에 함께 있지 않다.
- 위임 승인은 정책 승인을 기록하지 않는다. `brief approve`가 같은 호출에서 정책 승인을 쓰는 단계(`brief_approve.rs:297-299`)를 위임 경로는 건너뛴다. 정책이 이미 승인된 상태여야 위임이 서기 때문이다.
- 같은 리뷰와 같은 코드 트리로 다시 부르면 아무것도 쓰지 않고 `unchanged`다(`already_approved_so`의 규칙).
- `--json`의 `data`에는 `relay` 옆에 `delegation: { approver, role, actor, policyDigest, reviewId }`가 생긴다. 승인 뒤 brief를 고치면 지금처럼 `BRIEF_APPROVAL_STALE`이고, 새 판에 새 리뷰가 있어야 다시 위임 승인된다.

### F5 거절은 이유를 기계가 읽는 값으로 낸다

- 새 오류 코드 `DELEGATION_UNMET`는 종료 코드 2, `retryable` false다. `BRIEF_APPROVAL_REQUIRED`와 `RELAY_DIGEST_STALE`처럼 조건이 맞지 않아 아무것도 쓰지 않은 거절이다(`cli_error.rs:422,557`). `reason`은 F4의 여섯 값이고 등록 모양은 `BRIEF_INVALID_REASONS`와 같다(`cli_error.rs:339-343`). `canon schema --errors --json`, `brief approve`의 오류 목록(`schema_codes.rs`)에 실린다.
- 새 경고 코드 `DELEGATION_INVALID`(F1)가 `canon schema --warnings --json`에 실린다.
- 거절은 파일을 바꾸지 않는다. brief 파일, 정책 승인 파일, ledger의 해시가 호출 전후로 같다.

### F6 에이전트가 이 길을 찾는다

- `canon brief approve --help`와 `canon schema brief approve --json`의 `--delegated` 설명에 "delegation"이 들어 있다. 에이전트가 찾는 이 낱말이 0.45.0에서는 0번 나온다.
- `brief approve`의 역할 칸을 `[planner, orchestrator]`로 바꾼다(`schema.rs:106`). 두 역할의 가이드가 이미 이 명령을 부르라고 적는데 칸이 비어 있다(`role-orchestrator.md:5-11,527`). `review brief`의 칸은 `[reviewer]`다. `canon schema --as orchestrator`와 `--as reviewer`가 두 명령을 담고 역할 가이드의 생성 구역이 다시 만들어진다(`just docs`).
- `canon status`와 `brief show`의 다음 단계가 위임을 안다. 선언된 역할에 유효한 항목이 있고 정책이 승인되어 있으면, 승인을 기다리는 brief마다 상태에 맞는 단계를 낸다. 사람의 단계(`status.rs:1371`, `brief.rs:369-379`)는 그대로 뒤에 남는다. 사람이 대신 답해도 되기 때문이다.
  - 현재 digest에 계획 리뷰가 없다: reviewer의 `canon review brief <change> ...`.
  - 가장 최근 리뷰가 `revise`이거나 열린 blocker가 있다: planner의 수정 단계.
  - 조건이 모두 맞다: 항목의 `to` 역할의 `canon brief approve <change> --as <role> --actor <id> --delegated`.
  - `brief show --json`의 `data.delegation[]`은 항목마다 `{ to, ready, unmet(reason 또는 null), reviewId }`를 낸다.
- 에이전트 역할이 항목 없이 `brief approve`를 부르면 지금처럼 `ACTOR_DENIED`이다. 선언한 역할에 유효한 항목이 있고 정책이 승인되어 있으면 안내가 `--delegated` 호출을 relay보다 먼저 이름 붙인다(`relay.rs:187-205`, `run/brief.rs:14-28`). 거절 코드와 종료 값은 바뀌지 않는다.
- 가이드(`canon skills show`)에 위임 절을 더한다. `canon/skills/SKILL.src.md:22-60`의 작업 순서 1번 아래에 짧게, `role-orchestrator.md:513-550`과 `role-planner.md:281-305`, 새 `review brief` 절을 `role-reviewer.md`와 `canon-review.md`에, `delegation:` 키를 `canon-policy.md`에 쓴다. 절은 순환(F3)과 P0~P3 표(F2)와 3회차 규칙을 담는다. 스텁(`guide.rs:93,104`)에 한 줄을 더한다. `role-orchestrator.md:598`의 "사람이 바쁘다고 했으니 승인한다"는 줄은 항목이 있으면 위임 호출을 가리키도록 고친다.

### F7 사람이 나중에 읽는다

- `canon status`, `canon brief show`, 대시보드의 briefs 페이지가 위임 승인을 relay 승인과 따로 표시한다(`dashboard_briefs.rs:132`가 relay를 표시하는 자리). 항목은 위임한 사람, 받은 역할과 actor, 리뷰 id다. `brief show --json`의 `approval`은 `delegation` 객체를 낸다.
- 계획 리뷰와 finding은 기존 읽기로 본다. `canon query --kind review --change <id>`가 `plan` 필드를 가진 리뷰를 내고 `canon finding list <change>`가 발견을 낸다.
- 위임을 거두려면 정책에서 항목을 지우고 `canon policy approve`를 한다. 이미 쓴 `Approved:` 줄은 그대로이고, 그 뒤의 위임 승인은 `NO_GRANT`나 `POLICY_UNAPPROVED`로 거절된다.

## Acceptance

시험은 기계 계약만 단언한다. 오류 `code`, `reason`, `field`, 종료 값, id, 개수, 해시, 옵션과 필드의 존재를 보고, 메시지·hint·note의 문구는 단언하지 않는다. "delegation"이라는 낱말이 있는지(F6)는 오너가 요구한 찾을 수 있음의 점검이라 한 낱말만 본다.

- F1 정책에 유효한 항목과 승인이 있으면 `brief approve --delegated`가 조건 확인까지 간다. `policy.yaml`을 고치면 `POLICY_UNAPPROVED`로 거절하고 승인 파일의 바이트가 그대로다. 다음 어긋남은 각각 경고 `DELEGATION_INVALID`(필드는 항목 순번)이고 그 항목은 `NO_GRANT`다: 키 빠짐, 모르는 키, `acts: [policy-approve]`, `to: boss`, 빈 `approver`, `requires` 없음, 같은 `to`와 행위의 항목 둘. 승인 기록이 없는 정책과 승인 뒤 `delegation`이 바뀐 정책이 비어 있지 않거나 유효하지 않은 `delegation`을 가지면, 사람의 `brief approve`와 relay `brief approve`는 `policyHeld`에 `delegation`을 담고 `.canon/policy.approval.json`이 그대로다. `canon policy approve` 뒤에는 항목이 선다. `canon init`의 정책은 `delegation` 키 없이 파싱되고 `canon init --check`가 경고 없이 통과한다.
- F2 `review brief`는 `data`에 `reviewId`, `round`, `verdict`, `digest`를 내고 그 `digest`가 같은 순간의 `brief show --body --json`의 `digest`와 같다. 기록은 `kind: review`이고 `plan`이 있으며 `canon query --kind review --change <id> --json`에 나온다. 같은 인수의 반복은 `unchanged`다. 없는 change는 `BRIEF_NOT_FOUND`, 닫힌 change는 `CHANGE_CONFLICT`/`CLOSED`다. ==**계획 리뷰는 chore의 서명을 대신하지 못한다.**== chore에 계획 리뷰만 있으면 `change_review_gap`이 여전히 공백을 낸다. 같은 리뷰어의 계획 리뷰가 나중에 쓰여도 chore 서명은 `.canon/archive`로 밀려나지 않고, 그 반대도 같다. `plan`이 없는 옛 `Review` 기록은 같은 바이트로 읽고 쓴다. `finding add --review <계획 리뷰 id>`가 통과한다.
- F2, `--digest`: 지금 brief와 다른 digest를 준 `review brief`는 `RELAY_DIGEST_STALE`, 종료 2이고 ledger의 디렉터리 해시가 그대로다. `--digest`가 없거나 모양이 틀리면 `USAGE`다. 맞는 digest를 주면 기록의 `plan.digest`가 그 값이다.
- F3 `revise` 리뷰 뒤 brief를 고치면(digest가 바뀌면) 1회차 리뷰는 `NO_REVIEW`로 읽힌다. 2회차 `approve`가 있고 1회차 finding이 `fixed`로 닫히면 조건이 맞는다. 같은 회차를 두 리뷰어가 다른 digest에 기록해도 현재 digest의 것만 센다.
- F4 성공: 조건이 모두 맞는 brief 둘에 `--delegated`를 한 호출로 주면 종료 0이고 두 `Approved:` 줄에 위임 표지가 digest 앞에 있고 `brief show`의 `state`가 `approved`다. `data.delegation`의 `reviewId`가 그 리뷰의 id다. 같은 인수의 반복은 `unchanged`이고 파일이 그대로다. 정책 승인 파일은 호출 전후로 같다. 표지가 없는 `Approved:` 줄과 relay 표지의 줄은 지금처럼 읽힌다. `--approver`, `--note`, `--relayed-via`, `--digest` 중 하나와 `--delegated`를 같이 주면 `USAGE`, 역할 없이 주면 `USAGE`이고 아무것도 쓰이지 않는다. 승인 뒤 brief를 한 글자 고치면 `BRIEF_APPROVAL_STALE`이다.
- F5 `DELEGATION_UNMET`가 여섯 `reason`마다 한 저장소로 종료 2이고 `error.reason`이 그 값이다: `NO_GRANT`(`--as planner`인데 항목이 orchestrator), `POLICY_UNAPPROVED`, `NO_REVIEW`(리뷰 없음, 그리고 brief를 고친 뒤), `REVIEW_REVISE`, `SAME_ACTOR`(`--actor`가 리뷰의 `--actor`와 같음), `OPEN_BLOCKER`(`approve` 리뷰에 열린 blocker 둘이면 `error.details[]`가 둘이고 `field`가 `<change>#<round>.<seq>`). 거절마다 brief 파일, 정책 승인 파일, ledger의 디렉터리 해시가 그대로다. 둘 중 하나만 어긋난 id 둘의 호출은 둘 다 쓰지 않는다. brief 검사 blocker가 있는 brief는 위임 조건 전에 `BRIEF_INVALID`다. `canon schema --errors --json`에 `DELEGATION_UNMET`가 있고 그 `reasons`가 여섯 값이다.
- F6 `canon schema brief approve --json`에 `--delegated` 옵션이 있고 그 설명에 낱말 "delegation"이 있다. `canon schema --json` 전체에서 이 낱말이 한 번 이상 나온다(지금 0). `canon schema --as orchestrator --json`이 `brief approve`를 담고 `canon schema --as reviewer --json`이 `review brief`를 담는다. 위임 항목이 있는 저장소에서 `canon status --as orchestrator --json`의 `next[]`는 조건이 맞을 때 `role`이 `orchestrator`이고 `command`에 `--delegated`가 든 단계를 내고, 리뷰가 없을 때 reviewer의 `review brief` 단계를 낸다. 항목이 없는 저장소의 `next[]`는 바뀌지 않는다. 항목이 있는 저장소에서 `--as orchestrator`로 `--delegated` 없이 `brief approve`를 부르면 `ACTOR_DENIED`이고 `command`나 `hint`에 `--delegated`가 든다. 항목이 없으면 그 토큰이 없다. `canon skills show canon --full`에 `--delegated`와 `review brief`가 있다. 역할 가이드의 생성 구역이 `just docs` 뒤 변하지 않는다.
- F7 위임 승인 뒤 `status --json`의 승인 항목과 `brief show --json`의 `approval`이 `delegation` 객체를 내고 relay 객체는 비어 있다. 대시보드의 briefs 페이지가 위임 승인을 relay 승인과 다른 구역에 둔다. 항목을 지우고 `policy approve`를 한 뒤 새 brief의 위임 승인은 `NO_GRANT`이고 기존 `Approved:` 줄은 그대로 읽힌다.
- 호환: 변경 전에 통과하던 호출의 종료 값, 오류 코드, `data`는 같다. `canon schema --json`의 `contractVersion`은 올리지 않는다(ATIP 규격의 판을 따른다). 더해지는 것은 `review brief`, `--delegated`, `delegation:`, `Review.plan`, `DELEGATION_UNMET`, `DELEGATION_INVALID`, `brief approve --json`의 `delegation`, `brief show --json`의 `delegation[]`이다. `--approver`와 `--note`는 `--delegated`가 아닐 때 여전히 필수다.
- 점검: `just lint`, 워크스페이스 시험, `just test-callers`, `just docs`, `just rule-calls`(인수 규칙 행: `--delegated`가 `--approver`, `--note`, `--relayed-via`, `--digest`와 함께 못 오고 `--actor`를 요구함), `just conformance`, `cargo xtask check-generated`, `canon gate check`가 통과한다. 이 계획은 cargo를 돌리지 않았다.
- 문서: CHANGELOG의 Unreleased에 새 기능 한 구역(위임 항목, `review brief`, `--delegated`, 두 코드, 사람이 바꿔야 할 것 없음, 항목 없이는 동작이 같음)을 싣는다. `canon-policy`, `canon-review` 가이드, 역할 가이드, `README.md`가 위임을 말한다.

## Questions and assumptions

- 결정(오너): 2026-12-01 대화에서 정했다. 위임은 오너가 자거나 바쁠 때를 위한 것이다. 독립 계획 리뷰에서 P0·P1이 나오면 에이전트가 고치고 다시 리뷰받아 P0·P1이 없어진 뒤 위임으로 통과한다. 그 사이에 오너의 단계는 없다.
- 설계 결정(리드, 2026-12-01): 위임은 `.canon/policy.yaml`의 `delegation:`이고 정책이 승인된 동안만 선다. 계획 리뷰는 canon 기록이고 `canon review brief`로 남긴다. 위임 승인은 `canon brief approve --delegated`이다. 조건 어긋남은 코드 하나와 `reason`이다. relay는 그대로이고, 시작 정책에는 주석 예시만 넣고, 호환 경로와 별칭을 두지 않는다.
- 결정(리드, 2026-12-01): 이 변경은 `subject-lifecycle`, `review-attestation`, `gate-trust-spine` 셋에 채택한다. 셋 모두 실제로 바뀐다. `subject-lifecycle`은 relay 승인의 시나리오(`@flow:canon-0-32-relay-approval`)가 있고, `review-attestation`은 새 `review brief`와 `Review.plan`을, `gate-trust-spine`은 승인 표지의 자리와 chore 서명의 구분을 맡는다. `finding-lifecycle`, `atip-schema`, `skills-install`에는 채택하지 않는다.
- 결정(리드, 2026-12-01): `canon review brief`는 `--digest <change>=sha256:<hex>`를 필수로 받고, 다르면 relayed `brief approve`와 같은 digest 불일치로 거절한다(F2).
- 결정(리드, 2026-12-01): 계획 리뷰의 `provenance_ref`는 brief의 상대 경로다(F2). `deferred`인 blocker는 열린 것으로 세고 가장 최근 리뷰의 finding만 이 조건이 본다(F4).
- 결정(리드, 2026-12-01): canon은 회차 상한을 두지 않는다. 가이드는 3회차 뒤에도 P0·P1이 열려 있으면 멈추고 오너에게 보고하라고 적는다(F3).
- 결정(리드, 2026-12-01): `SAME_ACTOR`는 actor id 글자만 비교하고 세션은 비교하지 않는다(F3).
- 결정(리드, 2026-12-01): `brief approve`는 변경된 `delegation` 항목을 승인하지 않는다. 항목을 바꾼 뒤에는 사람이 `canon policy approve`를 따로 돌려야 한다(F1).
- 결정(리드, 2026-12-01): `brief approve`의 역할 칸은 `[planner, orchestrator]`이고, `policy approve`, `divergence accept`, `change defer|drop|reopen`의 칸은 이 변경이 바꾸지 않는다(F6).
- 가정: 같은 digest에 리뷰어 둘이 다른 verdict를 내면 가장 최근(회차, 같으면 기록 시각)이 이긴다. 리뷰어마다 가장 최근 리뷰만 ledger에 남는다(`archive.rs:140-149`). 둘의 판정을 모두 요구하려면 현재 digest의 리뷰어별 최신이 모두 `approve`여야 한다고 바꿀 수 있다. 오너의 "마지막 리뷰에 P0·P1이 없으면"이라는 문장에는 가장 최근 하나가 맞다.
- 가정: `change reopen` 뒤에도 현재 digest의 옛 리뷰는 세어진다. reopen은 사람이 다시 답하라는 뜻이지만(`brief_approve.rs:19-23`), 위임은 오너가 미리 준 것이고 brief가 같다. reopen 이후 기록만 세려면 리뷰의 시각을 reopen의 시각과 비교하는 조건이 하나 늘어난다.
- 가정: 이 계획은 cargo를 돌리지 않았다. 줄 번호는 `996293df4` 기준이고 구현자가 이름으로 다시 찾는다.

## Out of scope

- `policy approve`, `divergence accept`, `change defer|drop|reopen`, `migrate --commit`의 위임. `acts`는 `brief-approve` 하나로 시작하고 목록이라 나중에 늘 수 있다.
- relay의 변경. `approval: { relay: deny }`는 위임을 끄지 않는다. 위임을 끄는 것은 항목을 지우는 일이다.
- 리뷰어가 별도 프로세스인지, 사람인지 확인하는 일. 서명이나 대화 기록 첨부.
- 회차를 세고 상한에서 멈추는 canon의 기능, 리뷰어를 띄우는 자동화.
- chore의 변경 수준 리뷰(`review change`)의 변경. 이 변경이 더하는 `plan`은 그것을 대신하지 않는다.
- 대시보드의 승인 폼. 위임 승인은 명령으로만 한다.
- 새 기록 종류, `schema` 번호의 상승, ATIP `contractVersion`의 상승.

Approved: journey 2026-11-30T18:12:58Z — "Owner delegated plan approval (2026-12-01: 위임 시 P0/P1을 고쳐 없어지면 위임 통과); independent plan review r2 approve with no P0/P1; the owner did not read the brief." (relayed by orchestrator canon-BEA via chat) (code tree 015da5e386c11c3c068fee90e2981b6b5dd47729) (brief sha256:8bc9fe4c5e99ce4db560d33fe58cde5cf729311f42e759ee890aaf31ef8d3d9a)
