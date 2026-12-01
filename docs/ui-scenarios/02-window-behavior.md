# 02-window-behavior: Resize, minimize, move

- Priority: P0
- Preconditions: app running, main window visible.

## Steps
1. `resize-window` the main window to its minimum (600×560), then large (e.g. 1200×800). Screenshot each.
2. `minimize`, then `restore`. Snapshot.
3. `move-window` to another position (another display if `list-displays` shows one). Screenshot.
4. Open Settings (the `app.settings` "Settings" / "설정" button) and repeat steps 2–3 on the settings window (`--window-id`). It is fixed-size, so skip resizing.

## Expected
- The header, the queue (or the empty state) and the status bar stay unclipped at every size; the window does not go below 600×560.
- Settings tabs and rows don't overlap or overflow; the panel scrolls instead of cutting content.
- After restore, the snapshot has the same structure, names, and states as before minimize (refs differ).

## UX checks
- Is the minimum size sensible with a few jobs in the queue?
