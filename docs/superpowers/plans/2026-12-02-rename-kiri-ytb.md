# kiri → kiri-ytb 이름 변경과 AGENTS.md 템플릿 동기화 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 앱의 모든 이름을 `kiri`에서 `kiri-ytb`로 바꾸고, 업데이터 공개키를 교체하고, `AGENTS.md`와 에이전트 문서를 `template-rust-app` 규칙에 맞춘다.

**Architecture:** 동작은 바꾸지 않는 이름 변경이다. 토큰 종류별로 기계적 치환을 하고, 컴파일러와 기존 테스트, `git grep`으로 빠진 곳을 잡는다. 포맷 정리 → crate 이름 → 앱 식별자 → 스크립트·문서 → 템플릿 문서 동기화 순서로 커밋을 나눈다.

**Tech Stack:** Tauri 2, Rust workspace(`cargo`), React + TypeScript(Yarn 4, mise), shell/Node 스크립트.

**Spec:** `docs/superpowers/specs/2026-12-01-rename-kiri-ytb-design.md`

## Global Constraints

- 브랜치는 `feature/rename-kiri-ytb`. `master`에 직접 커밋하지 않는다.
- 모든 `node`/`yarn` 명령은 `mise exec --`로 실행한다.
- 표기 규칙: 하이픈을 쓸 수 있는 곳은 `kiri-ytb`, Rust/TS 식별자는 `kiri_ytb`, 대문자는 `KIRI_YTB`, 확장자는 `kiriytbpart`.
- 수정 금지: `docs/superpowers/**`(이 계획 문서 제외), `src-tauri/src/shared/migrations/**`, `yarn.lock`·`Cargo.lock`의 손 편집(빌드로만 갱신).
- 예전 이름을 찾아 정리하는 코드를 넣지 않는다. 새 앱은 `/Applications/kiri.app`, `/usr/local/bin/kiri`, `~/Movies/kiri`, `org.bobpark.kiri` 폴더를 읽지도 쓰지도 지우지도 않는다.
- 템플릿의 `main`/`develop` 브랜치 규칙, Windows·Linux 내용은 가져오지 않는다.
- UI 디자인(토큰, 색, 배치)은 바꾸지 않는다. 로고 글자가 길어져 헤더가 어긋나면 멈추고 사용자에게 묻는다.
- 실행 금지: `scripts/release-macos.sh`, `scripts/latest-json.mjs`, `gh release`, `gh repo rename`, `yarn tauri signer`, `bump-version-up.sh`(테스트가 임시 폴더에서 돌리는 것은 제외).
- 버전 파일을 손으로 고치지 않는다.
- 커밋 메시지는 `<prefix>: <subject>` 형식(`docs/agents/workflow/commit-messages.md`), 끝에 세션의 attribution 줄을 붙인다.
- 치환 명령은 macOS 기본 `perl`을 쓴다. 대상 파일 목록은 항상 `git ls-files`로 만든다(`node_modules`, `target` 제외).

## Review Focus

테스트가 직접 잡지 못하는데 사용자에게 문제가 될 가능성이 큰 것들이다.

1. **sidecar 이름 불일치:** `[[bin]] name`, `scripts/build-cli.sh`, `externalBin`, `cli_install.rs`의 `sidecar("…")` 넷 중 하나라도 어긋나면 빌드나 CLI 설치가 깨진다. Task 3의 `yarn sidecars` + `cargo test --workspace`로 확인한다.
2. **CLI와 앱의 소켓 경로 불일치:** `ipc.rs`의 경로와 앱의 번들 ID가 다르면 CLI가 "app is not running"만 낸다. Task 3 Step 5의 `socket_path` 테스트 단언을 새 경로로 고쳐 고정한다.
3. **yt-dlp 진행률 접두어:** `PROGRESS_TEMPLATE`와 `parse_progress`의 접두어가 다르면 진행률이 0%에 멈춘다. 기존 `ytdlp.rs` 테스트가 둘을 함께 쓰므로 Task 3에서 통과를 확인한다.
4. **`pubkey`와 `updater.key.pub` 불일치:** 한 글자라도 다르면 설치된 앱이 모든 업데이트를 거부한다. Task 3에 두 값이 같은지 보는 테스트를 추가한다.
5. **버전 올리기 스크립트가 새 crate를 못 찾음:** 머지 직후 GitHub Actions가 실패한다. Task 2에서 `scripts/bump-version-up.test.mjs`를 함께 고쳐 통과시킨다.

---

### Task 1: rustfmt 설정과 포맷 정리

**Files:**
- Create: `rustfmt.toml` (workspace 루트)
- Modify: `cargo fmt --all`이 바꾸는 Rust 파일(현재 4곳)

- [ ] **Step 1: 실패 확인**

`src-tauri/updater.key.pub`은 사용자가 미리 staged 해 둔 파일이다. Task 3의 커밋에 들어가야 하므로 먼저 내린다(파일은 지우지 않는다).

Run: `git restore --staged src-tauri/updater.key.pub && cargo fmt --all --check`
Expected: `Diff in …`이 나오며 exit 1.

- [ ] **Step 2: `rustfmt.toml` 작성**

```toml
edition = "2024"
max_width = 100
newline_style = "Unix"
```

- [ ] **Step 3: 포맷 적용**

Run: `cargo fmt --all && cargo fmt --all --check`
Expected: 두 번째 명령이 출력 없이 exit 0.

- [ ] **Step 4: 동작 변화 없음 확인**

Run: `mise exec -- yarn sidecars && cargo test --workspace`
Expected: 모든 테스트 PASS.

- [ ] **Step 5: Commit**

```bash
git add -u && git add rustfmt.toml
git commit -m "build: add rustfmt.toml and format the workspace"
```

---

### Task 2: crate와 폴더 이름 변경

**Files:**
- Move: `crates/kiri-core` → `crates/kiri-ytb-core`, `crates/kiri-cli` → `crates/kiri-ytb-cli`
- Modify: `Cargo.toml`, `src-tauri/Cargo.toml`, 두 crate의 `Cargo.toml`, `src-tauri/src/**`·`crates/**`의 `use kiri_core`, `src-tauri/src/main.rs`(`kiri_lib`), `src-tauri/tauri.conf.json`(`externalBin`), `scripts/build-cli.sh`, `bump-version-up.sh`, `scripts/bump-version-up.test.mjs`, `.github/workflows/bump-version.yml`, `Cargo.lock`(빌드로 갱신), 그리고 이 토큰들이 나오는 문서·주석

**Interfaces:**
- Produces: 패키지 `kiri-ytb-core`, `kiri-ytb-cli`, `kiri-ytb-app`. Rust 경로 `kiri_ytb_core::…`, `kiri_ytb_lib::run()`. sidecar 파일 `src-tauri/binaries/kiri-ytb-cli-aarch64-apple-darwin`. CLI 실행 파일 이름은 이 태스크에서는 아직 `kiri`다(Task 3에서 바꾼다).

- [ ] **Step 1: 폴더 이동**

```bash
git mv crates/kiri-core crates/kiri-ytb-core
git mv crates/kiri-cli crates/kiri-ytb-cli
```

- [ ] **Step 2: 토큰 치환**

저장소 주소 `bob-park/kiri-app`은 Task 4에서 바꾸므로 여기서는 건드리지 않는다.

```bash
git ls-files -z -- . ':!docs/superpowers' ':!src-tauri/src/shared/migrations' ':!*.lock' ':!src-tauri/icons' ':!assets' \
  | xargs -0 perl -pi -e '
      s/kiri_core/kiri_ytb_core/g;
      s/kiri_lib/kiri_ytb_lib/g;
      s/kiri-core/kiri-ytb-core/g;
      s/kiri-cli/kiri-ytb-cli/g;
      s/(?<!bob-park\/)kiri-app/kiri-ytb-app/g;
    '
```

- [ ] **Step 3: 치환이 놓치는 곳 확인**

- `bump-version-up.sh`: `CARGO_TOMLS`가 `crates/kiri-ytb-core/Cargo.toml`, `crates/kiri-ytb-cli/Cargo.toml`을, `CRATE_NAMES`가 `("kiri-ytb-app" "kiri-ytb-core" "kiri-ytb-cli")`를 가리키는지 본다.
- `.github/workflows/bump-version.yml`의 `git add` 줄이 새 경로인지 본다.
- `scripts/build-cli.sh`가 `cargo build -p kiri-ytb-cli --release` 후 `target/release/kiri`를 `src-tauri/binaries/kiri-ytb-cli-aarch64-apple-darwin`으로 복사하는지 본다.
- `src-tauri/src/app/cli_install.rs`의 테스트 함수 이름 `install_replaces_stale_kiri_cli_link`는 `install_replaces_stale_kiri_ytb_cli_link`로 고친다.

- [ ] **Step 4: 빌드와 테스트**

```bash
rm -f src-tauri/binaries/kiri-cli-*
mise exec -- yarn sidecars
cargo test --workspace
cargo fmt --all --check
mise exec -- yarn test
```

Expected: 모두 PASS. `Cargo.lock`에 `name = "kiri-ytb-app"`, `"kiri-ytb-core"`, `"kiri-ytb-cli"`가 있고 예전 세 이름은 없다(`grep -n 'name = "kiri' Cargo.lock`).

- [ ] **Step 5: Commit**

```bash
git add -A -- . ':!src-tauri/updater.key.pub' ':!docs/superpowers'
git commit -m "refactor: rename crates to kiri-ytb-core, kiri-ytb-cli and kiri-ytb-app"
```

---

### Task 3: 앱 이름, 번들 ID, CLI, 확장자, 경로, 공개키

**Files:**
- Modify: `src-tauri/tauri.conf.json`, `src-tauri/Info.plist`, `src-tauri/capabilities/default.json`, `src-tauri/src/**`(마이그레이션 제외), `crates/**`, `src/**`, `index.html`, `package.json`(`name`만), `scripts/build-cli.sh`
- Add to commit: `src-tauri/updater.key.pub` (Task 1에서 staged를 내려 둔 untracked 파일)
- Test: `src-tauri/src/app/pubkey_check.rs`, 기존 테스트 전부

**Interfaces:**
- Consumes: Task 2의 crate 이름과 sidecar 이름 `kiri-ytb-cli`.
- Produces(이후 태스크와 문서가 쓰는 정확한 값):

| 대상 | 값 |
| ---- | --- |
| `productName` | `kiri-ytb` |
| `identifier` | `org.bobpark.kiri-ytb` |
| CLI `[[bin]] name`, clap `name` | `kiri-ytb` |
| CLI 링크 (`cli_install::LINK`) | `/usr/local/bin/kiri-ytb` |
| `BUNDLE_ID` (`crates/kiri-ytb-cli/src/main.rs`) | `org.bobpark.kiri-ytb` |
| 소켓 | `~/Library/Application Support/org.bobpark.kiri-ytb/kiri-ytb.sock` |
| 환경 변수 | `KIRI_YTB_SOCKET` |
| DB 파일 | `kiri-ytb.db` |
| 패키지 확장자, 표식 (`files::PART_MARKER`) | `.kiriytbpart`, `.kiri-ytb` |
| 쓰기 확인 파일 | `.kiri-ytb-write-test` |
| 기본 저장 폴더 | `~/Movies/kiri-ytb` |
| 진행률 접두어 | `KIRI_YTB\|` |
| UTI | `org.bobpark.kiri-ytb.part` |
| Zustand devtools 이름, npm `name` | `kiri-ytb` |
| 실행 파일 | 앱 `kiri-ytb-app`(Cargo 패키지 이름, `mainBinaryName`은 두지 않는다), CLI `target/release/kiri-ytb` |

- [ ] **Step 1: 공개키 일치 테스트 작성 (실패 확인용)**

`src-tauri/src/app/pubkey_check.rs`의 `mod tests`에 추가한다.

```rust
#[test]
fn conf_pubkey_matches_updater_key_pub() {
    let conf: serde_json::Value =
        serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
    assert_eq!(
        conf.pointer("/plugins/updater/pubkey").and_then(|v| v.as_str()),
        Some(include_str!("../../updater.key.pub").trim())
    );
}
```

Run: `cargo test -p kiri-ytb-app conf_pubkey_matches_updater_key_pub`
Expected: FAIL (지금 `pubkey`는 예전 키다).

- [ ] **Step 2: `pubkey` 교체**

`src-tauri/tauri.conf.json`의 `plugins.updater.pubkey` 값을 `src-tauri/updater.key.pub`의 내용(개행 제외)으로 바꾼다. 디코드하면 `minisign public key: DBAD349F20A65283`이어야 한다. `endpoints`는 Task 4에서 바꾼다.

Run: `cargo test -p kiri-ytb-app conf_pubkey_matches_updater_key_pub`
Expected: PASS.

- [ ] **Step 3: 토큰 치환**

특수한 것부터 치환하고, 마지막에 남은 `kiri`를 `kiri-ytb`로 바꾼다.

```bash
git ls-files -z -- crates src-tauri src index.html package.json scripts/build-cli.sh \
    ':!src-tauri/src/shared/migrations' ':!src-tauri/icons' ':!src-tauri/updater.key.pub' \
  | xargs -0 perl -pi -e '
      s/KIRI_SOCKET/KIRI_YTB_SOCKET/g;
      s/MOVIES\/KIRI/MOVIES\/KIRI-YTB/g;
      s/\bKIRI\b(?![-_]YTB)/KIRI_YTB/g;
      s/kiripart/kiriytbpart/g;
      s/CARGO_BIN_EXE_kiri\b/CARGO_BIN_EXE_kiri-ytb/g;
      s/\bkiri(?=\.join\b|_in\b|\()/kiri_ytb/g;
      s/\blet kiri\b/let kiri_ytb/g;
      s/\bfn kiri\b/fn kiri_ytb/g;
      s/\bkiri\b(?![-_]ytb)/kiri-ytb/g;
    '
```

- [ ] **Step 4: 컴파일 오류와 어색한 곳 손보기**

Run: `cargo build --workspace --tests`

- 식별자 자리에 `kiri-ytb`가 들어가 컴파일이 깨진 곳은 `kiri_ytb`로 고친다(예: `crates/kiri-ytb-cli/tests/cli.rs`의 헬퍼 `kiri`, `kiri_in`, `engine.rs` 테스트의 지역 변수 `kiri`).
- `src/app/App.tsx`의 로고는 `kiri-ytb<span className="text-primary">.</span>`가 된다.
- 한국어 문구의 조사는 그대로 맞는다(`kiri-ytb가`, `kiri-ytb를`).
- `src-tauri/Info.plist`: UTI `org.bobpark.kiri-ytb.part`, 확장자 `kiriytbpart`, 설명 `kiri-ytb download`.
- `package.json`은 `"name": "kiri-ytb"`만 바뀌어야 한다. 의존성은 그대로다.
- `scripts/build-cli.sh`: `install -m 755 target/release/kiri-ytb src-tauri/binaries/kiri-ytb-cli-aarch64-apple-darwin`.

- [ ] **Step 5: 경로 단언 확인**

`crates/kiri-ytb-core/src/ipc.rs`의 `socket_path` 테스트가 다음을 단언하는지 본다.

```rust
assert!(socket_path().ends_with("Library/Application Support/org.bobpark.kiri-ytb/kiri-ytb.sock"));
```

`crates/kiri-ytb-core/src/ytdlp.rs`에서 `PROGRESS_TEMPLATE`가 `download:KIRI_YTB|…`로 시작하고 `parse_progress`가 `strip_prefix("KIRI_YTB|")`를 쓰는지 본다.

- [ ] **Step 6: 검사**

```bash
mise exec -- yarn sidecars
cargo test --workspace
cargo fmt --all --check
mise exec -- yarn test && mise exec -- yarn typecheck && mise exec -- yarn lint
git grep -n -i kiri -- crates src-tauri src index.html package.json ':!src-tauri/src/shared/migrations' | grep -v -i -E 'kiri[-_]?ytb'
```

Expected: 검사 모두 PASS, 마지막 `grep`은 출력 없음. `cargo fmt`가 실패하면 `cargo fmt --all`로 고친다(줄 길이가 늘어난 곳).

- [ ] **Step 7: Commit**

```bash
git add -A crates src-tauri src index.html package.json scripts/build-cli.sh Cargo.lock
git commit -m "feat: rename the app to kiri-ytb and rotate the updater public key"
```

본문에 번들 ID 변경으로 기존 설정·대기열이 이어지지 않는다는 점과 공개키 교체는 사용자 요청이라는 점을 한 줄씩 적는다.

---

### Task 4: 스크립트, 저장소 주소, 문서의 이름 변경

**Files:**
- Modify: `scripts/release-macos.sh`, `scripts/latest-json.mjs`, `scripts/latest-json.test.mjs`, `scripts/load-updater-key-macos.sh`, `scripts/bump-version-up.test.mjs`, `src-tauri/tauri.conf.json`(`endpoints`), `.gitignore`(주석), `README.md`, `AGENTS.md`, `docs/agents/**`, `docs/design/aurora-glass.md`, `docs/development.md`, `docs/release.md`

**Interfaces:**
- Consumes: Task 3의 값 표.
- Produces:

| 대상 | 값 |
| ---- | --- |
| `REPO` (`release-macos.sh`, `latest-json.mjs`) | `bob-park/kiri-ytb-app` |
| 업데이터 `endpoints` | `https://github.com/bob-park/kiri-ytb-app/releases/latest/download/latest.json` |
| `APP_NAME` (`load-updater-key-macos.sh`) | `kiri-ytb` → 키체인 `tauri-updater-kiri-ytb`, `tauri-updater-kiri-ytb-pw` |
| 릴리스 파일 | `kiri-ytb_<ver>_aarch64.dmg`, `kiri-ytb_<ver>_aarch64.app.tar.gz`, 번들 `kiri-ytb.app.tar.gz(.sig)` |
| 릴리스 제목 | `kiri-ytb $TAG` |

manifest 파일 이름은 `latest.json` 그대로다.

- [ ] **Step 1: 테스트 기대값 먼저 고치기**

`scripts/latest-json.test.mjs`: 입력 asset 이름을 `kiri-ytb.app.tar.gz.sig`로, 기대 URL을 `https://github.com/bob-park/kiri-ytb-app/releases/download/v0.2.0/kiri-ytb.app.tar.gz`로 바꾼다. `scripts/bump-version-up.test.mjs`: fixture의 `"name": "kiri"`, `"productName": "kiri"`를 `kiri-ytb`로 바꾼다.

Run: `mise exec -- yarn test`
Expected: `latest-json` 테스트 FAIL(스크립트가 아직 예전 저장소를 쓴다).

- [ ] **Step 2: 토큰 치환**

```bash
git ls-files -z -- scripts .github .gitignore README.md AGENTS.md CLAUDE.md docs src-tauri/tauri.conf.json \
    ':!docs/superpowers' \
  | xargs -0 perl -pi -e '
      s/bob-park\/kiri-app/bob-park\/kiri-ytb-app/g;
      s/KIRI_SOCKET/KIRI_YTB_SOCKET/g;
      s/kiripart/kiriytbpart/g;
      s/\bkiri\b(?![-_]ytb)/kiri-ytb/g;
    '
```

- [ ] **Step 3: 문서 내용 손보기**

- `docs/agents/workflow/release.md`, `docs/agents/configuration.md`, `docs/development.md`: 공개키는 `src-tauri/updater.key.pub`에 있고 `plugins.updater.pubkey`와 같은 내용이어야 한다고 적는다. 일치는 `conf_pubkey_matches_updater_key_pub` 테스트가 지킨다고 적는다.
- `docs/development.md`의 "예전 `~/.config/kiri/sign.env`" 문장은 과거 경로 설명이므로 치환을 되돌려 원래 경로로 둔다.
- `docs/agents/overview.md`: 이름과 식별자 절을 Task 3의 값 표와 맞춘다.
- `docs/agents/build-run.md`: dev 실행 파일 이름은 `kiri-ytb-app`, 번들은 `kiri-ytb.app`, CLI는 `target/release/kiri-ytb`.
- 치환으로 문장이 어색해진 곳(조사, 표 정렬)을 읽고 고친다.

- [ ] **Step 4: 검사**

```bash
mise exec -- yarn test
sh -n scripts/release-macos.sh && sh -n scripts/load-updater-key-macos.sh && sh -n scripts/build-cli.sh
git grep -n -i kiri -- . ':!docs/superpowers' ':!src-tauri/src/shared/migrations' ':!*.lock' | grep -v -i -E 'kiri[-_]?ytb'
```

Expected: 테스트 PASS, 문법 검사 출력 없음. 마지막 `grep`에는 `docs/development.md`의 `~/.config/kiri/sign.env` 한 줄만 남는다.

릴리스 스크립트는 실행하지 않는다.

- [ ] **Step 5: Commit**

```bash
git add -A scripts .github .gitignore README.md AGENTS.md CLAUDE.md docs src-tauri/tauri.conf.json
git commit -m "docs: rename kiri to kiri-ytb in scripts, repo URLs and docs"
```

스크립트 변경이 문서보다 크면 `build:`와 `docs:` 두 커밋으로 나눈다.

---

### Task 5: AGENTS.md 템플릿 동기화

템플릿: `/Users/hwpark/Documents/rust-workspace/template-rust-app`. 해당 파일을 직접 읽고 옮긴다.

**Files:**
- Create: `docs/agents/ui-testing.md`, `docs/ui-scenarios/01-launch-quit.md` ~ `07-update-check.md`
- Modify: `AGENTS.md`, `CLAUDE.md`, `docs/agents/testing.md`, `docs/agents/build-run.md`, `docs/agents/workflow/pr.md`, `docs/development.md`, `.gitignore`, `package.json`, `yarn.lock`

**Interfaces:**
- Consumes: Task 3·4의 이름.
- Produces: dev 실행 명령 `yarn dotenv -e .env.development.local -- yarn tauri dev`, 다섯 번째 검사 `cargo fmt --all --check`.

- [ ] **Step 1: `dotenv-cli` 추가 (사용자 승인됨)**

Run: `mise exec -- yarn add -D dotenv-cli@^11.1.0`
Expected: `package.json`의 `devDependencies`에 `dotenv-cli`만 추가되고 `yarn.lock`이 갱신된다.

- [ ] **Step 2: env 파일 없이 dev 실행이 되는지 확인**

`.env.development.local`이 없는 상태에서 `mise exec -- yarn dotenv -e .env.development.local -- yarn tauri dev`를 실행한다. 창이 뜨면 종료한다. 실패하면 `docs/agents/build-run.md`에 "빈 `.env.development.local`을 만든다"는 한 줄을 넣는다. `.gitignore`에 `.env*.local`과 `.ui-test-results/`를 추가한다.

- [ ] **Step 3: `AGENTS.md`**

- **Always**에 템플릿의 "Dev run" 항목을 추가한다.
- 템플릿의 "Before finishing a branch" 절을 Always 다음에 넣는다. `<base>` 설명은 "`master`"로만 쓴다(`develop`/`main` 언급 없음). "five checks"로 쓴다.
- **Map → Ops**에 UI Testing 항목을, **How to use**에 "Seeing, driving, or UI-testing the running app" 항목을 추가한다.
- Testing 항목 설명에 `cargo fmt`를 넣고, Convention Enforcement의 "four checks"를 "five checks"로 바꾼다.
- kiri-ytb 고유 줄(workspace, CLI, sidecar, Aurora Glass, `master`, macOS)은 그대로 둔다.

- [ ] **Step 4: 다섯 검사 반영**

- `docs/agents/testing.md`: TL;DR와 표에 `cargo fmt --all --check`(규칙은 루트 `rustfmt.toml`, `--check` 없이 실행하면 고쳐진다)를 넣고 "All five"로 바꾼다.
- `CLAUDE.md`: 검증 줄을 `cargo test --workspace`, `cargo fmt --all --check`, `yarn test`, `yarn typecheck`, `yarn lint`로, UI 작업의 실행 명령을 dotenv 명령으로 바꾼다.
- `docs/agents/workflow/pr.md`의 "four checks", `docs/development.md`의 "네 가지"를 다섯으로 바꾸고 명령을 추가한다.
- `docs/agents/build-run.md`, `docs/development.md`의 `yarn tauri dev` 실행 안내를 dotenv 명령으로 바꾼다(설명 문장 속 일반 언급은 그대로 둬도 된다).

- [ ] **Step 5: `docs/agents/ui-testing.md`**

템플릿 문서를 옮기되 다음을 바꾼다.

- Windows/Linux 내용(PowerShell 블록, 권한 수준, `at-spi2-core`, "Windows has no app menu")을 뺀다.
- 앱 이름 예시: dev는 `kiri-ytb-app`, 릴리스는 `kiri-ytb`.
- "Windows in this template" 절은 kiri-ytb의 실제 창으로 다시 쓴다. `tauri.conf.json`의 `app.windows`는 비어 있고 창은 `src-tauri/src/app/windows.rs`가 만든다. 그 파일과 `tray.rs`를 읽고 창 label, 제목, 설정 창 여는 방법을 적는다.
- "for every app built from this template" 문장은 "for kiri-ytb"로 바꾼다.

- [ ] **Step 6: `docs/ui-scenarios/01~07`**

템플릿의 7개 파일을 옮기고, 각 시나리오의 Steps/Expected를 kiri-ytb에 맞춘다.

- 실행 명령, i18n 키와 두 언어 문구는 `src/shared/i18n/{en,ko}.ts`, `src-tauri/src/app/i18n.rs`의 실제 값을 인용한다(예: 트레이 `open` "Open kiri-ytb" / "kiri-ytb 열기").
- 01의 "greeting heading"처럼 템플릿 화면에만 있는 기대값은 kiri-ytb의 메인 화면(빈 대기열 상태)으로 바꾼다.
- 그대로 재현할 수 없는 시나리오는 지우지 말고 `N/A`와 사유를 적는다.
- 시나리오는 이 브랜치에서 실행하지 않는다. 문서에 실행 결과를 지어 쓰지 않는다.

- [ ] **Step 7: 검사**

```bash
mise exec -- yarn test && mise exec -- yarn typecheck && mise exec -- yarn lint
git grep -n -E 'develop|release-windows|PowerShell|four checks' -- AGENTS.md CLAUDE.md docs/agents docs/ui-scenarios
```

Expected: 검사 PASS. `grep`은 `development`류의 단어만 걸리고 `develop` 브랜치, Windows 내용, "four checks"는 없다. `AGENTS.md`와 새 문서의 상대 링크가 가리키는 파일이 모두 있는지 본다.

- [ ] **Step 8: Commit**

```bash
git add package.json yarn.lock && git commit -m "build: add dotenv-cli for the dev run"
git add -A AGENTS.md CLAUDE.md .gitignore docs && git commit -m "docs: sync AGENTS.md with the template (dev run, ui testing, five checks)"
```

설계 문서와 이 계획 문서(`docs/superpowers/specs/2026-12-01-…`, `docs/superpowers/plans/2026-12-02-…`)도 두 번째 커밋에 포함한다.

---

### Task 6: 전체 검증과 마무리

**Files:** 없음(발견한 문제만 수정)

- [ ] **Step 1: 다섯 검사**

```bash
cargo test --workspace
cargo fmt --all --check
mise exec -- yarn test && mise exec -- yarn typecheck && mise exec -- yarn lint
```

Expected: 모두 PASS.

- [ ] **Step 2: 릴리스 컴파일**

Run: `mise exec -- yarn tauri build --no-bundle`
Expected: 성공. `target/release/kiri-ytb-app`이 생긴다.

- [ ] **Step 3: 실행해서 보기**

`mise exec -- yarn dotenv -e .env.development.local -- yarn tauri dev`로 띄운다.

- 창 제목, 헤더 로고, 트레이 툴팁과 메뉴, 설정의 CLI 탭(`/usr/local/bin/kiri-ytb` 표시)과 업데이트 탭(`kiri-ytb <version>`)을 라이트/다크 × ko/en에서 본다.
- 헤더 로고가 배치를 깨면 멈추고 사용자에게 묻는다.
- 새 데이터 폴더 `~/Library/Application Support/org.bobpark.kiri-ytb/`에 `kiri-ytb.db`와 `kiri-ytb.sock`이 생기는지, `org.bobpark.kiri` 폴더는 새로 만들어지거나 수정되지 않는지 본다.
- `./target/release/kiri-ytb --help`의 이름이 `kiri-ytb`인지, 앱이 켜진 상태에서 대기열 조회 명령이 응답하는지 본다.
- 설정 화면의 CLI 설치 버튼은 누르지 않는다(관리자 암호로 `/usr/local/bin`을 바꾼다).

- [ ] **Step 4: 이름 잔여 확인**

```bash
git grep -n -i kiri -- . ':!docs/superpowers' ':!src-tauri/src/shared/migrations' ':!*.lock' | grep -v -i -E 'kiri[-_]?ytb'
```

Expected: `docs/development.md`의 `~/.config/kiri/sign.env` 한 줄만.

- [ ] **Step 5: `better-interface` 리뷰**

새 "Before finishing a branch" 규칙대로, `git diff master...HEAD --name-only`에서 UI 파일(`src/**/*.{tsx,css}`, `src/shared/i18n/{en,ko}.ts`)을 뽑아 바뀐 화면만 `better-interface` 스킬로 본다. `HIGH`는 고치고 다섯 검사를 다시 돌린다. 겉모습이 바뀌는 수정은 먼저 사용자에게 묻는다. 나머지는 목록으로 보고한다.

- [ ] **Step 6: PR 설명 초안**

PR은 사용자가 요청할 때 만든다. 제목은 `[minor] rename the app to kiri-ytb`. 본문에 다음을 적는다.

- 바뀐 이름 표(Task 3·4의 값 표).
- 사용자가 직접 할 일: GitHub 저장소 이름을 `kiri-ytb-app`으로 변경하고 로컬 remote 주소 갱신, 빌드 장비 키체인에 `tauri-updater-kiri-ytb`·`tauri-updater-kiri-ytb-pw`가 있는지 확인.
- 기존 설치본은 설정·대기열이 이어지지 않고, 서명 키가 달라 자동 업데이트가 거부되므로 새 dmg로 설치해야 한다.
- 이 Mac의 `/Applications/kiri.app`은 다른 앱(`dev.kiri.app`)이므로 지우지 않는다.
- 실행하지 않은 것: 서명 빌드, 릴리스, `agent-desktop` 시나리오.
- 남긴 것: 배포된 마이그레이션 `0001_init.sql` 주석의 `kiri_core`, `docs/superpowers/`의 과거 문서.
