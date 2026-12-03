---
kind: chore
waive:
  - rule: "prose.length"
    section: "brief"
    reason: "같은 결함을 가진 호출을 표로 가려 범위를 정하고, 불변식과 점검이 구현자가 지켜야 하는 조건이다"
  - rule: "prose.length"
    section: "intent"
    reason: "원인 설명과 호출 조사표가 범위를 정하는 근거다"
  - rule: "prose.length"
    section: "invariants"
    reason: "범위 두 곳마다 지켜야 하는 조건이 하나씩 있다"
  - rule: "prose.length"
    section: "checks"
    reason: "점검마다 시험 이름과 명령을 그대로 말해야 구현자와 리뷰어가 같은 것을 돌린다"
  - rule: "prose.code-citation"
    section: "intent"
    reason: "함수, 파일, 오류 코드는 이 변경이 고치는 대상의 철자 자체다"
  - rule: "prose.code-citation"
    section: "invariants"
    reason: "함수와 타입 이름이 없어지거나 남는 것의 철자 자체다"
  - rule: "prose.code-citation"
    section: "checks"
    reason: "시험 이름, 파일, 명령, 오류 코드를 그대로 말해야 같은 것을 돌린다"
  - rule: "prose.parenthetical"
    section: "invariants"
    reason: "괄호는 파일과 값의 출처다"
  - rule: "prose.parenthetical"
    section: "checks"
    reason: "괄호는 점검이 덮는 불변식과 값의 출처다"
  - rule: "prose.sentence-length"
    section: "checks"
    reason: "시험 이름과 명령을 열거한 문장은 나누면 대응이 끊긴다"
  - rule: "prose.key-sentence"
    section: "invariants"
    reason: "불변식이 서로 독립이어서 하나만 고를 수 없다"
  - rule: "prose.key-sentence"
    section: "checks"
    reason: "점검이 서로 독립이어서 하나만 고를 수 없다"
---

# 승인 서명 검증이 검증기가 stdin을 읽기 전에 끝나도 SIGPIPE로 죽지 않는다

Source: journeyWorker/canon#164(0.48 PR #163의 CI에서 `spec030_reads::learn_promotion_13_…`가 한 번 `left: None`으로 실패), `crates/canon-gate/src/approval.rs:49-64`(`verify_ssh_signature`), `crates/canon-cli/src/run/entry.rs:15-21`(`set_sigpipe`), `crates/canon-store/src/git.rs:300-315`(`GitCall::run`), main `9e44e8985`(canon 0.48.0)

## Intent

서명이 깨진 승인을 canon이 받으면 종료 코드도 JSON 오류도 없이 신호로 죽는 경우가 있다. 기대 동작은 `strategy rollback`의 정상 거절, 곧 종료 코드 2와 `STRATEGY_SIGNATURE_INVALID`다.

원인은 `verify_ssh_signature`가 `ssh-keygen -Y verify`의 stdin을 파이프로 열고 payload를 쓰는 데 있다. 서명 형식이 깨졌으면 ssh-keygen은 stdin을 읽기 전에 255로 끝난다. 읽는 쪽이 없는 파이프에 canon이 쓰면 SIGPIPE가 오는데, canon은 시작할 때 SIGPIPE를 기본 동작으로 되돌려 두므로(`set_sigpipe(true)`) 이 신호가 canon을 종료시킨다. 쓰기가 ssh-keygen의 종료보다 먼저 끝나면 같은 입력이 정상 거절로 끝나기 때문에 결과는 스케줄링에 달려 있다. 0.48 PR #163의 CI에서 한 번 관찰됐고 로컬 1000회에서는 재현되지 않았다. 0.48이 만든 결함이 아니다.

고치는 방법은 파이프를 없애는 것이다. payload를 담은 파일을 ssh-keygen의 stdin으로 주면 canon은 자식 프로세스에 아무것도 쓰지 않고, 검증기가 읽기 전에 끝나도 canon에는 신호가 오지 않으며 ssh-keygen의 종료 상태가 판정한다. 신호 처리(`set_sigpipe`, 신호 차단)는 바꾸지 않는다. 이슈가 제안한 EPIPE 처리나 SIGPIPE 차단은 쓰는 스레드마다 따로 막아야 하는데, 파이프를 없애면 이 호출 전체에서 같은 결함이 한 번에 사라진다.

작업 공간에서 자식 프로세스의 piped stdin에 쓰는 코드를 모두 찾았다(`rg "stdin\(Stdio::piped" crates`와 `ChildStdin`, `stdin.take`).

| 호출 | 같은 결함 | 처분 |
| --- | --- | --- |
| `canon-gate/src/approval.rs`의 `verify_ssh_signature` | 있다. 이 이슈 | 범위. 호출자 넷(`strategy rollback`의 `rollback.rs:92`, `strategy promote`의 `evaluation.rs:304`, `evidence add`의 승인 `evidence.rs:1210`, 위험 승인의 `risk.rs:239`)이 이 함수 하나를 지난다 |
| `canon-store/src/git.rs`의 `GitCall::run` | 있다. 분리한 스레드가 git의 stdin에 `write_all`을 하고, 신호는 스레드가 아니라 프로세스를 죽인다. git이 읽기 전에 끝나는 경우는 index 잠금 충돌이나 잘못된 옵션이다 | 범위. stdin을 받는 호출자는 `git_rev.rs:67`(code tree 계산)과 `migrate_names.rs:501`(`--pathspec-from-file=-`)이다. 둘 다 `GitCall` 하나를 지난다 |
| `canon-cli/src/migrate_legacy_pins.rs`의 `CatFile` | 있다. 오래 사는 `git cat-file --batch`에 요청 줄을 쓰고, git이 시작하다 끝나면(소유자 불일치 등) 다음 쓰기가 canon을 죽인다. `canon migrate`가 pin 없는 옛 리뷰를 풀 때 돈다(`gate check`는 이 경로를 부르지 않는다) | 범위 밖. 남는 위험으로 둔다. 이유는 Out of scope에 적는다 |
| `canon-cli/tests/`의 `atip_canoncursor`, `atip_inputorder`, `atip_l0`, `atip_planjcs`, `init`, `input`, `pre_dispatch_hook` | 없다 | 범위 밖. canon을 자식으로 띄우는 시험 쪽 코드이고, 시험 하네스는 SIGPIPE를 무시하므로 canon이 먼저 끝나면 쓰기 오류만 난다. 배포되는 코드가 아니다 |
| `canon-cli/src/dispatch.rs:2840` | 없다 | stdout만 piped이고 stdin에 쓰지 않는다 |
| `canon-gate/src/hooks.rs:295`, `canon-cli/src/input.rs:1084` | 없다 | stdin이 null이다 |
| `canon-gate/src/risk.rs`, `staleness.rs`의 `GitCall::stdin` 호출 | 있다. 단 `#[cfg(test)]`다 | `GitCall`의 수정이 덮고 시험 코드는 바뀌지 않는다 |

## Category

refactor

## Invariants

- I1: 올바른 서명은 지금처럼 검증되고, 검증기가 읽기 전에 끝나는 서명은 검증기의 종료 상태가 판정한다. 오류 코드, 종료 코드, `--json`의 필드, 선언(`canon schema --json`, `docs/cli/canon.cli.json`)은 바뀌지 않는다. 바뀌는 것은 신호로 죽던 경우가 정상 거절이 되는 것 하나다.
- I2: 위 표의 범위 두 곳은 자식 프로세스의 파이프에 쓰지 않는다. `ChildStdin`과 `stdin.take()`는 `src/`에서 `migrate_legacy_pins.rs`의 `CatFile`에만 남는다. `set_sigpipe`와 신호 마스크는 건드리지 않는다.
- I3: payload 파일은 이름 없는 임시 파일이다. `canon-store`에 함수 하나(바이트를 받아 처음 위치로 감은 `File`을 돌려준다)를 두고 `GitCall::run`과 `verify_ssh_signature`가 같이 쓴다. 이름이 없으므로 지울 것이 없고, canon이 죽어도 남지 않는다. 서명 파일(`-s`가 경로를 요구한다)은 지금처럼 이름 있는 임시 파일이고 호출이 끝나면 지운다. `tempfile`을 `canon-store`의 실행 의존성(`[dependencies]`)으로 두는 것은 승인된 결정이다. `[dev-dependencies]`에서 옮기고, `canon-gate`는 이 함수를 쓰므로 새 의존성이 없다.
- I4: `GitCall::run`은 stdin이 있을 때 파일을 주고 없으면 지금처럼 `Stdio::null()`이다. 쓰기용 분리 스레드는 없어진다. 기한(`deadline`), 출력 한도, 종료 상태, 오류 종류는 같다. 4 MiB stdin과 큰 stdout을 함께 처리하는 지금의 시험이 그대로 통과한다.
- I5: 새 시험은 C1의 하나뿐이다. 겪지 못한 `GitCall`의 결함은 시험을 더하지 않고 기존 시험이 덮는다(시험 하네스가 SIGPIPE를 무시하므로 같은 신호를 만들 수 없다).

## Checks

- C1(I1, I2, 이 이슈): `crates/canon-cli/tests/spec030_reads.rs`의 `learn_promotion_13_…` 옆에 시험을 하나 더한다(같은 `learn.promotion.13`의 주장이므로 시나리오를 더하지 않는다). PATH 맨 앞에 가짜 `ssh-keygen`(stdin을 읽지 않고 `exit 255`하는 스크립트)을 둔 임시 폴더를 canon 자식의 환경에만 준다(시험 프로세스의 환경은 바꾸지 않는다). 정책이 고정한 `allowed_signers`에 payload를 파이프 버퍼보다 크게 만드는 긴 actor(약 100 KB)를 올리고 `canon strategy rollback … --actor <긴 actor> --signature-file <아무 서명 파일> --json`을 돌린다. payload에서 호출자가 정할 수 있는 필드는 actor뿐이고, actor가 `-I` 인자로도 가므로 리눅스의 인자 하나 한도(128 KiB)보다 작아야 한다. 단언은 기계 필드만이다: 종료 코드가 `Some(2)`(신호 종료는 `None`), `error.code`가 `STRATEGY_SIGNATURE_INVALID`, 디렉터리 해시가 시험 전과 같다.
- C2(I1, 결정성): C1의 시험을 고치기 전의 트리(main)에서 먼저 20회 돌려 매번 신호 종료(`None`)로 실패하는 것을 확인하고, 고친 뒤 샌드박스에서 20회 연속 통과한다. payload가 파이프 버퍼보다 커서 쓰기가 가짜 검증기의 종료까지 막혔다가 EPIPE를 만나므로 고치기 전에는 매번 실패한다.
- C3(I3, I4): 기존 시험이 고치지 않고 통과한다: `canon-store`의 `GitCall` 시험(`a_call_returns_what_git_wrote`, `a_large_stdin_and_a_large_stdout_do_not_deadlock`), `canon-gate`의 승인·위험 시험, `canon-learn`의 `authenticated_promotion`, `canon-cli`의 `spec030_reads`(`learn_promotion_12`처럼 진짜 ssh-keygen으로 서명하는 사례 포함), `strategy_promote`, `migrate_names`의 이동 시험.
- C4(I2): `rg -n 'ChildStdin|stdin\.take\(\)|stdin\(Stdio::piped' crates --glob '!**/tests/**' --glob '!**/migrate_legacy_pins.rs'` 결과가 비어 있다.
- C5(I1): 샌드박스에서 `cargo clippy --workspace --all-targets -- -D warnings`와 `cargo test --workspace`가 통과하고 `canon schema --json`, `docs/cli/canon.cli.json`, 생성 문서의 diff가 없으며 `canon gate check`가 위반 0이다. `Cargo.lock`의 diff는 비어 있다(`tempfile`은 이미 잠겨 있다).
- C6: CHANGELOG의 Unreleased에 `### Fixed` 항목 한 줄을 싣는다: 검증기가 stdin을 읽기 전에 끝나면 canon이 신호로 죽던 것이 정상 거절(`STRATEGY_SIGNATURE_INVALID` 등, 종료 코드 2)로 끝난다.

## Out of scope

- SIGPIPE의 처리(`set_sigpipe`, 스레드별 신호 차단, EPIPE를 삼키는 `write_all` 래퍼). 이 변경은 파이프를 없앤다.
- `ssh-keygen`을 라이브러리 서명 검증으로 바꾸는 일, 검증기 선택 설정.
- 승인 payload의 형식과 이름공간, 허용 서명자 정책, 오류 코드와 `hint` 문구.
- 시험 쪽 코드(`canon-cli/tests/`)가 canon의 stdin에 쓰는 방식.
- 0.48.1의 버전 올리기, 릴리스 커밋, 배포. 이 변경의 구현만 다룬다.
- `canon-cli/src/migrate_legacy_pins.rs`의 `CatFile`(남는 위험). `git cat-file --batch`는 EOF까지 stdin을 읽고 스스로 실패할 때만 일찍 끝나므로, 이 호출이 SIGPIPE를 맞는 경우는 git이 시작하다 끝나는 드문 경우뿐이다. 이를 없애려면 조회마다 git을 한 번씩 띄워야 하는데, 옛 pin이 많은 저장소에서 얼마나 느려지는지 재 보지 않았다. 드문 경우를 위해 잴 수 없는 비용을 지지 않는다.

## Questions and assumptions

- 방향(오케스트레이터): stdin을 임시 파일로 주고 신호 처리는 바꾸지 않는다. 이슈의 해법 제안(EPIPE를 검증기가 읽기를 멈춘 것으로 보고 종료 상태에 맡기거나 SIGPIPE를 차단)과 다르게, 파이프를 없애는 쪽을 골랐다.
- 결정: payload 파일은 이름 없는 임시 파일로 하고 `tempfile`을 `canon-store`의 실행 의존성으로 두는 것을 받았다. 이름 없는 파일은 지울 일이 없고 canon이 죽어도 남지 않는다. `tempfile`은 `Cargo.lock`에 `canon-store`의 의존성으로 이미 잠겨 있고(`canon-report`는 이미 실행 의존성으로, 그 밖의 여러 크레이트는 개발 의존성으로 쓴다), 그래서 `Cargo.lock`은 바뀌지 않는다.
- 가정: `ssh-keygen -Y verify`는 stdin을 EOF까지 읽으므로 일반 파일을 stdin으로 줘도 같게 동작한다[INFERENCE: 읽은 코드와 OpenSSH의 알려진 동작에서 얻었고 이 계획에서 실행하지 않았다]. 진짜 ssh-keygen으로 서명하는 `learn_promotion_12`가 이 경로를 덮는다.
- 가정: C1의 결정성은 파이프 버퍼가 64 KiB 이하라는 것에 기댄다(리눅스 기본 64 KiB, macOS는 16 KiB에서 64 KiB까지)[INFERENCE: 실행으로 확인하지 않았다]. 약 100 KB의 payload가 이 한도를 넘고, C2의 "고치기 전 20회 모두 실패"가 이를 확인한다. 한 번이라도 통과하면 actor를 늘리거나 시험 환경의 파이프 크기를 점검한다.
- 결정: `GitCall::run`은 범위에 남고 같은 임시 파일 stdin을 쓴다. `CatFile`은 범위에서 뺐다(Out of scope).
- 가정: 이 변경은 주제 `learn-promotion` 하나에 채택한다. 이 주제가 시나리오 `learn.promotion.13`(깨진 서명이 `STRATEGY_SIGNATURE_INVALID`로 끝난다)을 갖고 있고 CI 실패가 그 시험에서 났다. 같은 함수를 지나는 승인(`evidence`), 위험 승인, git 호출자의 주제는 채택하지 않는다. 그 시나리오들이 말하는 동작은 바뀌지 않기 때문이다[INFERENCE: 시나리오 문장을 모두 읽지 않았다]. 오너가 더 넣으라고 하면 `canon subject adopt`로 더한다.
- 가정: 새 시나리오는 없다. 기대 동작은 `learn.promotion.13`이 이미 말하고 있고, 이 변경은 그 동작이 스케줄링과 무관하게 지켜지게 한다.
- 이 계획은 cargo를 돌리지 않았다. 줄 번호는 main `9e44e8985` 기준이고 구현자가 이름으로 다시 찾는다.

Approved: journey 2026-12-03T07:49:29Z — "Owner's standing delegation (2026-12-01: P0/P1을 고쳐 없어지면 위임 통과). Non-breaking chore fixing #164. Independent plan review r1 approve, no P0/P1; text findings fixed. The owner did not read the brief." (relayed by orchestrator canon-BEA via chat) (code tree dfa7c28807df8365b4fac13acd9d0414f039d0e6) (brief sha256:243e54a67c0130ee40deae787f988d4b78430a586e69e4fc593edfa5361df92b)
