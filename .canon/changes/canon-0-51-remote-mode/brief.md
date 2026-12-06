---
waive:
  - rule: "prose.length"
    section: "brief"
    reason: "서버, 배포물, CLI 계약, 이전, 호환 분류를 한 brief에서 구현자와 리뷰어가 대조한다"
  - rule: "prose.length"
    section: "detail"
    reason: "명령 열 개의 계약, 서버 연산, 오류 코드, 분류표를 빠짐없이 열거해야 구현자가 다시 조사하지 않는다"
  - rule: "prose.length"
    section: "acceptance"
    reason: "단계마다 점검과 실패 경로가 있어야 한다"
  - rule: "prose.length"
    section: "questions"
    reason: "질문과 가정을 한 곳에 두어야 승인자가 빠짐없이 본다"
  - rule: "prose.code-citation"
    section: "detail"
    reason: "명령, 연산 id, 오류 코드, 설정 키는 이 변경이 새로 만드는 대상의 철자 자체다"
  - rule: "prose.code-citation"
    section: "acceptance"
    reason: "점검은 명령, 코드, 설정 키의 철자를 그대로 대조한다"
  - rule: "prose.code-citation"
    section: "questions"
    reason: "질문과 가정은 명령과 키의 이름으로 적어야 오너와 구현자가 같은 것을 본다"
  - rule: "prose.paragraph-length"
    section: "acceptance"
    reason: "한 단계의 성공 점검과 실패 점검을 한 항목에 둔다"
  - rule: "prose.parenthetical"
    section: "detail"
    reason: "근거가 되는 설계 절과 실측 항목을 괄호로 적어야 리뷰어가 문장과 대조한다"
  - rule: "prose.parenthetical"
    section: "questions"
    reason: "질문과 가정마다 근거가 되는 설계 절, 실측 항목, 명령의 철자를 괄호로 적어야 오너가 대조한다"
  - rule: "prose.sentence-length"
    section: "detail"
    reason: "연산의 계약과 순서를 한 문장에 열거해야 구현자가 항목을 빼먹지 않는다"
  - rule: "prose.sentence-length"
    section: "acceptance"
    reason: "한 단계의 점검과 그 실패 경로를 한 문장에 묶어야 시나리오로 옮길 때 짝이 맞는다"
  - rule: "prose.paragraph-length"
    section: "detail"
    reason: "한 항목이 서버의 한 구성 요소와 그 규칙을 모두 적어야 한다"
---
# canon 원격 모드 1단계: 기록을 Forgejo 저장소에 두는 opt-in 저장 방식, 서버와 배포물, 양방향 이전, hot 이름을 progress로 바꾸는 이전

Source: forca-storage `projects/canon/2026-12-05-2026-12-05-remote-hosting/`의 `DESIGN.md`(3판), `DECISIONS.md`, 그 아래 `spike/REPORT.md`와 `spike/scripts/`, `spike/logs/`, 이름 목록 `rename-hot-cold-inventory.md`. canon `origin/main` `4b38d1808`(0.49.0)의 `canon.yaml`, `docs/cli/canon.cli.json`, `CHANGELOG.md`, `crates/canon-store/src/storage.rs`, `crates/canon-store/src/git.rs`, `crates/canon-model/src/paths.rs`, `crates/canon-cli/src/write_lock.rs`, `crates/canon-cli/src/migrate_storage.rs`, `crates/canon-cli/src/removed_028.rs`, `crates/canon-gate/scripts/canon-gate-pre-commit.sh`. 0.50은 `next/0.50`(`febd4a3ef`)에서 만들어지는 중이어서 이 변경은 0.50이 나간 뒤의 `main` 위에서 만든다. 이름 바꾸기의 범위는 0.50 트리(`febd4a3ef`)를 `git grep`한 837줄, 152개 파일이다.

## Intent

canon 0.49와 0.50은 기록을 작업 폴더의 `.canon/`에 두고 추적 파일을 제품 저장소에 commit한다. 그래서 기록만 바꾼 commit이 제품 이력을 크게 차지하고, 기록 전용 `[skip ci]` commit이 squash로 main에 실려 CI가 건너뛰어진 일이 세 번 있었으며, 다른 세션과 사람은 push된 commit만 볼 수 있다. 승상은 기록을 서버의 Forgejo 저장소로 옮기기로 정했다. 이 brief는 그 첫 릴리스를 정한다. 같은 릴리스에서 `hot`이라는 이름도 바꾼다(단두대 #237, #239). 서버의 이름 공간과 로컬 파일이 한 낱말을 쓰게 하려는 것이다.

## Desired outcome

- 설정 파일에 `storage.mode: remote`와 `remote:`를 적은 저장소가 원격 모드다. 적지 않은 저장소는 0.50과 같다.
- 원격 모드의 제품 저장소에는 `.canon/`의 추적 파일이 없고 `.canon/`은 기록 저장소의 사본이다.
- 기록을 쓰는 명령은 commit 하나를 만들어 바로 push하고, 서버에 닿지 않으면 아무것도 남기지 않고 실패한다.
- `canon gate check`는 서버의 최신 기록으로 판정하고, 기본 브랜치의 HEAD마다 반영 commit이 있어야 통과한다.
- 서버는 chart 또는 compose 파일 하나로 뜬다.
- ==**`canon remote enable`과 `canon remote disable`이 로컬과 원격 사이를 양방향으로 옮기고 기록 파일의 내용이 같음을 확인한다.**==
- 이 릴리스는 깨지는 릴리스다. 진행 상태 파일의 이름이 바뀌고 `canon migrate`가 옮긴다(F9).

## User flow

1. F1 운영자가 서버를 설치한다 → 준비 Job이 계정을 만든다 → `canon-server check`가 통과한다.
2. F2 조직 관리자가 원격으로 옮긴다 → `canon remote enable`의 미리보기를 보고 `--commit --plan-digest`로 올린다 → 전환 branch를 합치면 원격 모드다.
3. F3 개발자와 에이전트가 쓴다 → `canon remote login` 뒤 쓰기가 commit하고 push한다 → ==**서버에 닿지 않으면 쓰기는 실패하고 사본은 그대로다.**==
4. F4 제품 branch에서 일한다 → 같은 이름의 기록 branch에 `canon remote sync`와 `canon remote publish`를 쓴다 → branch마다 그 branch의 기록이 보인다.
5. F5 CI가 gate를 돌린다 → `canon remote exchange --from-ci`가 저장소 하나의 토큰을 받는다 → 같은 규칙으로 판정한다.
6. F6 기본 브랜치의 CI가 `canon remote land`로 반영한다 → gate가 반영 commit을 확인한다.
7. F7 조직 관리자가 로컬로 되돌린다 → `canon remote disable`의 branch를 합친 뒤 `canon remote archive`가 서버를 닫는다.
8. F8 기여자가 호환을 확인한다 → 분류표의 행마다 시험이 있다.
9. F9 기존 저장소의 사용자가 올린다 → `canon migrate`가 진행 상태 파일을 옮긴다 → 옛 이름은 거절된다.

## Step detail

### F1 서버 설치

0단계에서 Forgejo 17.0.2(공식 단일 바이너리, SQLite)를 샌드박스에 띄워 확인한 것이 이 단계의 근거다. DESIGN과 다르거나 DESIGN이 열어 둔 것은 표에 모았다. 표의 "반영"은 이 brief에서 그것이 들어간 곳이다.

| 실측 항목 | 결과 | DESIGN의 가정 | 반영 |
| --- | --- | --- | --- |
| (a) 관리자가 다른 계정의 토큰을 만들고 한 저장소로 좁힘 | 된다. 만든 토큰은 그 저장소에 push하고 같은 계정이 쓰기 권한을 가진 다른 저장소에서는 git이 403이다. 저장소 메타 정보(`GET /repos/…`)는 다른 저장소에서도 200이 나온다 | 맞음 | F1 토큰 교환, 아래 위험 |
| (a) 토큰 만료 | 생성 API는 만료 항목이 없고 `expires_at`을 주어도 무시한다 | 맞음(서버가 지운다) | F1 sweep |
| (b) 기본 브랜치 보호 | 허용 목록 밖의 일반 계정, CI 일반 계정, 사이트 관리자 모두 git과 API 쓰기가 거절된다. 허용된 계정도 강제 push는 거절된다. `apply_to_admins`는 push에 영향이 없다 | 맞음 | F1 bootstrap |
| (b) `progress/**` | 덧붙이기는 되고 강제 push와 push로 지우기는 모두의 것이 거절된다. 중첩된 이름(`progress/feat/deep/y`)도 걸린다 | 맞음 | F3 예약 이름 |
| (c) 보호된 `progress/…`를 관리 API로 지우기 | 안 된다. 토큰과 관리자 비밀번호 모두 403 `branch protected`이고 이름 바꾸기는 500이다. 규칙을 지우고, branch를 지우고, 규칙을 다시 만드는 세 단계만 된다. 20개를 지우는 동안 규칙이 없는 시간은 약 1초였다 | DESIGN은 확인하지 못한 것으로 둠 | 1단계는 `progress/…`에 쓰지 않으므로 정리가 없다. 정리의 절차는 질문 1 |
| (d) 한 번의 bootstrap | 호출 6번, 0.3초. 다시 돌리면 같은 결과다. 보호 규칙을 협업자보다 먼저 만들면 push 허용 목록이 빈 채로 저장된다. 빈 저장소에는 아무나 처음 push한 branch가 기본 branch가 된다(`feat/x`가 `main` 대신 기본 branch가 됨). API로 `main`에 첫 commit을 먼저 만들면 막힌다 | DESIGN의 나열 순서가 틀림. 빈 저장소의 기본 branch는 DESIGN에 없던 위험 | F1 bootstrap의 순서 |
| (e) 쓰기 한 번 | git의 push만 재면 loopback에서 0.57~0.84초(load가 낮을 때, 한 번씩 잼). fetch, commit, push 전체는 load 2.5~8에서 중앙값 1.0초(n=20), load 4~6에서 중앙값 1.9초에 p90 2.6초(n=20)였다. 같은 branch에 쓰는 세션 넷이 겹치면 40건에 30초이고 load 25~30에서는 132초였다 | 0.1~0.3초로 추정 | F3 오류, 질문 2 |
| (e) canon `.canon` 크기의 기록 저장소(pack 21~38 MiB) | 첫 clone 10~17초(대부분 파일 57,249개의 checkout이고 전송만이면 1~2초). `--depth 1`로 받아도 14~17초라 줄지 않는다. 이후 fetch는 0.1초 안팎. 서버 메모리는 유휴 125~210 MB, 작업 중 250~350 MB | 추정 없음 | F3 사본 확보, F5 CI는 전체 history를 받는다, chart의 메모리 요청 |

- **0단계의 이름.** 0단계의 시험은 진행 상태의 이름 공간을 `hot/**`라고 불렀다(`spike/`의 스크립트와 로그에 그대로 있다). 보호 규칙은 이름을 glob으로 받으므로 결과는 이름과 무관하다. 이 brief는 새 이름 `progress/**`로 적고, 적합성 검사가 새 이름으로 다시 확인한다.
- **배포물과 자리.** 서버는 canon 저장소의 workspace에 crate 하나(`canon-server`)로 둔다. chart는 `deploy/chart/canon-remote`, compose 파일은 `deploy/compose/`, 설치 문서는 `docs/remote/`에 둔다. 별도 저장소로 두지 않는다. 기록 배치와 commit 표기의 상수(F3)를 CLI, gate, 서버가 하나의 정의로 쓰고, 서버와 chart가 CLI와 같은 버전으로 같은 태그에서 나가야 하며, 적합성 검사가 CLI의 시험 자료를 그대로 쓰기 때문이다. 치르는 값은 workspace의 빌드와 CI가 늘고 release 작업에 이미지와 chart 게시가 더해지는 것이다. `canon-server`는 `canon-model`과 `atip`에만 의존하고 `canon-store`, `canon-gate`, `canon-cli`에는 의존하지 않으며 의존 방향을 시험이 지킨다. 별도 저장소는 `canon-model`을 게시해야 하고 두 릴리스 열차의 버전이 어긋난다. 이미지는 `ghcr.io/journeyworker/canon-server`, chart는 같은 계정의 OCI 저장소에 게시한다(질문 6).
- **이미지.** Rust 정적 바이너리 하나. 하위 명령은 `serve`, `prepare`, `check`, `sweep`, `backup`이다.
- **chart.** Forgejo의 공식 chart를 의존으로 두고 이미지 꼬리표를 `17.0.2`처럼 부 버전까지 고정한다. canon 서버 Deployment, `prepare` Job(Helm hook, 여러 번 돌려도 같은 결과), `sweep` CronJob(5분마다), `backup` CronJob(선택), Forgejo 설정 사전값을 더한다. DB는 기본 SQLite이고 바깥 Postgres 설정을 함께 둔다. 사전값은 쓰지 않는 저장소 기능(이슈, PR, 위키, 프로젝트, 패키지, Actions)을 끄고 가입을 닫는다. 이 끄기는 0단계에서 시험하지 않았다(REPORT의 "확인하지 못한 것"). 적합성 검사가 확인한다.
- **compose.** Forgejo와 canon 서버 두 서비스, 볼륨 하나, 비밀 값 파일 하나. 같은 설정 파일을 쓴다. TLS는 쓰는 쪽의 리버스 프록시가 맡는다.
- **설정 파일.** 1단계의 키는 `url`(canon 서버의 바깥 주소), `forgejo.url`(서버가 Forgejo에 닿는 주소), `forgejo.adminTokenFile`, `forgejo.ciAccount`, `forgejo.landAccount`, `owners: [...]`(허용하는 소유자이고 같은 이름의 Forgejo 조직), `ci: [{kind: github-actions}]`, `tokenTtl`(기본 1h), `enableTokenTtl`(기본 10m)이다. 로그인 원천과 할당량은 Forgejo 자신의 설정이고 canon 설정에 넣지 않는다.
- **`prepare`.** Forgejo의 관리자 계정(chart가 비밀 값에서 만든 것)으로 한 번만 로그인해 `write:admin`, `write:organization`, `write:repository`, `write:user` 범위의 관리 토큰 `canon-server`를 만들고 `forgejo.adminTokenFile`에 쓴다. CI 일반 계정과 반영 계정을 만들고, `owners`의 조직마다 조직과 `writers` 팀(저장소 쓰기, 모든 저장소 포함)을 만든다. 이미 있으면 건드리지 않는다. 다만 토큰 파일이 없는데 Forgejo에 `canon-server` 토큰이 있으면 지우고 다시 만든다(Forgejo는 토큰 값을 한 번만 보여 준다). 가입은 닫혀 있으므로 사람의 계정은 운영자가 Forgejo에서 만들어 `writers` 팀에 넣고, 조직 관리자는 조직의 `Owners` 팀 구성원이다. 사람은 Forgejo에 로그인해 `write:repository` 범위의 개인 토큰을 만들어 `remote login`에 준다. 서버(`serve`)는 관리 토큰만 갖고 비밀번호는 갖지 않는다. 관리 토큰에 `write:admin`이 빠지면 토큰 교환이 403이다(실측). 조직과 팀의 생성, 토큰 파일을 쓰는 Job의 권한은 0단계에서 시험하지 않았다(가정).
- **bootstrap(저장소 하나).** 호출 순서는 (1) 조직 아래에 비어 있는 저장소를 만든다(`auto_init` 없음, 기본 브랜치 이름은 `tokens.create`의 `defaultBranch`), (2) 관리 토큰으로 `canon-layout.json`(`{"layout": 1}`)을 기본 브랜치의 첫 commit으로 만든다(contents API. 보호 규칙이 걸리기 전에만 된다), (3) CI 일반 계정과 반영 계정을 협업자로 넣는다(사람의 쓰기는 조직의 `writers` 팀이 갖는다), (4) 기본 브랜치 보호(push 허용 목록은 반영 계정 하나, 관리자 포함, 강제 push 불가)를 만든다, (5) `progress/**` 보호(쓰기 권한자의 덧붙이기만)를 만든다, (6) 저장소의 기본 브랜치가 `defaultBranch`가 아니면 되돌린다. (4)를 (3)보다 먼저 하면 허용 목록이 비므로 순서를 바꾸지 않는다. (2)를 하지 않으면 누가 먼저 push한 branch가 기본 branch가 된다. 이미 있는 규칙은 PATCH로 맞춘다. 0단계는 (2)부터 (5)의 순서로 만든 저장소에서 쓰기 권한자의 `progress/…` push가 기본 branch를 바꾸지 않고 반영 계정의 fast-forward가 되는 것까지 확인했다(`02e`). 호출 수는 0단계의 6번보다 늘었고(협업자 둘, 확인 호출) 다시 재지 않았다. (6)의 되돌리기 호출은 시험하지 않았다.
- **연산(atip/2 HTTP, 표면 `v1`).**

| 연산 | effect, idempotency | 입력 | 출력 `data` | 오류 |
| --- | --- | --- | --- | --- |
| `server.get` | read | 없음 | `{id, version, layout: [1], surface: "v1", forgejoVersion}` | 없음 |
| `repositories.get` | read | `id`(`<owner>:<name>`) | `{id, defaultBranch, layout, exists, protections: {default, progress}, gitUrl}` | `REPOSITORY_NOT_FOUND` |
| `tokens.create` | write, appends | `repository`(`<owner>:<name>`), `defaultBranch`(조직 관리자 경로에서만, 저장소를 만들 때 필수), 자격 증명(`Authorization`: CI의 OIDC 토큰, 또는 `Forgejo-Token` 헤더의 조직 관리자 Forgejo 토큰) | `{id, token, account, repository, expiresAt}` | `AUTHENTICATION_REQUIRED`, `OWNER_DENIED`, `REPOSITORY_NOT_FOUND`, `REPOSITORY_CONFLICT`, `UPSTREAM_UNAVAILABLE`(재시도 가능) |
| `repositories.archive` | write, replay-safe | `id`(`<owner>:<name>`, 조직 관리자 자격 증명) | `{id, archived: true}` | `REPOSITORY_NOT_FOUND`, `AUTHENTICATION_REQUIRED`, `OWNER_DENIED` |

`id`의 `:`는 ATIP의 id 문자 집합에 `/`가 없어서 쓴다. Forgejo의 소유자 이름에는 `:`가 들어가지 못해 하나로 읽힌다. 토큰 이름 안의 `<owner>/<name>`은 이름이고 id가 아니다.

- **토큰 교환 규칙.** 공통: 토큰은 `write:repository`에 그 저장소 하나로 좁히고(실측한 `repositories` 항목), 이름은 `canon:<만료 unix 초>:<소유자>/<이름>:<무작위>`로 한다. 이 이름에 `:`, `/`가 들어가도 되는 것을 실측했다. 자격 증명이 검증에 실패하면(OIDC 토큰의 서명, `aud`, 만료가 맞지 않거나 Forgejo가 `Forgejo-Token`을 거절함) 401 `AUTHENTICATION_REQUIRED`이고 사유는 `INVALID` 또는 `EXPIRED`다. 검증은 됐으나 허용되지 않으면 403 `OWNER_DENIED`이고 사유는 소유자가 `owners`에 없을 때 `NOT_ALLOWED`, 조직 관리자 경로의 사용자가 조직의 `Owners` 팀이 아닐 때 `NOT_ORG_OWNER`다. 호출자는 앞의 경우 토큰을 새로 받고 뒤의 경우 조직 관리자에게 묻는다.
  - CI 경로(`Authorization`): OIDC 토큰의 `aud`는 서버의 `url`이고, `iss`는 GitHub Actions의 발급자이고, `repository_owner`가 `owners`에 있어야 한다. 요청한 저장소가 토큰의 `repository`와 같아야 한다. 저장소를 만들지 않는다. 없으면 `REPOSITORY_NOT_FOUND`다(CI는 제품의 기본 브랜치를 알려 주는 입력이 없다). `ref`가 `refs/heads/<기록 저장소의 기본 브랜치>`이고 `event_name`이 `push`이면 반영 계정, 그 밖에는 CI 일반 계정의 토큰을 내준다. 수명은 `tokenTtl`이다.
  - 조직 관리자 경로(`Forgejo-Token`): 서버가 그 토큰으로 사용자를 읽어 조직의 `Owners` 팀 구성원인지 확인한다(0단계에서 시험하지 않았다). 저장소가 없으면 `defaultBranch`로 bootstrap해서 만든다. 저장소의 기본 브랜치에 표식 commit만 있거나 표식 commit과 `Canon-Op: enable` commit 하나뿐이면(enable을 다시 돌리는 경우) 반영 계정 토큰을 내주고, 그 밖에는 `REPOSITORY_CONFLICT`다. 이 토큰은 기록 기본 브랜치에 쓸 수 있으므로 수명이 `enableTokenTtl`이다(질문 9).
- **sweep.** Forgejo의 토큰 생성에는 만료가 없으므로(실측) 이름의 만료 시각이 지난 `canon:` 토큰을 관리 API로 지운다. 지운 토큰은 즉시 401이다(실측). 만료와 삭제 사이에는 최대 한 번의 sweep 주기만큼 토큰이 살아 있다. `progress/…` 정리는 1단계에 없다.
- **적합성 검사 `canon-server check`.** 임시 조직과 저장소를 만들어 0단계의 시험을 그대로 돌리고 지운다. 확인하는 것은 (1) 일반 계정과 관리자의 기본 브랜치 push 거절, (2) 반영 계정의 덧붙이기 허용과 강제 push 거절, (3) `progress/**`의 강제 push와 삭제 거절, (4) 좁힌 토큰의 다른 저장소 거절, (5) bootstrap을 두 번 돌려도 같은 결과와 빈 저장소의 기본 브랜치 유지, (6) 쓰지 않는 저장소 기능이 꺼져 있음이다. 쓰는 쪽이 자기 인스턴스에서 돌릴 수 있다.
- **`backup`.** 저장소마다 `git bundle`을 디렉터리에 쓴다. S3 올리기는 1단계에 없다.
- **관측.** 토큰 교환마다 호출자, 저장소, 내준 계정, 결과를 한 줄 로그로 낸다. 토큰 값은 남기지 않는다.

### F2 로컬에서 원격으로

`canon remote enable --url <서버 주소>`는 미리보기와 `planDigest`만 낸다. `--commit --plan-digest`가 실행한다(0.49 `migrate`와 같은 모양, ATIP-0041). 명령은 `migrate`와 따로 둔다. 한 명령이 옵션으로 effect를 바꾸는 것을 계약이 금하기 때문이다(ATIP-0027 1.1). 이것은 DESIGN 2.9의 "`canon migrate`의 저장 단계"와 다르다. 저장소는 이 경로에서만 만들어진다(질문 9).

미리보기에 나오는 것: 기록 저장소 이름(`<owner>/<name>`), 올릴 추적 파일의 수와 바이트, 제품의 기본 브랜치와 HEAD, 바뀌는 제품 파일 목록(`canon.yaml`, `.gitignore`, 추적에서 빠지는 `.canon/` 파일 수), 만들 branch 이름 `canon/enable-remote`다. `.github/workflows/`가 `canon remote exchange`를 부르지 않으면 전환 PR의 CI가 원격 모드로 돌며 `REMOTE_CREDENTIAL_REQUIRED`로 실패하므로 미리보기가 그 알림을 낸다.

실행 조건과 순서:

1. 제품 저장소는 기본 브랜치에 있고 작업 트리가 깨끗하며 HEAD가 그 브랜치의 원격 추적 ref와 같다. 아니면 `REMOTE_WORKTREE_CONFLICT`이다. `canon.yaml`은 로컬 모드이고 옛 `.canon/hot.db`가 남아 있지 않다(있으면 `STORAGE_MIGRATION_REQUIRED`다. F9). 제품 forge는 `origin`에서 읽은 `github.com/<owner>/<name>`이어야 한다(1단계는 GitHub만, 질문 4).
2. 자격 증명은 `canon remote login --url <서버>`로 미리 저장한 조직 관리자의 Forgejo 토큰이다. 서버의 `tokens.create`가 `defaultBranch`로 저장소를 bootstrap하고 반영 계정 토큰(수명 `enableTokenTtl`)을 내준다. 저장소에 표식 commit 말고 다른 기록이 있으면 `REPOSITORY_CONFLICT`다. 그때의 복구는 조직 관리자가 Forgejo에서 그 저장소를 지우는 것이다(저장소 삭제는 0단계에서 204를 확인했다).
3. CLI가 표식 commit을 받아 그 위에 기록 저장소의 첫 commit을 만든다. 내용은 제품 HEAD의 추적된 `.canon/` 파일 전부(`git ls-files .canon`)와 파생 파일을 무시하는 `.gitignore`다. 표식 파일은 이미 있다. commit 표기는 F3의 `Canon-Op: enable`과 제품 HEAD다. 반영 계정의 토큰으로 fast-forward push한다. 다시 돌렸을 때 서버에 이미 `Canon-Op: enable` commit이 있고 그 `Canon-Product-Rev`와 tree가 지금 제품 HEAD에서 만들 것과 같으면 push하지 않고 4로 넘어간다. 다르면 `REPOSITORY_CONFLICT`다.
4. 검증한다. 서버에서 다시 받은 tree에서 두 추가 파일을 뺀 것이 제품 HEAD의 `.canon/` 추적 tree와 파일 경로와 blob id까지 같아야 한다. 다르면 `REMOTE_VERIFY_FAILED`로 아무것도 바꾸지 않고 멈춘다. 서버의 저장소는 비어 있지 않게 되었으므로 2의 복구를 안내한다.
5. 작업 폴더의 `.canon/`을 그 자리에서 사본으로 바꾼다. `.canon/.git`을 만들고 `origin`을 걸고 받아온 기본 브랜치로 `reset`(작업 파일은 그대로, 내용이 같다). 로컬 SQLite와 파생 폴더는 `.gitignore`로 무시된 채 남는다.
6. 제품 저장소에서 `canon/enable-remote` branch를 만들어 checkout하고 한 commit으로 `.canon/`을 추적에서 빼고(`git rm -r --cached`), `.gitignore`에서 `.canon/`으로 시작하는 줄만 지우고 `.canon/` 한 줄을 더하고(다른 줄은 그대로), `canon.yaml`에 `storage.mode: remote`와 `remote:`를 쓴다. 이 commit이 지운 줄은 diff로 남아 disable이 되돌린다(F7). canon은 push와 PR을 하지 않는다. 사람이 합친다(질문 5).

- **사본 확보.** 원격 모드의 명령은 시작할 때 사본을 확보한다. `.canon/.git`이 없으면(전환 뒤 새로 clone한 저장소, CI, 다른 worktree) 기록 저장소를 전체 history로 clone하고(`--depth`를 쓰지 않는다. land, sync, 시작점 찾기, gate의 점검이 merge base와 first-parent 이력을 쓴다) 현재 제품 branch의 기록 branch를 checkout한다. 없으면 기록 기본 branch다. `.canon/`에 이 clone과 겹치는 파일이 있으면 `REMOTE_WORKTREE_CONFLICT`이다. 사본에서 추적 파일이 지워진 것은 초안이 아니다. 전환 PR을 pull하면 git이 `.canon/`의 추적 파일을 지우므로(enable한 폴더), 확보 단계가 그 파일을 사본에서 복원한다. `remote.get`, `login`, `logout`, `exchange`, `archive`는 자격 증명을 만들거나 사본이 필요 없으므로 사본을 확보하지 않는다. `remote.check`는 자기 fetch만 한다.
- 전환 PR이 합쳐지기 전의 작업 폴더는 `canon/enable-remote` branch에 있다. 이 branch에서는 읽기만 되고 기록 쓰기는 `REMOTE_BRANCH_DENIED`(`RESERVED`)다(이 branch에 기록 branch가 생기면 전환의 반영 commit이 모양을 하나로 정하지 못한다. F6). 다른 branch에는 추적된 `.canon/`이 있으므로 그 branch로 checkout하면 사본의 파일이 덮어써질 수 있다. 원격 모드의 명령은 현재 제품 tree에 추적된 `.canon/` 파일이 있으면 `REMOTE_TREE_CONFLICT`으로 거절하고 기본 브랜치를 받아오라는 안내를 낸다. `canon remote sync --adopt`만 이 점검에서 빠진다.
- **전환 PR의 CI.** 전환 PR의 head는 예약된 `canon/enable-remote`이고 tree가 이미 원격 모드다. 그 PR의 CI가 `canon evidence add-all --from-ci`를 돌리면 `REMOTE_BRANCH_DENIED`(`RESERVED`)로 실패한다. 이 PR에는 CI 실행 증거를 쓰지 않는다. `spec_coverage.require_ci_run`을 쓰는 저장소의 전환 PR은 그 요구에서 실패하며, 관리자는 그 실패를 알고 합치거나 워크플로가 이 branch에서 증거 단계를 건너뛰게 한다(질문 14). 워크플로의 `exchange` 단계와 `permissions: id-token: write`는 같은 PR에서 사람이 더한다. canon은 워크플로를 고치지 않는다.
- 열려 있던 branch는 전환 PR이 합쳐진 뒤 기본 브랜치를 합친다. `.canon/`의 modify/delete 충돌은 삭제를 고른다(`git rm`). 합친 commit에서 `canon remote sync --adopt <합치기 전 branch 끝>`을 돌린다. sync는 그 branch가 갈라진 시점(enable commit의 `Canon-Product-Rev`와의 merge base)의 `.canon/`, `<합치기 전 branch 끝>`의 `.canon/`, 기록 기본 브랜치 셋으로 3-way merge해 기록 branch의 첫 commit을 만들고 제품 index에서 `.canon/`을 뺀다(commit은 사람이 한다). 충돌하면 `REMOTE_MERGE_FAILED`가 충돌 파일을 적고 사본에 합치는 중인 상태를 남긴다.
- 전환 PR이 합쳐지기 전에 다른 PR이 기본 브랜치에 합쳐져 `.canon/`을 바꾼 경우의 기록은 전환의 반영이 가져온다(F6).
- 로컬 SQLite의 진행 상태(task, run, handoff)는 옮기지 않는다. 1단계의 원격 모드에서도 로컬 SQLite에 남고, `progress/**` 보호만 서버에 걸려 있다(질문 1).
- 기록의 git 이력은 옮기지 않는다. 첫 commit이 제품 commit을 가리킨다.

### F3 로그인과 쓰기

`canon.yaml`:

```yaml
storage:
  mode: remote        # local(기본값) | remote
remote:
  url: https://canon.example.com      # 필수. canon 서버
  git: https://git.example.com        # 선택. 생략하면 서버의 repositories.get이 알려 준 gitUrl을 사본에 캐시한다
  repo: github.com/acme/widget        # 선택. 생략하면 origin에서 정한다
```

- `remote:`는 `storage.mode: remote`일 때만 받는다. 그 밖에서는 `CONFIG_INVALID`, 사유 `STORAGE`다. `mode: remote`인데 `remote.url`이 없어도 같다. `attachments`는 그대로 쓰인다.
- 기록 저장소의 자리는 Forgejo의 조직 `<owner>`, 저장소 `<name>`이다(1단계의 forge는 `github.com`뿐이다). 이름은 소문자로 맞춘다.
- 기록 branch의 이름은 제품 branch의 이름과 같다. 이름이 `progress`이거나 `progress/`로 시작하는 제품 branch(`progress/**`는 진행 상태의 이름 공간이고 강제 push와 삭제가 막혀 있다), `canon/enable-remote`, `canon/disable-remote`에서는 원격 모드의 쓰기와 sync가 `REMOTE_BRANCH_DENIED`(`RESERVED`)로 거절된다.
- 제품 branch의 이름은 HEAD가 branch를 가리키면 그 이름이다. detached HEAD이면 `--from-ci`를 받는 명령(`gate.check`, `evidence.add-all`)이 `GITHUB_HEAD_REF`를 읽고, 비어 있으면 `GITHUB_REF_NAME`을 읽으며, `gate.check`는 `--branch`가 우선한다. `remote.land`의 제품 branch는 언제나 기본 브랜치이고(`Canon-Product-Ref`가 그것이다) `remote.land --branch`는 합칠 기록 branch를 뜻한다(F6). 그 밖의 쓰기 명령은 detached HEAD에서 `REMOTE_BRANCH_REQUIRED`으로 거절한다. 읽기는 기록 기본 branch를 읽는다.
- 제품의 기본 브랜치에서는 원격 모드의 기록 쓰기를 시작하기 전에 `REMOTE_BRANCH_DENIED`(`DEFAULT_BRANCH`)로 거절한다(기록 기본 branch는 보호되어 있고 land만 쓴다). 기본 브랜치의 push CI에서 `evidence add-all --from-ci`도 같다. PR의 CI가 PR의 기록 branch에 쓴 증거가 land로 기본 branch에 들어가므로 기본 브랜치 gate는 그 증거를 본다(질문 10).
- 기록 저장소의 배치 버전 1: 최상위는 지금의 `.canon/` 안쪽과 같다. 파일 이름 규칙과 digest 이름 규칙도 같다. 최상위에 `canon-layout.json`이 있다. 버전 1에서 경로나 branch 이름 규칙을 바꾸는 것은 깨는 변경이다. 폴더와 기록 종류를 더하는 것은 깨지 않는다.
- commit 표기(모든 기록 commit에 영구히 남는다. `Canon-Land`는 land commit에만 붙는다):

```
Canon-Product-Rev: git:4b38d1808…
Canon-Product-Ref: refs/heads/feat/x
Canon-Op: write | sync | publish | land | enable | disable
Canon-Land: merge | empty | import
Canon-Layout: 1
```

- 자격 증명은 사용자 설정 폴더(`XDG_CONFIG_HOME`, 없으면 `~/.config`)의 `canon/remote-credentials.json`(0600)에 서버 주소별로 저장한다. canon은 이 파일 말고 환경 변수에서 토큰을 읽지 않는다. 예외는 `--from-ci`를 줄 때 읽는 GitHub Actions의 환경 변수(F5, F6)다. git 호출에는 자식 프로세스의 환경(`GIT_CONFIG_*`)으로만 넘기고 인자나 URL에 넣지 않는다.
- **쓰는 명령의 규칙.** 지금 `.canon/`의 추적 경로에 쓰는 operation은 모두 기록 쓰기다(증거, 지적, 리뷰, subject, change 상태, brief와 change 폴더, spec, 정책과 그 승인, 첨부). 로컬 SQLite와 파생 폴더에만 쓰는 operation(task, run, handoff 등)은 1단계에서 그대로 로컬이다. `migrate`, `migrate-revert`, `purge`, `ledger compact`, `artifacts prune`처럼 `.canon/`을 통째로 다시 쓰거나 지우는 destructive operation은 원격 모드에서 `REMOTE_OPERATION_UNSUPPORTED`로 거절한다(삭제가 commit이 되지 못하고 사본 확보가 되돌리기 때문이다). 예외는 옛 `.canon/hot.db`가 있는 폴더의 `migrate`가 하는 진행 상태 단계(F9) 하나이고, 그 단계는 추적되지 않는 작업 폴더의 파일만 옮긴다. 이 분류는 catalog의 모든 쓰기 operation을 나열한 표에 있고, 분류되지 않은 쓰기 operation이 생기면 실패하는 시험이 있다.
- **쓰기 한 번.** 저장소 쓰기 잠금을 잡고, 사본을 확보하고, fetch하고, 사본을 건드리지 않고 tree를 만들어(`canon-store`의 임시 index) commit하고, push한다. 성공하면 사본이 그 commit으로 앞선다. batch(`--input` 배열)는 commit 하나, push 하나다. 같은 파일 이름이 digest를 담으므로 다시 시도해도 중복이 없다.
- 다른 쓰기가 먼저 들어와 push가 거절되면 다시 fetch하고 같은 기록으로 commit을 새로 만들어 시도한다. 상한은 8번이고 시도 사이에 무작위 지연을 둔다. 보호 규칙에 걸린 거절은 다시 시도하지 않는다. 손으로 고친 파일(사본의 초안)은 쓰기 commit에 들어가지 않고 그대로 남는다.
- **읽기.** 사람이 보는 읽기(`status`, `briefs get`, `query` 등)는 2초 안에 fetch하고, 닿지 않으면 마지막 사본으로 답하고 경고 `REMOTE_STALE`(받은 시각 포함)을 낸다. detached HEAD의 읽기는 기록 기본 branch를 읽는다. gate와 쓰기는 닿지 않으면 실패한다.
- **0단계 실측이 바꾼 것.** 쓰기 한 번(fetch, commit, push)은 loopback에서 load가 낮을 때 중앙값 1~2초였고(git의 push만은 0.6~0.8초) load가 오르면 수 초에서 10초 안팎까지 늘었다. 같은 branch에 쓰는 세션이 넷이면 각자 열 번 쓰는 데 거절이 서른 번 가까이 났고 40건에 30초가 걸렸다. 그래서 재시도 상한을 8로 하고 batch를 권하며, 쓰기 한 번의 서버 요청 수(fetch 한 번, push 한 번)를 시험으로 고정한다(F3 acceptance).
- **새 operation.** `remote` singleton:

| operation | effect, idempotency | 입력 | 출력 `data` |
| --- | --- | --- | --- |
| `remote.get` | read | 공통 `repo`, `as` | `{id: "remote", mode, url, git?, repo?, recordsBranch?, layout?, copy: {head, fetchedAt, behind, dirty}, credential: none\|valid\|expired}`. 로컬 모드는 `{id, mode: "local"}`. 서버에 닿지 않는다 |
| `remote.check` | read | 없음 | `{id, ok, checks: [{name, ok, detail}]}`: 서버와 CLI의 배치 버전과 표면 버전, 저장소 존재, 토큰으로 push 가능, 보호 규칙. 서버에 닿는다 |
| `remote.login` | write, replay-safe | `url`, `tokenStdin`(boolean) | `{id: <url>, url, kind: "token"}` |
| `remote.logout` | write, replay-safe | `url` | `{id: <url>, removed}` |
| `remote.exchange` | write, appends | `fromCi`(boolean. 1단계는 GitHub Actions만), `url`(생략하면 설정) | `{id: <url>, kind: "ci", account, repository, expiresAt}` |
| `remote.sync` | write, replay-safe | `branch`(생략하면 현재), `adopt`(합치기 전 제품 commit. F2) | `{id: <기록 branch>, productBranch, created, merged: [...], imported: <파일 수>, head}` |
| `remote.publish` | write, content-keyed | 없음 | `{id: <commit sha>, files, pushed}`. 보낼 것이 없으면 `status: unchanged` |
| `remote.land` | write, replay-safe | `fromCi`(boolean), `branch`, `productRev` | `{id: <제품 sha>, recordsBranch, landCommit, shape: merge\|empty\|import, status: landed\|unchanged}` |
| `remote.enable` | destructive, replay-safe(다시 돌리면 3에서 이어 감, F2) | `url`, `commit`, `planDigest` | 미리보기의 계획 또는 실행 결과(`branch`, `commit`) |
| `remote.disable` | destructive, replay-safe | `commit`, `planDigest` | 같음 |
| `remote.archive` | destructive, replay-safe | `url`, `repo`(생략하면 `origin`에서), `commit`, `planDigest` | `{id: <기록 저장소>, archived: true}`. 제품의 기본 브랜치가 로컬 모드일 때만(F7). 사본이 필요 없다 |

- 이 operation들은 새 이름이다. 기존 operation의 인자는 `gate.check`에 선택 인자 `fromCi`(boolean)와 `branch`(string)를 더하는 것 밖에 바꾸지 않고(F5, F8), 출력은 F9의 이름 바꾸기 밖에 바꾸지 않는다. 기존 쓰기 operation의 `effectNote`에 "원격 모드에서는 push한다"를 더한다.
- **새 오류 코드와 종료 코드.** 코드의 이름은 ATIP-0002 2.1의 `<SUBJECT>_<CONDITION>`을 따르고 refused와 retryable은 조건이 정하는 값이다(2.3. 시작한 뒤의 실패인 `FAILED`와 `INCOMPLETE`는 retryable을 코드마다 정한다). 규칙은 0.49와 같다. 일을 시작하기 전의 거절은 종료 2이고 그때 사본과 서버는 그대로다. 시작한 뒤의 실패는 종료 1이고 남는 상태는 표 아래에 적었다. 같은 코드에서 다음 행동이 다른 경우는 사유(`reason`)로 가른다.

| 코드와 사유 | 조건 | refused | retryable | 종료 | 때 |
| --- | --- | --- | --- | --- | --- |
| `REMOTE_MODE_REQUIRED` | REQUIRED | true | false | 2 | 로컬 모드에서 `remote.sync`, `publish`, `land`, `disable`, `check` |
| `REMOTE_CREDENTIAL_REQUIRED` | REQUIRED | true | false | 2 | 저장된 자격 증명이 없음 |
| `REMOTE_CREDENTIAL_EXPIRED` | EXPIRED | true | false | 2 | 저장된 자격 증명이 만료됨 |
| `REMOTE_UNAVAILABLE` | UNAVAILABLE | true | true | 2 | 시작 전에 서버에 닿지 않음 |
| `REMOTE_DENIED` | DENIED | true | false | 2 | 시작할 때의 fetch에서 401, 403. 토큰을 한 번 다시 받아 본 뒤에도 같음 |
| `REMOTE_PUSH_FAILED` | FAILED | false | false | 1 | push가 끝나지 않음. 사유 `DENIED`(401, 403), `PROTECTED`(보호 규칙의 거절) |
| `REMOTE_PUSH_INCOMPLETE` | INCOMPLETE | false | true | 1 | push가 끝나지 않았고 다시 돌리면 중복 없이 이어짐. 사유 `UNCONFIRMED`(연결이 끊겨 결과를 모름), `RETRIES_EXHAUSTED`(재시도 상한 8을 넘음) |
| `REMOTE_MERGE_FAILED` | FAILED | false | false | 1 | sync와 land의 3-way merge 충돌 |
| `REMOTE_DRAFT_CONFLICT` | CONFLICT | true | false | 2 | sync나 branch 전환이 겹치는 초안 때문에 시작하지 않고 멈춤(겹치는 파일을 알림) |
| `REMOTE_LAYOUT_UNSUPPORTED`, `REMOTE_SERVER_UNSUPPORTED` | UNSUPPORTED | true | false | 2 | 모르는 배치 버전이나 표면 버전 |
| `REMOTE_BRANCH_DENIED` | DENIED | true | false | 2 | 기록 쓰기와 sync를 허용하지 않는 제품 branch. 사유 `RESERVED`(`progress`, `progress/…`, `canon/enable-remote`, `canon/disable-remote`), `DEFAULT_BRANCH`(제품의 기본 브랜치) |
| `REMOTE_BRANCH_REQUIRED` | REQUIRED | true | false | 2 | detached HEAD이고 `--from-ci`가 없거나 환경 변수가 비어 있음 |
| `REMOTE_TREE_CONFLICT` | CONFLICT | true | false | 2 | 제품 tree에 추적된 `.canon/`이 있음 |
| `REMOTE_WORKTREE_CONFLICT` | CONFLICT | true | false | 2 | enable, disable의 작업 트리나 branch 조건 미충족, 사본 확보 때 `.canon/`과 겹침 |

| `REMOTE_VERIFY_FAILED` | FAILED | false | false | 1 | enable, disable의 검증(파일 경로와 blob id 대조)이 다름 |
| `REMOTE_COPY_STALE` | STALE | true | false | 2 | disable에서 사본이 기록 기본 branch의 끝과 다름 |
| `REMOTE_RECORDS_CONFLICT` | CONFLICT | true | false | 2 | disable에서 기록 기본 branch보다 앞선 기록 branch가 있음 |
| `REMOTE_MODE_CONFLICT` | CONFLICT | true | false | 2 | archive에서 제품의 기본 브랜치가 아직 원격 모드 |
| `REMOTE_OPERATION_UNSUPPORTED` | UNSUPPORTED | true | false | 2 | 원격 모드에서 `migrate`(옛 `.canon/hot.db`가 없을 때), `migrate-revert`(항상), `purge`, `ledger compact`, `artifacts prune` |
| `REMOTE_FORGE_UNSUPPORTED` | UNSUPPORTED | true | false | 2 | `origin`이 `github.com`이 아님 |

- 종료 1이 남기는 상태: `REMOTE_MERGE_FAILED`는 sync에서는 사본에 합치는 중인 상태를 남기고 land에서는 서버를 바꾸지 않는다. `REMOTE_VERIFY_FAILED`는 enable에서는 서버에 enable commit이 남고 제품 저장소는 그대로이며, disable에서는 만든 branch를 지운다. `REMOTE_PUSH_INCOMPLETE`의 `UNCONFIRMED`는 서버의 상태를 모르고 다시 돌리면 같은 결과가 나오며 `meta.next`는 서버의 상태를 읽는 `remote.get`을 맨 앞에 낸다. `REMOTE_PUSH_FAILED`와 `RETRIES_EXHAUSTED`는 서버를 바꾸지 않는다.
- 서버의 오류 코드(F1)는 CLI가 이름 그대로 낸다. `AUTHENTICATION_REQUIRED`(`INVALID`, `EXPIRED`), `OWNER_DENIED`(`NOT_ALLOWED`, `NOT_ORG_OWNER`), `REPOSITORY_NOT_FOUND`, `REPOSITORY_CONFLICT`는 refused, 종료 2이고, `UPSTREAM_UNAVAILABLE`은 retryable, 종료 2다. 같은 저장소가 한 레지스트리에 두 철자로 들어가지 않도록 하나도 `REMOTE_*`로 옮겨 내지 않는다. `REMOTE_CREDENTIAL_*`는 CLI가 저장된 자격 증명을 보고 서버에 가기 전에 낸다.

### F4 branch, sync, publish

- 제품 branch에서 처음 기록을 쓰면 같은 이름의 기록 branch를 만든다. 시작점은 제품 branch가 갈라진 지점(`merge-base`)보다 앞서지 않는 가장 최근의 반영 commit이다. 반영 commit은 기록 기본 branch의 first-parent 이력에서 `Canon-Product-Rev` 표기로 찾는다.
- `remote sync`는 (1) 기록 branch가 없으면 만들고, (2) 제품 branch가 main을 받아와 분기점이 앞으로 갔으면 그 사이의 반영 commit들을 기록 branch에 합치고(commit 표기 `Canon-Op: sync`), (3) 사본을 기록 branch의 끝으로 맞춘다. 사본에 손으로 고친 초안이 있으면 그 파일과 겹치는 갱신은 `REMOTE_DRAFT_CONFLICT`로 시작하기 전에 멈추고 겹치는 파일을 알린다. 겹치지 않으면 초안이 그대로 남는다. `--adopt`는 F2의 열려 있던 branch를 옮기는 데 쓴다.
- `remote publish`는 사본의 손으로 고친 파일(spec, brief 본문, 용어집 등)을 commit 하나로 만들어 push한다(`Canon-Op: publish`). 파일이 바뀐 것이 없으면 `status: unchanged`다. 쓰기 명령은 초안을 commit하지 않으므로 publish는 사람이 부르는 유일한 길이다.
- 사본의 현재 branch가 제품 branch와 다르면(제품 branch를 바꾼 경우) 다음 명령이 사본을 새 기록 branch로 맞춘다. 보내지 않은 초안은 새 branch의 작업 트리로 그대로 가져가고, 새 branch의 같은 파일과 겹치면 `REMOTE_DRAFT_CONFLICT`로 거절하고 publish를 안내한다.

### F5 CI의 gate

- 워크플로에는 OIDC 토큰을 받는 권한 한 줄(`permissions: id-token: write`)을 더한다. `canon remote exchange --from-ci`는 `--from-ci`를 줄 때만 GitHub Actions의 환경 변수(`ACTIONS_ID_TOKEN_REQUEST_URL`, `ACTIONS_ID_TOKEN_REQUEST_TOKEN`)를 읽는다. 대상(`audience`)은 서버의 `url`이다. 받은 토큰은 저장소 하나로 좁혀져 있고 그 작업 동안만 쓴다.
- CI는 기록 저장소를 전체 history로 받는다(F3 사본 확보). 실측에서 canon 크기의 기록 저장소는 `--depth 1`로 받아도 14~17초, 전체는 13~15초로 같다. 시간은 파일 57,249개의 checkout에 들고 전송에는 거의 들지 않는다. 작은 저장소는 이보다 훨씬 작다.
- 원격 모드의 `canon gate check`는 먼저 사본을 확보하고 fetch한다. 판정 규칙은 로컬 모드와 같고 원격 모드에서만 세 가지 점검이 더해진다.
  - `remote_tree`: 제품 tree에 `.canon/` 추적 파일이 있으면 실패한다.
  - `remote_land`: `--from-ci`로 기본 브랜치를 점검할 때만 돈다. HEAD에 대응하는 반영 commit이 없으면 실패한다. 개발자 기계의 `gate check`와 pre-commit은 이 점검을 하지 않는다.
  - `remote_land_integrity`: 반영 commit의 `Canon-Product-Rev`가 HEAD의 조상이고 표기가 모두 있으며, tree가 `Canon-Land`의 모양에 맞는다. `merge`는 두 부모의 3-way merge와 같고, `empty`는 부모가 하나이고 부모의 tree와 같고, `import`는 부모가 하나이고 부모의 tree에 전환의 `.canon/` 차이를 적용한 것과 같다(F6). 아니면 실패한다.
  
  ==**이 셋은 gate 안에 고정된 점검이고 정책 파일에는 없다(질문 3).**==
- PR에서는 GitHub Actions가 detached HEAD로 checkout하므로 현재 branch 이름이 없다. `gate check`에 선택 인자 `fromCi`(boolean)와 `branch`(string)를 더한다. 읽을 기록 branch는 `--branch`, 없으면 `--from-ci`의 `GITHUB_HEAD_REF`(PR의 head branch), 그것도 비면 `GITHUB_REF_NAME`, 그 밖에는 현재 branch다. 기록 branch가 없으면 기본 branch의 기록만 보이므로 증거가 없는 것으로 판정된다.
- 기본 브랜치의 push 워크플로는 한 job 안에서 `exchange`, `land`, `gate check` 순서로 단계를 둔다. land가 끝나기 전에 gate를 돌리면 `remote_land`가 실패하므로 두 job으로 나누지 않는다. 이 순서의 워크플로 예시를 `docs/remote/`에 둔다.
- fork에서 온 PR의 CI는 OIDC 토큰을 받지 못한다(DESIGN의 추정이고 직접 시험하지 않았다). 기록 저장소가 비공개이면 이 gate는 `REMOTE_CREDENTIAL_REQUIRED`로 실패한다. 공개 저장소의 익명 읽기는 2단계의 공개 인스턴스에서 다룬다.
- 설치된 pre-commit 스크립트(`canon gate check`를 호출한다)는 원격 저장소에서 commit마다 fetch한다. 서버에 닿지 않으면 기본(`CANON_GATE_ADVISORY=1`)은 경고만 내고 commit을 막지 않는다. `CANON_GATE_ADVISORY=0`이면 `REMOTE_UNAVAILABLE` 거절이 commit을 막는다.

### F6 반영

- 기본 브랜치에 push된 CI에서 `canon remote land --from-ci`를 돌린다. `exchange`가 반영 계정의 토큰을 받는다(OIDC의 `ref`가 기본 브랜치이고 `event_name`이 `push`일 때만).
- 어느 기록 branch를 합칠지는 `--from-ci`가 GitHub의 "commit에 연결된 PR" 조회 한 번(`GITHUB_TOKEN`, 읽기 권한)으로 그 PR의 head branch 이름을 읽어서 정한다. merge commit, squash, rebase 모두 같은 길이다. branch의 이름은 부모 commit에서 알 수 없기 때문이다. 이것은 canon이 forge를 부르는 유일한 곳이다(질문 5, 8). `--branch`를 주면 조회하지 않는다.
- 반영 commit은 세 모양이다.
  - `merge`: 기록 branch가 있으면 기록 기본 branch에 `--no-ff`로 합친 commit(부모 둘).
  - `empty`: 대응하는 기록 branch가 없으면(기록 없이 합쳐진 PR, 기본 브랜치에 직접 push) 부모가 기록 기본 branch의 끝 하나이고 tree는 부모와 같은 commit.
  - `import`: HEAD의 제품 tree에는 추적된 `.canon/`이 없고 첫 부모에는 있는 commit(전환 PR의 합치기)이다. 첫 부모의 `.canon/`과 enable commit의 `Canon-Product-Rev`의 `.canon/` 사이의 차이를 기록 기본 branch에 적용한 commit(부모 하나). enable과 전환 합치기 사이에 로컬 모드로 합쳐진 PR의 기록이 사라지지 않게 한다.
- 표기는 `Canon-Op: land`, `Canon-Land: <모양>`, `Canon-Product-Rev: git:<제품 기본 브랜치의 commit>`이다. 이미 그 제품 commit에 대한 반영 commit이 있으면 `status: unchanged`이고 push하지 않는다. 여러 번 돌려도 같은 결과다. 전환 PR의 합치기가 land 단계 없는 워크플로로 합쳐졌다면 관리자가 `canon remote land --product-rev <그 commit>`을 손으로 돌린다.
- 합칠 때 충돌하면 `REMOTE_MERGE_FAILED`로 CI가 실패한다. 사람이 사본에서 `remote sync`와 `remote publish`로 고친 뒤 job을 다시 돌린다.
- 이 단계에서 기록 branch는 지우지 않는다.

### F7 원격에서 로컬로

`canon remote disable`은 같은 미리보기와 `--commit --plan-digest`를 쓴다. 순서는 F2의 반대다.

1. 제품 저장소는 기본 브랜치에 있고 깨끗하며(아니면 `REMOTE_WORKTREE_CONFLICT`) 사본에 보내지 않은 초안이 없다. 자격 증명은 조직 관리자의 것이다. 기록 기본 branch보다 앞선 다른 기록 branch가 있으면 미리보기가 그 목록을 내고 `REMOTE_RECORDS_CONFLICT`로 거절한다. 사람이 그 제품 branch를 합쳐 land하거나 Forgejo에서 그 기록 branch를 지운 뒤 다시 돌린다.
2. 서버에서 기록 기본 branch를 받는다. 사본이 그 끝과 같지 않으면 `REMOTE_COPY_STALE`로 거절하고 `remote sync`를 안내한다.
3. 제품 저장소에 `canon/disable-remote` branch를 만든다. 한 commit으로 사본의 추적 파일(표식 파일과 사본의 `.gitignore` 제외)을 `.canon/` 아래의 추적 파일로 더하고, `.gitignore`는 enable 때 `.canon/` 줄을 바꾼 diff(`Canon-Op: enable` 표기가 붙은 제품 commit)를 거꾸로 적용해 그 줄만 되돌리고, `canon.yaml`의 `storage.mode`를 `local`로 하고 `remote:`를 뺀다.
4. 검증한다. 제품 branch의 `.canon/` 추적 tree가 사본의 기본 branch tree에서 표식 파일과 `.gitignore`를 뺀 것과 같다. 다르면 `REMOTE_VERIFY_FAILED`이고 만든 branch를 지운다. 사본(`.canon/.git`)은 그대로다.
5. 검증이 통과하면 `.canon/.git`을 지운다. 진행 상태는 옮길 것이 없다(1단계는 로컬의 `.canon/progress.db`에 남아 있다).

- 이 명령은 서버를 바꾸지 않는다. 사람이 `canon/disable-remote`를 합쳐 제품의 기본 브랜치가 로컬 모드가 된 뒤에 `canon remote archive --url <서버> --commit --plan-digest`가 기록 저장소를 `repositories.archive`로 읽기 전용으로 둔다(지우지 않는다). `remote:`가 이미 지워졌으므로 서버 주소는 `--url`로, 저장소 이름은 `origin`에서(`--repo`로 바꿀 수 있다) 받는다. 제품의 기본 브랜치가 로컬 모드인지는 `origin`을 fetch해서 그 `canon.yaml`로 판단하고, 아직 원격 모드이면 `REMOTE_MODE_CONFLICT`다. 서버에 그 저장소가 없으면 `REPOSITORY_NOT_FOUND`다. 합치지 않고 버려진 disable PR은 서버를 닫지 않으므로 원격 모드가 그대로 동작한다.
- 기록 branch의 이력은 옮기지 않는다.
- 실패하면 제품 저장소는 branch를 만들기 전 상태이고 서버는 바뀌지 않았다.

### F8 호환과 릴리스

분류의 기준은 ATIP-0004다. 새 operation, 새 오류 코드, 선택 출력 멤버의 추가는 minor이고 이름의 제거와 변경, 의미 변경은 major다. 기준선은 0.49와 0.50이다. 0.50은 atip 0.7로 올리는 릴리스이고 이 변경의 operation과 오류의 철자에는 영향이 없다.

| 항목 | 0.49, 0.50 대비 | 분류 | 비고 |
| --- | --- | --- | --- |
| 파일 `.canon/hot.db`와 `-wal`, `-shm` | `.canon/progress.db`와 `-wal`, `-shm`로 바뀐다 | **깨짐** | `canon migrate`가 옮긴다(F9). 옛 이름은 `STORAGE_MIGRATION_REQUIRED`(종료 2)로 거절된다 |
| `.gitignore`의 줄 `.canon/hot.db*` | `.canon/progress.db*`로 바뀐다 | **깨짐** | `canon migrate`가 그 줄만 바꾼다. 같은 저장소를 쓰는 모든 작업 폴더가 0.51로 올라가 `canon migrate`를 마친 뒤에 바뀐 `.gitignore`를 commit한다. 0.50에 남은 작업 폴더는 새 줄을 받아도 옛 파일이 추적되지 않은 파일로 보이고 0.50의 `init --check`가 옛 줄을 다시 요구한다. 이 규칙은 CHANGELOG의 `### Breaking`에도 적는다 |
| 출력 멤버 `hotStore`(`runs create`, `runs end`, `ingest plans`, `ingest records`의 보고서 8곳) | `progressStore` | **깨짐** | 멤버의 이름이 바뀌므로 네 operation의 `meta.schemaVersion`은 major가 오른다(ATIP-0004 2.2. 보고서마다 `SCHEMA_VERSION`을 올린다). `canon.cli.json`을 다시 만든다 |
| `store`(purge 보고)의 값 `hot`과 `source_tier`(보고 행)의 값 `hot` | `progress` | **깨짐** | `purge`의 `meta.schemaVersion`은 major가 오른다. `store`의 다른 값은 `ledger`, `source_tier`의 다른 값은 `git`이고 그대로다 |
| DuckDB 뷰 `stg_hot_records` | `stg_progress_records` | **깨짐** | `canon report build`가 만들고 웹 문서가 이름을 적는 뷰이므로 사용자의 SQL이 바뀐다 |
| `canon init --check`의 줄 이름 `hot-store`와 문장 `hot store:` | `progress-store`, `progress store:` | **깨짐** | `init --check`의 `meta.schemaVersion`은 major가 오른다 |
| migrate 미리보기의 문구 `in a hot or cold store` 등 설명 문구 | 새 이름의 문구 | 해당 없음 | 시험은 문구를 고정하지 않는다. 오류 코드의 철자는 `hot`이나 `cold`를 담은 것이 없어 그대로다 |
| 새 오류 코드 `STORAGE_MIGRATION_REQUIRED`(REQUIRED), `STORAGE_FILE_CONFLICT`(CONFLICT), `STORAGE_CORRUPT`(CORRUPT), `STORAGE_UNAVAILABLE`(UNAVAILABLE, retryable) | 새 코드 | 더하기 | 옛 파일 이름을 만난 거절과 이동 단계의 거절이다(F9) |
| 제거된 철자 표(`removed` 절)의 행 종류 | `file` 행이 더해진다 | 더하기 | 표의 생성기(`removed_028::releases`)와 `docs_generated`의 블록 이름이 0.51을 알게 된다 |
| 내부 환경 변수 `CANON_HOT_ROOT` | `CANON_PROGRESS_ROOT` | 계약 밖 | `INTERNAL_ENV`에 든 canon 자신의 변수이고 사용자가 정하는 값이 아니다 |
| `canon.yaml` | 바뀌는 키가 없다 | 더하기(없음) | `aging:`, `tiers:`는 0.47에서 이미 없어졌다(질문 11). 기존 canon.yaml의 주석에 든 옛 파일 이름은 사용자의 바이트이므로 migrate가 고치지 않는다. `canon init`은 새 주석을 쓴다 |
| `canon.yaml`의 `storage.mode: remote`와 `remote:` | 키를 적지 않은 저장소는 그대로 | 더하기 | 0.50 이하의 canon은 `mode`가 `local`이 아니면 거절한다 |
| 원격 모드로 바뀐 저장소를 0.50 이하의 canon으로 열기 | 거절(`CONFIG_INVALID`, `STORAGE`) | **깨짐(저장소 단위, 의도됨)** | 켠 저장소만 해당하고 `remote disable`로 되돌릴 수 있다. 되돌린 뒤에는 0.50 이하로 열린다 |
| `canon migrate`한 저장소를 0.50 이하의 canon으로 열기 | 거절하지 않는다. 진행 상태가 비어 보이고 0.50이 새 `.canon/hot.db`를 만든다 | **깨짐(저장소 단위)** | 내리기 전에 `canon migrate-revert`를 돌리면 현재의 행을 가진 파일이 `.canon/hot.db`로 돌아간다. 그냥 내렸다면 두 파일이 생기고 `STORAGE_FILE_CONFLICT`의 안내를 따른다 |
| `migrate`의 계획 | 첫 단계로 진행 상태 파일 이동과 `.gitignore` 줄 바꾸기가 더해진다 | 더하기 | 이미 옮긴 저장소에서는 할 일이 없다 |
| operation 11개(`remote.*`)와 `server`, `repositories`, `tokens`(서버, 별도 표면) | 새 이름 | 더하기 | `canon schema`의 operation 수와 컬렉션 수를 고정한 기존 시험은 숫자를 올린다. 값만 바뀌고 계약은 같다 |
| 오류 코드 `REMOTE_*` 21개 | 새 코드 | 더하기 | 이름은 ATIP-0002 2.1의 문법을 따르고 종료 코드 규칙은 그대로다 |
| 서버의 오류 코드 `AUTHENTICATION_REQUIRED`, `OWNER_DENIED`, `REPOSITORY_NOT_FOUND`, `REPOSITORY_CONFLICT`, `UPSTREAM_UNAVAILABLE` | CLI가 이름 그대로 내는 코드(`AUTHENTICATION_REQUIRED`는 코어 코드) | 더하기 | 서버는 검증 실패를 401, 허용 밖을 403으로 가른다 |
| 경고 `REMOTE_STALE` | 새 경고 | 더하기 | 원격 모드에서만 |
| 기존 operation의 인자 | `gate.check`에 선택 인자 `fromCi`(boolean), `branch`(string)가 더해진다. 나머지는 변경 없음 | 더하기 | `fromCi`는 `evidence.add-all`의 같은 이름과 같은 boolean이다(ATIP-0027 1.3) |
| 기존 쓰기 operation의 출력 | 원격 모드에서만 `meta.x-canon.remote`(commit, branch)가 더해진다 | 더하기 | 로컬 모드의 출력은 이 표의 이름 바꾸기 밖에 같다 |
| `status`의 출력 | 선택 멤버 `data.storage`(모드, 원격이면 사본 상태)가 더해진다 | 더하기 | `schemaVersion`의 minor를 올린다 |
| `gate check` | 원격 모드에서 사본 확보, fetch, 점검 셋이 더해진다 | 더하기(원격에서만) | 로컬 모드의 판정은 같다 |
| 종료 코드 0, 1, 2의 뜻 | 변경 없음 | 더하기(없음) | |
| 제품 저장소의 `.gitignore` | enable이 `.canon/`으로 시작하는 줄만 `.canon/` 한 줄로 바꾸고 다른 줄은 그대로 | 더하기(원격에서만) | disable이 그 줄만 되돌린다 |
| 설치된 pre-commit hook | 원격 저장소에서 commit마다 fetch. 서버에 닿지 않을 때 기본(`CANON_GATE_ADVISORY=1`)은 경고만, `=0`이면 commit을 막는다 | 더하기(원격에서만) | |
| `canon migrate`, `migrate-revert`, `purge`, `ledger compact`, `artifacts prune` | 원격 모드에서 `REMOTE_OPERATION_UNSUPPORTED`로 거절. 단 옛 `.canon/hot.db`가 있는 폴더의 `migrate`는 진행 상태 단계 하나만 하고 종료 0이다(F9) | 더하기(원격에서만) | 로컬 모드의 동작은 그대로다 |
| 새 배포물: 이미지, chart, compose | 새 산출물 | 더하기 | 버전은 CLI와 같다 |
| 로컬 모드의 동작과 출력 | 이 표의 이름 바꾸기와 옛 이름의 거절이 바뀐다 | 해당 없음 | 나머지는 기존 적합성 말뭉치가 bless 없이 통과해야 한다 |

깨지는 것은 두 갈래다. 하나는 이름 바꾸기(F9)다. 저장소마다, 작업 폴더마다 `canon migrate`를 한 번 돌려야 하고, 출력 멤버와 값과 뷰를 읽는 스크립트는 새 이름을 읽어야 한다. 별칭과 이중 읽기는 없다. 다른 하나는 원격 모드다. 켠 저장소를 0.50 이하의 canon이 열 수 없다. 그래서 이 릴리스의 CHANGELOG는 `### Breaking`으로 시작하고 0.49의 규칙대로 `canon migrate` 안내와 `<!-- canon:generated removed-051 -->` 블록(0.50 철자, 0.51 철자, 바뀐 것)을 둔다. 출력 멤버, 값, 뷰의 새 이름은 그 절의 목록에 적는다. 원격 모드의 나머지는 `### Added`다. 이 분류에 동의하는지는 질문 7이다.

- 버전 규칙: chart, 이미지, CLI는 같은 버전이다. CLI는 `server.get`의 배치 버전과 표면 버전을 읽어 모르면 `REMOTE_LAYOUT_UNSUPPORTED`, `REMOTE_SERVER_UNSUPPORTED`로 거절한다. Forgejo는 chart에서 부 버전까지 고정하고, 17의 지원 종료일과 19 LTS로 가는 순서는 DESIGN 3.1을 따른다.
- 커밋 계획(커밋마다 시험이 통과한다): (0) 이름 바꾸기와 migrate 단계와 옛 이름의 거절(F9. 이후의 코드가 새 이름 위에서 쓰이도록 가장 먼저 한다. 시나리오 문장을 다시 쓰는 `.canon/specs`의 feature 11개는 `scenario_digest`가 바뀌어 새 리뷰가 필요하므로 이 commit 안에서 그 리뷰를 다시 받는다), (1) 상수와 배치(`canon-model`), (2) `canon-server`의 토큰 교환, bootstrap, sweep과 적합성 검사, (3) chart와 compose, (4) CLI의 설정과 자격 증명과 쓰기 경로, (5) sync, publish, land와 gate 점검, (6) enable과 disable, (7) 문서와 CHANGELOG.

### F9 이름 바꾸기: hot을 progress로

사용자가 보는 이름에서 `hot`을 뺀다. 코드의 식별자도 같은 낱말로 바꿔 코드와 문서가 한 낱말을 쓴다. 별칭, 이중 읽기, 대체 경로는 없다. `cold`는 0.50에 사용자가 보는 이름으로 살아 있는 것이 없다(아래).

| 지금 이름 | 새 이름 | 보이는 곳 |
| --- | --- | --- |
| `.canon/hot.db`, `.canon/hot.db-wal`, `.canon/hot.db-shm` | `.canon/progress.db`, `.canon/progress.db-wal`, `.canon/progress.db-shm` | task, handoff, run의 sqlite 파일. 작업 폴더마다 하나다 |
| `.gitignore`의 `.canon/hot.db*` | `.canon/progress.db*` | `canon init`이 쓰는 줄, 이 저장소의 `.gitignore`, `scripts/bench/gen_corpus.py`의 말뭉치 |
| 출력 멤버 `hotStore` | `progressStore` | `docs/cli/canon.cli.json`의 보고서 8곳 |
| `store`와 `source_tier`의 값 `hot` | `progress` | purge 보고와 보고서 행, `canon-store/sql/views.sql`의 `source_tier` |
| DuckDB 뷰 `stg_hot_records` | `stg_progress_records` | `canon report build`가 만드는 뷰. `packages/website`의 `concepts/tiered-storage.mdx`가 이름을 적는다 |
| `canon init --check`의 `hot-store`와 `hot store:` | `progress-store`와 `progress store:` | init, migrate의 출력 |
| 원격의 `hot/<branch>`, 보호 `hot/**`, `repositories.get`의 `protections.hot` | `progress/<branch>`, `progress/**`, `protections.progress` | F1, F3(예약 이름) |
| `CANON_HOT_ROOT`(`INTERNAL_ENV`), `CANON_HOT_ROOT_ENV` | `CANON_PROGRESS_ROOT`, `CANON_PROGRESS_ROOT_ENV` | canon report가 자기 DuckDB에 넘기는 값 |
| 오류와 경고와 미리보기의 설명 문구 | 새 파일 이름 | `RETENTION_STORE_DENIED`, `RETENTION_STORE_UNAVAILABLE`, `STORAGE_ROWS_NOT_CARRIED`, `REPO_INVALID`의 안내(`read_cause.rs`), migrate 미리보기의 `in a hot or cold store`(`migrate_briefs.rs`). 코드의 철자는 그대로다 |
| 문서와 자료 | 새 이름 | `canon/skills/reference/canon-storage.md`, `canon-report-dashboard.md`, `README.md`, `ARCHITECTURE.md`, `docs/design/ledger-layout.md`, `packages/website`의 영어와 한국어 쪽(`concepts/tiered-storage.mdx`, `architecture.mdx`, `examples.mdx`, `cli.mdx`, `.impeccable/design.json`), `evals/tasks.json`, `scripts/bench/gen_corpus.py`, `conformance/cases`의 기대 출력 |
| 식별자 | | `HotStore`는 `ProgressStore`(`hot_store.rs`는 `progress_store.rs`), `Placement::Hot`는 `Placement::Progress`, `HOT_DB`, `HOT_DB_FILE`, `HOT_DB_GITIGNORE`는 `PROGRESS_DB`, `PROGRESS_DB_FILE`, `PROGRESS_DB_GITIGNORE`, `ReportError::HotTier`는 `ReportError::ProgressStore`, `fold_hot_kind`, `materialize_hot`, `hot_root`, `check_hot_db`와 이름에 `hot`이 든 시험과 시나리오 문장 |

- **`cold`.** 0.47이 지운 `tiers.cold`와 `aging`의 철자는 낡은 설정을 읽고 지우는 코드(`canon-store/src/storage.rs`의 `OLD_KEYS`와 `migrate_storage`의 시험 입력)와 옛 CHANGELOG, 그 제거를 설명하는 문서(`canon-storage.md`, 웹의 두 쪽)에만 남는다. 지금 canon.yaml이 받는 키가 아니고 지우는 쪽으로만 읽으므로 이름을 바꾸지 않는다. 코드 주석의 `cold tier`(`canon-learn`, `canon-store/src/archive.rs`)는 말을 고친다. 설정의 `aging.to` 값을 `archive`로 바꾸는 단계는 없다. 대상이 되는 키가 0.50에 없기 때문이다(질문 11).
- **옛 철자가 남는 자리.** `CHANGELOG.md`의 0.51 이전 항목과 0.51 항목의 생성 블록과 이름 바꾸기 목록, `.canon/changes/`의 지난 brief, `.canon/artifacts`와 장부의 증거와 기록, `tests/fixtures/v0_48`과 `ledger-0.29`의 옛 저장소 자료, 낡은 설정을 읽고 지우는 코드, 이 단계의 migrate와 거절의 시험과 fixture와 conformance와 시나리오다. 목록은 저장소의 파일(`crates/canon-cli/tests/fixtures/old-name-allowlist.txt`)로 두고 시험이 읽는다. 옛 철자를 이름으로 담는 생성 자료(`removed`의 `file` 행)는 파일 단위로 허용하지 않고 구조로 건너뛴다. 점검은 `canon schema --json`과 `docs/cli/canon.cli.json`의 `removed` 멤버와 모든 `<!-- canon:generated removed-* -->` 블록을 읽지 않는다(같은 파일에 새 이름의 멤버가 살아 있기 때문이다). 허용 목록에는 그 자료의 소스 파일, `LEGACY_PROGRESS_DB`를 정의한 파일, 지난 조사 문서 `docs/research/2026-10-22-cli-audit-surface.md`가 든다. 코드 안에서 옛 파일 이름을 적는 곳은 상수 `LEGACY_PROGRESS_DB`(옛 이름 `.canon/hot.db`)를 쓰는 넷이다. 진행 상태 단계, 단계가 끝나기 전의 계획이 파일을 찾는 함수, 옛 이름의 거절, `migrate_storage`가 낡은 설정의 기본값을 비교하는 자리다.
- **migrate 단계 `progress store`.** 실행에서는 다른 모든 단계보다 먼저 돈다(0.30의 장부 이름 바꾸기와 같다). 그러나 `migrate`는 모든 단계를 실제 저장소로 먼저 계획하고 나서 적용하므로, 계획하는 쪽이 옮기기 전의 파일을 봐야 한다. 그래서 `names` 단계의 행 다시 키 달기, 퇴역한 종류의 행 세기(`migrate_retired`), 스냅샷의 체크포인트, 저장소 설정 단계(`migrate_storage`)는 한 함수(`progress_db_for_plan`)로 파일을 찾는다. 그 함수는 옮기기 전이면 `.canon/hot.db`를, 옮긴 뒤면 `.canon/progress.db`를 돌려준다. 이 함수는 계획에서만 쓴다. 계획은 경로를 담지 않고 적용기(행 다시 키 달기, 퇴역한 행 지우기)가 진행 상태 단계 뒤에 열린 `ProgressStore`를 받는다. 옛 경로를 들고 있으면 옮긴 뒤 그 자리에 빈 파일이 새로 생겨 두 파일이 남는다. 스냅샷의 `skipped()`와 `derived()`는 두 이름과 각 sidecar를 모두 덮는다. `.gitignore`의 계획은 옛 줄이 있으면 그 줄을 바꾸고 없으면 새 줄을 더한다. 둘을 함께 쓰지 않는다. 0.48 저장소가 한 번에 0.51로 올라가는 시험은 `hot.db`에 session과 event 행이 든 새 fixture로 한다. `tests/fixtures/v0_48`은 `hot.db`가 없고 `storage:`가 이미 있어서 이 단계를 시험하지 못한다.
- **단계의 내용.** 미리보기는 `.canon/hot.db`의 이동, 종류별 행 수(task, handoff, run), 바뀌는 `.gitignore` 줄을 보이고 아무것도 쓰지 않는다. `--commit --plan-digest`는 WAL을 체크포인트하고 파일을 `.canon/progress.db`로 옮기고 `.gitignore`에서 `.canon/hot.db*` 줄만 바꾼다(다른 바이트는 그대로). 이동은 파일에 배타 잠금을 잡고 한다. 다른 연결이 파일을 열고 있으면 `STORAGE_UNAVAILABLE`(UNAVAILABLE, retryable)로 거절하고 아무것도 옮기지 않는다. 잠금 아래서 `wal_checkpoint(TRUNCATE)`를 하므로 이동 뒤 `hot.db-wal`과 `hot.db-shm`이 남지 않는다. 미리보기는 바뀐 `.gitignore`를 모든 작업 폴더가 migrate를 마친 뒤에 commit하라고 안내한다. 계획의 digest가 이동과 행 수와 줄을 모두 덮는다. 둘째 실행은 할 일이 없다. 이 단계는 `uncommitted()`의 검사에서 진행 상태 파일을 뺀다(그 파일은 옮기는 대상이고 gitignore 대상이다). 이미 `.gitignore`가 새 줄을 가진 저장소를 pull한 작업 폴더(다른 사람이 먼저 옮긴 경우)는 파일만 옮긴다. 그 사이에 `.canon/hot.db`가 추적되지 않은 파일로 보이므로 옛 이름의 거절 안내가 commit 전에 migrate를 돌리라고 말한다.
- **되돌리기.** 진행 상태 파일과 그 sidecar(두 이름 모두)는 스냅샷의 범위, 차이, 마지막 동일성 검사에서 뺀다. 대신 `migrate`가 단계 전의 파일을 체크포인트한 사본과 단계가 끝난 뒤의 내용 지문(모든 표의 행을 정렬해 sha256)을 스냅샷 옆에 둔다. `canon migrate-revert`는 `.canon/progress.db`의 지금 지문을 봉인 때의 것과 견준다. 같으면(옮긴 뒤 행을 쓰지 않았으면) 사본을 `.canon/hot.db`로 놓고 `.canon/progress.db`를 지운다. 같은 migrate의 퇴역 단계가 지운 session과 event의 행도 돌아오며 0.49가 한 약속과 같다. 다르면 `.canon/progress.db`를 체크포인트한 뒤 `.canon/hot.db`로 도로 옮긴다. 옮긴 뒤 쓴 행은 따라가고 퇴역 단계가 지운 행은 돌아오지 않으며 출력이 그 행 수를 낸다(질문 15). 어느 쪽이든 `.gitignore` 줄을 되돌린다. `.canon/hot.db`가 이미 있으면 `STORAGE_FILE_CONFLICT`로 거절한다.
- **원격 모드.** 진행 상태 파일은 추적되지 않는 작업 폴더의 파일이라 원격 모드에서도 옮길 수 있어야 한다. 그렇지 않으면 옛 파일을 가진 폴더가 영영 거절된다. 옛 `.canon/hot.db`가 있는 폴더의 `canon migrate`는 이 단계 하나만 계획하고 실행하며 종료 0이다. 기록 저장소를 바꾸는 나머지 단계는 계획에 나오지 않고 스냅샷도 만들지 않는다. 옛 파일이 없으면 `REMOTE_OPERATION_UNSUPPORTED`다. `migrate-revert`는 원격 모드에서 언제나 `REMOTE_OPERATION_UNSUPPORTED`다. 원격 저장소는 0.50이 열지 못해 내려갈 곳이 없고, 내리려면 `remote disable`이다. 옛 파일이 남은 사본에서는 사본을 확보하는 모든 명령(기록 쓰기, `remote sync`, `remote publish`, `remote land`, `gate check`)이 사본을 확보하기 전에 `progress_db_state`를 불러 `STORAGE_MIGRATION_REQUIRED`로 거절한다. 그렇지 않으면 `remote publish`가 사본의 손으로 만든 파일로 보고 옛 sqlite를 기록 저장소에 올릴 수 있다. `remote enable`의 미리보기도 같다.
- **거절.** 목적지 `.canon/progress.db`가 이미 있거나(`STORAGE_FILE_CONFLICT`), `.canon/hot.db`가 데이터베이스가 아니거나 디렉터리이면 migrate는 종료 2, `STORAGE_CORRUPT`(CORRUPT)로 거절하고 아무것도 쓰지 않는다. 진행 상태 파일은 작업 폴더마다 하나이므로 `git worktree`로 만든 다른 폴더도 각자 `canon migrate`를 돈다.
- **옛 이름의 거절.** 0.51에서 진행 상태 저장소를 여는 모든 길이 `.canon/hot.db`를 만나면 종료 2, `STORAGE_MIGRATION_REQUIRED`(REQUIRED, refused, 재시도 불가)로 거절한다. 길은 `Store`가 여는 task, handoff, run의 읽기와 쓰기, `search`와 추적 색인의 입력(`search/inputs.rs`), `report`와 `canon-report`의 뿌리(`report.rs`), `write_mode.rs`의 쓰기 검사, `init --check`이고, 같은 함수 하나(`progress_db_state`)를 부른다. `error.received`는 `.canon/hot.db`, `error.expected`는 `[".canon/progress.db"]`, `error.hint.operation`은 `migrate`이며 `error.field`는 없다. 아무것도 쓰지 않고 새 파일을 만들지 않는다. 장부의 기록 종류만 읽는 명령, `migrate`, `format`, `briefs check`, `schema`는 그 파일을 열지 않아 거절하지 않는다. 두 파일이 함께 있으면 `STORAGE_FILE_CONFLICT`(CONFLICT, refused)로 거절하고 `message`가 둘을 이름으로 적으며 `hint.text`가 둘 중 남길 쪽을 정하고 다른 쪽을 옆으로 치운 뒤 `canon migrate`를 돌리라고 말한다. 철자는 0.50이 쓰는 제거된 철자 표에 `file` 종류의 행(`.canon/hot.db`, `.canon/progress.db`, `since` 0.51.0)으로 더한다. 표의 생성기(`removed_028::releases`는 모르는 `since`를 0.48.1과 0.49.0으로 읽는다)와 `docs_generated`의 블록 이름을 0.51까지 넓히고, 거절과 spec의 `removed` 절과 CHANGELOG의 생성 블록이 그 자료 하나를 읽는다. 출력 멤버와 값과 뷰의 새 이름은 사용자가 치지 않는 이름이므로 CHANGELOG의 목록에 적고 표에는 넣지 않는다.

## Acceptance

- F1 `canon-server check`가 Forgejo 17.0.2에서 통과하고 6개 점검이 각각 이름으로 나온다. 같은 검사가 compose로 띄운 빈 인스턴스에서도 통과한다. `prepare`를 두 번 돌려도 계정, 조직, 팀, 토큰이 늘지 않고, 토큰 파일을 지운 뒤 돌리면 토큰이 다시 만들어진다. `tokens.create`가 만든 토큰은 그 저장소에 push되고 다른 저장소에서는 git이 403이다. 만료 시각이 지난 토큰은 `sweep` 뒤 401이다. CI 경로로 없는 저장소를 부르면 `REPOSITORY_NOT_FOUND`이고 저장소가 만들어지지 않으며, 조직 관리자 경로는 `defaultBranch`로 저장소를 만들고 기본 브랜치가 그 이름으로 남는다. 조직 관리자가 아닌 Forgejo 토큰은 `OWNER_DENIED`(`NOT_ORG_OWNER`)다. 실패 경로: 허용 목록에 없는 소유자는 `OWNER_DENIED`(`NOT_ALLOWED`), `aud`가 다른 토큰과 만료된 OIDC 토큰은 `AUTHENTICATION_REQUIRED`(401), Forgejo가 내려가 있으면 `UPSTREAM_UNAVAILABLE`(재시도 가능)이고 계정과 저장소가 만들어지지 않는다. 의존 방향 시험이 `canon-server`가 `canon-store`, `canon-gate`, `canon-cli`에 의존하면 실패한다. 서버의 연산이 `atip`의 HTTP 검사에서 검사기가 다루는 범위만큼 통과한다(가정의 HTTP 검사 범위).
- F2 canon 저장소의 사본(0.49 시점)을 서버에 enable하면 미리보기의 파일 수가 57,249이고, 실행 뒤 기록 저장소의 tree에서 두 추가 파일을 뺀 것이 제품 HEAD의 `.canon/` 추적 tree와 같다. 실행 뒤 `git status`가 깨끗하고 `canon status`가 원격 모드를 보고한다. 3의 push 뒤 프로세스를 죽이고 같은 명령을 다시 돌리면 push 없이 4부터 이어져 같은 결과가 나온다. 전환 PR을 합쳐 pull한 enable한 폴더는 다음 명령에서 사본의 지워진 파일이 복원되고 사본이 깨끗하다. 전환 뒤 새로 clone한 제품 저장소에서 `evidence add`와 `gate check`가 사본 확보부터 끝까지 돈다. enable 뒤 전환 합치기 전에 로컬 모드로 합쳐진 PR의 `.canon/` 변경이 전환의 land(`import`)로 기록 저장소에 들어간다. 열려 있던 branch가 `sync --adopt`로 기록 branch를 얻고 제품 index에서 `.canon/`이 빠진다. 실패 경로: 작업 트리가 깨끗하지 않으면 `REMOTE_WORKTREE_CONFLICT`이고, 서버가 다른 기록 있는 저장소에는 `REPOSITORY_CONFLICT`이며, 검증이 다르면 `REMOTE_VERIFY_FAILED`이고, 미리보기 뒤 제품 HEAD가 바뀌면 `PLAN_STALE`이고 아무것도 만들어지지 않는다.
- F3 원격 모드에서 `evidence add`가 서버의 기록 branch에 commit 하나를 만들고 표기가 F3의 commit 표기를 갖는다. `--input` 배열 batch는 commit 하나다. 같은 명령을 두 번 돌리면 두 번째는 `unchanged`다. 서버를 내리면 쓰기는 `REMOTE_UNAVAILABLE`로 거절되고 `.canon/`의 파일과 사본의 HEAD가 바뀌지 않는다. 제품의 기본 브랜치에서 쓰면 시작하기 전에 `REMOTE_BRANCH_DENIED`(`DEFAULT_BRANCH`)이고 서버로 아무 요청도 가지 않는다. 일반 계정으로 기록 기본 branch에 직접 push하면 `REMOTE_PUSH_FAILED`(`PROTECTED`)이고 재시도하지 않는다. 같은 branch에 동시에 쓰는 두 프로세스가 모두 반영되고 파일이 겹치지 않는다. 충돌 없는 쓰기 한 번은 서버에 fetch 한 번과 push 한 번만 보낸다(서버 쪽 요청 로그로 센다). 로컬 모드의 같은 명령은 네트워크를 쓰지 않는다(소켓을 막은 환경에서 통과). 모든 쓰기 operation이 분류표에 있다. `migrate`, `migrate-revert`, `purge`, `ledger compact`, `artifacts prune`은 원격 모드에서 `REMOTE_OPERATION_UNSUPPORTED`이고 `.canon/`이 그대로다(옛 `.canon/hot.db`가 있는 폴더의 `migrate`만 F9의 예외다). 실패 경로: 자격 증명이 없으면 `REMOTE_CREDENTIAL_REQUIRED`, `remote:` 없는 `mode: remote`는 `CONFIG_INVALID`, 시작할 때의 fetch가 403이면 `REMOTE_DENIED`(종료 2), push가 403이면 `REMOTE_PUSH_FAILED`(`DENIED`)(종료 1), detached HEAD에서 `--from-ci` 없이 쓰면 `REMOTE_BRANCH_REQUIRED`이다.
- F4 제품 branch에서 쓴 기록이 같은 이름의 기록 branch에만 있고 기본 branch에는 없다. main을 받아온 뒤 `remote sync`가 새 반영 commit을 합치고 두 번째 실행은 `unchanged`다. 손으로 고친 brief는 `remote publish`로 commit 하나가 되고 다시 부르면 `unchanged`다. 실패 경로: `progress/x`와 `canon/enable-remote` 제품 branch의 쓰기는 `REMOTE_BRANCH_DENIED`(`RESERVED`)다. 겹치는 초안이 있을 때 sync와 branch 전환은 `REMOTE_DRAFT_CONFLICT`로 멈추고 파일을 덮어쓰지 않는다.
- F5 GitHub Actions의 OIDC 토큰을 흉내 내는 시험용 발급자로 `remote exchange`가 CI 일반 계정과 반영 계정의 토큰을 규칙대로 가려 내준다(`ref`가 기본 브랜치이고 `push`일 때만 반영 계정). 새로 clone한 CI 작업에서 `remote exchange --from-ci`가 사본 없이 첫 명령으로 돈다. PR 환경(detached HEAD, `GITHUB_HEAD_REF` 설정)에서 `gate check --from-ci`가 PR head branch의 기록 branch를 읽고 `evidence add-all --from-ci`가 그 branch에 쓴다. 기본 브랜치 push 환경에서는 `evidence add-all --from-ci`가 `REMOTE_BRANCH_DENIED`(`DEFAULT_BRANCH`)다. 원격 모드의 gate가 로컬 모드와 같은 증거에서 같은 판정을 낸다. `remote_tree`, `remote_land`, `remote_land_integrity` 각각을 어기는 저장소에서 gate가 실패하고 이름이 나온다. 기본 브랜치 push 워크플로의 예시 순서(`exchange`, `land`, `gate check`)가 통과하고 land를 뺀 순서는 `remote_land`로 실패한다. 개발자 기계의 `gate check`는 `remote_land`를 하지 않는다. pre-commit은 서버가 없을 때 `CANON_GATE_ADVISORY=1`이면 통과하고 `0`이면 `REMOTE_UNAVAILABLE`로 막는다. 실패 경로: ==**서버가 내려가 있으면 gate는 `REMOTE_UNAVAILABLE`로 거절하고 오래된 사본으로 통과시키지 않는다.**==
- F6 merge commit, squash, rebase 세 방식으로 합쳐진 제품 commit 각각에 반영 commit이 하나 생기고(PR 조회를 시험용 응답으로 대신한다) 표기가 맞다. 기록 없이 합쳐진 PR과 기본 브랜치에 직접 push한 commit은 `empty` 반영 commit이 생기고 `remote_land_integrity`를 통과한다. 전환 PR의 합치기는 `import` 반영 commit이다(`canon/enable-remote`에는 기록 branch가 생기지 않는다). 같은 job을 다시 돌리면 `unchanged`다. 실패 경로: 반영 계정이 아닌 토큰으로는 기록 기본 branch에 push되지 않는다(0단계의 시험을 그대로 쓴다). 충돌이 나면 CI가 `REMOTE_MERGE_FAILED`로 실패하고 서버의 기본 branch는 그대로다.
- F7 enable한 저장소를 disable하면 제품 branch의 `.canon/` 추적 tree가 enable 직전과 같고 `.gitignore`의 바이트가 enable 직전과 같다(`.canon/` 밖의 줄이 있는 파일로 시험). disable만으로는 서버가 바뀌지 않는다. disable PR을 합친 뒤 `remote archive --url`이 기록 저장소를 읽기 전용으로 두고 지우지 않는다. 실패 경로: 사본이 서버와 다르면 `REMOTE_COPY_STALE`이고 서버와 제품 저장소는 그대로다. 기록 기본 branch보다 앞선 기록 branch가 있으면 `REMOTE_RECORDS_CONFLICT`가 그 목록을 낸다. 검증이 다르면 `REMOTE_VERIFY_FAILED`이고 만든 branch가 지워진다. 합치지 않은 disable PR 상태에서 `remote archive`는 `REMOTE_MODE_CONFLICT`이고 원격 모드의 쓰기와 land가 계속 된다. 서버에 없는 저장소는 `REPOSITORY_NOT_FOUND`다.
- F8 로컬 모드 저장소에서 기존 시험 전체가 bless 없이 통과하고 출력 바이트가 0.50과 같다(소켓을 막은 환경, 이름 바꾸기의 줄만 예외로 F9가 정한다). 분류표의 행마다 시험이 있다. 0.50의 canon으로 원격 저장소를 열면 `CONFIG_INVALID`다.
- 서버의 오류: 서버가 아직 모르는 저장소에 `remote exchange`는 `REPOSITORY_NOT_FOUND`, `remote archive`도 `REPOSITORY_NOT_FOUND`이고, 허용 목록 밖의 소유자는 `OWNER_DENIED`, 검증에 실패한 자격 증명은 `AUTHENTICATION_REQUIRED`, 내려간 Forgejo는 `UPSTREAM_UNAVAILABLE`(재시도 가능)이며 모두 종료 2이고 아무것도 쓰지 않는다. 전환 PR의 CI는 `canon/enable-remote`에서 `evidence add-all --from-ci`가 `REMOTE_BRANCH_DENIED`(`RESERVED`)다. detached HEAD에서 `remote land --branch`는 기록 branch를 고르고 `Canon-Product-Ref`는 기본 브랜치다.
- F9 0.50 모양의 저장소(task, handoff, run의 행이 든 WAL 모드의 `.canon/hot.db`와 sidecar, `.canon/hot.db*` 줄과 다른 줄이 든 `.gitignore`)에서 `canon migrate`의 미리보기는 이동과 종류별 행 수를 내고 아무것도 쓰지 않는다. `--commit --plan-digest` 뒤 `.canon/progress.db`의 종류별 행과 내용이 이전과 같고 `.canon/hot.db*`가 없으며 `.gitignore`는 그 줄만 바뀌었고 새 줄이 둘 생기지 않았다. 둘째 실행은 할 일이 없다. 옮긴 뒤 새 행을 쓰고 `migrate-revert`를 돌리면 `.canon/hot.db`가 그 새 행을 포함하고 `.gitignore` 줄이 돌아온다. session과 event 행이 든 WAL 모드의 `hot.db`와 0.46 이전의 `tiers:` 설정을 가진 fixture는 한 번의 migrate로 퇴역한 행이 지워지고 `storage:` 블록과 `.canon/progress.db`에 이르며 `.gitignore`에 줄이 중복되지 않고 둘째 실행은 비어 있다. 그 뒤 `migrate-revert`는 옮긴 뒤 행을 쓰지 않았으면 지워진 session과 event 행까지 `hot.db`에 돌려놓고, 행을 쓴 뒤이면 쓴 행을 지키고 지워진 행 수를 출력에 낸다. 새 줄을 가진 `.gitignore`를 pull한 둘째 clone(옛 `hot.db`가 있다)은 `canon migrate`가 `uncommitted` 거절 없이 파일만 옮긴다. 원격 모드의 작업 폴더에 옛 `.canon/hot.db`가 있으면 `canon migrate`는 그 단계만 돌려 종료 0으로 `.canon/progress.db`에 이르고 기록 저장소의 파일은 바뀌지 않는다. 옛 파일이 없으면 `REMOTE_OPERATION_UNSUPPORTED`이고 `migrate-revert`는 언제나 그렇다. 옛 파일이 남은 사본에서 기록 쓰기, `remote sync`, `remote publish`는 `STORAGE_MIGRATION_REQUIRED`이고 서버로 아무것도 가지 않는다. 옛 파일이 남은 저장소에 `remote enable`은 `STORAGE_MIGRATION_REQUIRED`다. 옮기지 않은 저장소에서 `canon query --kind task`, `canon search`, `canon report build`, `canon init --check`는 모두 종료 2, `STORAGE_MIGRATION_REQUIRED`, `error.received` `.canon/hot.db`, `error.expected` `[".canon/progress.db"]`, `error.hint.operation` `migrate`이고 `.canon/progress.db`가 생기지 않으며 `--kind change`는 읽힌다. `migrate`, `schema`, `briefs check`, `format`은 거절하지 않는다. 두 파일이 함께 있으면 거절과 migrate와 migrate-revert가 모두 `STORAGE_FILE_CONFLICT`이고 둘을 이름으로 적으며 아무것도 쓰지 않는다. 한쪽을 옆으로 치우면 다음 `migrate`가 성공한다. 데이터베이스가 아닌 `.canon/hot.db`는 migrate가 `STORAGE_CORRUPT`로 거절한다. 다른 연결이 `.canon/hot.db`를 열고 있으면 `STORAGE_UNAVAILABLE`이고 아무것도 옮기지 않으며, 옮긴 뒤에는 `hot.db-wal`과 `hot.db-shm`이 남지 않는다. 옛 이름 점검은 `git ls-files`의 모든 파일에서 허용 목록 밖의 이름을 찾는다. 정규식은 `hot\.db|hot_db|hotStore|hot_store|HotStore|HotTier|HOT_DB|HOT_ROOT|hot-store|hot store|stg_hot|Placement::Hot|"hot"|'hot'|(?<![A-Za-z])hot/|hot_root|fold_hot|materialize_hot|hot[ _-](db|tier|rung)\b`와 백틱으로 감싼 낱말 hot와 `cold`가 저장소 이름으로 쓰인 형태(`tiers\.cold|to: cold|cold[ _-]?(tier|rung|store)`)이고, `hot deals`, `builds cold` 같은 영어 문장은 걸리지 않는다. `canon schema --json`의 출력과 두 언어의 웹 문서도 같은 점검을 받되 `removed` 멤버와 `canon:generated removed-*` 블록은 구조로 건너뛴다. 건너뛰기가 같은 파일의 나머지를 가리지 않는지는 `hotStore`를 일부러 남긴 fixture가 걸리는 것으로 시험한다. conformance의 expected 출력과 spec은 새 이름으로 다시 쓰이고, 되돌려 읽으면 이름이 든 줄만 이전과 다르다. 새 철자 표의 생성 블록이 CHANGELOG와 CLI 문서에서 바이트 단위로 같다.
- 절차: 이 변경은 feature다. `canon briefs check`가 종료 코드 0이다. 독립 행위자의 플랜 리뷰가 `approve`이고 P0, P1이 없다. 승인은 사람의 답이다. 흐름 단계마다 시나리오가 있고 표면마다 실패 사례가 있으며, 시나리오마다 evidence와 다른 행위자의 review가 있다. 이 브랜치에는 구현이 없다. 되돌리는 방법은 저장소마다 `canon remote disable`이다. 릴리스를 되돌리는 방법은 chart를 이전 버전으로 돌리는 것이다.

## Questions and assumptions

- 질문 1: 진행 상태(task, run, handoff)의 `progress/<branch>` 쓰기를 이 릴리스에서 뺄지? 기본은 뺀다. 결정(진행 상태는 별도 브랜치, 기본 브랜치에 합치지 않음)은 그대로이고 구현 시점만 한 릴리스 늦춘다. 이유는 0단계 실측이다. 쓰기 한 번(fetch, commit, push)이 1~2초이고 task와 run은 canon 쓰기 중 가장 잦으며, 같은 branch에 쓰는 세션이 넷이면 거절이 잦다. 1단계는 `progress/**` 보호를 서버에 걸어 두어 배치 버전 1에서 이름 공간을 예약한다. 다음 변경에서 쓰기를 더하고 정리(규칙을 지우고, branch를 지우고, 규칙을 다시 만드는 세 단계. 실측으로 가능함)를 더한다. 이 변경에 넣기를 원하시면 F3에 단계 하나를 더해야 하고 시험과 구현이 크게 는다.
- 질문 2: 쓰기 한 번(fetch, commit, push)이 loopback에서 load가 낮을 때 중앙값 1~2초(load 2.5~8에서 1.0초, load 4~6에서 1.9초에 p90 2.6초)라는 실측을 받아들일지? DESIGN은 0.1~0.3초로 추정했다. 기본은 받아들인다. git의 push만은 0.6~0.8초였고 `file://`의 push는 0.06초였다. 나머지는 Forgejo를 거치는 시간이고 구간별로 나누지는 못했다. 서버와의 왕복 시간이 더해지고 load가 있으면 몇 배가 된다. 에이전트가 쓰기 명령을 많이 부르면 체감이 크다. batch로 한 번에 쓰는 것을 권한다.
- 질문 3: 원격 모드의 gate가 더하는 점검 셋(`remote_tree`, `remote_land`, `remote_land_integrity`)을 `policy.yaml`에 두지 않고 gate 안에 고정해도 되는지? 기본은 고정한다. DESIGN의 원칙 4(gate의 판정 규칙은 모드에 따라 달라지지 않는다)와 충돌하지 않는다고 본다. 같은 규칙을 기록이 놓인 자리가 달라서 하나 더 확인하는 것이다. 정책의 요구를 바꾸는 일이므로 오너가 정한다.
- 질문 4: 1단계의 forge를 GitHub(`github.com/<owner>/<name>`)로 한정해도 되는지? 기본은 한정한다. CI 신원 어댑터가 GitHub Actions 하나뿐이기 때문이다. 다른 forge의 이름 규칙(조직 이름에 호스트를 넣는 등)은 그 어댑터와 함께 정한다. 배치 버전 1은 이름을 더하는 것을 막지 않는다.
- 질문 5: 전환 branch의 push와 PR을 canon이 하지 않고 사람이 하게 해도 되는지? 기본은 그렇게 한다. canon은 제품 forge에 쓰지 않는다. 처음 쓰는 사람은 `git push`와 PR을 직접 해야 한다. `remote land --from-ci`가 PR 조회 한 번을 읽는 것만 예외다(질문 8).
- 질문 6: 이미지와 chart의 게시처를 GitHub Container Registry(`ghcr.io/journeyworker`)로 해도 되는지? 기본은 그렇게 한다. 사내는 Harbor로 옮겨 쓴다. 릴리스 번호는 0.51.0으로 가정했다.
- 질문 7: 이 릴리스를 `### Breaking`으로 내고 이름 바꾸기(F9)와 원격 저장소를 0.50 이하가 거절하는 것을 모두 그 절에 적어도 되는지? 기본은 그렇게 한다. 승상의 이름 지시가 `.canon/hot.db`와 출력 멤버를 바꾸므로 0.51은 어차피 깨지는 릴리스다. 원격 저장소의 거절은 켠 저장소에서만 일어나고 `remote disable`로 되돌릴 수 있다는 점을 같은 줄에 적는다. 0.49의 규칙대로 `canon migrate`와 별칭 없는 표를 첨부한다.
- 질문 8: `remote land --from-ci`가 `GITHUB_TOKEN`으로 GitHub의 "commit에 연결된 PR" 조회 한 번을 해도 되는지? 기본은 한다. merge commit의 부모와 squash, rebase한 commit에서 기록 branch 이름을 git만으로는 알 수 없다. 워크플로에 `permissions: pull-requests: read`가 더해진다. 하지 않으려면 land마다 `--branch`를 사람이나 워크플로가 주어야 한다.
- 질문 9: 서버가 저장소를 만드는 시점을 DESIGN의 "첫 토큰 교환"에서 "enable의 조직 관리자 경로"로 옮기고, 그 경로가 내는 반영 계정 토큰의 수명을 10분(`enableTokenTtl`)으로 줄여도 되는지? 기본은 그렇게 한다. CI는 제품의 기본 브랜치를 모르므로 CI가 저장소를 만들면 잘못된 기본 브랜치나 반영 계정 판정이 생긴다. 그 토큰은 기록 기본 branch에 쓸 수 있어서 짧게 두었다. 되돌리면 `tokens.create`에 기본 브랜치의 출처를 정해야 한다.
- 질문 10: 기본 브랜치 push CI에서는 `evidence add-all --from-ci`로 CI 증거를 쓰지 못하고(`REMOTE_BRANCH_DENIED`(`DEFAULT_BRANCH`)), PR의 CI가 PR의 기록 branch에 쓴 증거가 land로 기본 branch에 들어가는 것을 받아들일지? 기본은 받아들인다. 기록 기본 branch는 land만 쓰는 보호 branch이기 때문이다. `spec_coverage.require_ci_run`을 쓰는 저장소는 기본 브랜치 push 때 그 push의 새 CI 실행 증거가 없고 PR의 실행 증거를 본다. 로컬 모드의 같은 워크플로와 판정이 달라질 수 있으므로 정책에 영향이 있다.
- 질문 11: 이름 바꾸기 지시(#239)의 "저장 단계 `cold`를 `archive`로"는 0.50에 바꿀 대상이 없다. `aging:`과 `tiers:`는 0.47이 지웠고(`canon.yaml`이 받는 키는 `storage:`뿐이다) `to: cold`는 낡은 설정을 읽는 `migrate_storage`의 입력 자료로만 남아 있다. 그래서 이 brief는 `aging.to` 값을 바꾸는 단계를 두지 않고 `aging:` 키를 다시 받지 않는다. 또 `archive`는 0.50에서 이미 `.canon/archive/`(대체된 기록의 옛 판)와 `crates/canon-store/src/archive.rs`의 이름이다. 오래된 진행 상태를 옮기는 저장 단계를 앞으로 만든다면 그 이름이 겹치는지 그때 정해야 한다. 기본은 이번에 `cold`를 이름으로 쓰지 않고 `archive`를 새 의미로 쓰지 않는다. 승상이 `aging:`을 되살리려는 뜻이었다면 설정 키 하나를 새로 만드는 별도 변경이다.
- 질문 12: 서버의 예약 이름 `progress`와 `progress/**`가 제품 branch의 흔한 이름과 겹칠 수 있다. `progress/<이름>`은 제품 branch 이름으로 쓰는 팀이 많을 것이다. 기본은 이름을 `progress/`로 예약하고 겹치는 제품 branch의 기록 쓰기를 `REMOTE_BRANCH_DENIED`(`RESERVED`)로 거절한다. 거절이 잦으면 이름 공간을 `canon/progress/` 같은 더 긴 이름으로 옮겨야 하고, 한 번 정하면 배치 버전 1의 이름 규칙이므로 이 릴리스에서 정한다.
- 질문 13: 옛 철자를 일부러 남기는 자리(F9의 "옛 철자가 남는 자리")를 이렇게 정해도 되는지? 기본은 기록(지난 brief, 증거, CHANGELOG의 지난 항목, 옛 저장소의 시험 자료)을 고치지 않고, 코드에서는 상수 하나(`LEGACY_PROGRESS_DB`)와 낡은 설정을 읽고 지우는 표만 둔다. 이것은 옛 이름의 별칭이 아니다. 읽어서 거절하거나 옮기는 데만 쓴다.
- 질문 14: 전환 PR의 CI는 `canon/enable-remote`가 예약된 이름이어서 `evidence add-all --from-ci`를 하지 못하고, `spec_coverage.require_ci_run`을 쓰는 저장소의 전환 PR은 그 요구에서 실패해도 되는지? 기본은 그렇게 한다. 그 PR의 tree가 이미 원격 모드이고 기록 branch를 만들면 전환의 반영 commit이 모양을 하나로 정하지 못하기 때문이다. 정책에 영향이 있으므로 오너가 정한다. 대안은 그 branch의 `--from-ci` 쓰기만 기록 없이 성공으로 끝내는 것이다.
- 질문 15: `migrate-revert`가 옮긴 뒤 쓴 행을 지키는 것(F9)과, 같은 migrate의 퇴역 단계가 지운 행을 돌려놓겠다는 0.49의 약속이 부딪히는 경우를 이렇게 정해도 되는지? 기본은 옮긴 뒤 쓴 행이 없으면 지워진 행을 돌려놓고, 쓴 행이 있으면 그 행을 지키고 지워진 행은 돌려놓지 않으며 행 수를 출력에 낸다. 대안은 쓴 행이 있으면 revert를 거절하는 것이다. 그러면 되돌리기가 영영 막히는 저장소가 생긴다.
- 가정: Forgejo의 쓰지 않는 저장소 기능을 끄는 설정(이슈, PR, 위키, 프로젝트, 패키지, Actions)은 0단계에서 시험하지 않았다. 적합성 검사가 확인한다. 서버의 사람 로그인(OAuth2와 PKCE), 샌드박스 에이전트의 검증기 어댑터는 이 릴리스에 없다. 사람과 에이전트는 Forgejo의 개인 토큰을 `remote login --token-stdin`으로 저장한다. 어댑터는 같은 `tokens.create` 위에 더하므로 다음 변경에서 계약을 바꾸지 않는다.
- 가정: GitHub Actions의 OIDC 토큰을 서버가 검증하는 부분(서명, `aud`, 클레임)은 0단계에서 시험하지 않았다. 0단계는 관리자가 만든 좁힌 토큰의 push와 거절까지다. 검증은 시험용 발급자로 한다.
- 가정: 0단계에서 시험하지 않은 서버 쪽 호출은 `Forgejo-Token`으로 조직 `Owners` 팀 구성원을 확인하는 호출, `prepare`의 조직과 `writers` 팀 생성, 기본 브랜치를 되돌리는 호출, 저장소를 읽기 전용으로 두는 `repositories.archive`의 호출(Forgejo의 저장소 보관 PATCH), 협업자 둘과 확인 호출까지 더한 bootstrap의 호출 수, 토큰 파일을 쓰는 Helm hook Job의 Secret 권한이다. 구현의 첫 단계에서 적합성 검사로 확인한다.
- 가정: `atip`의 HTTP 검사는 열 개 binding 중 하나만 검사한다(atip `spec/STATUS.md`, 1판 조사 때 읽음). 그래서 F1의 점검은 검사기가 다루는 범위만큼으로 적었다.
- 가정: canon 저장소 크기의 기록은 첫 clone이 10~17초다. 대부분 checkout이므로 `--depth`는 효과가 없고 사본은 한 번만 clone한다.
- 위험: 같은 계정이 협업자인 모든 저장소의 메타 정보가 좁힌 토큰으로도 읽힌다(`GET /repos/…`가 200, 파일과 branch는 403). 저장소 이름이 비밀이면 안 된다. 조직 단위로 반영 계정을 나누는 것은 질문으로 올리지 않았다.
- 위험: 규칙을 잠시 지우는 시간(20개 기준 약 1초) 동안 `progress/**`에 강제 push가 가능하다. 이 릴리스에는 `progress/**`에 쓰는 코드가 없고 정리도 없으므로 해당하지 않는다. 정리를 더하는 변경에서 다시 본다.

## Out of scope

- `progress/<branch>`에 진행 상태를 쓰고 읽는 일과 그 정리(질문 1), 사람의 OAuth2 로그인, 샌드박스 검증기 어댑터, 사람의 GitHub 외 CI(GitLab CI, Forgejo Actions), GitHub 외 forge의 이름 규칙.
- 공개 인스턴스(`canon.chorok.dev`)와 터널, 사내 인스턴스의 매니페스트(인트라넷 저장소의 별도 변경), 익명 읽기를 쓰는 fork PR의 gate.
- 백업의 S3 올리기, 소유자별 할당량, 현황판, 서버 서명 승인, Git LFS, Forgejo 18과 19로의 올리기.
- 오프라인 쓰기 대기열, 두 모드를 섞은 저장, 서버에서 gate 실행, Forgejo의 포크와 패치.
- forge API로 PR을 만드는 일, 제품 저장소를 canon 서버가 읽는 일.
- 이 brief가 정한 이름 바꾸기(F9)와 `gate.check`의 선택 인자 둘 밖에서 기존 operation의 인자, 출력, 철자, 오류 코드를 바꾸는 일.

Approved: journey 2026-12-06T04:09:56Z — "journey approved in guillotine #257: option approve, all questions at their defaults" (relayed by orchestrator canon-ALB via guillotine) (code tree b1618f87ba3790620b7088ef82e3ae01be6fd615) (brief sha256:090fabb7498c19d548830db82a1162ef18a1995c515848ceec56107c69af8ded)
