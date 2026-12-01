# 01-launch-quit: Launch and quit

- Priority: P0
- Preconditions: app not running. `APP_NAME` set for the run mode ([ui-testing](../agents/ui-testing.md#setup)). `settings.general.closeToTray` on.

## Steps
1. Run `yarn dotenv -e .env.development.local -- yarn tauri dev` (or the release bundle). `wait` for a window of `"$APP_NAME"`.
2. `list-windows --app "$APP_NAME"`, then snapshot the main window.
3. Close the main window: `focus-window` + `press cmd+w`.
4. Open the tray menu (`list-surfaces`) and choose Open.
5. Open the tray menu again and choose Quit.

## Expected
- Step 2: a main window titled `kiri-ytb` (`src-tauri/src/app/windows.rs`). With an empty queue it shows `app.emptyHint` "Copy a YouTube link, then paste it" / "YouTube 링크를 복사한 뒤 붙여넣으세요". On a first launch it may show the component download (`app.toolsPreparingDesc`) first; `wait` for it to finish.
- Step 3: the window hides, the process keeps running (`list-apps` still lists it).
- Step 4: tray item native label `open` "Open kiri-ytb" / "kiri-ytb 열기" (`src-tauri/src/app/i18n.rs`) shows the main window again.
- Step 5: tray item `quit` "Quit" / "종료" exits; `list-apps` no longer lists the app. With downloads running, a native confirmation `quit_title` "Quit kiri-ytb?" / "kiri-ytb를 종료할까요?" appears first.
- No `role="alert"` element at any step.

## UX checks
- Is it clear that closing the window keeps the app running in the menu bar?
