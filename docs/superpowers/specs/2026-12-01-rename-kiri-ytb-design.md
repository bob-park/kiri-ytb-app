# kiri → kiri-ytb 이름 변경과 AGENTS.md 템플릿 동기화

- 날짜: 2026-12-01
- 브랜치: `feature/rename-kiri-ytb` (base `master`)

## 의도

1. 사용자가 쓰려는 Docker Desktop 대체 앱의 이름도 `kiri`라서, 같은 Mac에 두 앱을 함께 설치할 수 없다. 이 앱의 이름을 전부 `kiri-ytb`로 바꿔 충돌을 없앤다.
2. `AGENTS.md`와 관련 에이전트 문서를 `template-rust-app`의 최신 규칙에 맞춘다.

## 목표

- 앱, CLI, crate, 파일 확장자, 번들 ID, 저장소 주소 어디에도 단독 이름 `kiri`가 남지 않는다.
- `AGENTS.md`가 템플릿의 네 가지 추가 항목(Dev run, Before finishing a branch, UI Testing, 검사 5개)을 담는다.
- 다섯 가지 검사(`cargo test --workspace`, `cargo fmt --all --check`, `yarn test`, `yarn typecheck`, `yarn lint`)가 모두 통과한다.

## 하지 않는 것

- 기존 `kiri` 설치본의 데이터 이전. 설정과 대기열은 버린다(사용자 결정).
- 기존 설치본(v0.5.0 이하)이 자동 업데이트로 `kiri-ytb`가 되는 경로 지원. 새 dmg로 새로 설치한다. 서명 키가 바뀌어 그 경로는 저절로 막힌다("기존 설치본의 자동 업데이트" 참고).
- 예전 이름(`/usr/local/bin/kiri` 링크, `.kiripart` 패키지, 예전 Application Support 폴더)을 찾아 정리하는 코드. 그 이름들은 이제 다른 앱의 것일 수 있으므로 건드리지 않는다.
- `docs/superpowers/` 아래 과거 계획·설계 문서 수정. 당시 기록으로 그대로 둔다.
- 배포된 마이그레이션 `0001_init.sql` 수정(주석에 `kiri_core`가 남는다). 프로젝트 규칙상 수정 금지다.
- UI 디자인 변경. 문구 안의 이름만 바뀐다.
- 로컬 작업 폴더 이름(`kiri-app`) 변경.

## 실패로 보는 경우

- 새 앱이 다른 `kiri` 앱의 파일(`/Applications/kiri.app`, `/usr/local/bin/kiri`, `~/Movies/kiri`, `org.bobpark.kiri` 폴더)을 읽거나 쓰거나 지운다.
- 템플릿의 `main`/`develop` 브랜치 규칙이나 Windows 릴리스 내용이 문서에 섞여 들어온다.

## 접근 방식

| 방식 | 내용 | 대가 |
| ---- | ---- | ---- |
| A | 보이는 이름과 CLI 명령만 변경, 번들 ID 유지 | 기존 데이터 유지. 내부 이름은 `kiri`로 남음 |
| B | A + 번들 ID 변경 | 기존 데이터가 보이지 않음. 내부 이름은 남음 |
| **C (선택)** | crate, 확장자, 저장소까지 전부 변경 | 변경 파일 80개 이상, 기존 설치본과 단절 |

사용자가 C를 골랐다. 이름이 한 군데도 겹치지 않는 것이 목적이고, 기존 데이터와 설치본은 버려도 된다고 결정했다.

## 설계 1: 이름 변경

### 이름 대응표

| 대상 | 지금 | 변경 후 |
| ---- | ---- | ------- |
| 앱 이름(`productName`), 창 제목, 트레이 툴팁, `index.html` 제목, i18n 문구 | `kiri` | `kiri-ytb` |
| 번들 ID | `org.bobpark.kiri` | `org.bobpark.kiri-ytb` |
| CLI 명령, 설치 링크 | `kiri`, `/usr/local/bin/kiri` | `kiri-ytb`, `/usr/local/bin/kiri-ytb` |
| crate와 폴더 | `kiri-core`, `kiri-cli`, `kiri-app` | `kiri-ytb-core`, `kiri-ytb-cli`, `kiri-ytb-app` (`crates/kiri-ytb-core`, `crates/kiri-ytb-cli`) |
| Rust 식별자 | `kiri_core`, `kiri_lib` | `kiri_ytb_core`, `kiri_ytb_lib` |
| sidecar | `binaries/kiri-cli` | `binaries/kiri-ytb-cli` |
| npm 패키지 이름 | `kiri` | `kiri-ytb` |
| 다운로드 중 패키지 확장자, 표식 파일 | `.kiripart`, `.kiri` | `.kiriytbpart`, `.kiri-ytb` |
| 문서 타입 UTI (`Info.plist`) | `org.bobpark.kiri.part` | `org.bobpark.kiri-ytb.part` |
| 기본 저장 폴더 | `~/Movies/kiri` | `~/Movies/kiri-ytb` |
| DB, 소켓 | `kiri.db`, `kiri.sock` | `kiri-ytb.db`, `kiri-ytb.sock` |
| 환경 변수 | `KIRI_SOCKET` | `KIRI_YTB_SOCKET` |
| 키체인 항목 | `tauri-updater-kiri`, `tauri-updater-kiri-pw` | `tauri-updater-kiri-ytb`, `tauri-updater-kiri-ytb-pw` |
| 저장소, 업데이터 주소 | `bob-park/kiri-app` | `bob-park/kiri-ytb-app` |
| 릴리스 파일 | `kiri_<ver>_aarch64.dmg`, `kiri.app.tar.gz` | `kiri-ytb_<ver>_aarch64.dmg`, `kiri-ytb.app.tar.gz` |
| Zustand devtools 이름 | `kiri` | `kiri-ytb` |

| 업데이터 공개키 (`plugins.updater.pubkey`) | minisign `1B14787C3B027D17` | minisign `DBAD349F20A65283` (`src-tauri/updater.key.pub`의 내용) |

대응표의 변경 후 이름은 모두 작성자의 판단이다(사용자가 정한 것은 앱 이름 `kiri-ytb`와 저장소 이름 `kiri-ytb-app`).

대응표에 따로 적지 않았지만 같은 규칙으로 바뀌는 곳:

- `crates/kiri-cli/Cargo.toml`의 `[[bin]] name`, `scripts/build-cli.sh`의 `target/release/kiri`, 테스트의 `CARGO_BIN_EXE_kiri`. 세 곳은 함께 바뀌어야 sidecar 빌드가 맞는다.
- `crates/kiri-cli/src/main.rs`의 `BUNDLE_ID`와 clap `name`, `crates/kiri-core/src/ipc.rs`의 소켓 경로.
- `files.rs`의 쓰기 확인용 `.kiri-write-test`.
- `cli_install.rs`에서 우리 링크인지 판단하는 파일 이름 `kiri-cli`.
- `Info.plist`의 "kiri download" 문구, `capabilities/default.json`의 설명.
- `scripts/load-updater-key-macos.sh`의 `APP_NAME`, `release-macos.sh`와 `latest-json.mjs`의 `REPO`와 릴리스 제목.

### 업데이터 서명 키 교체

사용자가 새 키 쌍을 만들어 공개키를 `src-tauri/updater.key.pub`에 넣어 두었다(사용자 요청).

- `src-tauri/tauri.conf.json`의 `plugins.updater.pubkey`를 그 파일의 내용과 같은 글자로 바꾼다.
- `src-tauri/updater.key.pub`은 커밋한다. 템플릿과 같은 방식이다(공개키 파일과 `pubkey`가 같은 내용).
- `docs/agents/workflow/release.md`, `docs/agents/configuration.md`, `docs/development.md`에 공개키 파일 위치와 "두 곳이 같은 내용"이라는 점을 적는다.
- 개인키는 이 작업에서 다루지 않는다. 사용자가 키체인의 새 이름 항목에 새 개인키와 암호를 넣는다.

### 기존 설치본의 자동 업데이트

GitHub는 이름을 바꾼 저장소의 예전 주소를 새 주소로 넘겨 주므로, 예전 설치본(v0.5.0 이하)은 새 릴리스의 `latest.json`을 계속 받는다. 하지만 예전 공개키로는 새 키의 서명을 검증하지 못해 설치를 거부한다. 그래서 `/Applications/kiri.app` 자리를 덮어쓰는 일은 생기지 않고, manifest 파일 이름은 `latest.json` 그대로 둔다. 예전 설치본은 업데이트 오류를 보게 되며, 이는 받아들인다.

### 범위

- `git grep -i kiri`에 걸리는 82개 파일 중 "하지 않는 것"에 적은 파일을 뺀 전부.
- `Cargo.lock`은 빌드로 다시 만든다. 손으로 고치지 않는다.
- `App.tsx`의 로고 글자 `kiri.`는 `kiri-ytb.`로 바꾼다. 폭이 늘어 헤더가 깨지지 않는지 실행해서 확인한다.
- 테스트 안의 이름(임시 폴더 접두어, 테스트 함수 이름, fixture 경로)도 함께 바꾼다.

### 완료 확인

- `git grep -i kiri -- . ':!docs/superpowers' ':!src-tauri/src/shared/migrations' | grep -v -i -E 'kiri[-_]?ytb'` 결과가 없다.
- 다섯 가지 검사 통과.
- dev로 띄워 창 제목, 트레이, 설정 화면(CLI 탭, 업데이트 탭)을 라이트/다크, ko/en에서 확인한다.
- `yarn tauri build --no-bundle`로 릴리스 컴파일을 확인한다. 서명 빌드와 릴리스는 이 작업에서 실행하지 않는다.

## 설계 2: AGENTS.md 템플릿 동기화

kiri 고유 내용(workspace crate, CLI, sidecar, `master` 단일 브랜치, macOS 전용, Aurora Glass)은 유지하고, 템플릿에만 있는 항목을 kiri에 맞게 옮긴다.

| 항목 | 반영 내용 |
| ---- | --------- |
| Dev run | `AGENTS.md` Always에 `yarn dotenv -e .env.development.local -- yarn tauri dev` 규칙 추가. `dotenv-cli`를 devDependency로 추가(사용자 승인). `.env.development.local`은 git에서 제외하고, `build-run.md`, `CLAUDE.md`, `docs/development.md`의 실행 명령도 맞춘다. |
| Before finishing a branch | 템플릿 절을 그대로 추가하되 `<base>`는 `master` 하나로 쓴다. 검사 개수는 "다섯"으로 쓴다. |
| UI Testing | `docs/agents/ui-testing.md`와 `docs/ui-scenarios/01~07`을 가져온다. Windows/Linux 부분은 빼고, 창·트레이·메뉴 설명과 시나리오의 기대값은 kiri-ytb의 실제 화면에 맞게 고친다. `.ui-test-results/`를 `.gitignore`에 추가한다. Map과 How to use에 항목을 추가한다. |
| 검사 5개 | `cargo fmt --all --check`를 `testing.md`, `AGENTS.md`, `CLAUDE.md`에 추가한다. 템플릿의 `rustfmt.toml`을 workspace 루트에 두고 `cargo fmt --all`을 한 번 실행한다. 포맷 변경은 별도 커밋으로 나눈다. |

- 이 브랜치에서는 `agent-desktop` 시나리오를 실행하지 않고 문서만 추가한다. 실행에는 전역 설치와 손쉬운 사용 권한이 필요하다.
- 새 "Before finishing a branch" 규칙은 이 브랜치부터 적용한다. `App.tsx`와 i18n 사전이 바뀌므로 `better-interface` 리뷰를 바뀐 화면에 한해 돌린다.
- 시나리오 05(error-display)와 07(update-check)처럼 kiri-ytb에서 그대로 재현하기 어려운 것은 템플릿 규칙대로 사유와 함께 `N/A`로 적을 수 있다. 어느 것을 `N/A`로 둘지는 구현자가 실제 화면을 보고 정한다.
- `.env.development.local`에 무엇을 넣을지는 정해진 것이 없다. 파일이 없어도 dev 실행이 되는지 구현자가 확인하고, 안 되면 빈 파일을 만드는 안내를 문서에 적는다.

## 커밋 순서

1. `docs:` AGENTS.md 템플릿 동기화(문서, `dotenv-cli`, `.gitignore`)
2. `style:` `rustfmt.toml` 추가와 `cargo fmt --all`
3. `refactor:` crate와 폴더 이름 변경. `bump-version-up.sh`(`CARGO_TOMLS`, `CRATE_NAMES`), `scripts/bump-version-up.test.mjs`, `.github/workflows/bump-version.yml`의 `git add` 경로, 다시 만든 `Cargo.lock`을 같은 커밋에 넣는다. 나누면 머지 때 버전 올리기가 깨진다.
4. `feat:` 앱 이름, 번들 ID, CLI, 확장자, 경로 변경
5. `docs:` 문서와 스크립트의 이름 변경

접두어는 `docs/agents/workflow/commit-messages.md`를 따르고, 맞지 않으면 구현자가 조정한다.

PR 제목에는 `[minor]`를 붙여 0.6.0으로 올린다(작성자의 판단: 모든 식별자가 바뀌는 단절이지만 1.0 이전이다).

## 사용자가 직접 해야 하는 일

코드로 할 수 없거나 승인 없이 실행하지 않는 작업이다. PR 설명에도 적는다.

1. GitHub 저장소 이름을 `kiri-ytb-app`으로 바꾼다(머지 시점). 바꾼 뒤 로컬 remote 주소도 바꾼다.
2. 새 개인키와 암호를 키체인에 새 이름으로 저장한다: `tauri-updater-kiri-ytb`, `tauri-updater-kiri-ytb-pw`. 하지 않으면 서명 빌드가 실패한다.
3. 필요하면 예전 데이터 폴더(`~/Library/Application Support/org.bobpark.kiri`, `~/Library/Logs/org.bobpark.kiri`)를 지운다. 번들 ID가 우리 것이라 다른 앱과 겹치지 않는다.

지우면 안 되는 것: 이 Mac의 `/Applications/kiri.app`은 이미 다른 앱(`dev.kiri.app`)이다. `/usr/local/bin/kiri` 링크는 지금 없다. `~/Movies/kiri`는 다른 앱이 쓸 수 있으니, 안의 `.kiripart` 패키지만 확인하고 지운다.

## 구현자에게 남기는 것

- 대응표에 없는 `kiri` 사용처의 새 이름. 대응표의 규칙(하이픈 표기 `kiri-ytb`, 식별자 `kiri_ytb`, 대문자 `KIRI_YTB`, 하이픈을 못 쓰는 확장자는 `kiriytb`)을 따른다.
- UI 시나리오를 kiri-ytb 화면에 맞추는 세부 내용.
- 로고 글자가 길어져 헤더 배치가 어긋나면, 디자인을 바꾸지 말고 사용자에게 먼저 묻는다.
