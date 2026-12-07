---
waive:
  - rule: "prose.length"
    section: "brief"
    reason: "이슈 다섯 개의 측정, 분류 표, 흐름별 계약을 구현자와 리뷰어가 한 곳에서 대조한다"
  - rule: "prose.length"
    section: "intent"
    reason: "CI가 느린 원인의 측정, 검사기 0.9.0의 실패 목록, 저장소 21개의 조사가 이 변경의 범위를 정하는 근거다"
  - rule: "prose.length"
    section: "outcome"
    reason: "이슈 다섯 개의 결과, 추가와 깨짐의 분류 표, CHANGELOG 계획을 승인자가 한 번에 본다"
  - rule: "prose.length"
    section: "detail"
    reason: "거절마다의 received 유무, 링크의 검사 순서, 주석 줄의 표를 빠짐없이 적어야 구현자가 다시 조사하지 않는다"
  - rule: "prose.length"
    section: "acceptance"
    reason: "흐름마다 성공 시나리오와 실패 경로가 한 줄에 있어야 한다"
  - rule: "prose.length"
    section: "questions"
    reason: "journey가 정할 항목의 기본값과 대안, 선례의 출처와 가져온 것과 버린 것을 한 곳에 둔다"
  - rule: "prose.code-citation"
    section: "intent"
    reason: "명령, 오류 코드, 설정 키, 시험 바이너리의 이름은 측정과 조사가 지목한 대상의 철자 자체다"
  - rule: "prose.code-citation"
    section: "outcome"
    reason: "결과와 분류는 명령, 멤버, 오류 코드, 설정 키의 철자로 적어야 한다"
  - rule: "prose.code-citation"
    section: "flow"
    reason: "흐름의 호출은 명령의 철자 그대로다"
  - rule: "prose.code-citation"
    section: "detail"
    reason: "명령, 멤버, 오류 코드, 사유, 설정 키, 주석 줄은 이 변경이 바꾸는 대상의 철자 자체다"
  - rule: "prose.code-citation"
    section: "acceptance"
    reason: "점검은 명령, 코드, 사유, 멤버의 철자를 그대로 대조한다"
  - rule: "prose.code-citation"
    section: "questions"
    reason: "질문과 선례는 명령, 멤버, 코드의 이름으로 적어야 오너와 구현자가 같은 것을 본다"
  - rule: "prose.sentence-length"
    section: "detail"
    reason: "한 규칙의 대상(코드, 경로, 사유)을 한 문장에 열거해야 구현자가 항목을 빼먹지 않는다"
  - rule: "prose.sentence-length"
    section: "acceptance"
    reason: "commit 순서와 한 단계의 점검을 한 문장에 둔다"
  - rule: "prose.paragraph-length"
    section: "detail"
    reason: "한 항목이 한 규칙(기록, 검사 순서, 거절, 표)의 조건을 모두 적어야 한다"
  - rule: "prose.paragraph-length"
    section: "acceptance"
    reason: "절차의 점검 항목을 한 문단에 둔다"
---
# canon 0.52.0: 호출마다 카탈로그 전체를 만드는 시동 비용 제거, atip 크레이트와 검사기 0.9.0(거절이 입력을 되풀이하지 않는다), 암묵 openspec 소스 제거, skills-install의 디렉터리 링크, migrate가 고치는 scaffold 주석

Source: canon `origin/main` `0bc2e9c42`(0.51.0)의 `Cargo.toml`, `tools/atip-check/package.json`, `.github/workflows/test.yml`, `justfile`, `canon.yaml`, `README.md`, `CHANGELOG.md`, `canon/skills/reference/canon-gate.md`, `crates/canon-cli/src`(`spec.rs`, `input.rs`, `reports.rs`, `main.rs`, `run/entry.rs`, `run/skills.rs`, `cli_error.rs`, `paging.rs`, `plans.rs`, `gate.rs`, `brief.rs`, `migrate.rs`, `migrate_progress.rs`, `init.rs`, `skills.rs`, `progress_db.rs`, `validators.rs`, `schema.rs`, `remote/`), `crates/canon-server/src`(`http.rs`, `service.rs`), `crates/canon-cli/tests/gate.rs`. 태그 `v0.16.0`부터 `v0.50.0`까지의 `init.rs`. 이슈 journeyWorker/canon #176, #178, #180, #181, #182. atip 저장소 `origin/main` `80903cf`의 `CHANGELOG.md`(크레이트 0.7.0, 0.8.0, 검사기 0.8.0, 0.9.0), `spec/CHANGES.md`, `spec/ATIP-0002-errors.md`, `spec/ATIP-0006-redaction.md`, `spec/ATIP-0037-http-request.md`, `crates/atip-check/src/checks/documents.rs`, crates.io의 `atip` 0.6.0, 0.7.0, 0.8.0 소스. 이전 brief `canon-0-42-test-cost`, `canon-0-44-ci-optimize`, `canon-0-50-atip-0-7`, `canon-0-51-remote-mode`. 팀 메모리 `MEM-VIV-2612-0359-7`, `MEM-VIV-2612-0121-0`. 측정 원자료는 forca-storage `projects/canon/2026-12-07-0-52/`에 있다. `ci-180/`(GitHub 러너, CI 이력, `sandbox/`의 실험 스크립트와 `e1.out`, `e2.out`, `e3.out`), `sandbox-logs-all.tgz`(샌드박스의 기록), `atip-176/`, `survey-21-repos.json`이다. 릴리스 CI의 시험 바이너리별 시간은 `projects/canon/2026-12-05-2026-12-05-remote-hosting/impl/`의 `ci-offline-*.log`에서 읽었다.

## Intent

canon 0.51.0에는 이슈 다섯 개가 남아 있다. 둘(#176, #178)은 0.51.0의 계약을 깬다. 이 brief는 구현 전에 다섯 이슈를 측정하고 조사한 결과와, 그 위에서 정한 0.52.0의 범위를 적는다.

- CI의 `cargo test --workspace (offline)` 잡이 0.50.0에서 63분, 0.51.0에서 1시간 48분 걸렸다. 제한은 110분이다. 원인은 측정 1에 있다(#180).
- atip은 크레이트 0.8.0과 검사기 0.9.0까지 냈다. canon은 크레이트 0.6.0과 검사기 0.7.0에 고정되어 있다. 새 규칙 `L0.no-echo`는 틀이 답하는 거절이 호출자가 보낸 값을 되풀이하지 못하게 한다. canon의 거절은 그 값을 `error.received`에 싣는다(#176).
- `canon.yaml`에 `plans:` 키가 없으면 세 명령이 저장소 뿌리를 openspec 계획 소스로 가정한다. journey는 canon이 ingest 밖에서 openspec에 기대지 않게 하라고 세 번 지시했다. 날짜와 세션은 이슈에 있다(#178).
- 선택한 provider의 `skills` 디렉터리가 다른 provider 디렉터리를 가리키는 심볼릭 링크면 `canon skills-install`이 실패한다. 답은 `SKILLS_FAILED`, `refused: false`이고 hint는 쓰기 권한을 확인하라고 한다. bard가 0.51의 migrate 때 이 실패를 만났다(#181).
- `canon init`이 `canon.yaml`에 쓰는 주석은 0.51에서 `.canon/progress.db`를 적는다. `canon migrate`는 기존 저장소의 주석을 고치지 않아서 파일을 옮긴 뒤에도 주석이 `.canon/hot.db`를 적고 있다(#182).

### 측정 1: offline 잡이 느린 원인(#180)

==**원인은 0.49부터 canon의 모든 호출이 카탈로그 전체를 새로 만드는 것이다.**== 0.51이 더한 것은 operation 11개만큼의 증가와 러너 한 대의 속도 차이다. 네트워크 namespace는 원인이 아니다.

호출 한 번의 비용은 이렇게 쟀다. 샌드박스 `forca-canon-e77bf8d8`에서 `cargo build --locked -p canon-cli --bin canon`으로 만든 디버그 바이너리를 callgrind로 쟀다. 대상은 그 바이너리가 `init`한 빈 저장소의 `canon status --json`이다.

| 항목 | 0.50.0 | 0.51.0 |
| --- | --- | --- |
| 호출 한 번이 실행한 명령 수 | 29.3억 | 32.6억 |
| 그중 카탈로그 전체를 만드는 일 | 26.0억(89.0%) | 29.2억(89.6%) |
| 그 안에서 clap 명령 트리를 통째로 복제하는 일 | 23.4억(80.0%) | 27.6억(84.9%) |
| `canon --version`(카탈로그를 만들지 않는다) | 0.87억 | 0.94억 |
| 호출 시간(40회 중앙값) | 419 ms | 417 ms |

- 모든 호출이 입력을 읽기 전에 카탈로그 전체를 한 번 만든다. 카탈로그는 operation 92개의 예시 92줄과 validator의 거절 예 87줄을 명령 줄로 적어 두고, 한 줄을 풀 때마다 명령 트리 전체를 복제한다. 복제 179번이 호출 한 번의 85%다.
- 실험 빌드 셋으로 줄일 수 있는 몫을 쟀다(0.51.0의 소스에 몇 줄을 고쳤고 측정 뒤 되돌렸다). 첫째는 명령 트리를 줄마다 복제하지 않고 한 벌을 다시 쓴다. 둘째는 카탈로그에 넣는 보고서 JSON Schema를 만들지 않는다. 셋째는 의존 크레이트만 `opt-level = 2`로 컴파일하고 canon의 크레이트는 디버그로 둔다. 같은 샌드박스에서 같은 `canon status --json`을 쟀다. CPU 시간은 user와 sys의 합이고 30회의 중앙값이다.

| 빌드 | 명령 수 | CPU 시간 |
| --- | --- | --- |
| 0.51.0, 디버그 | 32.6억 | 325 ms |
| 복제 제거, 디버그 | 13.9억 | 200 ms |
| 복제 제거와 스키마 생략, 디버그 | 9.5억 | 120 ms |
| 복제 제거, 의존 크레이트 최적화 | 6.9억 | 99 ms |
| 복제 제거와 스키마 생략, 의존 크레이트 최적화 | 4.2억 | 64 ms |
| 복제 제거, release | 3.4억 | 47 ms |
| 복제 제거와 스키마 생략, release | 2.0억 | 30 ms |

- 복제를 없앤 빌드의 `canon schema` 답 네 개와 `status --json`의 답은 0.51.0과 바이트가 같았다. 스키마를 생략한 빌드도 `status --json`과 `schema --json`의 답이 같았다. 복제를 없앤 뒤 남은 13.9억의 75%(10.5억)는 여전히 카탈로그다. 그 안에서 보고서 스키마를 만드는 일이 4.7억이고 atip 크레이트의 투영이 3.2억이다.
- 어느 빌드에서나 `canon schema --json`의 비용은 `canon status --json`과 같다(release에서 3.3억과 3.4억). 카탈로그를 답하는 호출과 답하지 않는 호출이 같은 일을 한다. `canon --version`은 디버그 0.94억, release 0.21억이다.
- callgrind의 명령 수는 같은 바이너리를 다시 재도 0.001% 안에서 같았다.
- 이 코드는 0.49의 atip/2 이식에서 들어왔다. CI의 시험 단계는 0.48.1에서 8.4분이었고 0.49.0에서 68.8분과 71.5분, 0.50.0에서 59.9분, 0.51.0에서 97.7분이다. `test.yml`의 주석 "가장 긴 실행은 36.5분"은 0.49 이전의 값이다.

0.50.0에서 0.51.0으로 늘어난 몫은 따로 쟀다. 같은 GitHub 러너 한 대(AMD EPYC 9V45, 4 CPU)에서 두 버전의 시험 바이너리 셋을 namespace 밖과 안에서 두 번씩 돌렸다. 단위는 초다.

| 시험 바이너리 | 0.50.0 밖 | 0.50.0 안 | 0.51.0 밖 | 0.51.0 안 | 릴리스 CI 0.50.0 | 릴리스 CI 0.51.0 |
| --- | --- | --- | --- | --- | --- | --- |
| `subject` | 36.1, 34.0 | 34.2, 35.3 | 43.7, 38.1 | 42.6, 40.8 | 35.4 | 60.5 |
| `atip_input13` | 44.3, 44.0 | 45.0, 42.4 | 60.8, 54.2 | 53.7, 58.6 | 42.8 | 81.9 |
| `brief_format` | 48.7, 47.3 | 46.6, 47.5 | 56.1, 57.6 | 56.1, 59.4 | 47.0 | 82.7 |

- 코드: 같은 러너에서 0.51.0은 0.50.0의 1.12~1.37배다. operation이 84개에서 95개로 늘어 호출 한 번의 명령 수가 11% 늘었다. 샌드박스의 네 바이너리도 1.0~1.2배였다.
- namespace: `test.yml`의 no-network 단계가 만드는 사용자 namespace와 네트워크 namespace 안팎의 차이는 두 버전 모두 측정 잡음 안이다. `sudo`로 네트워크 namespace만 만든 실행도 같다. 이슈가 의심한 10%는 재현되지 않았다.
- 러너: 릴리스 CI의 0.50.0 값은 위 러너의 0.50.0 값과 같다. 릴리스 CI의 0.51.0 값은 같은 바이너리를 위 러너에서 돌린 값의 1.45~1.48배다. `ubuntu-26.04` 러너 12대를 한 번에 띄워 보니 CPU가 다섯 종류였고, 고정한 단일 스레드 작업이 0.46초에서 0.87초(1.9배), 프로세스 2,000번 띄우기가 0.70초에서 1.17초(1.7배)였다. 위 러너는 그중 가장 빠른 종류다. [추정] 0.51.0 릴리스 실행은 느린 종류의 러너를 받았다. 그 실행의 로그에는 CPU 이름이 없다.
- 합: 1.2(코드) 곱하기 1.45(러너)가 이슈의 1.8배다. 러너는 고를 수 없다. 잡이 0.49 이전처럼 10분대면 러너 차이로 제한을 넘지 않는다.

### 측정 2: 검사기 0.9.0을 0.51.0에 돌린 결과(#176)

측정은 같은 샌드박스에서 `origin/main` `0bc2e9c42`를 CI의 `atip` 잡과 같은 `cargo build --locked -p canon-cli --features remote-fake`로 빌드한 바이너리로 했다. 인자는 `atip check --level L2 --jobs 6 --deep --json --fixture crates/canon-cli/tests/atip/canon.fixture.json`이고 DuckDB는 CI와 같은 1.5.6이다. 기준선으로 고정된 검사기 0.7.0을 먼저 돌렸고 통과했다(통과 63, 지원하지 않음 4).

- 검사기 0.9.0은 종료 코드 1, `LEVEL_FAILED`다. 검사 68개 가운데 63개가 통과하고 MUST 1개가 실패한다. 통과한 것 가운데 MUST는 60개다. 나머지 넷은 canon이 선언하지 않는 기능이어서 판정하지 않는다. MUST인 `L2.idempotency-key`, `L2.work`, `L2.stream`과 SHOULD인 `L1.search`다. 이 넷은 0.7.0에서도 같다.
- 실패한 규칙은 `L0.no-echo` 하나다(ATIP-0006 1.1). 발견은 853건이고 모두 "`INPUT_INVALID`가 `received`를 싣는다"다. operation 95개 가운데 89개에서 나왔다. 850건은 `--input` 문서의 거절이고 3건은 명령 줄(`--limit=0`)의 거절이다. 걸리지 않은 여섯은 `dashboard`, `remote.exchange`, `remote.land`, `remote.login`, `remote.publish`, `remote.sync`다.
- 검사기 0.8.0의 결과는 0.9.0과 `meta.toolVersion`만 다르다.
- 크레이트만 올린 트리도 쟀다. `atip`을 0.7.0이나 0.8.0으로 올리면 canon은 두 곳에서 컴파일되지 않는다. 페이지 읽기가 `cursor::expired`를 부르는 자리와 `schema` 답의 거절을 만드는 자리다. 두 호출에서 없어진 인자만 뺀 트리를 검사기 0.9.0으로 돌렸다. 실패는 여전히 `L0.no-echo` 하나이고 발견은 853건에서 10건으로 준다. 10건은 operation 다섯(`briefs.check`, `briefs.get`, `prompts.get`, `strategies.approval-payload`, `subjects.get`)의 `/id`를 canon의 validator가 거절한 답이다. 크레이트 0.7.0과 0.8.0의 결과가 같다.
- 검사기가 보내지 않는 거절도 봤다. 0.6.0과 0.7.0의 두 바이너리에 표식 문자열을 넣은 호출 23개를 보냈다. 크레이트를 올린 뒤에도 clap이 거절한 명령 줄(없는 명령, 모르는 옵션, 틀린 값, 남는 operand)의 답과 `SKILL_NOT_FOUND`가 `received`와 `message`에 표식을 싣는다. 검사기는 규칙 위반을 `--input` 문서로 보내므로 이 답들을 거의 판정하지 않는다. `CURSOR_INVALID`의 hint는 크레이트를 올리면 글만 남는다. 모르는 키의 이름은 크레이트를 올린 뒤에도 `error.field`의 포인터에 남고 규칙이 허락한다.

### 조사: canon을 쓰는 저장소 21개(#178, #181, #182)

GitHub 코드 검색으로 기본 브랜치에 `canon.yaml`이 있는 저장소 21개(KantoRegion 14, journeyWorker 7)를 찾아 읽었다.

- `plans:` 키가 없는 저장소는 없다. ==**암묵 openspec 소스에 기대는 저장소는 조사에서 나오지 않았다.**== 이슈 #178의 댓글은 bard를 그 사용자로 적었지만 bard의 `canon.yaml`은 `plans.sources`에 `{dialect: openspec, root: .}`를 이미 적고 있다. bard의 migrate 계획이 낸 "openspec change 149개"는 그 명시한 소스에서 읽은 것이다. `openspec/changes/`가 있는 저장소도 bard 하나다.
- `.claude/skills`가 `../.agents/skills`를 가리키는 링크인 저장소는 bard와 eevee다. bard는 `skills.providers: [claude, omp]`여서 링크 쪽 provider만 선택했다. eevee는 `[codex, omp]`여서 실제 디렉터리 쪽만 선택했고 지금도 설치가 된다.
- `canon.yaml`의 셋째 줄이 아직 `.canon/hot.db`를 적는 저장소는 archive, bard, lots, lute, pit-wall 다섯이다. atip과 vivid-ui는 손으로 고쳤다. bard의 주석에는 0.49가 바꾼 명령 철자(`canon task done`, `canon finding add|close`, `canon brief approve`)도 옛 그대로 있다.

## Desired outcome

- ==**호출 한 번의 시동 비용이 0.51.0의 6분의 1 이하다.**== 빈 저장소의 `canon status --json` 한 번이 실행하는 명령 수가 CI가 시험에 쓰는 빌드에서 5.0억 이하이고 release 빌드에서 2.5억 이하다. 0.51.0의 디버그 빌드는 32.6억이다. 출력은 한 바이트도 바뀌지 않는다.
- GitHub 러너에서 offline 잡이 70분 안에 끝난다. 목표는 no-network 시험 단계 35분 이하다. 잡의 제한 시간과 `test.yml`의 주석은 고친 뒤 잰 값으로 다시 적는다.
- 같은 원인이 돌아오면 CI가 실패한다. 두 빌드의 명령 수를 callgrind로 재서 저장소에 적은 한도를 넘으면 실패하는 점검을 둔다.
- canon 0.52.0이 검사기 0.9.0의 `atip check --level L2 --deep`을 통과한다. 크레이트와 검사기의 버전은 `Cargo.toml`, `Cargo.lock`, `tools/atip-check/package.json`, `bun.lock`, CI 주석, README, `justfile`에서 한 값이다.
- 입력 검증, 프레이밍, 바인딩이 낸 거절은 `error.received`와 `details[].received`를 싣지 않고, `message`와 `hint`에 호출자가 보낸 값을 적지 않는다. canon 자신의 거절은 canon이 아는 상수와 서버나 lock이 스스로 밝힌 값만 `received`에 싣는다.
- `canon.yaml`에 `plans:` 키가 없으면 canon은 `.canon/changes/`만 읽는다. 외부 계획은 `plans.sources`가 이름 붙인 것만 읽는다. `canon migrate`는 `plans:`가 없고 `openspec/changes/`에 change 자료가 남는 저장소에 `plans.sources: [{dialect: openspec, root: .}]`를 쓴다.
- `.claude/skills -> ../.agents/skills` 같은 배치에서 `canon skills-install`이 성공하고 `canon skills-check`가 깨끗하다. 같은 실제 경로에는 한 번만 쓴다. 잎 파일의 링크와 저장소 밖을 가리키는 링크는 `refused: true`, 종료 코드 2로 거절하고 hint가 그 링크를 가리킨다.
- `canon migrate`가 `canon.yaml`에서 canon이 내보낸 scaffold 주석의 옛 줄을 지금 줄로 바꾼다. 줄의 바이트가 내보낸 옛 줄과 같을 때만 바꾸고 다른 줄은 그대로다.
- 0.51.0의 계약에서 깨지는 것은 아래 분류 표의 "깨짐" 행이 전부다. 다른 깨짐이 구현 중에 나타나면 구현자가 멈추고 journey가 정한다.

### 분류: 0.51.0의 안정한 계약 대비 추가인가 깨짐인가

0.51.0의 안정한 계약은 인자, 출력 멤버와 값, 오류 코드와 `reason`과 `field`, 종료 코드, `canon.yaml`의 키와 기본값이다. 기준은 ATIP-0004다. 선택 멤버와 새 코드의 추가는 더하기이고, 멤버의 제거와 코드의 변경과 기본값의 제거는 깨짐이다.

| # | 변경 | 분류 | 근거와 옮기는 방법 |
| --- | --- | --- | --- |
| 1 | 호출마다 카탈로그를 만드는 비용을 줄인다. 명령 트리 한 벌, 보고서 스키마 없는 구조 단계(F1) | 계약 변화 없음 | 모든 출력이 바이트까지 같다. 기존 적합성 말뭉치가 bless 없이 통과한다 |
| 2 | 명령 수 한도 점검, offline 잡의 제한 시간, dev 프로파일의 의존 크레이트 최적화(F1) | 계약 변화 없음 | CI와 빌드 설정이다. 배포하는 release 바이너리의 프로파일은 그대로다 |
| 3 | 코어 코드의 거절(`INPUT_INVALID`, `OPERATION_NOT_FOUND`, `PLAN_STALE`)에서 `error.received`와 `details[].received`가 없어진다(F2) | **깨짐**(출력 멤버 제거) | ATIP-0006@2.0, ATIP-0002@3.0. 값을 읽던 호출자는 `error.field`(인자의 포인터)와 자신이 보낸 요청을 읽는다 |
| 4 | canon 자신의 코드의 거절 가운데 입력에서 온 값을 싣던 `received`가 없어진다. 대상은 F2의 표다 | **깨짐**(출력 멤버 제거) | 질문 2. canon이 아는 상수와 서버나 lock이 밝힌 값은 남는다 |
| 5 | `CURSOR_INVALID`의 `error.hint`가 다시 시작하는 단계(`operation`, `arguments`)에서 글(`text`)로 바뀐다. `PLAN_STALE`이 권하는 다시 미리보기 단계의 `arguments`에서 `cursor`가 빠진다(F2) | **깨짐**(출력 멤버 제거) | 크레이트 0.7.0, ATIP-0006 1.1, ATIP-0041 1.3. 호출자는 `cursor`를 빼고 같은 요청을 다시 보낸다. 다시 미리보기는 새 계획의 첫 페이지부터 읽는다 |
| 6 | 거절의 `message`와 `hint.text`가 입력값을 적지 않는다(F2) | 계약 밖(문구) | 호출자는 `message`를 해석하지 않는다(ATIP-0002 1.1). 시험은 문구를 고정하지 않는다 |
| 7 | canon 서버의 HTTP 표면(F2): handler가 낸 401(Forgejo가 토큰을 거절한 `INVALID`)이 `QUERY`를 받는 경로에서 싣던 `Accept-Query` 헤더가 없어진다. 서버가 내는 OpenAPI 문서의 union에 `discriminator`가 생긴다 | **깨짐**(한 경우의 응답 헤더 제거)과 더하기(문서의 새 키워드) | ATIP-0037@4.0, ATIP-0052@3.0. 다른 401에는 0.51.0에도 그 헤더가 없다. canon CLI는 그 헤더를 읽지 않는다. 서버는 `BODY_TIMEOUT`을 내지 않는다(질문 3) |
| 8 | `plans:` 키가 없을 때의 암묵 openspec 소스가 없어진다. 그 소스에 기대던 저장소에서 `tasks done`이 거절되고 외부 brief의 승인 보류가 풀린다(F3) | **깨짐**(기본값 제거) | `canon migrate`가 필요한 저장소에 `plans.sources` 항목을 쓰고 그 뒤의 판정은 0.51.0과 같다. 조사한 21개 저장소는 해당이 없다 |
| 9 | `canon migrate` 계획의 새 항목 둘: `plans.sources` 쓰기(F3), scaffold 주석 줄 바꾸기(F5) | 더하기 | 해당 없는 저장소의 계획은 0.51.0과 같다 |
| 10 | `skills` 디렉터리 링크 배치에서 설치가 성공한다(F4) | 더하기 | 0.51.0에서는 실패하던 호출이다 |
| 11 | install lock, `skills-install` 보고서, `skills-check` 보고서의 새 선택 멤버 `links`(F4) | 더하기 | 링크가 없으면 멤버가 없고 lock은 0.51.0과 바이트가 같다. 두 보고서의 `meta.schemaVersion`은 minor가 오른다 |
| 12 | `skills-install`, `canon init`, `canon migrate`의 심볼릭 링크 거절이 `SKILLS_FAILED`(`refused: false`, 종료 1)에서 새 코드 `SKILLS_TARGET_INVALID`(`refused: true`, 종료 2)로 바뀐다. `canon.yaml`을 쓴 뒤의 `init`은 `INIT_INCOMPLETE`의 새 사유다(F4) | **깨짐**(한 경우의 오류 코드와 종료 코드) | 질문 8. 이슈 #181이 잘못된 분류라고 적은 답이다 |
| 13 | 새 오류 코드 `SKILLS_TARGET_INVALID`와 사유 셋(F4) | 더하기 | 오류 registry에 한 항목 |
| 14 | `canon init`이 쓰는 주석의 `canon change new`가 `canon changes create`로 바뀐다(F5) | 계약 밖(주석) | 값과 키는 그대로다 |
| 15 | 크레이트와 검사기의 고정 버전 | 계약 변화 없음 | 호출자가 보는 변화는 3~7번이다. 오류 registry의 답(`canon schema --errors`, `--error INPUT_INVALID`, `--error CURSOR_INVALID`)은 크레이트 0.6.0과 0.7.0에서 바이트가 같다(측정 2의 호출 23개) |
| 16 | change id의 설명 문구에서 `openspec/changes/`가 빠진다(F3). 기록 스키마의 `description`과 `/id` 거절의 문구다 | 계약 밖(문구) | 형식과 값은 그대로다. 스키마 파일의 바이트는 설명만큼 바뀐다 |

### CHANGELOG 계획

0.52.0 항목은 0.49부터의 규칙대로 `### Breaking`으로 시작한다.

- `### Breaking`: 첫 문단은 "모든 저장소에서 `canon migrate`를 미리보기로 한 번 돌린다"다. 이어서 분류 표의 깨짐 여섯 행(3, 4, 5, 7, 8, 12)을 항목으로 적는다. `received`가 없어지는 코드의 목록과 남는 코드의 목록, `CURSOR_INVALID`의 새 hint를 적는다. `plans:` 없는 저장소의 새 동작(거절되는 `tasks done`, 풀리는 승인 보류)과 migrate가 쓰는 줄, 바뀐 오류 코드도 적는다. 0.52는 명령과 옵션과 파일의 철자를 바꾸지 않으므로 생성 블록 `removed-052`는 없다.
- `### Added`: `skills` 디렉터리 링크 배치의 지원과 `links` 멤버, `SKILLS_TARGET_INVALID`, migrate의 새 항목 둘.
- `### Changed`: 호출 한 번의 시동 비용(잰 값과 함께), dev 프로파일의 의존 크레이트 최적화, atip 크레이트와 검사기의 버전, `canon init`의 주석.
- `### Upgrading`: `canon migrate`의 미리보기와 commit, `received`를 읽던 스크립트가 대신 읽을 멤버, 원격 모드 저장소가 손으로 고칠 줄(`plans.sources` 항목과 F5의 표의 주석 줄).

## User flow

1. F1 canon을 부르는 모든 호출자와 CI가 `canon status` 같은 명령을 부른다 → ==**명령이 명령 트리를 복제하지 않고 보고서 스키마를 만들지 않고 답한다**== → 같은 답을 0.51.0의 6분의 1 이하의 계산으로 받는다.
2. F2 틀린 입력을 보낸 호출자가 거절을 받는다 → 거절이 인자의 위치(`field`)와 규칙(`reason`, `expected`)을 말하고 보낸 값은 되풀이하지 않는다 → 호출자가 자신의 요청에서 그 인자를 고쳐 다시 보낸다.
3. F3 `plans:` 없이 `openspec/changes/`를 쓰던 저장소의 담당자가 0.52로 올리고 `canon migrate`를 돌린다 → 미리보기가 `plans.sources`에 쓸 줄을 보여 준다 → commit 뒤 canon이 그 소스를 전과 같이 읽는다.
4. F4 `.claude/skills`가 `.agents/skills`를 가리키는 저장소의 담당자가 `canon skills-install`을 부른다 → 설치가 실제 디렉터리에 한 번 쓰고 링크를 보고한다 → `canon skills-check`가 깨끗하다.
5. F5 0.50 이하의 `canon init`이 만든 `canon.yaml`을 가진 저장소의 담당자가 `canon migrate`를 돌린다 → 미리보기가 바꿀 주석 줄을 줄 번호와 함께 보여 준다 → commit 뒤 주석이 지금의 이름을 적고 손으로 고친 줄은 그대로다.

## Step detail

### F1 호출 한 번의 시동 비용(#180)

- 지금: 모든 호출이 카탈로그 전체를 한 번 만든다(측정 1). 카탈로그를 읽는 곳은 입력 읽기만이 아니다. 입력 읽기(호출된 operation 찾기, 그 인자 명세, atip 크레이트의 요청 처리에 넘기는 카탈로그), `meta.next`의 단계 만들기, 모든 답의 `meta.operation`을 확인하는 디버그 단언, 실패한 답의 `meta`, 거절의 `expected`, id validator, 옛 철자 안내, `canon context`, `--fields`의 계획, `canon schema`의 답, 문서 생성이 읽는다. atip 크레이트의 요청 처리는 카탈로그 전체(operation의 collection, query registry, relation 대상)를 받으므로 operation 하나의 명세만으로는 돌지 않는다. 그래서 0.52는 카탈로그를 만들지 않는 길을 내지 않고 만드는 비용을 줄인다.
- 카탈로그는 두 부분이다. 구조는 tree, collection 문서, operation 문서, 오류와 경고 registry다. 보고서 스키마는 operation마다의 `schemas` 문서다. 보고서 스키마를 읽는 곳은 `canon schema`의 답, `--fields`의 계획, 문서 생성 셋이고 나머지는 구조만 읽는다.
- 바뀌는 것 셋.
  - (1) ==**명령 트리 한 벌.**== 예시와 거절 예를 풀 때, 그리고 `meta.next`의 단계를 풀 때 줄마다 트리를 복제하지 않고 한 벌을 다시 쓴다. 예시와 거절 예를 푸는 자리만 고친 실험 빌드에서 32.6억이 13.9억이 된다.
  - (2) 카탈로그를 구조 단계와 스키마 단계로 나눈다. 구조만 읽는 호출은 보고서 스키마를 만들지 않는다. 스키마를 읽는 세 곳만 전체 카탈로그를 만든다. 두 단계는 같은 표에서 만든다. `fields`를 선언한 출력 10개는 선택할 수 있는 경로 목록이 operation 문서에 들어가므로 그 보고서의 스키마는 구조 단계에서도 만든다. 13.9억이 9.5억이 된다. atip 크레이트의 투영은 operation이 가리키는 스키마가 표에 있어야 통과한다. 실험 빌드는 그 자리에 빈 객체 스키마를 넘겼다. 구현하는 자리는 질문 13이다.
  - (3) dev 프로파일이 의존 크레이트를 `opt-level = 2`로 컴파일한다. canon의 크레이트는 디버그 그대로다. 디버그 단언과 `CANON_WITNESS_DIR` 기록은 canon의 크레이트에 있어서 그대로 남는다. 이 저장소의 dev 프로파일은 의존 크레이트의 디버그 정보를 이미 끈다. (1)과 합쳐 6.9억, 셋을 합쳐 4.2억이 된다. 빈 프로파일 디렉터리에서 canon 바이너리를 처음 만드는 빌드는 샌드박스(12 CPU)에서 62초였고 의존 크레이트를 최적화하면 132초였다. CI는 의존 크레이트의 빌드를 캐시한다(질문 14). 캐시 키는 `rust-toolchain.toml`과 `Cargo.lock`의 해시여서 프로파일만 바꾸면 옛 캐시가 남는다. 0.52는 캐시 키에 `Cargo.toml`의 해시를 더한다. PR의 실행은 캐시를 저장하지 않으므로 PR에서 재는 시간은 의존 크레이트를 새로 빌드하는 시간을 포함한다.
- 지켜야 하는 것: 모든 명령의 출력과 종료 코드가 0.51.0과 바이트까지 같다. `canon schema`의 모든 답과 `docs/cli/canon.cli.json`이 같다. 디버그 빌드가 `CANON_WITNESS_DIR`에 남기는 기록도 같다. 그래서 이 단계는 F2보다 먼저 commit하고, 그 commit에서 기존 적합성 말뭉치와 생성물 비교가 bless 없이 통과해야 한다.
- 구조 단계가 전체와 어긋나지 않게 하는 장치 둘. 구조 단계의 tree, collection 문서, operation 문서, 두 registry가 전체 카탈로그의 것과 같다는 시험을 둔다. 구조 단계의 카탈로그는 `schemas`를 읽는 길을 내놓지 않는 타입으로 감싸서 canon의 코드가 구조 단계에서 스키마를 읽지 못하게 한다. 크레이트에 넘기는 참조로 읽는 길은 타입이 막지 못한다. 그래서 자리에 넣는 스키마에 표식 값을 두고, 적합성 말뭉치의 어느 답에도 그 표식이 없음을 시험한다.
- 기준: 빈 저장소의 `canon status --json` 한 번의 명령 수가 CI가 시험에 쓰는 빌드(dev 프로파일)에서 5.0억 이하, release 빌드에서 2.5억 이하다. 실험 빌드의 4.2억과 2.0억에 여유를 둔 값이다. callgrind로 재고 값을 evidence에 묶는다.
- 새 점검: 같은 측정을 CI가 한다. 스크립트 하나가 빈 저장소에서 `canon status --json`을 callgrind로 한 번 돌리고, 명령 수가 저장소의 한 파일에 적은 한도를 넘으면 실패한다. dev 프로파일 바이너리는 `offline` 잡이, release 바이너리는 `bench-shape` 잡이 이미 만들므로 각 잡에 한 단계씩 둔다. 명령 수는 러너의 속도와 무관하다. `status`와 `schema`의 CPU 시간을 비교하는 점검은 두지 않는다. 두 호출의 비용이 같아서 판정할 수 없다(측정 1).
- CI: 고친 뒤 offline 잡을 GitHub 러너에서 돌려 시험 단계와 잡의 시간을 잰다. `timeout-minutes`는 `test.yml`의 규칙(가장 긴 실행의 세 배를 5분 단위로 올림)으로 다시 정하고 주석의 "36.5분"을 잰 값으로 바꾼다. `justfile`의 "약 2분"(`atip-deep`)도 잰 값으로 바꾼다. 0.51.0에서 깊은 점검은 샌드박스에서 12분 35초였다.
- namespace와 러너: no-network 단계의 namespace는 그대로 둔다. 비용이 없다(측정 1). 러너의 CPU 종류는 고르지 않는다.
- 실패 경로: 명령 수가 한도를 넘으면 새 점검이 실패한다. 구조 단계와 전체 카탈로그가 다른 답을 내면 위의 비교 시험과 기존 시험(`cli_spec`, 적합성 말뭉치, 검사기의 `L1.catalog`)이 실패한다. 두 단계는 같은 표에서 읽어야 하고 표를 두 벌 두지 않는다. 구현한 값이 기준에 못 미치면 구현자가 프로파일을 붙여 멈춘다.

### F2 atip 크레이트와 검사기 0.9.0: 거절이 입력을 되풀이하지 않는다(#176)

- 규칙의 출처: ATIP-0006@2.0 1.1은 입력 검증, 프레이밍, 바인딩이 낸 거절이 `received`를 싣지 않고 `message`, `hint`, `details`에 입력값을 되풀이하지 않는다고 정한다. `received`는 도구 자신의 거절이 비밀이 아님을 아는 값에만 쓴다. ATIP-0002@3.0이 오류 객체의 정의를 같은 말로 고쳤다. 검사기의 `L0.no-echo`는 검사기가 보낸 입력 규칙 위반(모르는 키, 틀린 타입, 빠진 인자)의 답에 `received`가 있으면 실패한다. 도구의 handler가 낸 거절은 판정하지 않는다.
- 크레이트가 바꾸는 것(0.6.0과 0.7.0의 소스를 비교해 확인했다): 입력 읽기, `fields`, `query`, `help`, `plan`, `schema` 답의 거절이 `received`를 싣지 않고 문구가 값을 적지 않는다. `CURSOR_INVALID`의 hint는 글이고 `cursor::expired`와 `cursor::Reason::error`는 인자를 받지 않는다. `PLAN_STALE`은 받은 digest를 `received`와 문구에 적지 않고, 그 미리보기 단계는 `cursor`도 뺀다. `INPUT_INVALID`의 예약 사유 `BODY_TIMEOUT`은 HTTP 상태 408이다. 0.8.0은 파생 OpenAPI 문서의 union에 `discriminator`를 더한다(ATIP-0052@3.0).
- canon이 직접 만드는 거절: clap이 거절한 명령 줄을 canon이 봉투로 옮기는 자리와 canon의 validator는 크레이트 밖이다. 아래 표가 `received`를 싣는 자리 전부다(0.51.0의 CLI와 서버 소스에서 `received`를 채우는 호출 37곳).

| 코드와 경우 | 0.51.0의 `received` | 0.52.0 |
| --- | --- | --- |
| `OPERATION_NOT_FOUND`: 없는 명령 단어, `canon schema <이름>`의 없는 이름 | 그 단어 | 없음 |
| `INPUT_INVALID`: 모르는 옵션, 남는 operand, 값 오류, 인자 사이의 규칙 위반 | 옵션이나 값 | 없음 |
| `INPUT_INVALID`: validator가 거절한 값(`/id`, `--regime`, `/url`, `/productRev`, `/adopt`) | 그 값 | 없음 |
| 배치 원소의 오류 | 자식 호출의 `received`를 옮김 | 자식이 싣는 것만 옮긴다. 규칙은 그대로다 |
| `SKILL_NOT_FOUND` | 받은 guide id | 없음. `expected`와 `suggestions`는 그대로다 |
| `REMOTE_UNAVAILABLE`, `REMOTE_DENIED`, `REMOTE_CREDENTIAL_REQUIRED`, `REMOTE_CREDENTIAL_EXPIRED` | 서버나 기록 저장소의 URL | 없음. URL은 자격 증명을 담을 수 있다 |
| `REMOTE_FORGE_UNSUPPORTED`, `REMOTE_BRANCH_DENIED`(`RESERVED`, `DEFAULT_BRANCH`), `CONFIG_INVALID`(`STORAGE`, `remote.git`이 서버의 주소와 다를 때) | 제품 저장소 이름, branch 이름, `remote.git`의 URL | 없음 |
| canon 서버의 `REPOSITORY_NOT_FOUND`, `INPUT_INVALID`, `OWNER_DENIED`, `REPOSITORY_CONFLICT` | 저장소 id, 소유자, 로그인 이름 | 없음 |
| `STORAGE_MIGRATION_REQUIRED`, `STORAGE_FILE_CONFLICT` | 상수 `.canon/hot.db` | 그대로 |
| `SKILLS_ARGUMENT_INVALID` | install lock이 적은 harness 이름 | 그대로 |
| `REMOTE_SERVER_UNSUPPORTED` | 서버가 답한 상태 코드나 표면 버전 | 그대로 |
| canon 서버가 낸 오류를 CLI가 옮길 때 | 서버의 `received`를 옮김 | 서버가 싣는 것만 옮긴다 |

- 남기는 기준(질문 2): `received`는 canon의 컴파일된 상수이거나, 서버나 install lock이 스스로에 대해 밝힌 값일 때만 싣는다. 이번 호출의 인자, `--input`, 환경 변수, 설정 파일의 URL과 이름에서 온 값은 싣지 않는다. canon은 그 값이 비밀이 아님을 알 수 없다. 기준이 하나여야 새 거절을 쓰는 사람이 값마다 판단하지 않는다.
- `message`와 `hint.text`: 거절을 둘로 나눈다. 틀의 거절은 handler가 돌기 전에 난 거절, 계약이 정한 operation(`schema`, `skills list`, `skills get`)의 거절, 그리고 어디서 났든 코드가 `INPUT_INVALID`인 거절이다. handler 안에서 값을 확인하다 낸 `INPUT_INVALID`(`/productRev`, `/adopt`, `--regime`, `/url`)도 입력 검증이다. clap이 거절한 명령 줄, 입력 읽기, 카탈로그에 선언한 validator, `--fields`, cursor가 handler 전이다. 틀의 거절은 문구에도 값을 적지 않고 인자의 이름과 어긴 규칙을 적는다(ATIP-0006 1.1). `SKILL_NOT_FOUND`가 여기에 든다. canon 자신의 거절은 handler가 검증을 통과한 인자로 일하다 낸 거절이다(`CHANGE_NOT_FOUND`, `SUBJECT_NOT_FOUND`, `TASK_NOT_FOUND`, 서버의 `REPOSITORY_NOT_FOUND` 등). 이 거절의 문구는 0.52에서 바꾸지 않고, 찾지 못한 id처럼 선언한 형식을 통과한 값을 계속 적는다. 예외는 URL이다. 표에서 `received`가 없어지는 거절 가운데 URL을 싣던 것(`REMOTE_UNAVAILABLE`, `REMOTE_DENIED`, `REMOTE_CREDENTIAL_REQUIRED`, `REMOTE_CREDENTIAL_EXPIRED`, `CONFIG_INVALID`)은 문구에서도 URL을 뺀다. URL은 자격 증명을 담을 수 있다. 사람이 읽는 출력(JSON이 아닌 모드)의 `received:` 줄은 `received`와 함께 없어진다.
- `suggestions`: 지금은 `received`와 `expected`의 가까운 이름을 봉투를 만들 때 계산한다. 0.52는 거절을 만드는 자리에서 계산하고 값은 버린다. `suggestions`의 원소는 `expected`의 이름이고 입력이 아니다.
- 따라갈 수 있는 단계: `error.hint`와 `meta.next`의 단계는 검증을 통과한 인자를 실을 수 있다(ATIP-0006 1.1). canon의 단계 가운데 검증 전의 인자를 싣는 것은 `CURSOR_INVALID`의 hint 하나였고 크레이트가 글로 바꾼다. 비밀을 인자로 받는 operation은 없다. `remote login`의 토큰은 stdin으로 받는다.
- canon 서버의 401: ATIP-0037@4.0은 사유와 무관하게 모든 401에서 `Accept-Query`를 뺀다. 0.51.0의 서버가 내는 401은 세 갈래다. (1) 자격 증명이 없는 `MISSING`과 (2) 경로를 풀기 전에 CI 토큰을 판정한 `INVALID`, `EXPIRED`에는 지금도 그 헤더가 없다. (3) handler가 낸 `INVALID`(Forgejo가 `Forgejo-Token`을 거절했을 때)는 경로를 푼 뒤의 답이어서 `QUERY`를 받는 경로(`repositories.get`)에서 헤더가 붙는다. 크레이트 0.7.0과 0.8.0의 `http` 모듈도 `MISSING`만 빼므로 크레이트를 올려도 (3)은 그대로다. 세 버전의 소스를 읽어 확인했고 서버를 띄워 보지는 않았다. 0.52는 세 갈래 모두에서 헤더가 없고 시험이 갈래마다 확인한다. 서버가 (3)을 (2)와 같은 길로 답하게 고친다(질문 11).
- canon 서버의 나머지: 서버는 요청 본문의 시간 제한을 구현하지 않으므로 `BODY_TIMEOUT`을 내지 않는다(질문 3). 서버의 OpenAPI 문서는 크레이트가 카탈로그에서 매번 만들어 답하고 저장소에 기록한 사본이 없다. 크레이트 0.8.0에서는 그 문서의 union에 `discriminator`가 생긴다.
- 고정할 곳: `Cargo.toml`의 `atip`, `Cargo.lock`, `tools/atip-check/package.json`과 `bun.lock`, `.github/workflows/test.yml`의 주석, `README.md`, `justfile`. 한 곳이라도 옛 버전이 남으면 0.50이 둔 시험이 실패한다.
- 크레이트 버전(질문 1): 기본은 0.8.0이다. 0.8.0은 검사기 0.9.0과 같은 날 나온 짝이고(ATIP-0052@3.0), 0.7.0과의 차이는 파생 OpenAPI 문서를 만드는 두 파일뿐이다. 두 버전 모두 같은 두 곳만 고치면 컴파일되고 검사기의 결과가 같다(측정 2). 구현 중에 더 새 크레이트가 나와도 0.52는 0.8.0에 둔다. 새 버전으로 올리려면 측정 2를 그 버전으로 다시 한다.
- 실패 경로: 표에서 "그대로"인 거절은 `received`를 계속 싣고 시험이 그 값을 확인한다. 표에 없는 자리에서 `received`를 싣는 코드가 생기면 시험이 실패한다(Acceptance의 표식 시험). 검사기만 올리고 크레이트를 올리지 않은 트리, 또는 그 반대는 CI에서 실패한다.

### F3 암묵 openspec 소스의 제거(#178)

- 지금: `canon.yaml`에 `plans:` 키가 없으면 한 함수가 `{dialect: openspec, root: <저장소>}`를 소스로 만들어 돌려준다. 그 함수를 읽는 곳은 셋이다. (1) `canon tasks done`의 task 위치 찾기. (2) 외부 change의 `proposal.md`를 찾는 brief 판정. `briefs get`, `briefs check`, `briefs approve`, `canon status`의 주제별 brief 판정, `evidence add`와 `evidence add-all`의 brief 보류, 주제 전이의 brief 공백 안내, 채택 경고가 이 판정을 쓴다. (3) `canon migrate`의 change 계획. `ingest-plans`, `query`, `dispatch`는 이미 `plans:`가 없으면 외부 소스를 읽지 않는다. 한 저장소 안에서 명령마다 답이 다르다.
- 바뀌는 것: (1)과 (2)가 나머지와 같은 규칙을 쓴다. 외부 계획은 `plans.sources`가 이름 붙인 것만 읽고, canon 자신의 `.canon/changes/`는 지금처럼 항목 없이 읽는다. 기본값을 만드는 코드와 그 기본값을 설명하는 문서를 같은 변경에서 지운다. 문서는 `canon-gate.md`의 task flip 절, README의 배치 표에서 `openspec/` 줄, canon 자신의 `canon.yaml`에서 그 기본값을 피하려고 키를 남긴다고 적은 주석, 세 모듈의 설명, 그리고 change id를 "`openspec/changes/` 아래의 디렉터리 이름"이라고 적은 설명(`JOIN_SPINE.md`, 기록 스키마의 `description`, `/id` 거절의 문구)이다. 별칭, 경고 뒤 읽기, 단계별 전환은 없다.
- `plans:` 없이 `openspec/changes/`가 있는 저장소에서 0.52의 동작: `canon tasks done <n> --parent <change>`는 `TASK_NOT_FOUND`, 종료 코드 2로 거절하고 `tasks.md`를 고치지 않는다. 0.51.0이 `plans: {sources: []}`인 저장소에서 내는 답과 같다. 외부 change의 brief는 `proposal.md`를 찾지 못한 상태로 답한다. `canon migrate` 밖의 어느 명령도 `openspec/` 디렉터리를 보지 않는다(질문 4).
- 승인 gate도 그 저장소에서 바뀐다. canon의 brief 없이 외부 `proposal.md`만 있는 change를 채택한 주제는 0.51.0에서 그 proposal이 승인되지 않았으면 evidence가 보류된다. 0.52는 그 proposal을 찾지 못하므로 그 change를 brief가 없는 change로 판정하고 evidence를 보류하지 않는다. `status`의 brief 판정에서 `source`가 없어지고 주제 전이가 brief 공백을 말하지 않는다. `canon migrate`가 소스를 쓰면 0.51.0과 같은 판정으로 돌아온다. 그래서 CHANGELOG의 Breaking 절은 0.52로 올린 뒤 다른 명령보다 먼저 `canon migrate`의 미리보기를 돌리라고 적는다(질문 4).
- migrate 단계: 조건은 "`plans:` 키가 없고, `openspec/changes/` 아래에 이번 실행이 옮기지 않는 change 자료가 하나 이상 남는다"다. change 자료는 openspec 읽기가 change로 읽은 디렉터리와 읽지 못해 남긴 디렉터리이고 `archive/` 아래를 포함한다. 조건이 맞으면 미리보기가 `plans.sources: [{dialect: openspec, root: .}]`를 `canon.yaml`에 쓰는 일을 계획에 올린다. 계획의 digest가 이 편집을 덮고 `--commit --plan-digest`가 쓴다. 둘째 실행은 할 일이 없다.
- 편집의 규칙은 기존 migrate의 `canon.yaml` 편집과 같다. 텍스트로 더하고, 주석과 줄 끝을 지키고, 결과를 다시 읽어 `plans` 말고 다른 키가 그대로일 때만 쓴다.
- migrate 자신의 읽기와 순서: `plans:`가 없으면 migrate만 저장소 뿌리의 `openspec/`을 0.51.0과 같이 읽는다. 옛 배치를 아는 명령은 migrate 하나다. migrate는 change 이동을 먼저 계획하고, 이동 뒤에 `openspec/changes/`에 남는 change 자료가 있을 때 소스 항목을 계획에 올린다. 0.16 이전에 canon이 `openspec/changes/` 아래에 만든 change를 `.canon/changes/`로 옮기는 지금의 동작은 `plans:` 없는 저장소에서도 그대로다. 옮긴 뒤 남는 자료가 없으면 항목을 쓰지 않는다(질문 5). `plans:` 키가 있는 저장소는 `sources: []`여도 건드리지 않는다. 그 저장소는 외부 계획이 없다고 이미 적었다.
- 원격 모드: 이 단계는 원격 모드에서 돌지 않는다(F5의 원격 모드 항목, 질문 12).
- 되돌리기: `canon migrate-revert`가 `canon.yaml`을 migrate 전의 바이트로 돌린다. 0.51.0은 `plans.sources`의 openspec 항목을 그대로 읽으므로 항목을 쓴 뒤 0.51.0으로 내려가도 동작이 같다.
- 실패 경로: `canon.yaml`을 읽을 수 없거나 YAML이 아니면 지금처럼 종료 코드 2이고 아무것도 쓰지 않는다. `plans:` 키를 안전하게 더할 수 없는 모양이면 migrate 전체를 `CONFIG_INVALID`, 사유 `CANON_YAML`, 종료 코드 2로 거절하고 다른 단계도 쓰지 않는다. 편집한 글을 다시 읽은 값이 의도한 변경과 다를 때가 그 경우다. 미리보기와 commit이 같은 답을 낸다. 0.51.0의 저장 설정 편집이 쓰는 거절과 같다.
- 기본값이 돌아오지 못하게 하는 시험: `plans:` 없는 `canon.yaml`과 `openspec/changes/<change>/proposal.md`, `tasks.md`를 가진 fixture에서 `tasks done`이 거절되고, 외부 brief 읽기가 `proposal.md`를 찾지 못하고, 소스 목록이 `.canon/changes/`만 낸다. 0.51.0의 시험 `gate_task_compat_default_resolves_openspec_at_repo_when_plans_is_absent`는 반대를 단언하므로 지운다.

### F4 `skills-install`: 다른 provider 디렉터리를 가리키는 `skills` 링크(#181)

- 지금: 선택한 provider의 투영 경로(`<provider 뿌리>/skills/canon/<파일>`)의 어느 구성 요소든 심볼릭 링크면 설치가 실패한다. 답은 `SKILLS_FAILED`, `refused: false`, 종료 코드 1이다. 아무것도 쓰지 않았는데 실패로 분류되고 hint가 원인과 무관하다.
- 받아들이는 배치는 하나다. 선택한 provider의 `skills` 디렉터리(`.claude/skills`, `.agents/skills`, `.omp/skills`, `.pi/skills`) 자체가 심볼릭 링크이고, 그 링크를 끝까지 푼 실제 경로가 저장소 안에 있으며 canon의 네 provider 가운데 다른 하나의 `skills` 디렉터리와 같은 경우다. 가리키는 provider가 선택되었는지는 묻지 않는다(질문 6). bard는 `claude`와 `omp`만 선택했고 링크는 codex의 자리를 가리킨다.
- 설치는 선택한 provider마다 `skills` 디렉터리를 풀어 실제 투영 뿌리를 구하고, 같은 실제 뿌리에는 한 번만 쓴다. 두 provider가 한 뿌리를 가리키면 파일은 한 벌이다. 실제 뿌리를 구하는 계산은 한 곳에 두고 설치, 점검, doctor, `ownedPaths`, lock의 `files`와 `retained_files`, 고아 파일 찾기가 모두 그 결과를 쓴다. 키가 속하는 provider는 그 키의 실제 뿌리에 닿는 선택된 provider다. 선택된 provider가 링크로 닿는 뿌리의 키는 그 뿌리의 원래 provider가 선택되지 않았어도 `files`에 들고 `retained_files`에는 들지 않는다. 그래서 같은 배치의 둘째 설치는 아무 파일도 쓰지 않고 lock의 바이트가 첫 설치와 같다.
- 기록: install lock의 `files` 키는 실제 경로(`.agents/skills/canon/SKILL.md`)다. git이 추적하는 경로와 같아야 `ownedPaths`와 formatter 제외 목록이 실제 파일을 가리킨다. `providers`는 선택한 provider 그대로다. lock에 새 선택 멤버 `links`가 생긴다. 원소는 `{provider, path, target}`이고 `path`는 링크(`.claude/skills`), `target`은 실제 디렉터리(`.agents/skills`)다. 두 provider를 모두 선택했으면 `providers`에 둘 다 있고 `files`는 한 벌이며 `links`가 링크 쪽 provider를 적는다. 링크가 없으면 멤버를 쓰지 않고 lock은 0.51.0과 바이트가 같다.
- 출력: `skills-install`과 `skills-check`의 보고서에 같은 모양의 선택 멤버 `links`가 더해진다. `ownedPaths`는 실제 뿌리의 glob을 한 번 낸다. `skills-check`의 `statuses[]`는 provider마다 한 줄이고 `path`는 실제 경로다. `skills-doctor`는 선택한 provider의 링크로 닿는 투영을 "선택하지 않은 provider의 남은 투영"으로 세지 않는다.
- 검사 순서(쓰기 전이고 하나라도 걸리면 아무것도 쓰지 않는다): (1) provider 뿌리(`.claude`)는 링크가 아니다. (2) `skills`가 링크면 실제 경로를 구한다. 저장소 뿌리도 한 번 실제 경로로 풀어서 실제 경로끼리 비교한다. 저장소에 닿는 경로의 조상이 링크여도(macOS의 `/var`) 판정이 같다. 끊어졌거나 순환하거나, 저장소 밖이거나, 네 provider의 `skills` 디렉터리가 아니면 거절한다. (3) 실제 뿌리 아래의 `canon` 디렉터리와 그 아래 모든 구성 요소와 잎 파일은 링크가 아니다. (4) 링크의 대상 경로의 구성 요소(`.agents`, `.agents/skills`)도 링크가 아니다. 링크는 한 단계만 받는다.
- 거절: 새 오류 코드 `SKILLS_TARGET_INVALID`다. 조건은 `INVALID`, `refused: true`, 종료 코드 2, 재시도 불가다. 사유는 셋이다. `SYMLINK_LEAF`는 잎 파일이나 `canon` 아래 구성 요소가 링크일 때, `SYMLINK_OUTSIDE`는 실제 경로가 저장소 밖이거나 풀 수 없을 때, `SYMLINK_UNMANAGED`는 저장소 안이지만 provider의 `skills` 디렉터리가 아니거나 provider 뿌리나 대상 경로가 링크일 때, 그리고 0.51.0이 이미 거절하는 저장소 디렉터리 자체가 링크일 때다. hint는 받아들이는 배치를 적고 `error.field`는 없다. 링크의 경로는 canon이 저장소에서 읽은 값이어서 문구에 적는다(질문 2의 기준에서 입력이 아니다). `skills-check`와 `skills-doctor`는 받아들이는 배치를 같은 계산으로 풀고, 받아들이지 않는 링크에서는 0.51.0과 같이 답한다. install lock과 `canon.yaml`이 링크일 때의 거절도 이 코드의 `SYMLINK_LEAF`로 옮긴다.
- 같은 설치를 쓰는 다른 명령: `canon init`과 `canon migrate`의 skill stub 재설치가 같은 설치 함수를 부른다. 둘 다 받아들이는 배치를 같은 계산으로 받는다. 받아들이지 않는 링크에서 `canon init`의 미리보기는 `SKILLS_TARGET_INVALID`(위의 사유, `refused: true`, 종료 코드 2)로 답한다. `canon.yaml`을 쓴 뒤의 `canon init`은 0.51.0의 규칙대로 `INIT_INCOMPLETE`로 답하고 사유가 `SKILLS_TARGET_INVALID`다. 0.51.0은 두 경우 모두 `SKILLS_FAILED`다. `canon migrate`는 계획을 세울 때 그 링크를 만나면 `SKILLS_TARGET_INVALID`, 종료 코드 2로 거절하고 아무것도 쓰지 않는다. 오류 registry에서 이 코드를 선언하는 operation은 `skills-install`, `init`, `migrate`이고, `init-check`가 같은 계획을 세우면 그것도 든다. `INIT_INCOMPLETE`의 사유에 `SKILLS_TARGET_INVALID`가 더해진다.
- 바꾸지 않는 것: bundle 자체에 든 링크의 거절, 쓰기 권한의 사전 점검(`WRITE_DENIED`, `WRITE_INVALID`), 선택하지 않은 provider의 투영을 건드리지 않는 규칙, 이전 lock이 증명하는 파일만 지우는 규칙. canon은 링크를 만들거나 지우지 않는다.
- 링크가 사라진 뒤: `.claude/skills`를 실제 디렉터리로 바꾸면 `skills-check`가 `manifestOk: false`와 `missing`을 내고 다음 설치가 `.claude/skills/canon/`에 쓴다. 옛 실제 뿌리(`.agents/skills/canon/`)의 파일은 지우지 않는다. 그 뿌리에 닿는 선택된 provider가 없으면 0.51.0의 규칙대로 선택하지 않은 provider의 투영이 되어 `retained_files`에 남고 `skills-doctor`가 남은 투영으로 센다. codex도 선택되어 있으면 codex의 `files`로 남는다.

### F5 `canon migrate`가 고치는 scaffold 주석(#182)

- 지금: `canon init`이 `canon.yaml`에 쓰는 주석은 릴리스마다 바뀌었는데 `canon migrate`는 기존 저장소의 주석을 고치지 않는다. 0.51의 brief는 그 주석을 "사용자의 바이트"로 보고 고치지 않는다고 적었다. 이 변경은 "canon이 내보낸 바이트 그대로인 줄은 canon의 줄"로 그 판단을 좁힌다.
- 표 하나: canon이 내보낸 scaffold 주석 줄의 이력을 코드의 표 한 곳에 둔다. 행은 옛 줄들과 지금 줄들의 짝이다. `canon init`은 표의 지금 줄을 쓰고 migrate는 옛 줄을 지금 줄로 바꾼다. 0.52의 표는 아래 다섯 행에서 시작한다. 태그 여섯 개(0.16.0, 0.28.0, 0.47.0, 0.48.1, 0.49.0, 0.50.0)의 `init`이 쓴 주석을 0.51.0과 비교해 얻었다. 구현자는 나머지 태그가 같은 자리에 내보낸 줄을 찾아 표에 더한다. 0.16.0의 `canon divergence stage` 줄이 그 예다. 표 안의 `\|`는 `|` 한 글자다. 표의 줄은 그 태그의 `init.rs`가 쓰는 문자열 그대로이고 끝에 공백이 없다. 표의 표기와 소스가 다르면 소스가 맞다.

| # | 옛 줄(내보낸 릴리스) | 지금 줄 | 바꾼 릴리스 |
| --- | --- | --- | --- |
| 1 | ``# `.canon/hot.db` (never committed), every other kind in `.canon/ledger/`.`` (0.47부터 0.50까지) | ``# `.canon/progress.db` (never committed), every other kind in `.canon/ledger/`.`` | 0.51 |
| 2 | ``  # `canon task done` flips a task's checkbox in their tasks.md.`` (0.48까지) | ``  # `canon tasks done` flips a task's checkbox in their tasks.md.`` | 0.49 |
| 3 | ``  # Staged writes (`canon evidence add`, `canon finding add\|close`,``와 다음 줄 ``  # `canon divergence add`) promote in the same run. `manual` keeps`` (0.48까지) | ``  # Staged writes (`canon evidence add`, `canon findings create\|close`,``와 ``  # `canon divergences add`) promote in the same run. `manual` keeps`` | 0.49 |
| 4 | `` #   # `canon brief approve`, `canon policy approve`, `canon divergence accept` `` (0.48까지) | `` #   # `canon briefs approve`, `canon policy approve`, `canon divergences accept` `` | 0.49 |
| 5 | ``  # canon's own changes live in .canon/changes/<slug>/ (`canon change``와 다음 줄 ``  # new` writes brief.md there); every reader reads them`` (0.51까지) | `canon changes create`를 적은 두 줄. 줄 나눔은 구현자가 정해 표에 적는다 | 0.52 |

- 5행은 0.51.0의 `canon init`이 아직 내보내는 낡은 철자다. 0.49가 `canon change new`를 `canon changes create`로 바꾸면서 이 주석을 놓쳤다. 0.52의 `init`이 새 줄을 쓰고 표가 옛 두 줄을 갖는다.
- 일치 규칙: 줄 끝 문자(`\n`, `\r\n`)를 뺀 줄의 바이트가 표의 옛 줄과 같을 때만 바꾼다. 공백 하나가 달라도 바꾸지 않는다. 여러 줄 행은 줄들이 그 순서로 붙어 있을 때만 바꾼다. 줄 끝 문자는 원래 것을 지킨다. 같은 옛 줄이 파일에 여러 번 있으면 모두 바꾼다.
- 다른 줄은 한 바이트도 바뀌지 않는다. 주석 단계는 `canon.yaml`의 값을 바꾸지 않는다. 한 번의 migrate가 여러 단계로 `canon.yaml`을 고치면(F3의 항목, 기존의 `skills.providers`와 저장 설정) 모든 편집을 합친 글을 한 번 다시 읽어, 값이 모든 단계가 의도한 변경과 같을 때만 쓴다. 주석만 바뀌므로 값이 다르면 결함이고, F3과 같이 `CONFIG_INVALID`, 사유 `CANON_YAML`, 종료 코드 2로 거절한다.
- 미리보기: 바꿀 줄마다 줄 번호, 옛 줄, 새 줄을 계획의 한 항목으로 낸다. 계획의 digest가 이 편집을 덮는다. 바꿀 줄이 없으면 이 단계는 계획에 나오지 않는다. 0.51의 migrate를 이미 끝낸 저장소에서도 주석 줄이 남아 있으면 이 단계가 계획에 나온다.
- 원격 모드: 원격 모드의 `canon migrate`는 0.51.0과 같이 진행 상태 파일의 이동만 한다. 이 단계와 F3의 단계는 원격 모드에서 돌지 않고, 옮길 파일이 없을 때의 `REMOTE_OPERATION_UNSUPPORTED`도 그대로다(질문 12). 원격 모드의 migrate는 backup을 만들지 않아서 `canon.yaml`을 고치면 `migrate-revert`로 돌릴 수 없다. 조사한 21개 저장소는 모두 local 모드다. 원격 모드 저장소의 담당자는 CHANGELOG의 Upgrading 절이 적은 줄을 손으로 고친다.
- 되돌리기: `canon migrate-revert`가 `canon.yaml`을 migrate 전의 바이트로 돌린다.
- 실패 경로: 손으로 고친 줄(끝에 말을 덧붙인 줄, 들여쓰기를 바꾼 줄)은 그대로이고 계획에도 나오지 않는다. `canon.yaml`에 commit하지 않은 변경이 있어도 단계는 돈다. 0.51.0의 `canon.yaml` 편집들과 같이 migrate가 고치기 전의 파일을 backup에 복사하고 `migrate-revert`가 그 바이트로 돌린다.
- 표가 낡지 않게 하는 시험: 표의 지금 줄이 모두 `canon init`이 쓰는 `canon.yaml`에 있고 옛 줄은 하나도 없다. 저장소의 옛 fixture(`v0_48`의 `canon.yaml`)에 migrate를 돌리면 옛 줄이 남지 않는다.

## Acceptance

==**시나리오는 아래 표의 순서로 둔다.**== id는 구현자가 `canon scenarios create`로 만든다. 모든 시나리오는 기계가 읽는 값(코드, 사유, 종료 코드, `field`, 멤버의 유무, 파일의 바이트, 개수)만 단언하고 문구는 단언하지 않는다.

| 흐름 | 시나리오(성공) | 실패 경로 |
| --- | --- | --- |
| F1 | 빈 저장소의 `canon status --json`의 명령 수가 CI가 시험에 쓰는 빌드에서 5.0억 이하, release 빌드에서 2.5억 이하이고 측정값이 evidence에 묶여 있다. `canon schema`의 답과 `docs/cli/canon.cli.json`이 고치기 전과 바이트가 같다. 구조 단계의 tree, collection 문서, operation 문서, 두 registry가 전체 카탈로그의 것과 같다. 고친 뒤의 PR에서 offline 잡이 70분 안에 끝나고 그 실행의 주소가 evidence에 묶여 있다 | 명령 수 점검의 판정 함수에 한도보다 큰 측정을 주면 실패를 낸다. 한도 파일이 없거나 callgrind의 출력에서 명령 수를 읽지 못하면 점검이 실패한다. F1의 commit에서 없는 명령과 모르는 옵션의 거절은 0.51.0과 바이트가 같다 |
| F2 | 검사기 0.9.0의 `atip check --level L2 --deep`이 0.52.0의 바이너리와 픽스처로 종료 코드 0이다. 측정 2가 지목한 규칙이 통과한다. 모든 operation에 표식 문자열을 값(틀린 타입의 값, 규칙에 어긋난 값, 남는 operand, 없는 명령 단어)으로 보내서 틀의 거절(`INPUT_INVALID`, `OPERATION_NOT_FOUND`, `CURSOR_INVALID`, `SKILL_NOT_FOUND`)을 받으면 답의 어디에도 그 문자열이 없다. 모르는 키와 모르는 옵션의 이름으로 보내면 `error.field`의 포인터에만 있다 | `STORAGE_MIGRATION_REQUIRED`의 `received`는 `.canon/hot.db`다. `SKILL_NOT_FOUND`는 `received`가 없고 `expected`가 guide id 전부다. `CURSOR_INVALID`의 hint에 `operation`과 `arguments`가 없다. canon 서버의 401은 세 갈래(자격 증명 없음, CI 토큰 거절, handler의 Forgejo 토큰 거절) 모두 `Accept-Query`가 없다. 버전을 적은 곳이 하나라도 다르면 시험이 실패한다 |
| F3 | `plans:`가 없고 `openspec/changes/`에 change 둘(하나는 `archive/` 아래)이 있는 fixture에서 `canon migrate`의 미리보기가 `plans.sources`에 쓸 항목을 내고 아무것도 쓰지 않는다. commit 뒤 `canon.yaml`에 그 항목이 있고 다른 줄은 바이트가 같으며, `tasks done`이 그 소스의 task를 찾는다. 둘째 실행은 할 일이 없다. `migrate-revert` 뒤 `canon.yaml`이 처음의 바이트다 | migrate 전의 같은 fixture에서 `canon tasks done 1 --parent <change>`가 `TASK_NOT_FOUND`, 종료 코드 2이고 `tasks.md`가 바뀌지 않으며, 외부 brief 읽기가 `proposal.md`를 찾지 못한다. 그 외부 change를 채택한 주제의 시나리오에 `evidence add`가 brief 보류 없이 기록되고, migrate의 commit 뒤에는 0.51.0과 같이 보류된다. `plans: {sources: []}`인 fixture는 migrate가 건드리지 않는다. `openspec/changes/`가 비어 있으면 항목을 쓰지 않는다. `plans:`가 없고 `openspec/changes/`에 canon이 만든 change만 있는 fixture에서는 그 change가 `.canon/changes/`로 옮겨지고 소스 항목은 쓰이지 않는다 |
| F4 | `.claude/skills -> ../.agents/skills`이고 `skills.providers: [claude, omp]`인 fixture에서 `skills-install`이 종료 코드 0이고 `.agents/skills/canon/`에 한 벌을 쓴다. lock의 `files` 키가 실제 경로이고 `links`가 `[{provider: claude, path: .claude/skills, target: .agents/skills}]`다. `skills-check`가 `clean: true`다. `[claude, codex]`를 선택하면 파일은 한 벌이고 `providers`에 둘 다 있다. 링크가 없는 fixture의 lock은 0.51.0과 바이트가 같다. 링크 fixture의 둘째 `skills-install`은 아무 파일도 쓰지 않고 lock의 바이트가 같다. 같은 링크 배치에서 `canon init`이 종료 코드 0이고 한 벌을 쓴다. 링크를 실제 디렉터리로 바꾼 뒤의 설치는 `.claude/skills/canon/`에 쓰고 `.agents/skills/canon/`의 파일을 지우지 않으며 그 키가 lock의 `retained_files`에 있다 | `.claude/skills/canon/SKILL.md`가 링크면 `SKILLS_TARGET_INVALID`, 사유 `SYMLINK_LEAF`, `refused: true`, 종료 코드 2다. `.claude/skills`가 저장소 밖을 가리키면 `SYMLINK_OUTSIDE`, 저장소 안의 다른 디렉터리(`docs/skills`)를 가리키면 `SYMLINK_UNMANAGED`다. 세 경우 모두 어떤 파일도 생기거나 바뀌지 않는다 |
| F5 | 0.50의 scaffold 주석을 가진 `canon.yaml`에서 migrate의 미리보기가 1행의 줄 번호와 옛 줄과 새 줄을 내고, commit 뒤 그 줄이 `.canon/progress.db`를 적으며 다른 줄은 바이트가 같다. 0.48의 scaffold에서는 1~5행이 모두 바뀐다. `\r\n` 파일은 줄 끝이 그대로다. 둘째 실행은 할 일이 없다 | 옛 줄 끝에 말을 덧붙인 줄과 들여쓰기를 바꾼 줄은 바뀌지 않고 계획에 나오지 않는다. 3행의 두 줄 사이에 다른 줄이 끼어 있으면 바꾸지 않는다 |

- 모든 표면에 실패 사례가 있고 시나리오마다 evidence와 다른 행위자의 review가 있다. `canon gate check`가 깨끗하다.
- 절차: 이 변경은 feature다. `canon briefs check`가 종료 코드 0이다. 독립 플랜 리뷰가 `approve`이고 열린 P0, P1이 없으며 최신 digest에 묶여 있다. 승인은 journey가 한다. 깨짐이 있어서 위임 승인의 범위 밖이다. 릴리스 전에 `just atip-deep`을 한 번 돌린다.
- commit 순서(commit마다 시험이 통과한다): (0) F1, (1) F2의 버전 고정과 `received` 제거, (2) F3, (3) F4, (4) F5, (5) 문서와 CHANGELOG. F1을 먼저 하면 뒤의 commit들의 시험이 빨라지고 F1의 "출력이 바이트까지 같다"를 F2의 변화와 섞지 않고 확인한다.
- 되돌리는 방법: 0.51.0 바이너리를 다시 설치한다. migrate가 쓴 `plans.sources` 항목과 주석은 0.51.0이 그대로 읽는다. `links`가 든 install lock은 0.51.0이 그 멤버를 무시하고 읽지만 링크 배치의 설치는 다시 실패한다.

## Questions and assumptions

### 선례와 버린 대안

"확인"은 이 세션에서 출처를 읽은 것이고 "기억"은 읽지 않고 적은 것이어서 구현 전에 확인한다.

| 흐름 | 선례 | 출처 | 가져온 것 | 버린 것과 이유 |
| --- | --- | --- | --- | --- |
| F1 | clap의 `try_get_matches_from_mut`: 만든 명령 트리를 소비하지 않고 다시 푼다 | 확인(clap_builder 4.6.0 소스) | 예시를 풀 때 트리 한 벌을 다시 쓴다 | 없음 |
| F1 | canon 0.42 `canon-0-42-test-cost`: nextest는 시험마다 프로세스를 띄워 시험 시간의 합이 `cargo test`의 4.4배였고 보류했다 | 확인(brief) | 원인을 재서 없앤다 | 이슈의 둘째 안(nextest 분할과 matrix)을 버린다. 비용을 나눌 뿐 없애지 않고 러너 시간을 더 쓴다 |
| F1 | canon 0.29의 `bench-shape`: 벽시계 대신 러너의 속도와 무관한 값을 판정한다. 0.44의 brief는 같은 트리의 시험이 러너에 따라 1,013초와 654초였다고 적었다 | 확인(`test.yml`, brief) | 러너와 무관한 값으로 판정한다 | CPU 시간의 비. `status`와 `schema`의 비용이 같아서 비로는 이 원인을 잡지 못한다(측정 1). 초 단위의 절대 기준도 버린다. 러너의 CPU가 1.9배까지 다르다 |
| F1 | rustc의 성능 측정(rustc-perf)과 SQLite의 측정: 벽시계 대신 실행한 명령 수를 주된 값으로 쓴다. 잡음이 작다 | 기억 | 명령 수의 한도를 CI에서 판정한다 | 캐시 적중이나 벽시계까지 재는 일. 이 변경이 막으려는 것은 계산량의 회귀다 |
| F1 | Cargo의 프로파일 재정의(`[profile.dev.package."*"]`): 의존 크레이트만 최적화하고 자신의 크레이트는 디버그로 둔다. Bevy의 설치 안내가 같은 설정을 권한다 | 기억 | dev 프로파일에서 의존 크레이트만 `opt-level = 2` | canon의 크레이트까지 최적화하는 일. 디버그 단언과 증인 기록이 시험에서 빠진다 |
| F1 | 명령을 푼 뒤에 그 명령의 정의만 만드는 CLI(click의 lazy group 등) | 기억 | 호출이 읽는 부분(구조)만 만들고 읽지 않는 부분(보고서 스키마)은 만들지 않는다 | 호출된 operation 하나의 명세만 만드는 안. atip 크레이트의 요청 처리가 카탈로그 전체를 받는다. 카탈로그를 빌드 때 만들어 바이너리에 넣는 안과 디스크 캐시도 버린다. 생성물과 코드가 두 벌이 되거나 무효화할 상태가 생긴다 |
| F1 | 제한 시간만 올리기, 시험용 canon 전체를 최적화 빌드로 바꾸기 | 이슈 #180 | 없음 | 앞의 것은 원인을 가린다. 뒤의 것은 디버그 빌드만 남기는 증인 기록(`CANON_WITNESS_DIR`)과 canon의 디버그 단언을 시험에서 뺀다 |
| F2 | ATIP-0006@2.0, ATIP-0002@3.0, ATIP-0028@2.1, ATIP-0052@3.0과 검사기의 `L0.no-echo` | 확인(명세, `CHANGES.md`, 검사기 소스) | 규칙 그대로 | 없음 |
| F2 | Stripe API의 오류 객체: 틀린 인자의 이름(`param`)을 주고 값은 주지 않는다 | 기억(검색 결과의 발췌만 읽었다) | 위치와 규칙으로 고치게 한다 | 값을 그대로 되돌려주는 방식(Kubernetes API의 `Invalid value: "x"`, 기억). 로그와 모델의 문맥으로 비밀이 샌다 |
| F2 | canon 0.49의 결정 `MEM-VIV-2612-0121-0`: 고를 수 없는 경로는 `/fields/<index>`로 가리킨다 | 확인(팀 메모리) | 포인터가 원소를 가리키므로 값이 없어도 호출자가 찾는다 | 없음 |
| F3 | Terraform 0.13의 `0.13upgrade`: 암묵이던 provider 출처를 설정 파일에 명시한 줄로 써 준다 | 기억(업그레이드 안내의 제목과 발췌만 읽었다) | 한 번 돌리는 명령이 암묵 기본값을 명시한 설정으로 바꾼다 | Terraform은 `hashicorp/` 이름 공간의 암묵 기본값을 남겼다. canon은 남기지 않는다 |
| F3 | canon 0.47(낡은 저장 설정 키를 migrate가 고친다), 0.51(`hot.db`의 별칭 없는 이름 바꾸기), commit `71ed1898f`(`sources: []`만 고치고 기본값을 남겼다), 교훈 `MEM-VIV-2612-0359-7` | 확인(CHANGELOG, brief, 이슈 댓글, 팀 메모리) | 기본값과 문서와 시험을 한 변경에서 지우고, 기본값이 돌아오면 실패하는 시험을 둔다 | git 2.0의 `push.default`처럼 경고 기간을 두는 전환(기억). 이중 경로다 |
| F4 | vercel-labs/skills: 한 벌을 canonical 디렉터리에 두고 agent 디렉터리를 그 링크로 만든다. `--copy`는 agent마다 복사한다 | 확인(`docs/commands.md`) | agent의 `skills` 디렉터리가 canonical을 가리키는 링크면 같은 설치 대상으로 본다 | canon이 링크를 만드는 일. canon은 provider마다 파일을 쓰고 저장소의 배치를 바꾸지 않는다 |
| F4 | rsync `--keep-dirlinks`, GNU tar `--keep-directory-symlink`: 받는 쪽의 디렉터리 링크를 디렉터리로 다룬다 | 기억(man 페이지의 위치만 확인) | 디렉터리 링크를 따라가 쓴다 | 어느 링크든 따라가는 일. canon은 알려진 디렉터리 하나의, 저장소 안의, canon이 쓰는 자리를 가리키는 링크만 받는다 |
| F4 | canon의 `ARTIFACTS_STORE_INVALID`: 실제 디렉터리가 아닌 저장 자리를 `INVALID`, `refused: true`로 거절한다 | 확인(오류 registry) | 새 코드의 조건과 종료 코드 | `WRITE_INVALID`에 사유를 더하는 안. 그 코드는 "디렉터리가 없거나 디렉터리가 아니다"로 정의되어 있다 |
| F4 | Linux `openat2`의 `RESOLVE_BENEATH`, Rust의 cap-std: 경로 풀기를 뿌리 아래로 묶는다 | 기억 | 없음 | 검사와 쓰기 사이의 바꿔치기를 막는 일. canon의 다른 쓰기와 같은 수준을 유지한다(위험에 적는다) |
| F5 | dpkg의 conffile: 설치된 파일이 이전에 내보낸 판과 같으면 새 판으로 바꾸고, 사용자가 고쳤으면 남긴다 | 기억(Debian Policy의 해당 부록 위치만 확인) | "내보낸 바이트 그대로일 때만 바꾼다" | 파일 단위의 판정. `canon.yaml`은 사용자의 설정과 scaffold 주석이 한 파일에 있어서 줄 단위로 한다 |
| F5 | vercel-labs/skills의 `update --prune`: 설치된 사본이 원본과 정확히 같을 때만 지운다 | 확인(`docs/commands.md`) | 같은 규칙 | 없음 |
| F5 | canon 0.17의 migrate: canon이 쓴 scaffold와 바이트가 같은 `proposal.md`만 옮긴다. 0.51의 migrate: `.gitignore`에서 canon이 쓴 그 줄만 바꾸고 줄 끝을 지킨다. 0.50의 F4: 옛 철자 표 한 곳에서 거절과 문서를 만든다 | 확인(소스, brief) | 줄 단위의 일치, 줄 끝 유지, 표 한 곳 | 주석 안의 옛 철자를 정규식으로 찾아 바꾸는 안. 사용자가 쓴 문장을 고친다 |

### journey가 정할 것

깨짐과 정책에 닿는 항목이다. 각 항목의 기본은 답이 없을 때 구현이 따르는 값이다.

- 질문 1: atip 크레이트를 0.8.0으로 올릴지? 기본은 0.8.0으로 올린다. 이슈 #176은 0.7을 적었지만 그 뒤에 0.8.0이 검사기 0.9.0과 함께 나왔다. canon에 보이는 차이는 canon 서버가 내는 OpenAPI 문서의 `discriminator`뿐이다(분류 표 7번). 대안은 0.7.0이다. 그러면 서버의 OpenAPI 문서가 검사기 0.9.0이 기대하는 파생(ATIP-0052@3.0)과 다르다. 지금 CI는 서버의 HTTP 표면에 검사기를 돌리지 않으므로 실패하지는 않는다.
- 질문 2: `received`를 남기는 기준을 "canon의 상수와, 서버나 install lock이 스스로 밝힌 값"으로 정하고 F2의 표대로 빼도 되는지? 기본은 그렇게 한다. ATIP-0006은 도구 자신의 거절에 `received`를 허락하지만 값이 비밀이 아님을 도구가 알아야 한다. 인자와 설정에서 온 값은 canon이 알 수 없다. 대안은 검사기가 지목한 거절과 크레이트의 거절만 고치고 canon 자신의 코드는 그대로 두는 것이다. 그러면 깨짐이 분류 표의 4번만큼 줄지만 URL과 id가 거절에 남는다. 문구는 기준이 다르다. 틀의 거절과 URL만 문구에서 값을 빼고, handler가 낸 거절의 문구는 형식을 통과한 id를 계속 적는다(F2). 문구까지 모두 빼는 것이 다른 대안이고 handler의 문구 전부를 고쳐야 한다.
- 질문 3: canon 서버가 요청 본문의 시간 제한(408, `BODY_TIMEOUT`)을 0.52에서 구현할지? 기본은 하지 않는다. 명세에서 선택(MAY)이고, 서버 앞의 ingress가 요청 시간을 제한한다. 공개 인스턴스를 낼 때 다시 본다.
- 질문 4: `plans:` 없이 `openspec/changes/`가 있는 저장소를 실행 중인 명령(`status`, `tasks done`)이 알아보고 `canon migrate`를 권할지? 기본은 권하지 않고 `canon migrate`만 그 배치를 안다. 실행 중인 명령이 `openspec/`을 들여다보면 journey가 세 번 지우라고 한 의존이 경고의 모양으로 남는다. 조사한 21개 저장소에 해당하는 곳이 없다. 대안은 0.49가 옛 retrieve hook에 한 것처럼 `status`가 경고와 `meta.next`의 `migrate`를 내는 것이다. 권하지 않으면 migrate를 돌리지 않은 저장소에서 외부 brief의 승인 보류가 알림 없이 풀린다(F3).
- 질문 5: `plans:`가 없고 옮긴 뒤 `openspec/changes/`에 남는 자료도 없는 저장소에 migrate가 `plans: {sources: []}`를 쓸지? 기본은 쓰지 않는다. 0.52에서 키가 없는 것과 빈 목록은 같은 뜻이다.
- 질문 6: 링크가 가리키는 provider를 선택하지 않은 배치(bard: `claude`와 `omp`만 선택, 링크는 codex의 자리)도 받을지? 기본은 받는다. 이슈의 인수 기준이 bard의 배치다. 그 자리는 canon이 codex를 위해 쓰는 자리여서 canon이 아는 경로다. 대안은 가리키는 provider도 선택해야 받는 것이고, 그러면 bard는 `skills.providers`에 `codex`를 더해야 한다.
- 질문 7: `links`를 install lock과 두 보고서에 새 멤버로 더해도 되는지? 기본은 더한다. 실제 경로의 `files` 키만으로는 `claude`를 선택했는데 `.claude/` 아래 키가 없는 lock을 읽는 사람이 이유를 알 수 없다. 대안은 멤버 없이 매번 디스크에서 다시 계산하는 것이다.
- 질문 8: 심볼릭 링크 거절의 코드를 `SKILLS_FAILED`(종료 1)에서 `SKILLS_TARGET_INVALID`(종료 2)로 바꾸는 깨짐을 받아들일지? 기본은 받아들인다. 이슈 #181이 `refused: true`를 요구하고, `refused`는 코드의 조건이 정하므로 `SKILLS_FAILED`로는 낼 수 없다. 종료 코드 1을 보고 다시 시도하던 스크립트는 종료 코드 2를 본다.
- 질문 9: migrate가 고치는 scaffold 주석을 이슈가 적은 한 줄(`hot.db`)에서 0.49의 명령 철자 세 행과 `canon change new`의 한 행까지 넓혀도 되는지? 기본은 넓힌다. 같은 규칙(내보낸 바이트와 같을 때만)이고 bard의 주석에 그 줄들이 남아 있다. 대안은 1행만 고치는 것이다.
- 질문 10: 0.52.0을 `### Breaking`으로 내고 분류 표의 깨짐 여섯 행을 그 절에 적는 데 동의하는지? 기본은 그렇게 한다.
- 질문 11: handler가 낸 401에서 `Accept-Query`를 빼는 일을 어디서 할지? 기본은 canon 서버에서 고친다. 서버가 handler의 401을 경로를 풀기 전의 401과 같은 길로 답해서 세 갈래가 한 곳을 지난다. ATIP-0037@4.0도 401을 경로가 정해지기 전 단계의 답으로 본다. 0.52는 atip의 새 릴리스를 기다리지 않는다. 크레이트의 `http` 모듈이 `MISSING`만 빼는 것은 atip 저장소에 이슈로 알린다. 대안은 크레이트의 수정을 기다려 그 버전으로 고정하는 것이다. 그러면 측정 2를 새 버전으로 다시 해야 하고 0.52가 그 릴리스에 묶인다.
- 질문 12: 원격 모드에서도 migrate가 F3과 F5의 단계를 돌릴지? 기본은 돌리지 않고 0.51.0의 규칙(원격 모드의 migrate는 진행 상태 파일의 이동만 한다)을 그대로 둔다. 조사한 21개 저장소에 원격 모드가 없다. 대안은 원격 모드의 migrate에 `canon.yaml`의 backup과 되돌리기를 더하고 두 단계를 돌리는 것이다. 그러면 `REMOTE_OPERATION_UNSUPPORTED`이던 호출의 일부가 성공으로 바뀐다.
- 질문 13: 구조 단계를 어디서 구현할지? 기본은 canon 안에서 한다. 구조 단계의 투영에는 보고서 스키마의 자리에 빈 객체 스키마를 넘기고, 그 카탈로그를 `schemas`를 내놓지 않는 타입으로 감싼다. 0.52는 atip의 새 릴리스를 기다리지 않는다. 대안은 atip 크레이트의 투영이 스키마 없이 구조만 만드는 API를 갖게 하는 것이다. 자리만 채운 값이 없어지지만 0.52가 그 릴리스에 묶인다.
- 질문 14: dev 프로파일에서 의존 크레이트를 최적화해도 되는지? 기본은 한다. 개발자의 첫 빌드가 느려지고(canon 바이너리의 첫 빌드가 샌드박스에서 62초에서 132초) 그 뒤의 시험과 호출이 빨라진다. 대안은 CI에서만 그 설정을 주는 것이다. 그러면 CI와 개발자의 빌드가 달라진다.

### 이슈와 다르게 정한 것

- #176의 인수 기준은 검사기 0.8.x이고 크레이트는 0.7이다. 이 brief는 그 뒤에 나온 검사기 0.9.0과 크레이트 0.8.0에 고정한다. 검사기 두 버전의 결과는 같다(측정 2, 질문 1).
- #181은 lock에 두 provider를 기록하라고 적었다. 이 brief는 `providers`를 선택한 그대로 두고 링크와 그 대상을 새 멤버 `links`에 적는다. bard의 lock에 `codex`는 나오지 않는다(질문 6, 7).
- #182가 옛 주석이 남았다고 적은 저장소는 atip, lots, pelago-site, vivid-ui다. 조사에서 옛 줄이 남은 곳은 archive, bard, lots, lute, pit-wall이다. atip과 vivid-ui는 그 뒤에 손으로 고쳤고 pelago-site는 코드 검색에 나오지 않아 읽지 못했다.
- #178의 댓글은 bard가 암묵 소스를 쓴다고 적었다. bard는 소스를 명시하고 있다(조사). #178의 인수 기준은 `openspec/changes/`가 있고 `plans:`가 없는 저장소에 migrate가 항목을 쓰는 것이다. 이 brief는 그 디렉터리에 change 자료가 남을 때만 쓴다. 비어 있거나 모두 옮겨지는 디렉터리에는 쓰지 않는다(질문 5).
- #180은 nextest 분할과 matrix를 둘째 안으로 적었다. 이 brief는 원인을 없애고 그 안을 버린다(선례 표).

### 가정과 위험

- 가정: 0.52.0은 `next/0.52`에서 `origin/main`(0.51.0) 위에 만들고 주제 `atip-contract`에 채택한다. 0.50과 같은 방식이다. `skills-install`과 plan 읽기의 시나리오가 다른 주제에 속하면 구현을 시작할 때 orchestrator가 그 주제에도 채택한다.
- 가정: F1의 기준(5.0억, 2.5억)은 실험 빌드의 측정값(4.2억, 2.0억)에 여유를 둔 값이다. 실험 빌드는 `meta.next`의 복제를 고치지 않았고 타입으로 감싸지도 않았다. 구현이 기준에 못 미치면 구현자가 프로파일을 붙여 멈추고 기준을 다시 정한다.
- 가정: callgrind의 명령 수가 GitHub 러너의 CPU 종류에 따라 얼마나 다른지는 재지 않았다. 같은 기계에서는 0.001% 안에서 같았다. libc가 CPU에 맞춰 고르는 루틴 때문에 몇 퍼센트 다를 수 있어서 한도에 여유를 뒀다. GitHub 러너에서 valgrind를 돌려 보지도 않았다. 러너에서 쓸 수 없으면 구현자가 멈추고 점검의 수단을 다시 정한다.
- 가정: 조사는 기본 브랜치의 `canon.yaml`만 읽었다. 코드 검색에 잡히지 않는 저장소와 개인 작업 폴더의 배치는 모른다. 그래서 F3의 migrate 단계는 해당하는 저장소가 나오지 않았어도 둔다.
- 가정: F4는 검사와 쓰기 사이에 링크를 바꿔치기하는 동시 공격을 막지 않는다. 대상은 사용자가 쓰기 권한을 가진 자신의 작업 폴더이고 canon의 다른 쓰기도 같은 수준이다.
- 가정: canon 서버의 401과 `Accept-Query`는 코드를 읽어 판단했고 서버를 띄워 확인하지 않았다. Acceptance의 시험이 확인한다.
- 위험: 러너의 CPU는 1.9배까지 다르다(측정 1). F1 뒤에도 잡의 시간은 실행마다 그만큼 흔들린다. 제한 시간은 느린 러너에서 잰 값의 세 배로 잡아야 한다.
- 위험: atip 명세는 아직 `draft`다. `atip/2`의 다음 개정이 다시 호환되지 않게 바뀌면 canon도 다시 깨져야 한다. 0.50의 brief가 적은 위험과 같다.
- 위험: 외부 change의 brief를 찾는 코드는 openspec 방언의 `proposal.md`만 안다. F3은 암묵 기본값만 지우고 이 한정은 그대로 둔다(Out of scope).

## Out of scope

- offline 잡을 nextest나 matrix로 나누는 일, canon 자신의 크레이트를 최적화해 시험하는 일, 카탈로그를 만들지 않고 답하는 길(operation 하나의 명세, atip 크레이트의 요청 처리 API 변경), no-network 단계의 namespace를 바꾸는 일, 러너의 종류를 고르는 일.
- 카탈로그를 빌드 때 만들어 바이너리에 넣는 일과 디스크 캐시.
- canon 서버의 요청 본문 시간 제한(질문 3), canon 서버의 HTTP 표면을 `atip check`로 검사하는 일, MCP binding.
- 외부 change의 brief 읽기가 openspec 방언의 `proposal.md`만 아는 한정을 푸는 일, `plans.sources`에 새 방언을 더하는 일, openspec과 superpowers의 읽기 자체.
- canon이 provider 디렉터리의 링크를 만들거나 지우는 일, provider 뿌리(`.claude`)나 `canon` 디렉터리 자체가 링크인 배치, 링크를 두 단계 이상 따라가는 일.
- scaffold 주석 밖의 `canon.yaml` 줄과 사용자가 쓴 주석을 고치는 일, 다른 scaffold 파일(`AGENTS.md`, hook)의 주석.
- 별칭, 두 철자를 함께 받는 동작, 경고 기간을 두는 전환.
- 기록의 필드 이름 `openspec_change_slug`를 바꾸는 일. 기록 스키마의 필드 이름이어서 바꾸려면 기록의 migrate가 따로 필요하다.
- 다른 저장소의 파일을 고치는 일. bard와 eevee의 `canon.yaml`과 링크는 각 저장소의 담당자가 0.52로 올릴 때 migrate와 설치로 바꾼다.

Approved: journey 2026-12-07T06:44:34Z — "journey approved in guillotine #312: option approve, all questions at defaults" (relayed by orchestrator canon-PER via guillotine) (brief sha256:dd76700d8ee7201a02adcc2cf5acecb780eea839e5d52b7d964356d747680639)
