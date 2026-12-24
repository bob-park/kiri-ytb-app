# Download Size Progress Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A downloading job row shows `58.5 MB / 130.4 MB` (downloaded / total of the whole job) on its own line under the progress bar.

**Architecture:** yt-dlp prints downloaded and total bytes on each progress line and the whole-job total once before the download. `ProgressTracker` sums them across the video and audio streams. The numbers travel `Progress` → `pipeline::Report` → `model::Job` → the frontend DTO, and `JobRow` renders them with the existing `formatBytes`.

**Tech Stack:** Rust (`crates/kiri-ytb-core`, `src-tauri`), React + TypeScript, `node:test`.

**Spec:** `docs/superpowers/specs/2026-12-24-download-size-progress-design.md`

## Global Constraints

- Branch `feature/download-size-progress`. Commit prefixes per `docs/agents/workflow/commit-messages.md`.
- No dependency changes. No `tauri` in `kiri-ytb-core`. No new colors, tokens or i18n strings.
- `total_bytes_estimate` is never used. A wrong total is never shown: without an exact total, only the downloaded size shows.
- Out of scope: encoding stage, local transcode, CLI output, tray menu.
- Code and comments in English.

## Review Focus

- A progress line from before this change (5 fields, no byte fields): must still parse, with `downloaded`/`total` = `None`. Test in Task 1.
- HLS video + m4a audio: the pre-download total holds only the audio size; the total must be `None` for the whole job, including the audio stream. Test in Task 1.
- Subtitle downloads: their bytes must not count. Test in Task 1.
- A job stopped mid-download and restarted, or a job loaded from an older database row without the new fields: sizes start empty, no crash. `#[serde(default)]` + clearing next to `speed`/`eta`; test in Task 2.
- Byte values printed as floats (`1024.0`): must parse. Test in Task 1.

---

### Task 1: Byte counts in `ytdlp.rs`

**Files:**
- Modify: `crates/kiri-ytb-core/src/ytdlp.rs`

**Interfaces:**
- Produces:
  - `PROGRESS_TEMPLATE` ends with `|%(progress.downloaded_bytes)s|%(progress.total_bytes)s` (fields 6 and 7).
  - `pub const TOTAL_PREFIX: &str = "KIRI_YTB_TOTAL|";`
  - `Progress { fraction: f32, speed: Option<String>, eta: Option<String>, downloaded: Option<u64>, total: Option<u64> }`
  - `download_args` adds, right after the `--progress-template` pair: `--print`, `before_dl:KIRI_YTB_TOTAL|%(filesize,filesize_approx)s`, `--no-quiet`.
  - `ProgressTracker::feed` returns `Progress` whose `downloaded`/`total` are whole-job sums.

- [ ] **Step 1: Write the failing tests** (tests module of `ytdlp.rs`)

```rust
#[test]
fn parses_byte_counts() {
    let p = parse_progress("KIRI_YTB| 45.3%|1000000|00:10|NA|NA|4193280|6302125").unwrap();
    assert_eq!((p.downloaded, p.total), (Some(4193280), Some(6302125)));
    let float = parse_progress("KIRI_YTB| 45.3%|1000000|00:10|NA|NA|1024.0|NA").unwrap();
    assert_eq!((float.downloaded, float.total), (Some(1024), None));
    let old = parse_progress("KIRI_YTB| 45.3%|1000000|00:10|NA|NA").unwrap();
    assert_eq!((old.downloaded, old.total), (None, None));
}

#[test]
fn tracker_sums_bytes_across_streams() {
    let mut t = ProgressTracker::new(2);
    assert!(t.feed("KIRI_YTB_TOTAL|10804411").is_none());
    t.feed("[download] Destination: /tmp/v.f160.mp4");
    let a = t.feed("KIRI_YTB| 50.0%|1|00:01|NA|NA|2251143|4502286").unwrap();
    assert_eq!((a.downloaded, a.total), (Some(2251143), Some(10804411)));
    t.feed("KIRI_YTB|100.0%|1|00:00|NA|NA|4502286|4502286");
    t.feed("[download] Destination: /tmp/v.f251.webm");
    let b = t.feed("KIRI_YTB| 66.5%|1|00:01|NA|NA|4193280|6302125").unwrap();
    assert_eq!((b.downloaded, b.total), (Some(4502286 + 4193280), Some(10804411)));
}

#[test]
fn tracker_total_without_the_pre_download_line_is_the_sum_seen() {
    let mut t = ProgressTracker::new(1);
    t.feed("[download] Destination: /tmp/a.webm");
    let p = t.feed("KIRI_YTB| 10.0%|1|00:01|NA|NA|100|1000").unwrap();
    assert_eq!((p.downloaded, p.total), (Some(100), Some(1000)));
}

#[test]
fn tracker_hides_the_total_when_a_stream_has_none() {
    // HLS video + m4a: the pre-download total is the audio size only.
    let mut t = ProgressTracker::new(2);
    t.feed("KIRI_YTB_TOTAL|7070878");
    t.feed("[download] Destination: /tmp/v.f270.mp4");
    let v = t.feed("KIRI_YTB| 10.0%|1|00:30|8|82|13000000|NA").unwrap();
    assert_eq!((v.downloaded, v.total), (Some(13000000), None));
    t.feed("[download] Destination: /tmp/v.f140.m4a");
    let a = t.feed("KIRI_YTB| 50.0%|1|00:01|NA|NA|3535439|7070878").unwrap();
    assert_eq!((a.downloaded, a.total), (Some(13000000 + 3535439), None));
}

#[test]
fn tracker_bytes_skip_subtitles_and_never_go_backwards() {
    let mut t = ProgressTracker::new(1);
    t.feed("[download] Destination: /tmp/v.ko.vtt");
    assert!(t.feed("KIRI_YTB|100.0%|1|00:00|NA|NA|5000|5000").is_none());
    t.feed("[download] Destination: /tmp/v.mp4");
    t.feed("KIRI_YTB| 50.0%|1|00:01|NA|NA|500|1000");
    let back = t.feed("KIRI_YTB| 40.0%|1|00:01|NA|NA|400|1000").unwrap();
    assert_eq!((back.downloaded, back.total), (Some(500), Some(1000)));
}
```

Also extend `download_args_video_with_subs` with:

```rust
assert!(
    s.contains("--print before_dl:KIRI_YTB_TOTAL|%(filesize,filesize_approx)s --no-quiet"),
    "{s}"
);
```

- [ ] **Step 2: Run and see them fail**

Run: `cargo test -p kiri-ytb-core ytdlp`
Expected: compile error (`downloaded`, `total` are not fields of `Progress`).

- [ ] **Step 3: Implement**

- `parse_progress`: read fields 6 and 7 as `f64` → `u64`; anything unparsable is `None`.
- `ProgressTracker`: keep the pre-download total, the bytes of finished media streams, the current stream's bytes and total, the sum of finished streams' totals, an `exact` flag (false once a media progress line has no total) and the shown byte count. On a media `Destination` line, fold the current stream into the finished sums. Whole-job total = `max(pre-download total, finished totals + current total)` while `exact`, else `None`. Shown bytes use `max`, like `shown`.
- `--no-quiet` is needed because `--print` turns on quiet mode and the tracker reads `[download] Destination:` lines; say so in a one-line comment.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p kiri-ytb-core`
Expected: the `ytdlp` tests pass. Other modules may not compile yet only if they build `Progress` literals (none do today).

- [ ] **Step 5: Commit**

```bash
git add crates/kiri-ytb-core/src/ytdlp.rs
git commit -m "feat: read downloaded and total bytes from yt-dlp"
```

### Task 2: Carry the bytes to the job

**Files:**
- Modify: `crates/kiri-ytb-core/src/pipeline.rs` (`Report`, every `Report { .. }` literal)
- Modify: `crates/kiri-ytb-core/src/model.rs` (`Job`)
- Modify: `crates/kiri-ytb-core/src/engine.rs` (lines near 375, 427, 446, 584, 616: wherever `speed`/`eta` are set or cleared)
- Modify: `crates/kiri-ytb-core/src/queue.rs` (near 72, 107), `crates/kiri-ytb-core/src/testutil.rs`, `crates/kiri-ytb-cli/src/main.rs` (test literal), `src-tauri/src/app/tray.rs`, `src-tauri/src/app/updater.rs` (job literals)

**Interfaces:**
- Consumes: `Progress.downloaded`, `Progress.total` from Task 1.
- Produces: `Report.downloaded_bytes: Option<u64>`, `Report.total_bytes: Option<u64>`; `Job.downloaded_bytes: Option<u64>`, `Job.total_bytes: Option<u64>`, both `#[serde(default)]`, serialized as `downloaded_bytes` / `total_bytes`.

- [ ] **Step 1: Write the failing tests**

In `engine.rs`, extend the test around line 1129 that sets `j.speed`/`j.eta` before a stop and asserts they are cleared: also set `j.downloaded_bytes = Some(1)` and `j.total_bytes = Some(2)` and assert both are `None` afterwards. In `model.rs` tests (or next to an existing `Job` serde test), assert that a job JSON without the two keys deserializes with both `None`.

- [ ] **Step 2: Run and see them fail**

Run: `cargo test --workspace`
Expected: compile error (unknown fields).

- [ ] **Step 3: Implement**

Add the fields; in `pipeline::download` pass `p.downloaded`/`p.total`; every other `Report` literal uses `None`. In the engine, copy them from the report next to `job.speed = r.speed` and clear them at every place `speed`/`eta` are cleared (same for `queue.rs`). Add `None` to the remaining `Job` literals.

- [ ] **Step 4: Run the tests**

Run: `cargo test --workspace && cargo fmt --all --check`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates src-tauri
git commit -m "feat: carry downloaded and total bytes on the job"
```

### Task 3: Show the size line in the job row

**Files:**
- Modify: `src/domain/queue/apis/queue.dto.ts` (`Job`: `downloaded_bytes: number | null; total_bytes: number | null;`)
- Modify: `src/utils/format.ts`, `src/utils/format.test.ts`, `src/utils/queue.test.ts` (job fixture)
- Modify: `src/domain/queue/components/JobRow.tsx`

**Interfaces:**
- Consumes: `Job.downloaded_bytes`, `Job.total_bytes` (JSON keys from Task 2).
- Produces: `jobSize(job: Job): string` and `jobRate(job: Job): string` in `src/utils/format.ts`.

- [ ] **Step 1: Write the failing tests** (`src/utils/format.test.ts`; add the two fields to its `job()` fixture as `null`)

```ts
void test('describes a downloading job without progress numbers', () => {
  assert.equal(jobDetail(job({ kind: 'downloading' }), t), '1080p60 · preset.mp4-h264 · Subs ko');
});

void test('formats the downloaded and total size', () => {
  const d = job({ kind: 'downloading' });
  assert.equal(jobSize({ ...d, downloaded_bytes: 61341696, total_bytes: 136734310 }), '58.5 MB / 130.4 MB');
  assert.equal(jobSize({ ...d, downloaded_bytes: 61341696, total_bytes: null }), '58.5 MB');
  assert.equal(jobSize({ ...d, downloaded_bytes: 0, total_bytes: 136734310 }), '0 B / 130.4 MB');
  assert.equal(jobSize(d), '');
});

void test('formats speed and eta', () => {
  assert.equal(jobRate(job({ kind: 'downloading' })), '2.1 MB/s · 00:12');
  assert.equal(jobRate({ ...job({ kind: 'downloading' }), speed: null, eta: null }), '');
});
```

Replace the old `describes a downloading job` test with the first one.

- [ ] **Step 2: Run and see them fail**

Run: `mise exec -- yarn test`
Expected: FAIL (`jobSize` is not exported).

- [ ] **Step 3: Implement**

- `jobDetail`: drop the `downloading` branch.
- `jobSize`: `''` when `downloaded_bytes` is `null`; else `formatBytes(downloaded) || '0 B'`, plus ` / formatBytes(total)` when `total_bytes` is set (same pattern as `src/utils/tools.ts:87`).
- `jobRate`: `[job.speed, job.eta].filter(Boolean).join(' · ')`.
- `JobRow`: when `kind === 'downloading'`, render under the progress bar

```tsx
<div className="text-muted mt-1 flex min-h-[15px] justify-between gap-2 text-[10.5px] tabular-nums">
  <span className="truncate">{jobSize(job)}</span>
  <span className="shrink-0">{jobRate(job)}</span>
</div>
```

(`min-h` keeps the row height steady before the first numbers arrive.)

- [ ] **Step 4: Run the five checks**

Run: `cargo test --workspace && cargo fmt --all --check && mise exec -- yarn test && mise exec -- yarn typecheck && mise exec -- yarn lint`
Expected: all pass.

- [ ] **Step 5: Look at the running app**

Run: `mise exec -- yarn dotenv -e .env.development.local -- yarn tauri dev`, add `https://www.youtube.com/watch?v=NM4_okFSHAY` at best quality.
Expected: under the bar, left `N MB / 130.x MB` counting up through video and audio, right speed · eta; second line is `1080p · 원본` only. Check Light and Dark, 한국어 and English.

- [ ] **Step 6: Commit**

```bash
git add src
git commit -m "feat: show downloaded and total size on a downloading job"
```
