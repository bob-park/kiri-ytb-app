# HLS Merge Failure Fix Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `parse_probe` picks a non-HLS format over an HLS one at the same (height, fps), so `https://www.youtube.com/watch?v=NM4_okFSHAY` downloads and merges.

**Architecture:** One comparison changes in `parse_probe`: the "better format" order becomes `(not HLS, tbr)` instead of `tbr`. A format is HLS when its `protocol` starts with `m3u8`. Nothing else in the engine changes.

**Tech Stack:** Rust (`crates/kiri-ytb-core`), `serde_json`, `cargo test`.

**Spec:** `docs/superpowers/specs/2026-12-24-hls-merge-failure-design.md`

## Global Constraints

- Branch: `hotfix/hls-merge-failure` (already created). Commit prefix `fix:`.
- No dependency changes. No `tauri` in `kiri-ytb-core`.
- Code and comments in English.
- Out of scope: merge failures of HLS-only qualities; the container of the "Original" preset.

## Review Focus

- A format with no `protocol` key (the existing fixture): must count as non-HLS. Covered by the existing `parses_qualities_best_per_resolution`.
- `protocol: "m3u8"` (not only `m3u8_native`): must count as HLS. Covered by the new test (720p row).
- A height offered only over HLS: must still be listed. Covered by the new test (2160p row).
- A real download of the failing link in the running app: no unit test can cover it. Task 1 Step 6 checks it by hand.

---

### Task 1: Prefer non-HLS formats in `parse_probe`

**Files:**
- Modify: `crates/kiri-ytb-core/src/ytdlp.rs` (`parse_probe`, lines 114–141; tests module)

**Interfaces:**
- Produces: no signature change. `parse_probe(json: &str) -> Result<VideoInfo, String>` stays as is.

- [ ] **Step 1: Write the failing test** in the `tests` module of `ytdlp.rs`

```rust
#[test]
fn prefers_non_hls_over_higher_tbr_hls() {
    // HLS tbr is the declared peak bitrate, so it beats DASH on tbr alone;
    // the mpegts it produces fails to merge into mkv.
    let json = r#"{"id":"x","title":"t","formats":[
      {"format_id":"270","ext":"mp4","vcodec":"avc1.640028","acodec":"none","height":1080,"fps":30.0,"tbr":5449.487,"protocol":"m3u8_native"},
      {"format_id":"137","ext":"mp4","vcodec":"avc1.640028","acodec":"none","height":1080,"fps":30,"tbr":2388.765,"protocol":"https","filesize":130427194},
      {"format_id":"136","ext":"mp4","vcodec":"avc1.64001F","acodec":"none","height":720,"fps":30,"tbr":1249.199,"protocol":"https"},
      {"format_id":"232","ext":"mp4","vcodec":"avc1.64001F","acodec":"none","height":720,"fps":30.0,"tbr":2628.447,"protocol":"m3u8"},
      {"format_id":"625","ext":"mp4","vcodec":"vp09.00.50.08","acodec":"none","height":2160,"fps":30.0,"tbr":15000,"protocol":"m3u8_native"}
    ]}"#;
    let q = parse_probe(json).unwrap().qualities;
    let ids: Vec<_> = q.iter().map(|q| q.format_id.as_str()).collect();
    assert_eq!(ids, vec!["625", "137", "136"]); // HLS only where nothing else exists
    assert_eq!(q[1].filesize, Some(130427194));
}
```

- [ ] **Step 2: Run it and see it fail**

Run: `cargo test -p kiri-ytb-core prefers_non_hls`
Expected: FAIL, ids are `["625", "270", "232"]`.

- [ ] **Step 3: Change the comparison in `parse_probe`**

Add a helper next to `is_video`: `fn is_hls(f: &Value) -> bool` (true when `protocol` is a string starting with `m3u8`). In the loop, rank each format by the tuple `(!is_hls(f), tbr)` and replace a slot only when the new rank is greater (compare the bool first, then `tbr` with `total_cmp`). Update the comment above the loop to say non-HLS wins before tbr, and why in one line.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p kiri-ytb-core`
Expected: PASS, including the unchanged `parses_qualities_best_per_resolution`.

- [ ] **Step 5: Run the five checks**

Run: `cargo test --workspace && cargo fmt --all --check && mise exec -- yarn test && mise exec -- yarn typecheck && mise exec -- yarn lint`
Expected: all pass.

- [ ] **Step 6: Check the real link in the running app**

Run: `mise exec -- yarn dotenv -e .env.development.local -- yarn tauri dev`, add `https://www.youtube.com/watch?v=NM4_okFSHAY` at best quality.
Expected: the job finishes and the file plays with sound. The options sheet shows a size for 1080p.

- [ ] **Step 7: Commit**

```bash
git add crates/kiri-ytb-core/src/ytdlp.rs
git commit -m "fix: prefer non-hls formats so the merge does not fail"
```
