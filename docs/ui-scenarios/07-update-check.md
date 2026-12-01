# 07-update-check: Update check responds

- Priority: P0
- Preconditions: app running. Network available (or note that it isn't).

## Steps
1. Open Settings, Updates tab. Snapshot.
2. Activate `settings.update.check` "Check now" / "지금 확인". Snapshot immediately, then `wait` for the status text to change.
3. From the tray, choose `check_update` "Check for Updates" / "업데이트 확인".

## Expected
- Step 1: `settings.update.appVersion` shows `kiri-ytb <version>` with the version from `src-tauri/tauri.conf.json`, and `settings.update.lastCheck` shows the last check time (or `settings.update.never` "never" / "없음").
- Step 2: the button reads `settings.update.checking` "Checking…" / "확인 중…", then the status is `settings.update.upToDate` "You're up to date" / "최신 버전입니다", an available update (`update.ready`), or an error toast. It never stays on Checking.
- If an update is ready, the tray item reads `install_update` "Install v…" / "v… 설치". Don't install unless the user agrees (it restarts the app).
- The updater also runs in dev and asks the real endpoint (`plugins.updater.endpoints`). With no published release for the current repository name the check fails; record that with the error text, don't call it a FAIL without checking `latest.json`.
- The Components section (`settings.update.components`) lists yt-dlp, FFmpeg and Deno. Don't press `settings.update.updateAll` unless the user agrees (it downloads).

## UX checks
- Is the result readable without opening a log?
