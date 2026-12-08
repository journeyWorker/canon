# canon 0.54.0 (DRAFT for journey's approval): OpenSpec 지원 종료. `openspec` 계획 방언, 그 write-back과 ingest 어댑터, 그 이름을 적은 문서와 스킬과 적합성 사례를 지운다(#183)

Source: canon `origin/main` `fc4b78cfe`(0.52.1)의 `crates/canon-ingest/src/plan_adapters/openspec.rs`, `artifact_adapters/openspec_task.rs`, `plan_registry.rs`, `plan_writeback.rs`, `crates/canon-cli/src/plans.rs`, `gate.rs`, `brief.rs`, `migrate.rs`, `init.rs`, `dispatch.rs`, `removed_028.rs`, `scaffold_comments.rs`, `canon/skills/reference/*`, `conformance/cases/*`. 이슈 journeyWorker/canon #183, #178. bard#1642(KantoRegion/bard, 병합 2026-12-08T15:17:54Z).

이 brief는 DRAFT이고 journey의 승인을 기다린다. 제거 자체는 정해진 결정이다(guillotine #312: "그 openspec 이제 아무도 안쓰더라 지원종료하잠."). 이 brief가 묻는 것은 제거 계획이다. 깨짐이 있어서 위임 승인의 범위 밖이다.

## Intent

- journey가 2026-12-07에 OpenSpec 지원 종료를 정했다(MEM-VIV-2612-0494-9). 0.52는 암묵 소스만 지웠다(#178). 이 변경은 `plans.sources`의 `openspec` 방언, openspec change 디렉터리의 `PlanWriteBack`, ingest 어댑터(계획 어댑터 `openspec`과 artifact 어댑터 `openspec_task`), 그 이름을 적은 문서와 스킬과 적합성 사례를 한 변경에서 지운다. 메모리 MEM-VIV-2612-0359-7의 교훈이 그 방식이다: 한 번에 하나씩 지우면 기본값과 문서가 남아 되살아난다. 그래서 코드, 기본값, 문서, 시험을 같은 변경에서 지우고, 돌아오면 실패하는 시험을 둔다.
- 이슈의 선행 조건("bard를 먼저 옮기거나 보관한다")은 충족되었다. bard#1642가 2026-12-08에 bard의 `openspec` 소스를 지웠다: `openspec/changes` 78개와 보관 72개는 역사로 남고, 가져오지 않았다. 마지막으로 `openspec/`을 건드린 커밋은 2026-09-30이고 이후 없고, `openspec/`을 건드리는 열린 PR도 없고, `.canon/changes`의 brief가 그것을 가리키지도 않는다.
- 날짜가 어긋난다: bard#1642의 본문은 "canon 0.53 removes the OpenSpec dialect"라고 적는다. 0.53은 이 변경이 아니라 `canon-0-53`(위임 범위, #197)이다. 이 brief는 0.54.0이다. bard는 0.53으로 올라도 영향이 없다.

## Desired outcome

- `openspec` 코드 경로가 남지 않는다: 계획 어댑터, `PlanWriteBack` 구현, artifact 어댑터 `openspec_task`, 레지스트리의 항목, 외부 `proposal.md`를 찾는 brief 판정, migrate의 openspec 단계(0.16/0.17 배치를 옮기는 일, 0.52의 `plans.sources` 쓰기), `canon init`의 주석 예시, 문서, 스킬, 적합성 사례, 웹사이트, evals.
- ==**`dialect: openspec`을 적은 `canon.yaml`은 제거된 철자의 거절로 거절된다.**== 거절은 대체를 이름 붙인다: 그 소스를 지우고 디렉터리는 역사로 둔다. 거절 문구는 아래 "거절".
- 외부 계획 방언은 `superpowers`(읽기 전용) 하나가 남는다. 외부 계획의 `canon tasks done`은 지금도 superpowers가 `Unsupported`이므로 외부 task를 뒤집는 길이 없어진다. canon 자신의 `.canon/changes/<slug>/tasks.md`만 뒤집힌다.
- 호출이 이미 통과하던 것은 해당이 없는 저장소에서는 그대로 통과한다(조사: 영향받는 저장소 없음).

### 영향받는 곳(조사)

`~/Workspace/*/canon.yaml`의 파일 23개(작업 트리)와 GitHub 기본 브랜치의 canon.yaml 24개(bard 포함)를 읽어, YAML 줄이 `dialect: openspec`인 줄(주석이 아닌 줄)을 찾았다.

| 결과 | 저장소 | 증거 |
| --- | --- | --- |
| ==**`dialect: openspec`을 쓰는 저장소: 0개**== | 작업 트리 23개와 원격 24개 | `grep -nE '^\s*-?\s*dialect:\s*openspec'`의 결과가 모두 비어 있다 |
| 주석 예시 `#   - dialect: openspec ...`만 있음(canon init의 scaffold) | agent-catalog(16행), agent-governance(16), agent-memory(16), archive(21), atip(21), effectrum(16), forca(16), intranet(16), lots(21), lute(21), nabom-log(16), nabom-log-private(16), oshiz-qa(16), pelago(16), pelago-site(21), pit-wall(21), vivid-ui(21) | 17곳. 영향 없음(주석). 원격 SHA: agent-catalog `d187a5d761`, agent-governance `4f5240a004`, agent-memory `08f458a1ad`, archive `aa1be87cd3`, effectrum `cf5404503e`, forca `0d561a997a`, intranet `0acd6cd3e5`, vivid-ui `53fafbf97f`, atip `54f84ed2b2`, pit-wall `f1433d7978`, pelago `d427d2683b`, pelago-site `584ab0063c`. lots `17640dc`, lute `0670a4dc`, nabom-log `fe3556ed`, nabom-log-private `d8e1b866`, oshiz-qa `920fa79e8`은 `git fetch` 뒤의 `origin/main` |
| 언급 없음 | eevee, kino, lifeshot, sprix, pixel-forge(sprix의 작업 트리), canon | `plans.sources: []` 또는 superpowers만 |
| bard | `KantoRegion/bard` `main@af6e75da7e` | `plans.sources`는 `superpowers`(`docs/superpowers/plans`) 하나. bard#1642가 openspec 소스를 지웠다. 작업 트리 `~/Workspace/bard`는 `canon.yaml`이 없고 25커밋 뒤처져 있다(옛 `origin/main`에는 `{dialect: openspec, root: .}`가 있었다) |

- 0.52 brief의 조사 표(`planDialects`에 openspec)는 주석 줄을 읽은 것이어서 틀렸다(`nas:forca-storage/projects/canon/2026-12-07-0-52/survey-21-repos.json`의 15곳). 이 brief의 조사는 YAML의 활성 줄만 읽었다. 조사하지 못한 곳: 개인 폴더, GitHub 조직 밖, 코드 검색에 안 잡히는 저장소. 그래서 거절이 필요하다(아래).
- `openspec/` 디렉터리를 가진 저장소는 bard 하나로 알려져 있다. bard의 `openspec/changes`는 canon이 읽지 않는 파일이 된다. bard의 devDependency `@fission-ai/openspec`와 `openspec-*` 스킬은 canon의 일이 아니다(bard#1642가 따로 정리한다고 적었다).

### 거절

- 대상: `plans.sources[]`의 `dialect`가 `openspec`인 `canon.yaml`. `plans.sources`를 읽는 모든 명령이 같은 거절을 한다(읽는 곳은 `plans.rs`의 `configured_plan_sources` 하나다: `status`, `briefs`, `tasks done`, `ingest-plans`, `query`, `dispatch`, `canon init-check`).
- 코드는 `CONFIG_INVALID`, 종료 코드 2, `refused: true`, 새 `reason` `PLANS`(`canon.yaml`의 `plans:` 절이 쓸 수 없다. 0.51의 `STORAGE`와 같은 자리). `error.field`는 없고 `received`도 없다. 쓰기도 없다. 문구는 값을 정하지 않고 이 이름들을 적는다. 거절 문구(영어, 구현자가 표에 적는다): "canon.yaml `plans.sources[<n>]` names the `openspec` plan dialect, which canon 0.54 removed. Remove that entry from `plans.sources` and keep the `openspec/` directory as history; canon reads nothing under it." `error.expected`는 남은 방언 `superpowers`다. hint는 `canon.yaml`을 고치라는 글이다(`hint.operation`은 없다).
- 제거된 철자의 표(`removed_028.rs`)에 새 종류 `dialect`의 행 하나: 옛 `openspec`, 새 `none`(대체 명령이 없다. 0.50이 둔 `NONE`), 한 문장의 이유, `since` `0.54.0`. 표는 `canon schema --json`의 `removed`와 CHANGELOG의 생성 블록 `removed-054`를 만든다.
- 일회성 `canon ingest-plans --dialect openspec --plan-source <path>`도 같은 철자의 거절이다(이 호출이 모르는 방언에 하던 거절의 코드로, 제거된 철자의 hint와 함께). 호출자가 보낸 값은 되풀이하지 않고 표의 상수 `openspec`만 적는다(0.52의 `received` 기준).
- migrate는 이 항목을 지우는 단계를 두지 않는다(질문 2). 조사에서 영향받는 저장소가 없고, 고치는 일은 `canon.yaml`의 두 줄을 지우는 것이다.

### 코드를 지우는 크기(재서 적은 값. 구현하지 않았다)

기준: `rg -il openspec`(`target`, `.git`, `CHANGELOG.md`, `.canon/ledger`, `.canon/archive` 제외) 138개 파일, `git` `fc4b78cfe`.

| 묶음 | 파일 | 줄 | 방식 |
| --- | --- | --- | --- |
| 어댑터 두 개 통째 | `canon-ingest/src/plan_adapters/openspec.rs`(1,513줄), `artifact_adapters/openspec_task.rs`(521줄) | 2,034 | 파일을 지운다. `mod.rs`, `plan_registry.rs`(`OPENSPEC` 항목), `artifact_registry.rs`의 줄을 고친다 |
| fixture 두 디렉터리 | `canon-ingest/tests/fixtures/plan_openspec`(17파일, 95줄), `openspec_task`(1파일, 14줄) | 109 | 디렉터리를 지운다 |
| 소스의 나머지 | 47개 파일, 285줄이 `openspec`을 적는다(주석 157, 코드와 문자열 128): `canon-cli`의 `migrate.rs`(53줄이 적는다. 0.16/0.17 배치 이동 ~18~75행, 소스 쓰기/지우기 ~862~1110행, `add_plan_source`와 `drop_plan_source` ~1305~1360행), `plans.rs`, `brief.rs`(외부 `proposal.md` 판정, ~392~455행), `dispatch.rs`(19), `gate.rs`, `init.rs`(주석 예시 두 줄), `evidence.rs`, `canon-ingest`(`plan_adapter.rs`, `plan_registry.rs`, `plan_writeback.rs`, `task_rows.rs`, `artifact_adapter.rs`, `plan_selftest.rs`, `superpowers.rs`와 `canon.rs`의 주석), `canon-model`, `canon-plugin`, `canon-vocab`, `canon-learn`, `canon-policy`, `canon-store`, `canon-report` | 285 | 고친다 |
| 시험 | `canon-cli/tests`와 `canon-ingest/tests`의 26개 파일, 249줄(`migrate.rs` 53, `plans_ingest.rs` 48, `plan_writeback_seam.rs` 21, `plan_fixture_dialect_seam.rs` 18, `gate.rs` 17, `atip_refusal_exit_codes.rs` 13 등) | 249 | 지우거나 superpowers와 canon 방언으로 바꾼다 |
| 스키마와 fixture json | 18개 파일 18줄(핸드오프 스키마의 필드 `openspec_change_slug` 포함) | 18 | 필드 이름은 남긴다(질문 3) |
| 적합성 사례 | `conformance/cases`의 20개 파일 28줄. `openspec/` 디렉터리를 가진 `repo/`: `migrate-pointer-brief-and-config`(6), `status-brief-unapproved`(4), `gate-task-warns-canon-command-proof`, `migrate-refused-uncommitted` | 28 | 사례를 지우거나 고치고 `bless`한다 |
| 스킬과 문서 | `canon/skills/reference`의 6개 파일 34줄(`canon-plan-import.md`의 "The `openspec` dialect" 절, `canon-gate.md`, `canon-subject.md`, `canon-inventory.md`, `canon-artifact-ingest.md`, `role-planner.md`), `README`와 `AGENTS.md`와 `ARCHITECTURE.md`와 `canon.yaml`과 `docs/cli`의 4개 파일 12줄, 웹사이트 7개 파일 12줄, `evals` 2개 파일 9줄 | 67 | 고친다 |
| 역사(그대로) | `CHANGELOG.md`(10줄), `docs/research`와 `docs/design`(5개 파일 10줄), `.canon/ledger`와 `.canon/archive`와 승인된 brief | | 건드리지 않는다. 승인된 brief는 고치지 않는다(MEM-VIV-2612-0205-7) |

- 통째로 지우는 것은 20개 파일 2,143줄이다. 나머지는 고치는 줄이다(소스 285, 시험 249, 문서와 사례 95, 스키마 18). 실제 `git diff --stat`은 구현 때 잰다.
- 지우지 않는 것: `.canon/policy.yaml` 머리말의 주석(`openspec/changes/s10-vocab-pilot/`을 가리킨다). 고치면 정책 digest가 바뀌어 사람이 정책을 다시 승인해야 한다. 설계의 이력이라 그대로 둔다(질문 4).

## User flow

1. F1 0.54로 올린 저장소의 `canon.yaml`에 `dialect: openspec`이 없다 → 어느 명령도 달라지지 않는다. 일부 주석 예시만 낡은 채 남는다 → `canon migrate`가 낡은 주석 두 줄을 지운다.
2. F2 `canon.yaml`에 `dialect: openspec`이 있는 저장소의 담당자가 0.54로 올린다 → 계획을 읽는 첫 명령이 제거된 철자의 거절과 대체를 보여 준다 → 담당자가 `plans.sources`에서 그 항목을 지우고 `openspec/`은 역사로 둔다 → 같은 명령이 통과한다.
3. F3 에이전트가 `canon ingest-plans --dialect openspec ...`를 부른다 → 같은 철자의 거절을 받는다.

## Step detail

### F1 `openspec`을 지우는 순서와 코드

- 지우는 순서(커밋마다 시험이 통과한다): (0) 거절과 제거된 철자의 행을 먼저 낸다(방언은 아직 있다. 거절이 레지스트리 조회보다 앞선다). (1) 어댑터 둘, 레지스트리, fixture, 그 시험. (2) `brief.rs`의 외부 `proposal.md` 판정과 `status`의 `briefs[].source`. (3) migrate의 openspec 단계. (4) `canon init`의 주석 예시와 scaffold 표의 삭제 행. (5) 문서, 스킬, 적합성, 웹사이트, evals, CHANGELOG.
- 외부 `proposal.md` 판정을 지우면 `status`의 `briefs[]`에서 `source` 멤버가 없어진다(0.52 brief가 "openspec 방언의 `proposal.md`만 안다"고 적은 그 코드). 멤버 제거는 깨짐이다. `openspec` 소스가 없어서 값이 나오던 저장소는 이미 없다.
- scaffold 표(`scaffold_comments.rs`): `canon init`이 쓰던 주석 두 줄(`#   - dialect: openspec      # openspec/changes/<change>/proposal.md + tasks.md`, `#     root: .`. 0.28.0~0.52.1의 같은 줄)을 지우는 행을 더한다. 지금 표는 옛 줄과 새 줄의 줄 수가 같아야 해서 삭제를 못 한다. `current`가 빈 행을 삭제로 읽고 미리보기가 `new` 없는 줄 번호와 옛 줄을 낸다. 일치 규칙은 0.52와 같다(바이트가 같을 때만). 0.16.0이 쓴 활성 줄(`- dialect: openspec`)은 거절이 잡는다.
- `openspec_change_slug`(핸드오프 레코드의 필드 이름)는 남긴다. 기록 스키마의 필드여서 바꾸려면 기록의 migrate가 따로 필요하고, 이미 쓴 기록은 역사다(질문 3).
- `canon tasks done`의 외부 계획 경로(`PlanWriteBack::locate_task`의 openspec 구현)가 없어지고 canon 자신의 방언만 task를 뒤집는다. `plan_writeback.rs`의 trait은 canon과 superpowers가 쓰므로 남는다.
### F2 제거된 철자의 거절

- 거절의 코드, `reason`, 문구, 제거된 철자의 표는 Desired outcome의 "거절"이 정한다. 읽는 자리는 `plans.rs`의 `configured_plan_sources` 하나여서 모든 소비자가 같은 거절을 한다. 거절은 레지스트리 조회보다 앞선다.
- 실패 경로: 거절이 방언의 제거와 같은 커밋에 들어가야 한다. 방언만 지우면 거절 문구가 "등록되지 않은 방언"으로 돌아간다. 한 군데라도 `openspec`을 적는 살아 있는 코드나 문서가 남으면 새 시험이 실패한다(아래).

### F3 일회성 `--dialect openspec`

- `canon ingest-plans --dialect openspec --plan-source <path>`는 F2와 같은 거절이다. 값은 되풀이하지 않고 표의 상수를 적는다.

## Acceptance

==**시나리오는 아래 표의 순서로 둔다.**== 주제는 `release-054`, 흐름 태그는 `canon-0-54-openspec-end.F1`~`F3`, id는 `<area>.release054.<nn>`이고 구현자가 만든다. 문구는 단언하지 않는다.

| id | 흐름 | 시나리오(성공) | 실패 경로 |
| --- | --- | --- | --- |
| `plans.release054.01` | F2 | `plans.sources: [{dialect: superpowers, ...}]`만 있는 `canon.yaml`은 `status`, `ingest-plans`, `tasks done`(canon 자신의 task), `briefs`가 0.52.1과 같이 답한다 | `dialect: openspec`이 든 `canon.yaml`은 위 명령 모두 `CONFIG_INVALID`, `reason` `PLANS`, 종료 코드 2이고 `error.field`와 `received`가 없고 `error.expected`가 `superpowers`이고 아무것도 쓰이지 않는다. `plans.sources[]`의 둘째 항목이 openspec이어도 같다 |
| `plans.release054.02` | F3 | `canon schema --json`의 `removed`에 `dialect`/`openspec`/`none` 행이 있고 CHANGELOG의 생성 블록이 그 표와 바이트가 같다 | `ingest-plans --dialect openspec --plan-source <path>`는 같은 거절이고 쓰지 않는다 |
| `plans.release054.03` | F1 | `canon init`이 쓴 `canon.yaml`에 `openspec`이 없다. 어댑터 레지스트리와 artifact 레지스트리에 `openspec`, `openspec_task`가 없다(`canon-ingest`의 시험) | 살아 있는 소스, 문서, 스킬, 적합성 사례에서 `openspec`을 적은 줄을 센다(역사 목록 제외). 0이 아니면 실패한다 |
| `migrate.release054.04` | F1 | 0.52.1의 scaffold 주석 두 줄(`openspec` 예시)을 가진 `canon.yaml`에서 migrate의 미리보기가 두 줄의 줄 번호와 옛 줄을 내고 commit 뒤 두 줄이 없다. 둘째 실행은 할 일이 없다. `migrate-revert`가 처음의 바이트로 돌린다 | 손으로 고친 줄은 지우지 않는다. `\r\n` 파일은 줄 끝이 그대로다. `openspec/changes/`가 있는 저장소에서 migrate가 그 디렉터리를 읽지 않고 `plans.sources`를 쓰지 않는다 |
| `plans.release054.05` | F1 | `status --json`의 `briefs[]`에 `source` 멤버가 없다. 외부 `proposal.md`는 찾지 않는다 | `.canon/changes/`의 brief 승인 판정은 바뀌지 않는다 |

- 적합성 말뭉치: 지운 사례 외에는 bless 없이 통과하고, 바뀐 사례는 한 곳(`status`의 `source`, `schema`의 `removed`, 어댑터 목록 문구)에서만 bless한다.
- 절차: 이 변경은 feature이고 깨짐이 있다(`status`의 `source` 멤버, `openspec` 방언, 외부 task의 `tasks done`, migrate의 openspec 단계). `canon briefs check`가 종료 코드 0이다. 독립 계획 리뷰가 `approve`이고 열린 P0, P1이 없다. ==**승인은 journey가 한다**==(깨짐이 있어 위임 범위 밖이고 삭제·폐기에 든다). 0.53 위임 범위의 `touches: [deletion]`이 이 brief에 해당한다.

### 계획: 건드리는 파일

- 지운다: `crates/canon-ingest/src/plan_adapters/openspec.rs`, `crates/canon-ingest/src/artifact_adapters/openspec_task.rs`, `crates/canon-ingest/tests/fixtures/plan_openspec/`, `.../openspec_task/`, `conformance/cases/*/repo/openspec/`, `canon-plan-import.md`의 방언 절.
- 고친다: `crates/canon-ingest/src/{plan_registry,plan_adapters/mod,artifact_registry,artifact_adapters/mod,plan_adapter,plan_writeback,task_rows,artifact_adapter,plan_selftest,lib}.rs`, `crates/canon-cli/src/{plans,gate,brief,migrate,init,dispatch,evidence,removed_028,scaffold_comments,cli_error,status}.rs`, 위 조사의 다른 크레이트 주석, `crates/canon-cli/tests/{migrate,plans_ingest,gate,subject,status,change,init,atip_*}.rs`와 `canon-ingest/tests/{plan_writeback_seam,plan_fixture_dialect_seam}.rs`, `docs/cli/canon.cli.json`(생성), `README.md`, `AGENTS.md`, `ARCHITECTURE.md`, 스킬 `canon-gate.md`, `canon-subject.md`, `canon-inventory.md`, `canon-artifact-ingest.md`, `role-planner.md`, 웹사이트 7개 파일, `evals`, `CHANGELOG.md`(`### Breaking`으로 시작. 첫 문단 "영향은 `canon.yaml`에 `dialect: openspec`을 적은 저장소뿐이다", 생성 블록 `removed-054`).
- 시험 계획: 시나리오 다섯을 위 순서로. 거절 시험은 명령마다 부르고 코드와 `reason`과 파일의 바이트를 본다. "남은 줄 수" 시험은 역사 목록 밖의 `openspec`을 센다. 지운 시험 가운데 지우는 방언만 단언하던 것은 지우고 `canon`과 `superpowers`가 같은 계약을 단언하는 시험은 남긴다. 무거운 빌드와 시험은 샌드박스 `forca-canon-7a74ba34`에서 돌린다.

## Questions and assumptions

### journey가 정할 것

- 질문 1(승인): 지원 종료와 위 제거 범위를 승인하는지. 기본은 승인이다(정해진 결정). 영향받는 저장소는 조사에서 없다.
- 질문 2: `canon migrate`가 `dialect: openspec` 항목을 지우는 단계를 둘지. 기본은 두지 않는다. 영향받는 저장소가 없고 거절이 대체를 적는다. 대안은 0.17의 `drop_plan_source`를 남겨 지우는 단계를 두는 것이다. 그러면 openspec 코드가 하나 남는다.
- 질문 3: `openspec_change_slug`(핸드오프 레코드의 필드 이름)를 남길지. 기본은 남긴다. 이름을 바꾸려면 기록의 migrate가 따로 필요하고 이미 쓴 기록은 고치지 않는다.
- 질문 4: `.canon/policy.yaml` 머리말의 `openspec/changes/s10-vocab-pilot/` 주석을 남길지. 기본은 남긴다(정책 digest가 바뀐다).
- 질문 5: canon <0.17에서 올리는 저장소가 migrate로 `openspec/changes/`의 change를 옮길 길이 없어지는 것을 받아들일지. 기본은 받아들인다. 그런 저장소는 조사에 없고 0.53으로 먼저 migrate하면 된다고 CHANGELOG가 적는다.
- 가정: 조사는 활성 줄만 읽었다. GitHub 조직 밖과 개인 폴더는 모른다. 그래서 거절이 migrate 단계보다 우선한다.
- 가정: 구현하지 않았고 빌드와 시험을 돌리지 않았다. 크기는 `rg`로 쟀다.

## Materials

- 메모리: MEM-VIV-2612-0494-9("canon ends OpenSpec support", 2026-12-07, Claim: "그 openspec 이제 아무도 안쓰더라 지원종료하잠."), MEM-VIV-2612-0359-7(세 번의 요청 뒤에도 암묵 openspec 기본값이 남았다. 기본값, 문서, 시험을 한 변경에서 지우고 되살아나면 실패하는 시험을 둔다), MEM-VIV-2612-0490-1(0.52 승인), MEM-VIV-2612-0205-7(승인된 brief는 고치지 않는다), MEM-VIV-2612-0857-3와 MEM-VIV-2612-0851-2(삭제·폐기는 journey를 기다린다). 검색어: "canon ends OpenSpec support", "OpenSpec", "openspec removal bard", "bard openspec changes archived", "plans.sources dialect".
- lost-tech(검색어 "openspec"): K36("openspec-vendor discoveries", bard `analysis/vendor-audits/openspec/`, DORMANT)와 L2-remaining(bard `openspec/specs` 목록, UNVERIFIED)은 둘 다 bard의 `openspec/`을 가리킨다. 역사로 남는 디렉터리여서 이 변경이 건드리지 않는다. E3, L1-remaining, N19는 openspec과 무관한 항목이다.
- journey의 말: 턴 말뭉치(`nas:forca-storage/projects/bibliotheca/2026-12-05-journey-turns-corpus/turns.jsonl`, 마지막 턴 2026-12-03)의 openspec 검색: 2026-10-12 "아니.. 근데 왜 오픈스펙에 쓰는거야..? 쓰면 캐논 자체적인 곳이어야지. 오픈스펙이나 슈퍼파워 뭐 claude adr 같은거나 플랜문서나 그런건 쓰는 쪽이 미리 준비해서 넣어주는거고." 2026-10-14 "task.md 는 뭐야?? 오픈스펙 얘기하는고얌??" 지원종료의 말은 2026-12-07 단두대 #312(말뭉치 밖. MEM-VIV-2612-0494-9의 Claim)다.
- NAS: `nas:forca-storage/projects/canon/2026-12-07-0-52/`(0.52 brief, 조사 `survey-21-repos.json`(주석을 읽어서 틀림), `canon-repos.txt`).
- bard#1642(KantoRegion/bard, 병합 2026-12-08T15:17:54Z): 열린 PR 없음, 마지막 `openspec/` 커밋 2026-09-30, `openspec/changes` 78개와 보관 72개를 가져오지 않고 역사로 둔다.
- 이슈: journeyWorker/canon #183(제거 요청), #178(암묵 소스, 0.52).
- wiki와 inside: `forca wiki`에 검색 명령이 없다. searched: none.
- 코드 조사: 위 크기 표와 거절의 자리(`plans.rs`의 `configured_plan_sources`가 모든 소비자의 한 길이다). 0.16.0의 `canon init`은 활성 소스 `{dialect: openspec, root: .}`를 썼고 0.28.0부터 주석 예시였다(태그의 `init.rs`).

## Out of scope

- bard의 `openspec/` 디렉터리, `@fission-ai/openspec` devDependency, `openspec-*` 스킬을 지우는 일(bard의 정리).
- superpowers 방언의 write-back, `plans.sources`에 새 방언을 더하는 일.
- `openspec_change_slug` 필드의 이름을 바꾸는 일, `.canon/policy.yaml`의 주석을 고치는 일, 승인된 brief와 CHANGELOG와 ledger의 역사.
- 다른 저장소의 `canon.yaml`을 고치는 일.
