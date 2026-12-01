# 04-settings-persist: Settings survive a restart

- Priority: P0
- Preconditions: app running. Note the current theme, language, close-to-menu-bar and auto-check values so they can be restored after the test.

## Steps
1. Open Settings. Select the settings window with `--window-id` (both windows are open).
2. General tab: set `settings.general.theme` to `settings.general.themeDark` "Dark" / "다크"; set `settings.general.language` to the other language; toggle `settings.general.closeToTray`.
3. Updates tab: toggle `settings.update.autoCheck` "Check for updates automatically" / "자동으로 업데이트 확인".
4. Quit from the tray (`quit`), relaunch, open Settings.
5. Restore the original values.

## Expected
- Step 2: the UI switches theme and language immediately, in both windows, the settings window title (`settings_title`) and the tray labels (`open`, `check_update`, `quit`), all in `src-tauri/src/app/i18n.rs`.
- Step 4: every value from steps 2–3 is unchanged after relaunch.
- No `role="alert"`.

## UX checks
- Is it obvious that changes save without a Save button?
