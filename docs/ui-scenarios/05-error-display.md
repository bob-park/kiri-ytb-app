# 05-error-display: Errors are understandable

- Priority: P0
- Preconditions: app running, main window focused. Back up the clipboard and restore it after ([ui-testing](../agents/ui-testing.md#tauri-notes)).

## Steps
1. `clipboard-set` a text that is not a YouTube link (e.g. `hello`), then `press cmd+v` in the main window.
2. Snapshot the window.
3. Activate the toast's close button.

## Expected
- Step 2: a toast shows `errors.INVALID_URL` "That's not a YouTube link" / "YouTube 링크가 아닙니다", not a raw code or stack trace. kiri-ytb shows errors as toasts with `role="alert"` (`src/shared/components/Toasts.tsx`).
- No job was added to the queue.
- Step 3: `toast.close` "Close" / "닫기" removes the toast.

## UX checks
- Does the message say what to do next?
