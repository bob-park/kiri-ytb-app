# 03-keyboard: Keyboard-only operation

- Priority: P0
- Preconditions: app running, main window focused. Use `press` only, no clicks.

## Steps
1. `press tab` until the `app.settings` "Settings" / "설정" button is focused, then `press return`.
2. In Settings, `press tab` through every control on the General tab; snapshot after each to read the focused element.
3. `press tab` to another tab and `press return` to select it. Also try `press right` / `press left` on a focused tab.
4. Change theme and language using only `tab` / arrows / `return` / `space`.
5. `press escape`. Then `press cmd+w`.

## Expected
- Step 1 opens the settings window, titled with the native label `settings_title` "kiri-ytb Settings" / "kiri-ytb 설정" (`src-tauri/src/app/i18n.rs`).
- Step 2: every control is reachable and has a name in the tree: tabs `settings.tab.general` "General" / "일반", `settings.tab.download` "Downloads" / "다운로드", `settings.tab.cli` "CLI", `settings.tab.update` "Updates" / "업데이트"; rows `settings.general.language`, `settings.general.theme`, `settings.general.closeToTray`.
- Step 3: `return` on a tab changes the selected tab (`aria-selected`) and the content below. Known gap, not a FAIL: the tabs (`src/app/settings/SettingsApp.tsx`) have no arrow-key handler and the content has no `role="tabpanel"`; record what the arrow keys do under accessibility issues.
- Step 4 changes take effect without a mouse.
- Step 5: record what `escape` does (not a FAIL either way). `cmd+w` closes the settings window.

## UX checks
- Is the focus ring visible in both themes?
- Is the tab order the visual order?
