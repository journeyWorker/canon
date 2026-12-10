# canon 0.54.0 (DRAFT for journey's approval): OpenSpec 지원 종료. `openspec` 계획 방언, 그 write-back과 ingest 어댑터, 그 이름을 적은 문서와 스킬과 적합성 사례와 시나리오를 지운다(#183)

Source: canon `origin/main` `fc4b78cfe`(0.52.1)의 `crates/canon-ingest/src/plan_adapters/openspec.rs`, `artifact_adapters/openspec_task.rs`, `plan_registry.rs`, `plan_writeback.rs`, `crates/canon-cli/src/plans.rs`, `gate.rs`, `brief.rs`, `migrate.rs`, `init.rs`, `dispatch.rs`, `references.rs`, `status.rs`, `removed_028.rs`, `scaffold_comments.rs`, `canon/skills/reference/*`, `conformance/cases/*`, `.canon/specs/*`. 이슈 journeyWorker/canon #183, #178. bard#1642(KantoRegion/bard, 병합 2026-12-08T15:17:54Z). 계획 리뷰 라운드 1(`plan-reviewer-053`, 커밋 `60c6b0e39c`).

이 brief는 DRAFT이고 journey의 승인을 기다린다. 제거 자체는 정해진 결정이다(guillotine #312: "그 openspec 이제 아무도 안쓰더라 지원종료하잠."). 이 brief가 묻는 것은 제거 계획이다.

절차: 이 brief는 삭제·폐기(기능, 방언, 파일, 시나리오를 없앤다)다. journey의 2026-12-08 규칙(MEM-VIV-2612-0857-3)은 삭제·폐기를 journey가 기다리는 항목으로 둔다. 그래서 위임 승인의 범위 밖이고 journey가 직접 승인한다. 0.53이 낼 `touches: [deletion]`이 이 brief에 해당한다(0.53은 아직 나오지 않았다). 이 brief는 계획 리뷰의 질문이 아니다.

## Intent

- journey가 2026-12-07에 OpenSpec 지원 종료를 정했다(MEM-VIV-2612-0494-9). 0.52는 암묵 소스만 지웠다(#178). 이 변경은 `plans.sources`의 `openspec` 방언, openspec change 디렉터리의 `PlanWriteBack`, ingest 어댑터(계획 어댑터 `openspec`과 artifact 어댑터 `openspec_task`), 그 이름을 적은 문서와 스킬과 적합성 사례와 시나리오를 한 변경에서 지운다. 메모리 MEM-VIV-2612-0359-7의 교훈이 그 방식이다: 하나씩 지우면 기본값과 문서가 남아 되살아난다. 그래서 코드, 문서, 시험, 시나리오를 같은 변경에서 지우고 되살아나면 실패하는 시험을 둔다.
- 이슈의 선행 조건("bard를 먼저 옮기거나 보관한다")은 충족되었다. bard#1642가 2026-12-08에 bard의 `openspec` 소스를 지웠다. `openspec/changes` 78개와 보관 72개는 역사로 남고 가져오지 않았다. 마지막으로 `openspec/`을 건드린 커밋은 2026-09-30이다.
- 이슈의 선행 조건은 하나 더 있다. 활성 `openspec` 소스를 가진 저장소가 bard 말고도 있다(아래 조사: nyang-quest, tactus). 이 변경은 그 둘을 고치기 전에 릴리스하지 않는다(질문 1).
- 날짜가 어긋난다. bard#1642의 본문은 "canon 0.53 removes the OpenSpec dialect"라고 적는다. 0.53은 이 변경이 아니라 `canon-0-53`(위임 범위, #197)이다. 이 brief는 0.54.0이다.

## Desired outcome

- `openspec` 코드 경로가 남지 않는다: 계획 어댑터, `PlanWriteBack` 구현, artifact 어댑터 `openspec_task`, 레지스트리의 항목, 외부 `proposal.md`를 찾는 brief 판정, migrate의 openspec 단계(0.16/0.17 배치를 옮기는 일, 0.52의 `plans.sources` 쓰기), `canon init`의 주석 예시, 문서, 스킬, 적합성 사례, 이 변경에 묶인 시나리오, 웹사이트, evals.
- ==**`dialect: openspec`을 적은 `canon.yaml`은 제거된 철자의 거절로 거절된다.**== 거절은 대체를 이름 붙인다: 그 소스를 지우고 디렉터리는 역사로 둔다. 거절의 코드, 종료 코드, `refused`는 명령마다 아래 표가 정한다.
- 외부 계획 방언은 `superpowers`(읽기 전용) 하나가 남는다. 외부 계획의 task를 뒤집는 길이 없어지고 canon 자신의 `.canon/changes/<slug>/tasks.md`만 뒤집힌다.
- 영향받는 저장소는 둘이다(nyang-quest, tactus). 둘의 `canon.yaml`을 먼저 고치고 릴리스한다. 고치지 못한 저장소는 0.54로 올리는 순간 아래 거절을 본다.

### 영향받는 곳(조사)

방법: `gh repo list`로 토큰이 보는 조직 여덟 곳(journeyWorker 104, KantoRegion 147, NHNNEXT 46, vinyfans 8, Vivident-UI 3, vivident-b2b 2, Vivident-ART 1, anisibellum 0)의 저장소를 보관된 것까지 읽어 311개를 얻고, 각 기본 브랜치의 `canon.yaml`을 contents API로 읽어 YAML로 해석했다(`Bun.YAML.parse`로 `plans.sources[].dialect`를 판정하므로 `{dialect: openspec, root: .}` 같은 흐름 형식과 블록 형식 모두 잡는다). `canon.yaml`이 있는 저장소는 28개이고 283개는 404다(다시 읽어도 모두 404, 일시 오류 없음). 원자료는 NAS `nas:forca-storage/projects/canon/2026-12-08-0.53-plan/`(`survey-plans-sources.txt`, `canon-yaml-copies.tgz`, `README.md`)에 있다. 첫 조사는 `~/Workspace`의 작업 트리와 0.52의 21개 목록만 읽었고 grep이 블록 형식의 줄만 봐서 이 둘을 놓쳤다.

| 결과 | 저장소(기본 브랜치 `main`의 SHA) | 증거 |
| --- | --- | --- |
| ==**활성 `dialect: openspec` 소스: 2개**== | journeyWorker/nyang-quest `a063928e71`, journeyWorker/tactus `ac518ec538` | `plans.sources: [{dialect: openspec, root: openspec/changes}]`. 둘 다 `.canon/` 아래에 changes나 specs가 없다(트리 읽기) |
| `superpowers` 소스만 | KantoRegion/bard `2a43967c2e`(`docs/superpowers/plans`), journeyWorker/lifeshot `e36cda12a5`(`docs/plans`) | bard#1642가 openspec 소스를 지웠다 |
| `sources: []` | KantoRegion agent-catalog `d73b63afcf`, agent-governance `6ede4710fe`, agent-memory `31f398cb1a`, archive `39e0e542f3`, eevee `9aa18cf655`, effectrum `cf5404503e`, forca `0c8d703d1e`, intranet `a7b96f886b`, kino `431ca873af`, lots `fc92d1a1d2`, oshiz-qa `1afb46a7fa`, sprix `fa7833629b`, vivid-ui `bf8c39c954`. journeyWorker atip `3df5864bde`, brinewake `4849fcac57`, canon `cea05766e0`, lute `0956bea89b`, nabom-log `80602242dd`, nabom-log-private `d8e1b866c0`, pit-wall `f1433d7978`, storyboard `5c4d64f0d9`, tidehollow `8f9749efa2`. vivident-b2b pelago `d427d2683b`, pelago-site `584ab0063c` | 영향 없음. 이 가운데 주석 예시 `#   - dialect: openspec ...`만 가진 곳이 많다(아래 주석 단계) |

- nyang-quest: 마지막 커밋 2026-07-22, 저장소에 `openspec/` 디렉터리가 없다(트리에 `README.md`뿐). 소스 `root: openspec/changes`가 없는 디렉터리를 가리키므로 0.52.1에서도 계획을 읽는 명령은 "plan source root does not exist"로 이미 거절한다(`validate_source_roots`). 사실상 죽은 항목이다.
- tactus: 마지막 `openspec/` 커밋 `ac518ec538`(2026-07-22). `openspec/changes/act1-vertical-slice/{proposal.md,tasks.md}` 하나가 있고 tasks.md의 항목은 읽은 앞 12줄이 모두 `[x]`다. canon의 brief나 시나리오가 그것을 가리키지 않는다(`.canon/` 아래 changes 없음).
- 조사하지 못한 곳: 개인 폴더, 두 조직 밖의 저장소, 비공개로 읽지 못한 저장소. 그래서 거절이 필요하다.
- bard의 작업 트리 `~/Workspace/bard`는 `canon.yaml`이 없고 `origin/main`보다 26커밋 뒤처져 있다. bard의 `openspec/` 디렉터리, devDependency `@fission-ai/openspec`, `openspec-*` 스킬은 canon의 일이 아니다(bard#1642가 따로 정리한다고 적었다).

### 거절: 코드, 종료 코드, refused를 명령마다

기준: `0.52.1` 바이너리에 등록되지 않은 방언(`dialect: bogus`)을 넣은 저장소에서 명령마다 낸 답을 읽었다(`canon init`으로 만든 임시 저장소, `--json`). 지금 답이 명령마다 다르다. 읽는 자리는 `plans.rs`의 `configured_plan_sources` 하나지만 소비자가 `PlansError`를 제각각 옮긴다. 이 변경은 그 한 자리에서 `openspec` 항목을 등록 조회보다 앞서 새 오류 `PlansError::DialectRemoved`로 거절한다. 그 오류의 `cli_error()`가 `CONFIG_INVALID`, `reason` `PLANS`(새 사유, `CONFIG_INVALID_REASONS`에 더한다), `refused: true`, 종료 코드 2, `field`와 `received` 없음, `error.expected` `[superpowers]`, hint는 글이다. 문구(영어, 구현자가 표에 적는다): "canon.yaml `plans.sources[<n>]` names the `openspec` plan dialect, which canon 0.54 removed. Remove that entry from `plans.sources` and keep the `openspec/` directory as history; canon reads nothing under it." 소비자는 이 오류를 이미 가진 갈래로 옮긴다.

| 명령 | 0.52.1이 등록되지 않은 방언에 낸 답(읽은 것) | 0.54가 `openspec` 항목에 내는 답 |
| --- | --- | --- |
| `canon tasks done`(`gate.rs`의 `locate_task`) | `TASK_NOT_FOUND`, `refused: true`, 종료 2(문구가 방언을 적는다) | `CONFIG_INVALID`/`PLANS`, `refused: true`, 종료 2. `cli_error()`가 `Some`이어서 `LocateFailure::Corpus`로 옮겨진다. 코드가 바뀐다 |
| `canon runs create --task`, `canon evidence add --task`(`dispatch::validate_task_binding`) | `PlanCorpus`로 옮겨진 문구만 다른 오류 | `PlanConfig`로 옮겨져 `CONFIG_INVALID`/`PLANS`, `refused: true`, 종료 2. `dispatch.rs`의 `to_cli_error`는 `PlanConfig`에서 코드, hint, `reason`만 다시 만들고 `expected`를 버린다(367~385행). 이 변경이 그 갈래에 안쪽 오류의 `expected`를 옮기는 줄을 더한다(`RoleRegimeMismatch`가 `expected`를 싣는 것과 같은 방식). 시나리오 01이 `expected`를 단언한다 |
| `canon ingest-plans`(`plans.sources` 읽기) | `INGEST_FAILED`, `refused` 없음, 종료 1 | `CONFIG_INVALID`/`PLANS`, `refused: true`, 종료 2. `run/ingest.rs`의 오류 옮기기에 이 갈래를 더한다 |
| `canon init-check`(`init.rs`의 `plans` 점검) | `[FAIL] plans`, `CONFIG_CHECK_FAILED`, 종료 1 | 그대로(이 읽기는 남는다). 문구가 위 거절 |
| `canon status` | 종료 0, 경고 `CONFIG_UNREADABLE`(`status.rs`가 `brief::plan_roots`로 읽다 실패할 때)와 `REFERENCES_UNCHECKED`(`Sources::load`가 실패할 때) | 종료 0, 경고 `REFERENCES_UNCHECKED`만. `plan_roots`가 없어져 `CONFIG_UNREADABLE`는 `status`에서 나오지 않는다. 경고의 글 "so no brief reads as approved"도 없어진다(질문 5) |
| `canon query` | 종료 0, `data.dangling.unchecked`가 참조 검사를 못 한 이유를 싣는다(`query.rs`) | 그대로. 경고는 내지 않는다(0.52.1도 내지 않는다) |
| `canon search` | 종료 0, 경고 `REFERENCES_UNCHECKED`(`search/mod.rs`) | 그대로 |
| `canon migrate` | `MIGRATION_INVALID`, `refused: true`, 종료 2(`plan_changes`가 `load_plan_sources_from_config`로 읽다 실패) | 그 읽기가 openspec 단계와 함께 없어지므로 `migrate`는 `plans:`를 읽지 않는다. 거절도 경고도 없고 `openspec` 항목이 있는 저장소도 다른 저장소와 같이 진행한다(질문 2) |
| `canon briefs get`, `briefs check`, `briefs approve` | 읽지 않는 것이 아니라 `brief::plan_roots`로 읽고 실패하면 외부 proposal이 없다고 본다 | `plan_roots`가 없어져 `plans.sources`를 읽지 않는다. 답이 바뀌지 않는다 |
| `canon subjects move`와 reopen(`subject.rs`의 `brief_gap`), `canon evidence add`(`--task` 없이, `evidence.rs`의 `attested_briefs`) | `plan_roots`로 읽고 실패하면 외부 proposal이 없다고 본다. `subjects move`는 읽기 실패를 advisory로 말한다 | `plan_roots`가 없어져 읽지 않는다. 그 advisory(읽기 실패)는 없어진다. 외부 proposal을 찾지 않으므로 brief가 없는 change로 판정한다 |
| `canon ingest-plans --dialect openspec --plan-source <p>`(일회성) | 등록 조회에 걸려 `INGEST_FAILED`, 종료 1 | `INPUT_INVALID`, `reason` `INVALID_VALUE`, `field` `--dialect`, `refused: true`, 종료 2, `error.expected` `[superpowers]`, hint는 글이고 값은 되풀이하지 않는다. 0.39의 은퇴한 `--kind` 값(`retired_kind`)과 같은 갈래다 |

- 제거된 철자의 표(`removed_028.rs`)에 새 종류 `Value`의 행 하나: 옛 값 `openspec`, 범위 `ingest-plans`의 `--dialect`와 `canon.yaml`의 `plans.sources[].dialect`, 새 `none`(0.50의 `NONE`, 대체가 없다), 한 문장의 이유, `since` `0.54.0`. 표는 `canon schema --json`의 `removed`와 CHANGELOG의 생성 블록 `removed-054`를 만든다. `Removed::expected_values()`는 대체가 없는 행(`replacement == NONE`)에 빈 목록을 내고 hint가 "nothing replaces it"이다(`removed.rs`의 83~86행). 이 변경이 `retired_kind`와 같은 갈래를 하나 더한다: `Value` 행이면 `expected`가 남은 방언(`[superpowers]`)이고 hint가 "the `openspec` dialect was removed in 0.54.0; remove the source and keep the directory as history"다. 이 갈래가 없으면 `expected`가 비어 이 brief의 계약이 깨진다. 구현이 일회성 호출을 `validators`의 값 거절로 낼지 핸들러에서 낼지는 구현자가 정하고, 위 표의 코드, 사유, 필드, 종료 코드가 계약이다.
- `canon.yaml`의 항목에는 값을 적지 않는다(0.52의 `received` 기준). 문구의 `openspec`은 표의 상수다.

### 코드를 지우는 크기(재서 적은 값)

기준: `git grep -il openspec fc4b78cfe -- . ':!CHANGELOG.md'`. 첫 조사의 `rg -il`은 점 디렉터리(`.canon`)를 건너뛰어 138개로 잘못 셌다. `git grep`은 479개다.

| 묶음 | 파일 | 방식 |
| --- | --- | --- |
| 역사(건드리지 않음) | `.canon/artifacts` 132, `.canon/archive` 115, `.canon/ledger` 33, `.canon/changes` 2(승인된 `canon-0-30-plans-cutover`와 `canon-0-52`) 합 282개. 이 brief 자신은 살아 있는 쪽의 이 변경이 쓰는 파일이다 | ledger와 evidence와 승인된 brief는 기록이다(MEM-VIV-2612-0205-7). `CHANGELOG.md`와 `docs/research` 4, `docs/design` 1도 역사다 |
| 살아 있는 것 | 197개 파일, 878줄(`git grep -ic`). 이 가운데 6개는 건드리지 않는다: `.canon/policy.yaml`(허용 목록), `docs/research` 4개, `docs/design` 1개(역사). 이 변경이 고치거나 지우는 것은 191개다. 이 brief 자신은 `fc4b78cfe`에 없어서 어느 쪽에도 세지 않는다. 282 + 197 = 479 | 아래 |
| 지우는 코드: artifact 어댑터 하나 | `canon-ingest/src/artifact_adapters/openspec_task.rs`(521줄)와 그 fixture `tests/fixtures/openspec_task`(1파일 14줄) | 파일을 지운다 |
| 옮기고 줄이는 코드: 변경 디렉터리 엔진 | `canon-ingest/src/plan_adapters/openspec.rs`(1,513줄)는 통째로 지울 수 없다. 남는 canon 방언(`plan_adapters/canon.rs`)이 `ChangeDirLayout`, `parse_root`, `layout_source_files`, `parse_one`, `locate`, `flip`, `change_dir`를 쓰고(`canon.rs`의 58~84행), `superpowers.rs`가 `derive_status`를 쓴다. 파일의 약 1,380줄(행 문법과 의존 표지 해석, 변경 디렉터리 탐색, 진단 상수, 시험)은 방언과 무관한 엔진이다. openspec의 것은 어댑터 구조체와 두 impl(약 80줄), `OPENSPEC_LAYOUT`, `proposal_path`와 `brief_path`, `nested` 갈래(`openspec/changes` 아래로 들어가는 탐색 한 줄), 그리고 openspec만 단언하는 시험 아홉 개 안팎(`dialect_id_is_openspec`, `parse_version…`, `resolve_source…` 둘, `proposal_path…`, `root_pointed_one_level_above_openspec_changes…`, `a_changes_named_directory…`, `source_files_at_a_repository_root…`, `parse_at_a_repository_root_reads_only_openspec_changes`)이다. 줄 수는 구현 때 `git diff --stat`으로 잰다 | 새 모듈 `plan_adapters/change_dir.rs`로 엔진을 옮기고(이름은 하는 일에서 땄다) openspec 부분만 지운다 |
| fixture | `canon-ingest/tests/fixtures/plan_openspec`(17파일 95줄) | 지우지 않고 canon의 배치로 바꾼다. `proposal.md`는 `brief.md`가 되고 `openspec/changes/` 중첩이 없어진다. 엔진 시험이 이 fixture로 돈다. `.writing-baseline.json`의 해당 경로도 새 경로로 바꾼다 |
| `crates/*/src` | 47개 파일 285줄(주석 157, 코드와 문자열 128)이 `openspec`을 적는다. 큰 곳: `canon-cli`의 `migrate.rs`(53줄), `dispatch.rs`(19), `plans.rs`, `brief.rs`, `gate.rs`, `init.rs`, `evidence.rs`, `canon-ingest`의 `plan_adapter.rs`, `plan_registry.rs`, `plan_writeback.rs`, `task_rows.rs`, `artifact_adapter.rs`, `plan_selftest.rs` | 고친다 |
| 시험 | 26개 파일 249줄(`migrate.rs` 53, `plans_ingest.rs` 48, `plan_writeback_seam.rs` 21, `plan_fixture_dialect_seam.rs` 18, `gate.rs` 17 등) | 지우거나 `canon`과 `superpowers`로 바꾼다 |
| 스키마와 fixture json | 18개 파일 18줄(핸드오프의 `openspec_change_slug`) | 남긴다(질문 3) |
| 적합성 사례 | `conformance` 67개 파일(사례 29개). `openspec/` 디렉터리를 가진 `repo/`: `migrate-pointer-brief-and-config`, `status-brief-unapproved`, `gate-task-warns-canon-command-proof`, `migrate-refused-uncommitted`. 나머지는 `canon.yaml` 주석 예시와 기대 출력 | 지우거나 고치고 한 곳에서 bless한다 |
| 이 저장소의 시나리오 | `.canon/specs`의 feature 파일 9개 39줄: `authoring/{change 4, init 2, migrate 13}`, `context/status` 3, `evidence/add` 1, `ingest/{artifacts 1, plans 9}`, `plans/release052` 5, `subject/lifecycle` 1 | 아래 "시나리오의 은퇴" |
| 스킬과 문서 | `canon/skills/reference`의 6개 파일(`canon-plan-import.md`의 "The `openspec` dialect" 절, `canon-gate.md`, `canon-subject.md`, `canon-inventory.md`, `canon-artifact-ingest.md`, `role-planner.md`), `README`, `AGENTS.md`, `ARCHITECTURE.md`, `canon.yaml`, `.gitignore` 17행의 주석, `docs/cli/canon.cli.json`, 웹사이트 7개 파일, `evals` 2개 파일 | 고친다 |

- 통째로 지우는 것은 artifact 어댑터 하나와 그 fixture(2개 파일 535줄)이다. 계획 어댑터의 엔진은 옮기고 openspec 부분(약 80줄의 어댑터와 impl, 레이아웃 상수, `proposal_path`, `brief_path`, `nested` 갈래, 시험 아홉 개 안팎)만 지운다. 나머지는 고치는 줄이다. 실제 `git diff --stat`은 구현 때 잰다.
- 남기는 것(허용 목록, 시나리오 03이 센다. 시험은 이 목록의 정확한 경로를 가진다): (1) `crates/canon-cli/src/removed_028.rs`의 `openspec` 행과 `scaffold_comments.rs`의 옛 줄들, (2) 거절 문구와 `PlansError::DialectRemoved`가 있는 `plans.rs`와 `cli_error.rs`, (3) `openspec_change_slug`를 읽고 쓰는 `canon-model/src/handoff.rs`, `canon-ingest/src/artifact_adapters/handoff.rs`, `canon-cli/src/search/graph.rs`, `canon-vocab/src/handoff_compile.rs`, 스키마 json과 그 fixture(질문 3), (4) `.canon/policy.yaml` 1행의 주석(질문 4), (5) 위 역사 목록, (6) 이 brief와 `CHANGELOG.md`의 새 항목, (7) 거절을 시험하려고 `dialect: openspec`을 일부러 적는 입력: 새 시험 파일 `crates/canon-cli/tests/plans_openspec_removed.rs`(시나리오 01과 02가 시험 때 만드는 `canon.yaml`의 글), 0.52.1의 주석을 보존한 fixture `crates/canon-cli/tests/fixtures/v0_48/canon.yaml.fixture`와 `v0_50/canon.yaml.fixture`(시나리오 04의 입력)와 `ledger-0.29/canon.yaml`, (8) 새 적합성 사례 `conformance/cases/plans-openspec-removed/`(거절의 입력과 기대 출력)와 제거된 철자의 표를 출력하는 기대 출력(`conformance/cases/usage-removed-spellings/expected/`, `atip-1-1-schema-documents/expected/`), (9) 생성물 `docs/cli/canon.cli.json`의 `removed` 절, (10) 방언이 제거되었다고 한 문장으로 알리는 `canon/skills/reference/canon-plan-import.md`, (11) 고칠 수 없는 고정 fixture 셋: `crates/canon-cli/tests/fixtures/v0_27/repo/AGENTS.md`, `crates/canon-cli/tests/fixtures/v0_27/skill/reference/role-planner.md`, `crates/canon-cli/tests/fixtures/v0_48/AGENTS.md.fixture`(옛 릴리스가 쓴 글을 그대로 고정한 것이다), (12) 이 변경의 시나리오 파일 `.canon/specs/kind=feature/area=*/release054.feature`(시나리오 글이 방언의 이름을 적는다). 시험 때 임시 디렉터리에 만드는 입력은 저장소 파일이 아니어서 목록에 없다. 나머지 적합성 사례의 `repo/canon.yaml`은 새 주석으로 고쳐 `openspec`이 없어진다.

## User flow

1. F1 `canon.yaml`에 `dialect: openspec`이 없는 저장소가 0.54로 올린다 → 아래 표의 답이 바뀌는 곳(`status`가 경고 `CONFIG_UNREADABLE`를 더는 내지 않는다, `migrate`가 `plans:`를 읽지 않는다)은 이 저장소에서는 일어나지 않는다. 주석 예시와 낡은 문장은 `canon migrate`가 고친다.
2. F2 `canon.yaml`에 `dialect: openspec`이 있는 저장소(nyang-quest, tactus)의 담당자가 0.54로 올린다 → 계획을 읽는 명령이 위 표대로 거절하고 대체를 보여 준다 → 담당자가 `plans.sources`에서 그 항목을 지우고 `openspec/`은 역사로 둔다 → 같은 명령이 통과한다.
3. F3 에이전트가 `canon ingest-plans --dialect openspec --plan-source <path>`를 부른다 → 위 표의 일회성 거절을 받는다.

## Step detail

### F1 `openspec`을 지우는 순서와 코드

- 순서(커밋마다 컴파일되고 시험이 통과한다. 엔진을 먼저 옮기고, 소비자와 그 시험을 같은 커밋에서 떼고, 어댑터를 마지막 코드 커밋에서 지운다): (0) ==**엔진을 옮긴다.**== `plan_adapters/openspec.rs`에서 방언과 무관한 엔진(`ChangeDirLayout`, `parse_root`, `layout_source_files`, `parse_one`, `locate`, `flip`, `change_dir`, 탐색, 행과 의존 표지 해석, `derive_status`, 진단 상수 `DIAG_*`, `why_summary`, `spec_delta_files`, `count_drop_diagnostics`)를 새 모듈 `plan_adapters/change_dir.rs`로 옮긴다. `canon.rs`와 `superpowers.rs`와 `plan_selftest.rs`와 `task_rows.rs`의 문서 참조가 새 경로를 쓴다. `openspec.rs`에는 어댑터 구조체와 두 impl, `OPENSPEC_LAYOUT`, `proposal_path`, `brief_path`만 남는다. 엔진 시험은 새 모듈로 따라가며 openspec 어댑터 대신 `CanonPlanAdapter`와 canon 배치로 바뀐 fixture(`proposal.md`는 `brief.md`)로 돈다. 동작이 바뀌지 않으므로 방언은 아직 등록되어 있고 모든 시험이 통과한다. 진단 상수는 엔진이 canon의 변경 디렉터리에도 내므로 남는다. (1) 소비자와 그 시험을 같은 커밋에서 뗀다: `brief.rs`의 `plan_roots`와 외부 `proposal.md` 판정(`openspec::proposal_path` 가져오기와 `brief_of`의 갈래), 그 호출자(`status.rs`의 823행 근처, `evidence.rs`의 306행과 1677행 근처, `subject.rs`의 1459행 근처, `brief.rs`의 898행 근처), `migrate.rs`의 `use openspec::proposal_path`와 `find_plan_adapter("openspec")`와 openspec 단계(`plan_changes`의 872행 근처와 그것이 부르는 이동과 소스 쓰기/지우기 함수), `dispatch.rs`의 시험이 `find_plan_adapter("openspec")`로 읽는 자리(2684행 근처). 이 갈래들을 행사하던 시험(`tests/migrate.rs`, `status.rs`, `subject.rs`, `evidence.rs`, `gate.rs`의 openspec 사례)과 그 적합성 사례(`status-brief-unapproved`, `migrate-pointer-brief-and-config`, `gate-task-warns-canon-command-proof`)도 이 커밋에서 지우거나 canon 배치로 고친다. 그래야 이 커밋이 통과한다. (2) 어댑터 둘(`openspec.rs`와 `openspec_task.rs`), 레지스트리의 항목, `openspec_task` fixture, 그 어댑터만 단언하던 시험(`plan_writeback_seam.rs`, `plan_fixture_dialect_seam.rs`, `plans_ingest.rs`의 openspec 사례)과 `plan_selftest`의 openspec 사례를 지우고 같은 커밋에서 거절(`DialectRemoved`와 `Value` 행)을 낸다. 둘이 같은 커밋이어야 `openspec`이 "등록되지 않은 방언"으로 읽히는 순간이 없다. (3) `canon init`의 주석과 scaffold 표. (4) 이 저장소의 시나리오 은퇴. (5) 문서, 스킬, 적합성, 웹사이트, evals, CHANGELOG.
- `status`의 `briefs[].source`: 이 멤버는 두 곳에서 채워진다. `BriefStatus.source`는 canon 자신의 `brief.md`가 있으면 그 파일의 `Source:` 줄이다(`brief.rs`의 475행 근처, 모든 canon brief가 가진다). brief가 없고 외부 openspec `proposal.md`만 있으면 그 경로다(499행 근처). 지워지는 것은 둘째 갈래뿐이다. 그 갈래가 `brief_exists: false`와 함께 내던 `source`가 없어지고 그 change는 brief가 없는 change와 같이 보인다. 첫째 갈래는 그대로다. 둘째 갈래가 내던 `enforced: true`(외부 proposal은 승인을 요구했다)도 함께 없어져 그런 change는 brief가 없는 change의 `enforced`로 판정된다. 외부 proposal만 있던 change의 승인 보류가 풀리는 것이다(0.52 brief가 암묵 소스에서 적은 것과 같은 종류의 깨짐이다). 함께 고친다: `brief.rs`의 모듈 문서(64~75행)와 필드 문서(282~290행)와 `(false, Some(source), …)` 갈래의 문구(345~390, 672행 근처), `docs/cli/canon.cli.json`의 `briefs[].source` 설명(`status`의 보고서 스키마가 만든다).
- scaffold 표(`scaffold_comments.rs`): 지금 표는 행마다 옛 줄과 새 줄의 줄 수가 같아야 한다. 이 변경이 그 제한을 푼다. 한 행의 `current`가 옛 줄보다 짧거나 비어도 된다(삭제). 미리보기는 지우는 줄을 `new` 없이 낸다. (가) 새 행: `canon init`이 쓰던 `#   - dialect: openspec      # openspec/changes/<change>/proposal.md + tasks.md`와 `#     root: .`를 지운다(`current` 없음). 옛 줄은 그 두 줄을 쓴 태그(0.28.0~0.52.1)의 글이고 구현자가 0.17~0.27의 태그가 같은 자리에 쓴 줄을 `init.rs`에서 읽어 더한다. (나) ==**지금의 행 1을 바꾼다.**== 행 1은 `current`가 한 줄 `  # `canon tasks done` flips a task's checkbox in their tasks.md.`이고 옛 줄이 `canon gate task`(0.17.0~0.27.0)와 `canon task done`(0.28.0~0.48.1)다. 이 한 줄 행을 그대로 두면 0.17~0.48의 파일이 행 1로 먼저 한 줄이 바뀌고 새 행에 둘째 실행에서 또 바뀐다(시나리오 04의 "둘째 실행은 할 일이 없다"가 깨진다). 그래서 행 1을 새 행으로 합친다. 새 행의 `current`는 한 줄 `  # which canon only reads and never writes into.`이고(외부 방언이 `superpowers`뿐이어서 "except that `canon tasks done` flips a task's checkbox in their tasks.md"가 거짓이 된다), 옛 줄은 두 줄 짝이다: 첫 줄은 모든 태그에서 `  # which canon only reads: it never writes into them, except that`, 둘째 줄은 `  # `canon gate task` flips a task's checkbox in their tasks.md.`(0.17.0~0.27.0), `canon task done`(0.28.0~0.48.1), `canon tasks done`(0.49.0~0.52.1)다. 구현자가 태그마다 `init.rs`가 쓴 글을 읽어 표를 채운다(표의 글이 맞다). 일치 규칙은 0.52와 같다(바이트가 같을 때만, 줄 끝을 지킨다). 0.16.0이 쓴 활성 줄은 거절이 잡는다. `canon-0-53`도 이 파일에 행을 더하므로 0.53이 먼저 들어간다.
- `canon tasks done`은 외부 계획의 task를 뒤집지 못한다. `plan_writeback.rs`의 trait은 canon의 방언이 쓰고 superpowers가 `Unsupported`를 내므로 남는다.
- `openspec_change_slug`(핸드오프의 필드 이름)는 남긴다(질문 3).

### F2 제거된 철자의 거절

- 계약은 Desired outcome의 표다. 이 단계는 그 표의 구현이다: 한 곳(`configured_plan_sources`)에서 거절하고 소비자의 `PlansError` 옮기기를 표대로 고친다(`gate.rs`의 `LocateFailure`, `dispatch.rs`의 `validate_task_binding`, `run/ingest.rs`).
- 실패 경로: 방언의 제거와 같은 커밋에 거절이 있어야 한다. 한 군데라도 `openspec`을 적는 살아 있는 코드나 문서가 허용 목록 밖에 남으면 시나리오 03이 실패한다.

### F3 일회성 `--dialect openspec`

- Desired outcome의 표 마지막 행이 계약이다. `ingest-plans`가 `--dialect`를 받는 자리는 지금 핸들러의 등록 조회이고, 이 변경이 그 자리의 `openspec`을 표의 값 거절로 바꾼다.

## Acceptance

==**시나리오는 아래 표의 순서로 둔다.**== 주제는 `release-054`, 흐름 태그는 `canon-0-54-openspec-end.F1`~`F3`, id는 `<area>.release054.<nn>`이고 구현자가 만든다. 문구는 단언하지 않는다.

| id | 흐름 | 시나리오(성공) | 실패 경로 |
| --- | --- | --- | --- |
| `plans.release054.01` | F2 | `plans.sources: [{dialect: superpowers, ...}]`만 있는 `canon.yaml`은 `status`, `ingest-plans`, `tasks done`(canon 자신의 task), `briefs get`이 0.52.1과 같이 답한다 | `dialect: openspec`이 든 `canon.yaml`에서 명령마다 위 표를 단언한다. `tasks done`, `runs create --task`, `evidence add --task`, `ingest-plans`는 `CONFIG_INVALID`/`PLANS`/`refused: true`/종료 2이고 `field`와 `received`가 없고 `expected`가 `superpowers`다. `init-check`는 `CONFIG_CHECK_FAILED`/종료 1이다. `status`는 종료 0과 경고 `REFERENCES_UNCHECKED`이고 경고 `CONFIG_UNREADABLE`가 없다. `search`는 종료 0과 경고 `REFERENCES_UNCHECKED`다. `query`는 종료 0이고 `data.dangling.unchecked`가 차 있고 경고는 없다. `migrate`, `briefs get`, `subjects move`, `evidence add`(`--task` 없이)는 `plans:`를 읽지 않으므로 거절도 경고도 없고 답이 `openspec` 항목이 없는 저장소와 같다. `plans.sources[]`의 둘째 항목이 openspec이어도 같고 거절은 아무것도 쓰지 않는다 |
| `plans.release054.02` | F3 | `canon schema --json`의 `removed`에 `Value` 행 `openspec`/`none`이 있고 CHANGELOG의 생성 블록이 그 표와 바이트가 같다 | `ingest-plans --dialect openspec --plan-source <path>`는 `INPUT_INVALID`/`INVALID_VALUE`/`field` `--dialect`/`refused: true`/종료 2이고 쓰지 않는다 |
| `plans.release054.03` | F1 | `canon init`이 쓴 `canon.yaml`에 `openspec`이 없다. 어댑터 레지스트리와 artifact 레지스트리에 `openspec`, `openspec_task`가 없다(`canon-ingest`의 시험) | `git grep -il openspec`을 허용 목록(위 (1)~(12)) 밖에서 센 값이 0이 아니면 실패한다. 시험은 허용 목록의 정확한 경로를 가진다 |
| `migrate.release054.04` | F1 | 0.52.1과 0.48.1과 0.17.0의 scaffold 주석(openspec 예시 두 줄과 "except that `canon tasks done` flips …" 두 줄, 태그마다의 철자)을 가진 `canon.yaml` 각각에서 migrate의 미리보기가 줄 번호와 옛 줄을 내고(바뀌는 줄은 새 줄과 함께, 지우는 줄은 새 줄 없이) commit 뒤 예시가 없고 문장이 한 줄이다. `canon init`이 쓴 `canon.yaml`도 같다. 한 번의 실행으로 끝나고(행 1의 옛 철자도 같은 새 행이 한 번에 바꾼다) 둘째 실행은 할 일이 없다. `migrate-revert`가 처음의 바이트로 돌린다 | 손으로 고친 줄은 지우지 않는다. `\r\n` 파일은 줄 끝이 그대로다. `openspec/changes/`가 있는 저장소에서 migrate가 그 디렉터리를 읽지 않고 `plans.sources`를 쓰지 않는다 |
| `plans.release054.05` | F1 | `status --json`의 `briefs[].source`는 canon brief의 `Source:` 줄을 계속 싣는다. `.canon/changes/<c>/brief.md`가 없고 `openspec/changes/<c>/proposal.md`만 있는 fixture에서 그 change는 `brief_exists: false`이고 `source`가 없다 | `.canon/changes/`의 brief 승인 판정은 바뀌지 않는다 |
| `gate.release054.06` | F1 | 은퇴한 시나리오의 `.feature` 줄을 지우고 `canon inventory sync`를 돌리면 장부에 그 시나리오의 `removed: true` 기록이 더해지고(0.52.1에서 관찰: `demo.one.02`가 `removed: true`) `canon gate check`가 깨끗하다. 은퇴한 시나리오의 옛 evidence와 review는 장부에 남는다. `plans.release052.11`을 방언과 무관한 내용으로 고쳐 남기므로 `canon-0-52.F3`의 시나리오가 있고 `brief.flow-uncovered`가 없다. 각 은퇴한 표면에는 `@case:failure` 시나리오가 하나 이상 남는다(이 변경의 거절 시나리오 `plans.release054.01`~`02`를 그런 표면에 둔다) | 한 표면의 마지막 `@case:failure` 시나리오를 은퇴시키면 `canon gate check`가 `uncovered-cell`로 실패한다(0.52.1에서 관찰: 같은 표면에서 `@case:failure`인 `s02`가 있으면 깨끗하고, 줄을 지우면 `uncovered-cell demo.one`이며 `canon inventory sync`를 돌려도 같다). `plans.release052.10`, `12`만 은퇴하고 `11`까지 지우면 `canon-0-52.F3`가 시나리오 없이 남아 `brief.flow-uncovered`다(계획 리뷰 라운드 3의 관찰을 옮긴 것이다. 이 계획이 따로 재지 않았다) |

- 적합성 말뭉치: 지운 사례 외에는 bless 없이 통과하고, 바뀐 사례는 한 곳(`schema`의 `removed`, `status`의 보고서 스키마, 거절 문구, 주석 예시, 경고 registry에서 `CONFIG_UNREADABLE`를 뺀 것을 싣는 `atip-1-1-registries-and-groups/expected/4.out`)에서만 bless한다.
- 절차: 이 변경은 feature이고 깨짐이 있다(`openspec` 방언, 외부 task의 `tasks done`, migrate의 openspec 단계, 소비자의 오류 코드, `status`의 외부 proposal `source`, 경고 `CONFIG_UNREADABLE`의 제거, `migrate`가 `plans:`를 읽지 않는 것). `canon briefs check`가 종료 코드 0이다. 독립 계획 리뷰가 `approve`이고 열린 P0, P1이 없다. 승인은 위 "절차"대로 journey가 한다.
- 끝에서 `canon gate check`가 깨끗하다.

### 시나리오의 은퇴

- 이 저장소의 `.canon/specs`는 `openspec`을 적는 feature 파일 9개(39줄)를 가진다. 0.39의 `canon-0-39-session-ingest-removal`이 선례다. 장부는 추가만 하는 곳이어서(지우는 것은 `Run`과 `Trajectory`뿐) 시나리오의 evidence와 review를 지우지 않는다. 은퇴는 `.feature` 파일에서 그 시나리오의 줄을 지우고 `canon inventory sync`를 돌려 `removed: true` 기록을 장부에 더하는 것이다(0.52.1의 임시 저장소에서 관찰). `gate.rs`의 `overlay_stale_index`가 지운 시나리오를 메모리에서 이미 없는 것으로 표시하므로 `sync`를 빼먹어도 `canon gate check`의 결과는 같다. 그래서 `sync`는 게이트를 통과시키는 일이 아니라 장부에 은퇴를 남기는 일이고, 이 계획은 `sync`를 빼먹는 실패를 약속하지 않는다. 은퇴가 실제로 일으키는 실패는 둘이다: 한 표면의 마지막 `@case:failure` 시나리오를 지우면 `uncovered-cell`(관찰함), 한 흐름의 시나리오를 모두 지우면 `brief.flow-uncovered`(라운드 3의 관찰). 둘 다 시나리오 06이 닫는다.
- 대상을 가른다. (가) 방언 자체를 단언하는 시나리오는 지운다: `ingest/plans.feature`의 openspec 읽기 9줄, `ingest/artifacts.feature`의 `openspec_task` 1줄, `authoring/migrate.feature`의 openspec 이동 13줄, `plans/release052.feature`의 `plans.release052.10`과 `12`(migrate가 openspec 소스를 쓰는 일과 openspec 디렉터리만 있는 저장소. 주제 `release-052`는 출시되었으므로 이 지움은 출시된 주제의 시나리오를 은퇴시킨다. 질문 6). `plans.release052.11`은 은퇴시키지 않고 고친다. 이 파일의 세 시나리오가 `canon-0-52.F3`의 전부여서 셋을 모두 은퇴시키면 승인된 brief `canon-0-52`의 F3에 시나리오가 없어 `brief.flow-uncovered`가 된다. 고친 `11`은 방언과 무관하게 남는 계약을 단언한다: `plans:`가 없는 저장소에서 `tasks done`은 `TASK_NOT_FOUND`/종료 2이고 `tasks.md`를 고치지 않는다(openspec proposal과 migrate 뒤의 보류 이야기를 뺀다). (나) 다른 일을 단언하고 예시로만 openspec을 쓰던 시나리오(`authoring/change`, `authoring/init`, `context/status`, `evidence/add`, `subject/lifecycle`)는 `canon` 방언이나 `superpowers`로 고친다. 고친 시나리오는 계약이 같으면 id를 유지한다.
- 구현자가 파일별로 어느 시나리오가 (가)인지 표로 적어 이 brief의 승인 뒤에 은퇴시킨다. 끝에서 `canon gate check`가 깨끗해야 한다(시나리오 06).

### 계획: 건드리는 파일

- 지운다: `crates/canon-ingest/src/plan_adapters/openspec.rs`(엔진을 `change_dir.rs`로 옮긴 뒤 남는 어댑터 부분), `crates/canon-ingest/src/artifact_adapters/openspec_task.rs`, `crates/canon-ingest/tests/fixtures/openspec_task/`, `conformance/cases/*/repo/openspec/`, `canon-plan-import.md`의 방언 절. 옮긴다: `plan_adapters/change_dir.rs`(새 모듈)와 `tests/fixtures/plan_openspec/`(canon 배치의 fixture로 바꾸고 이름을 `plan_change_dir`로 한다), `.writing-baseline.json`의 해당 경로.
- 고친다: `crates/canon-ingest/src/{plan_registry,plan_adapters/mod,artifact_registry,artifact_adapters/mod,plan_adapter,plan_writeback,task_rows,artifact_adapter,plan_selftest,lib}.rs`, `crates/canon-cli/src/{plans,gate,brief,migrate,init,dispatch,evidence,references,status,run/ingest,removed_028,removed,scaffold_comments,cli_error}.rs`, 위 조사의 다른 크레이트 주석, `crates/canon-cli/tests/{migrate,plans_ingest,gate,subject,status,change,init,atip_*}.rs`와 `canon-ingest/tests/{plan_writeback_seam,plan_fixture_dialect_seam}.rs`, `.canon/specs`의 9개 feature 파일(은퇴), `docs/cli/canon.cli.json`(생성), `README.md`, `AGENTS.md`, `ARCHITECTURE.md`, `.gitignore`, `canon.yaml`(이 저장소: 주석을 migrate로), 스킬 `canon-gate.md`, `canon-subject.md`, `canon-inventory.md`, `canon-artifact-ingest.md`, `role-planner.md`, 웹사이트 7개 파일, `evals`, `CHANGELOG.md`(`### Breaking`으로 시작. 첫 문단 "영향은 `canon.yaml`에 `dialect: openspec`을 적은 저장소뿐이다", 생성 블록 `removed-054`).
- 시험 계획: 시나리오 여섯을 위 순서로. 시나리오 06은 임시 저장소에서 지운 줄과 `inventory sync`의 유무를 가르는 두 호출로 시험한다. 거절 시험은 명령마다 부르고 코드와 종료 코드와 `refused`와 파일의 바이트를 본다. 허용 목록 시험은 `git grep` 결과를 정확한 경로 목록과 비교한다. 지운 시험 가운데 방언만 단언하던 것은 지우고 `canon`과 `superpowers`가 같은 계약을 단언하는 시험은 남긴다. 무거운 빌드와 시험은 샌드박스 `forca-canon-7a74ba34`에서 돌린다.

## Questions and assumptions

### journey가 정할 것

- 질문 1: 영향받는 저장소 둘(nyang-quest, tactus)을 누가 언제 고치는지. 기본은 canon-owner가 0.54 릴리스 전에 각 저장소에 `plans.sources` 항목을 지우는 PR을 연다(두 줄 변경, `openspec/` 디렉터리는 그대로). nyang-quest는 이미 없는 디렉터리를 가리키고 tactus는 `openspec/changes/act1-vertical-slice` 하나가 있다. 두 저장소의 담당자가 journey라면 대안은 journey가 직접 고치는 것이다. 이 brief는 다른 저장소의 파일을 고치지 않는다.
- 질문 2: `canon migrate`가 `dialect: openspec` 항목을 지우는 단계를 둘지. 기본은 두지 않는다. 영향받는 저장소는 둘이고 고치는 일은 두 줄을 지우는 것이며 거절이 대체를 적는다. 이 변경 뒤 `migrate`는 `plans:`를 읽지 않으므로 `openspec` 항목이 있는 저장소에서도 거절하지 않는다(0.52.1이 등록되지 않은 방언에 낸 `MIGRATION_INVALID`가 없어진다). 대안은 `migrate`가 `plans.sources`를 읽고 `openspec` 항목을 지우거나 거절하는 것이다. 그러면 `openspec` 코드나 `plans:` 읽기가 하나 남는다.
- 질문 3: `openspec_change_slug`(핸드오프 레코드의 필드 이름)를 남길지. 기본은 남긴다. 읽는 곳이 둘이다(`artifact_adapters/handoff.rs`, `search/graph.rs`). 이름을 바꾸려면 기록의 migrate가 따로 필요하고 이미 쓴 기록은 고치지 않는다.
- 질문 4: `.canon/policy.yaml` 1행의 주석을 남길지. 기본은 남긴다(고치면 정책 digest가 바뀌어 사람이 정책을 다시 승인해야 한다).
- 질문 5: `canon status`에서 경고 `CONFIG_UNREADABLE`(`status.rs`의 `plan_roots` 호출이 `plans:`를 못 읽을 때만 내던 것)가 없어지는 것을 받아들일지. 기본은 받아들인다. 그 호출은 외부 `proposal.md`를 찾던 코드여서 함께 없어지고 그 경고의 유일한 생산자였다. `status`는 계속 `Sources::load`로 `plans:`를 읽고 `openspec` 항목에서 경고 `REFERENCES_UNCHECKED`(종료 0)를 낸다. 경고 코드 `CONFIG_UNREADABLE`는 다른 생산자가 없어서 경고 registry에서 지우고 CHANGELOG의 Breaking에 적는다(구현자가 `grep`으로 생산자가 하나뿐임을 확인한다). 대안은 `status`가 새 읽기로 `CONFIG_UNREADABLE`를 계속 내는 것이다. 그러면 `plans:` 읽기가 하나 늘고 그 문구는 "so no brief reads as approved"가 아니라 새 글이어야 한다. `status`를 거절로 바꾸는 것은 `status`가 읽기 전용 점검이라는 계약을 깬다.
- 질문 6: 출시된 주제 `release-052`의 시나리오 `plans.release052.10`과 `12`를 은퇴시키고 `11`을 방언과 무관하게 고쳐 남기는 것을 받아들일지. 기본은 받아들인다. 사라지는 기능을 단언하는 시나리오가 남으면 `canon gate check`가 그 기능을 요구한다. `11`을 남겨야 승인된 brief `canon-0-52`의 F3가 시나리오를 잃지 않는다. 대안은 세 시나리오를 모두 남기고 시험을 지우는 것이나 주제를 `retired`로 옮기는 것인데 둘 다 사라진 기능을 단언하는 시나리오를 게이트가 계속 요구하게 하거나 장부를 거짓으로 둔다(주제를 `retired`로 옮겨도 시나리오 줄은 남아 `canon-0-52.F3`의 코드가 없는 시험이 된다).
- 질문 7: canon 0.17 이전에서 올리는 저장소가 migrate로 `openspec/changes/`의 change를 옮길 길이 없어지는 것을 받아들일지. 기본은 받아들인다. 조사한 311개 가운데 그런 저장소가 없다(nyang-quest와 tactus는 `.canon/changes`가 없지만 canon 0.17 이전의 이동 대상인 canon이 쓴 change가 아니다). 0.53으로 먼저 migrate하면 된다고 CHANGELOG가 적는다.
- 가정: 조사는 기본 브랜치의 `canon.yaml`만 읽었다. 두 조직 밖과 개인 폴더는 모른다. 그래서 거절이 필요하다.
- 가정: 구현하지 않았고 빌드와 시험을 돌리지 않았다. 크기는 `git grep`으로, 거절의 현재 답은 0.52.1 바이너리로 쟀다. 표의 "0.54가 내는 답"은 설계다.

## Materials

- 메모리: MEM-VIV-2612-0494-9("canon ends OpenSpec support", 2026-12-07, Claim: "그 openspec 이제 아무도 안쓰더라 지원종료하잠."), MEM-VIV-2612-0359-7(세 번의 요청 뒤에도 암묵 openspec 기본값이 남았다. 기본값, 문서, 시험을 한 변경에서 지운다), MEM-VIV-2612-0490-1(0.52 승인), MEM-VIV-2612-0205-7(승인된 brief는 고치지 않는다), MEM-VIV-2612-0857-3와 MEM-VIV-2612-0851-2(삭제·폐기는 journey가 승인한다). 검색어: "canon ends OpenSpec support", "OpenSpec", "openspec removal bard", "bard openspec changes archived", "plans.sources dialect".
- lost-tech(검색어 "openspec"): K36(bard `analysis/vendor-audits/openspec/`)과 L2-remaining(bard `openspec/specs`)은 bard의 `openspec/`을 가리킨다. 역사로 남는 디렉터리여서 이 변경이 건드리지 않는다. E3, L1-remaining, N19는 openspec과 무관하다.
- journey의 말: 턴 말뭉치(`nas:forca-storage/projects/bibliotheca/2026-12-05-journey-turns-corpus/turns.jsonl`, 마지막 턴 2026-12-03). openspec 검색: 2026-10-12 "아니.. 근데 왜 오픈스펙에 쓰는거야..? 쓰면 캐논 자체적인 곳이어야지. 오픈스펙이나 슈퍼파워 뭐 claude adr 같은거나 플랜문서나 그런건 쓰는 쪽이 미리 준비해서 넣어주는거고." 2026-10-14 "task.md 는 뭐야?? 오픈스펙 얘기하는고얌??" 지원종료의 말은 단두대 #312(2026-12-07, MEM-VIV-2612-0494-9의 Claim)다.
- 이웃 저장소가 같은 문제를 푸는 방식(저장소를 읽었다): journeyWorker/nyang-quest(`main` `a063928e71`, `canon.yaml`의 `plans.sources: [{dialect: openspec, root: openspec/changes}]`, `openspec/` 디렉터리가 없고 `.canon/`의 changes도 없다. 소스가 죽은 항목이다)와 journeyWorker/tactus(`main` `ac518ec538`, 같은 항목, `openspec/changes/act1-vertical-slice/{proposal.md,tasks.md}`, 마지막 `openspec/` 커밋 2026-07-22, `.canon/changes` 없음. 이 저장소의 작업은 canon의 brief가 아니라 openspec 파일에 있다). 두 저장소는 canon 0.54에서 소스를 지우면 되고 가져올 brief가 없다. bard#1642는 같은 문제를 "소스를 지우고 디렉터리는 역사로 둔다, 가져오지 않는다"로 풀었다. 이 brief의 대체 문구가 그 방식이다. bard 말고 소스를 지운 다른 저장소는 없다(311개 조사, 28개가 `canon.yaml`을 가진다).
- NAS: `nas:forca-storage/projects/canon/2026-12-07-0-52/`(0.52 brief, 조사 `survey-21-repos.json`은 주석 줄을 읽어서 틀림, `canon-repos.txt`). 이 변경의 조사 원자료는 `nas:forca-storage/projects/canon/2026-12-08-0.53-plan/`(`survey-plans-sources.txt` 28행, `canon-yaml-copies.tgz`, `README.md`)에 있다.
- bard#1642: 병합 2026-12-08T15:17:54Z. 열린 PR 없음, 마지막 `openspec/` 커밋 2026-09-30, `openspec/changes` 78개와 보관 72개를 가져오지 않고 역사로 둔다.
- 이슈: journeyWorker/canon #183, #178.
- 0.52.1 바이너리로 잰 거절의 현재 답: 임시 저장소에서 `dialect: bogus`를 넣고 `status`, `query`, `init-check`, `tasks done`, `ingest-plans`(두 형태), `migrate`를 실행했다(위 표의 둘째 열).
- wiki와 inside: `forca wiki`에 검색 명령이 없다. searched: none.
- 코드 조사: 위 크기 표와 거절의 자리(`plans.rs`의 `configured_plan_sources`와 소비자들). 0.16.0의 `canon init`은 활성 소스 `{dialect: openspec, root: .}`를 썼고 0.28.0부터 주석 예시였다(태그의 `init.rs`).

## Out of scope

- bard의 `openspec/` 디렉터리, `@fission-ai/openspec` devDependency, `openspec-*` 스킬을 지우는 일(bard의 정리).
- 다른 저장소의 `canon.yaml`을 고치는 일(질문 1가 누가 하는지를 묻는다).
- superpowers 방언의 write-back, `plans.sources`에 새 방언을 더하는 일.
- `openspec_change_slug` 필드의 이름을 바꾸는 일, `.canon/policy.yaml`의 주석을 고치는 일, 승인된 brief와 CHANGELOG와 ledger의 역사.

Approved: journey 2026-12-09T03:40:44Z — "journey approved in guillotine #568: option 승인. "nyang-quest와 tactus 는 그.. dogfood 프로젝트다. canon 의 작동 테스트용이므로 신경쓰지 않아도 된다."" (relayed by orchestrator canon-PER via guillotine) (code tree 0ad214bcf5de4fff3fdbb1b957b34764ced8f78f) (brief sha256:b3b61711b020db0f91c88cda1dcfc1f028d13f942bf88d3499e0564b24a09b59)
