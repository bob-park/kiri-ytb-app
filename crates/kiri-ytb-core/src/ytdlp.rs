//! yt-dlp arguments and output parsers. `runner` runs the process.
use crate::model::{JobOptions, Tools};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

pub const PROGRESS_TEMPLATE: &str = "download:KIRI_YTB|%(progress._percent_str)s|%(progress.speed)s|%(progress._eta_str)s|%(progress.fragment_index)s|%(progress.fragment_count)s|%(progress.downloaded_bytes)s|%(progress.total_bytes)s";

/// Printed once before the download: the size of the whole job (video + audio).
pub const TOTAL_PREFIX: &str = "KIRI_YTB_TOTAL|";

const HOSTS: [&str; 5] = [
    "youtube.com",
    "www.youtube.com",
    "m.youtube.com",
    "music.youtube.com",
    "youtu.be",
];

/// An http(s) URL with a YouTube host and a path.
pub fn is_youtube_url(s: &str) -> bool {
    let s = s.trim();
    let Some(rest) = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("http://"))
    else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let has_path = rest.len() > authority.len() + 1;
    HOSTS.contains(&host.as_str()) && has_path
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Quality {
    pub format_id: String,
    pub height: u32,
    pub fps: Option<u32>,
    pub vcodec: String,
    /// Estimated size (video + bestaudio)
    pub filesize: Option<u64>,
    pub label: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct VideoInfo {
    pub id: String,
    pub title: String,
    pub channel: Option<String>,
    pub duration_secs: Option<f64>,
    pub thumbnail: Option<String>,
    /// Highest quality first
    pub qualities: Vec<Quality>,
    pub subtitles: Vec<String>,
    pub auto_subtitles: Vec<String>,
}

fn text(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").to_string()
}
fn num(v: &Value, k: &str) -> f64 {
    v[k].as_f64().unwrap_or(0.0)
}
fn size(f: &Value) -> Option<u64> {
    f["filesize"].as_u64().or(f["filesize_approx"].as_u64())
}
fn has_audio(f: &Value) -> bool {
    f["acodec"].as_str().is_some_and(|a| a != "none")
}
fn is_video(f: &Value) -> bool {
    f["vcodec"].as_str().is_some_and(|v| v != "none")
        && f["height"].as_u64().is_some()
        && f["ext"].as_str() != Some("mhtml")
}
fn is_hls(f: &Value) -> bool {
    f["protocol"]
        .as_str()
        .is_some_and(|p| p.starts_with("m3u8"))
}
fn is_audio(f: &Value) -> bool {
    f["vcodec"].as_str() == Some("none") && has_audio(f)
}
fn label(height: u32, fps: Option<u32>) -> String {
    match fps {
        Some(f) if f > 30 => format!("{height}p{f}"),
        _ => format!("{height}p"),
    }
}
fn short_codec(vcodec: &str) -> String {
    match vcodec.split('.').next().unwrap_or("") {
        "avc1" | "h264" => "AVC".into(),
        "vp09" | "vp9" => "VP9".into(),
        "av01" => "AV1".into(),
        "hev1" | "hvc1" => "HEVC".into(),
        other => other.to_uppercase(),
    }
}
fn langs(v: &Value, auto: bool) -> Vec<String> {
    let mut out: Vec<String> = v
        .as_object()
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default();
    out.retain(|k| k != "live_chat" && !(auto && k.ends_with("-orig")));
    out.sort();
    out
}

pub fn parse_probe(json: &str) -> Result<VideoInfo, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| format!("invalid yt-dlp output: {e}"))?;
    let formats = v["formats"].as_array().cloned().unwrap_or_default();
    let audio_size = formats
        .iter()
        .filter(|f| is_audio(f))
        .max_by(|a, b| num(a, "abr").total_cmp(&num(b, "abr")))
        .and_then(size);

    // One format per (height, fps): non-HLS first, then the highest tbr. HLS tbr is the
    // declared peak, and its mpegts output fails to merge into mkv.
    let mut best: Vec<(Quality, (bool, f64))> = Vec::new();
    for f in formats.iter().filter(|f| is_video(f)) {
        let height = f["height"].as_u64().unwrap_or(0) as u32;
        let fps = f["fps"].as_f64().map(|x| x.round() as u32);
        let rank = (!is_hls(f), num(f, "tbr"));
        let extra = if has_audio(f) {
            0
        } else {
            audio_size.unwrap_or(0)
        };
        let q = Quality {
            format_id: text(f, "format_id"),
            height,
            fps,
            vcodec: short_codec(f["vcodec"].as_str().unwrap_or("")),
            filesize: size(f).map(|s| s + extra),
            label: label(height, fps),
        };
        match best
            .iter_mut()
            .find(|(b, _)| b.height == height && b.fps == fps)
        {
            Some(slot) if rank > slot.1 => *slot = (q, rank),
            Some(_) => {}
            None => best.push((q, rank)),
        }
    }
    let mut qualities: Vec<Quality> = best.into_iter().map(|(q, _)| q).collect();
    qualities.sort_by(|a, b| b.height.cmp(&a.height).then(b.fps.cmp(&a.fps)));

    Ok(VideoInfo {
        id: text(&v, "id"),
        title: text(&v, "title"),
        channel: v["channel"]
            .as_str()
            .or(v["uploader"].as_str())
            .map(String::from),
        duration_secs: v["duration"].as_f64(),
        thumbnail: v["thumbnail"].as_str().map(String::from),
        qualities,
        subtitles: langs(&v["subtitles"], false),
        auto_subtitles: langs(&v["automatic_captions"], true),
    })
}

/// "best" | "audio" | "<N>p". Without that exact height: the best one below it, else the lowest.
/// Ok(None) means audio only.
pub fn resolve_quality(qualities: &[Quality], want: &str) -> Result<Option<Quality>, String> {
    match want {
        "audio" => Ok(None),
        "best" => Ok(qualities.first().cloned()),
        w => {
            let h: u32 = w
                .strip_suffix('p')
                .and_then(|n| n.parse().ok())
                .ok_or_else(|| w.to_string())?;
            Ok(qualities
                .iter()
                .find(|q| q.height <= h)
                .or(qualities.last())
                .cloned())
        }
    }
}

/// Per requested language: manual subtitles if present, else auto-generated ones, else dropped.
pub fn pick_subtitles(info: &VideoInfo, langs: &[String]) -> (Vec<String>, bool) {
    let mut out = Vec::new();
    let mut auto = false;
    for l in langs {
        if info.subtitles.contains(l) {
            out.push(l.clone());
        } else if info.auto_subtitles.contains(l) {
            out.push(l.clone());
            auto = true;
        }
    }
    (out, auto)
}

fn deno_flag(tools: &Tools) -> String {
    format!("deno:{}", tools.deno.display())
}

pub fn probe_args(url: &str, tools: &Tools) -> Vec<String> {
    vec![
        "-J".into(),
        "--no-playlist".into(),
        "--js-runtimes".into(),
        deno_flag(tools),
        "--".into(),
        url.into(),
    ]
}

pub fn download_args(url: &str, o: &JobOptions, tools: &Tools, out_dir: &Path) -> Vec<String> {
    let format = match &o.format_id {
        // H.264 over HLS is MPEG-TS with packets that have no timestamp: ffmpeg refuses to
        // merge it into mkv (opus audio), but mp4 (m4a audio) works.
        Some(id) if !o.preset.is_audio_only() => {
            format!("{id}[protocol^=m3u8][vcodec^=avc1]+bestaudio[ext=m4a]/{id}+bestaudio/{id}")
        }
        _ => "bestaudio".into(),
    };
    // ffmpeg and ffprobe share a directory, so pass the directory.
    let ffmpeg_dir = tools
        .ffmpeg
        .parent()
        .unwrap_or(Path::new("/"))
        .display()
        .to_string();
    let mut a: Vec<String> = vec![
        "-f".into(),
        format,
        "--no-playlist".into(),
        "--newline".into(),
        "--color".into(),
        "never".into(),
        "--progress-template".into(),
        PROGRESS_TEMPLATE.into(),
        "--print".into(),
        format!("before_dl:{TOTAL_PREFIX}%(filesize,filesize_approx)s"),
        // --print turns on quiet mode; the tracker needs the "[download] Destination:" lines.
        "--no-quiet".into(),
        "--ffmpeg-location".into(),
        ffmpeg_dir,
        "--js-runtimes".into(),
        deno_flag(tools),
    ];
    if !o.subtitles.is_empty() {
        a.push("--write-subs".into());
        if o.auto_subtitles {
            a.push("--write-auto-subs".into());
        }
        a.extend([
            "--sub-langs".into(),
            o.subtitles.join(","),
            "--convert-subs".into(),
            "srt".into(),
        ]);
    }
    a.extend([
        "-o".into(),
        out_dir.join("%(title)s.%(ext)s").display().to_string(),
        "--".into(),
        url.into(),
    ]);
    a
}

#[derive(Clone, Debug, PartialEq)]
pub struct Progress {
    pub fraction: f32,
    pub speed: Option<String>,
    pub eta: Option<String>,
    /// Bytes downloaded so far. From `parse_progress`: of the current stream. From the tracker: of the job.
    pub downloaded: Option<u64>,
    /// Exact size in bytes, same scope as `downloaded`. None when yt-dlp only has an estimate (HLS).
    pub total: Option<u64>,
}

/// yt-dlp prints byte counts as integers or floats, and "NA" when unknown.
fn bytes(s: Option<&str>) -> Option<u64> {
    s?.trim().parse::<f64>().ok().map(|b| b as u64)
}

/// Parses only lines printed by PROGRESS_TEMPLATE.
/// For fragmented downloads (HLS) yt-dlp computes the percent from an estimated total, so it
/// jumps around; with fragment counts, fragments done / total is used instead.
pub fn parse_progress(line: &str) -> Option<Progress> {
    let rest = line.trim().strip_prefix("KIRI_YTB|")?;
    let mut parts = rest.split('|');
    let pct: f32 = parts
        .next()?
        .trim()
        .trim_end_matches('%')
        .trim()
        .parse()
        .ok()?;
    let clean = |s: Option<&str>| {
        s.map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with("Unknown") && *s != "N/A" && *s != "NA")
            .map(String::from)
    };
    // Speed arrives as raw bytes/s and is shown as MB/s in units of 1024², like the sizes.
    let speed = parts
        .next()
        .and_then(|v| v.trim().parse::<f64>().ok())
        .map(|bps| format!("{:.1} MB/s", bps / 1_048_576.0));
    let eta = clean(parts.next());
    let num = |s: Option<&str>| s.and_then(|s| s.trim().parse::<u32>().ok());
    let fraction = match (num(parts.next()), num(parts.next())) {
        (Some(index), Some(count)) if count > 0 => index as f32 / count as f32,
        _ => pct / 100.0,
    };
    Some(Progress {
        fraction: fraction.clamp(0.0, 1.0),
        speed,
        eta,
        downloaded: bytes(parts.next()),
        total: bytes(parts.next()),
    })
}

/// 2 when video and audio are downloaded separately, else 1.
pub fn expected_streams(o: &JobOptions) -> usize {
    if o.format_id.is_some() && !o.preset.is_audio_only() {
        2
    } else {
        1
    }
}

const SUBTITLE_EXT: [&str; 9] = [
    "vtt", "srt", "ttml", "srv1", "srv2", "srv3", "json3", "ass", "lrc",
];

/// Turns the whole yt-dlp output into download progress that never goes backwards.
/// Subtitle progress is ignored; video + audio are chained as 0–95% / 95–100%.
/// Byte counts are summed over the media streams, so they describe the whole job.
pub struct ProgressTracker {
    streams: usize,
    media: usize,
    skipping: bool,
    shown: f32,
    /// Whole-job size printed before the download (TOTAL_PREFIX).
    expected: Option<u64>,
    /// Bytes and exact totals of the streams already finished.
    done: (u64, u64),
    /// Bytes and exact total of the stream being downloaded.
    current: (u64, Option<u64>),
    /// False once a stream had no exact total; the job total is then unknown.
    exact: bool,
    shown_bytes: u64,
    /// The media file being downloaded; yt-dlp prints its Destination again after a retry.
    last_media: String,
}

impl ProgressTracker {
    const VIDEO_SHARE: f32 = 0.95;

    pub fn new(streams: usize) -> Self {
        Self {
            streams: streams.max(1),
            media: 0,
            skipping: false,
            shown: 0.0,
            expected: None,
            done: (0, 0),
            current: (0, None),
            exact: true,
            shown_bytes: 0,
            last_media: String::new(),
        }
    }

    pub fn feed(&mut self, line: &str) -> Option<Progress> {
        if let Some(total) = line.trim().strip_prefix(TOTAL_PREFIX) {
            self.expected = bytes(Some(total));
            return None;
        }
        if let Some(path) = line.trim().strip_prefix("[download] Destination: ") {
            let ext = Path::new(path)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("");
            self.skipping = SUBTITLE_EXT.contains(&ext);
            if !self.skipping && path != self.last_media {
                self.last_media = path.to_string();
                self.media += 1;
                self.done.0 += self.current.0;
                self.done.1 += self.current.1.unwrap_or(0);
                self.current = (0, None);
            }
            return None;
        }
        let p = parse_progress(line)?;
        if self.skipping {
            return None;
        }
        let (lo, hi) = match (self.streams, self.media) {
            (1, _) => (0.0, 1.0),
            (_, 0 | 1) => (0.0, Self::VIDEO_SHARE),
            _ => (Self::VIDEO_SHARE, 1.0),
        };
        self.shown = self.shown.max(lo + (hi - lo) * p.fraction);
        match p.total {
            Some(t) => self.current.1 = Some(t),
            None => self.exact = false,
        }
        // A stream already on disk (restart) reports one finished line with no byte count.
        let finished = if p.fraction >= 1.0 { p.total } else { None };
        let downloaded = p.downloaded.or(finished).map(|d| {
            self.current.0 = self.current.0.max(d);
            self.shown_bytes = self.shown_bytes.max(self.done.0 + self.current.0);
            self.shown_bytes
        });
        // The pre-download size counts only streams with a known size, so it is trusted
        // only while every stream seen so far had an exact total.
        let total = self
            .exact
            .then(|| (self.done.1 + self.current.1.unwrap_or(0)).max(self.expected.unwrap_or(0)));
        Some(Progress {
            fraction: self.shown,
            downloaded,
            total,
            ..p
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Preset;
    use std::path::PathBuf;

    const FIXTURE: &str = include_str!("../tests/fixtures/probe.json");

    fn tools() -> Tools {
        Tools {
            ytdlp: "/bin/yt-dlp".into(),
            deno: "/bin/deno".into(),
            ffmpeg: "/app/MacOS/ffmpeg".into(),
            ffprobe: "/app/MacOS/ffprobe".into(),
        }
    }

    #[test]
    fn accepts_youtube_urls() {
        for u in [
            "https://www.youtube.com/watch?v=abc123",
            "https://youtube.com/watch?v=abc123",
            "http://m.youtube.com/watch?v=abc123",
            "https://music.youtube.com/watch?v=abc123",
            "https://youtu.be/abc123",
            "https://www.youtube.com/shorts/abc123",
            "  https://youtu.be/abc123?t=10  ",
        ] {
            assert!(is_youtube_url(u), "{u}");
        }
    }

    #[test]
    fn rejects_other_input() {
        for u in [
            "",
            "hello",
            "youtube.com/watch?v=abc",
            "https://vimeo.com/1",
            "https://youtube.com.evil.com/watch?v=x",
            "https://notyoutube.com/watch?v=x",
            "https://youtube.com/",
            "ftp://youtube.com/watch?v=x",
        ] {
            assert!(!is_youtube_url(u), "{u}");
        }
    }

    #[test]
    fn parses_probe_metadata() {
        let info = parse_probe(FIXTURE).unwrap();
        assert_eq!(info.id, "abc123");
        assert_eq!(info.title, "Rust in 100 Seconds");
        assert_eq!(info.channel.as_deref(), Some("Fireship"));
        assert_eq!(info.duration_secs, Some(144.0));
        assert_eq!(info.subtitles, vec!["en", "ko"]);
        assert_eq!(info.auto_subtitles, vec!["en", "ja", "ko"]);
    }

    #[test]
    fn parses_qualities_best_per_resolution() {
        let q = parse_probe(FIXTURE).unwrap().qualities;
        let ids: Vec<_> = q.iter().map(|q| q.format_id.as_str()).collect();
        assert_eq!(ids, vec!["299", "136", "18"]); // higher tbr wins; storyboards and audio excluded
        assert_eq!(q[0].label, "1080p60");
        assert_eq!(q[1].label, "720p");
        assert_eq!(q[0].vcodec, "AVC");
        assert_eq!(q[0].filesize, Some(85_000_000 + 3_000_000)); // video + bestaudio
        assert_eq!(q[2].filesize, Some(20_000_000)); // formats with audio are not summed
    }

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

    #[test]
    fn rejects_garbage_probe_output() {
        assert!(parse_probe("not json").is_err());
    }

    #[test]
    fn resolves_quality() {
        let q = parse_probe(FIXTURE).unwrap().qualities;
        let id = |w: &str| resolve_quality(&q, w).unwrap().map(|q| q.format_id);
        assert_eq!(id("best").as_deref(), Some("299"));
        assert_eq!(id("1080p").as_deref(), Some("299"));
        assert_eq!(id("720p").as_deref(), Some("136"));
        assert_eq!(id("480p").as_deref(), Some("18"));
        assert_eq!(id("144p").as_deref(), Some("18")); // nothing lower: the lowest one
        assert_eq!(id("audio"), None);
        assert!(resolve_quality(&q, "hd").is_err());
    }

    #[test]
    fn picks_manual_then_auto_subtitles() {
        let info = parse_probe(FIXTURE).unwrap();
        let langs = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            pick_subtitles(&info, &langs(&["ko", "en"])),
            (langs(&["ko", "en"]), false)
        );
        assert_eq!(
            pick_subtitles(&info, &langs(&["ko", "ja", "fr"])),
            (langs(&["ko", "ja"]), true)
        );
        assert_eq!(pick_subtitles(&info, &[]), (vec![], false));
    }

    #[test]
    fn probe_args_use_deno() {
        let a = probe_args("https://youtu.be/x", &tools());
        assert_eq!(
            a,
            vec![
                "-J",
                "--no-playlist",
                "--js-runtimes",
                "deno:/bin/deno",
                "--",
                "https://youtu.be/x"
            ]
        );
    }

    #[test]
    fn download_args_video_with_subs() {
        let o = JobOptions {
            format_id: Some("299".into()),
            preset: Preset::Mp4H264,
            subtitles: vec!["ko".into(), "ja".into()],
            auto_subtitles: true,
            max_height: None,
        };
        let a = download_args(
            "https://youtu.be/x",
            &o,
            &tools(),
            &PathBuf::from("/c/jobs/1"),
        );
        let s = a.join(" ");
        // An H.264 HLS video is paired with m4a so it merges into mp4; anything else is unchanged.
        assert!(
            s.starts_with(
                "-f 299[protocol^=m3u8][vcodec^=avc1]+bestaudio[ext=m4a]/299+bestaudio/299 --no-playlist"
            ),
            "{s}"
        );
        assert!(s.contains("--ffmpeg-location /app/MacOS"), "{s}");
        assert!(s.contains("--js-runtimes deno:/bin/deno"), "{s}");
        assert!(
            s.contains("--write-subs --write-auto-subs --sub-langs ko,ja --convert-subs srt"),
            "{s}"
        );
        assert!(
            s.contains(&format!("--progress-template {PROGRESS_TEMPLATE}")),
            "{s}"
        );
        assert!(
            s.contains("--print before_dl:KIRI_YTB_TOTAL|%(filesize,filesize_approx)s --no-quiet"),
            "{s}"
        );
        assert_eq!(a[a.len() - 3], "/c/jobs/1/%(title)s.%(ext)s");
        assert_eq!(a[a.len() - 2], "--");
        assert_eq!(a.last().unwrap(), "https://youtu.be/x");
    }

    #[test]
    fn download_args_audio_only_without_subs() {
        let o = JobOptions {
            format_id: Some("299".into()),
            preset: Preset::Mp3,
            subtitles: vec![],
            auto_subtitles: false,
            max_height: None,
        };
        let a = download_args("u", &o, &tools(), Path::new("/d"));
        assert_eq!(&a[..2], ["-f", "bestaudio"]);
        assert!(!a.iter().any(|x| x.starts_with("--write")));
    }

    #[test]
    fn parses_progress_lines() {
        let p = parse_progress("KIRI_YTB|  45.3%|2202009.6|00:12").unwrap();
        assert!((p.fraction - 0.453).abs() < 1e-4);
        assert_eq!(p.speed.as_deref(), Some("2.1 MB/s"));
        assert_eq!(
            parse_progress("KIRI_YTB|1.0%|450000|00:12")
                .unwrap()
                .speed
                .as_deref(),
            Some("0.4 MB/s")
        );
        assert_eq!(
            parse_progress("KIRI_YTB|1.0%|NA|00:12").unwrap().speed,
            None
        );
        assert_eq!(p.eta.as_deref(), Some("00:12"));
        let done = parse_progress("KIRI_YTB|100.0%|Unknown B/s|NA").unwrap();
        assert_eq!((done.fraction, done.speed, done.eta), (1.0, None, None));
        assert!(parse_progress("[download] Destination: x.mp4").is_none());
        assert!(parse_progress("KIRI_YTB|  N/A%|x|y").is_none());
    }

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
        let a = t
            .feed("KIRI_YTB| 50.0%|1|00:01|NA|NA|2251143|4502286")
            .unwrap();
        assert_eq!((a.downloaded, a.total), (Some(2251143), Some(10804411)));
        t.feed("KIRI_YTB|100.0%|1|00:00|NA|NA|4502286|4502286");
        t.feed("[download] Destination: /tmp/v.f251.webm");
        let b = t
            .feed("KIRI_YTB| 66.5%|1|00:01|NA|NA|4193280|6302125")
            .unwrap();
        assert_eq!(
            (b.downloaded, b.total),
            (Some(4502286 + 4193280), Some(10804411))
        );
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
        let a = t
            .feed("KIRI_YTB| 50.0%|1|00:01|NA|NA|3535439|7070878")
            .unwrap();
        assert_eq!((a.downloaded, a.total), (Some(13000000 + 3535439), None));
    }

    #[test]
    fn tracker_does_not_count_a_retried_stream_twice() {
        // After a transport error yt-dlp resumes and prints the same Destination again.
        let mut t = ProgressTracker::new(2);
        t.feed("KIRI_YTB_TOTAL|1100");
        t.feed("[download] Destination: /tmp/v.f137.mp4");
        t.feed("KIRI_YTB| 60.0%|1|00:01|NA|NA|600|1000");
        t.feed("[download] Destination: /tmp/v.f137.mp4");
        let p = t.feed("KIRI_YTB| 70.0%|1|00:01|NA|NA|700|1000").unwrap();
        assert_eq!((p.downloaded, p.total), (Some(700), Some(1100)));
        assert!(p.fraction < 0.95, "still the video stream: {}", p.fraction);
    }

    #[test]
    fn tracker_counts_a_stream_that_was_already_downloaded() {
        // Restart after the video finished: one finished line with a total and no byte count.
        let mut t = ProgressTracker::new(2);
        t.feed("KIRI_YTB_TOTAL|10804411");
        let v = t.feed("KIRI_YTB|100.0%|NA|NA|NA|NA|NA|4502286").unwrap();
        assert_eq!((v.downloaded, v.total), (Some(4502286), Some(10804411)));
        t.feed("[download] Destination: /tmp/v.f251.webm");
        let a = t
            .feed("KIRI_YTB| 50.0%|1|00:01|NA|NA|3151062|6302125")
            .unwrap();
        assert_eq!(
            (a.downloaded, a.total),
            (Some(4502286 + 3151062), Some(10804411))
        );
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

    #[test]
    fn fragment_counts_win_over_estimated_percent() {
        // HLS: the percent uses an estimated size and fluctuates. Fragment counts win.
        let p = parse_progress("KIRI_YTB| 21.7%|1000000|00:10|10|41").unwrap();
        assert!((p.fraction - 10.0 / 41.0).abs() < 1e-4);
        let manifest = parse_progress("KIRI_YTB|100.0%|Unknown B/s|NA|0|41").unwrap();
        assert_eq!(manifest.fraction, 0.0);
        let plain = parse_progress("KIRI_YTB| 45.3%|1000000|00:10|NA|NA").unwrap();
        assert!((plain.fraction - 0.453).abs() < 1e-4);
    }

    #[test]
    fn tracker_never_goes_backwards_on_hls() {
        // lines captured from a real 4K HLS download (the percent drops 25.2 → 21.7)
        let mut t = ProgressTracker::new(1);
        let lines = [
            "[download] Destination: /tmp/v.f625.mp4",
            "KIRI_YTB|100.0%|Unknown B/s|NA|0|41",
            "KIRI_YTB| 10.6%|1000000|00:30|1|41",
            "KIRI_YTB|  5.5%|1000000|00:30|1|41",
            "KIRI_YTB| 25.2%|1000000|00:20|9|41",
            "KIRI_YTB| 21.7%|1000000|00:20|10|41",
            "KIRI_YTB| 26.8%|1000000|00:19|10|41",
        ];
        let shown: Vec<f32> = lines
            .iter()
            .filter_map(|l| t.feed(l))
            .map(|p| p.fraction)
            .collect();
        assert_eq!(shown.len(), 6);
        assert_eq!(shown[0], 0.0, "manifest must not show 100%");
        assert!(shown.windows(2).all(|w| w[1] >= w[0]), "{shown:?}");
    }

    #[test]
    fn tracker_clamps_plain_percent_and_ignores_subtitles() {
        let mut t = ProgressTracker::new(1);
        assert!(t.feed("[download] Destination: /tmp/v.ko.vtt").is_none());
        assert!(
            t.feed("KIRI_YTB|100.0%|1000000|00:00").is_none(),
            "subtitle progress ignored"
        );
        t.feed("[download] Destination: /tmp/v.mp4");
        assert_eq!(
            t.feed("KIRI_YTB| 50.0%|1000000|00:01").unwrap().fraction,
            0.5
        );
        let back = t.feed("KIRI_YTB| 40.0%|2000000|00:02").unwrap();
        assert_eq!(back.fraction, 0.5);
        assert_eq!(
            back.speed.as_deref(),
            Some("1.9 MB/s"),
            "speed still updates"
        );
    }

    #[test]
    fn tracker_maps_video_then_audio_streams() {
        let mut t = ProgressTracker::new(2);
        t.feed("[download] Destination: /tmp/v.f625.mp4");
        assert!((t.feed("KIRI_YTB|100.0%|1000000|00:00").unwrap().fraction - 0.95).abs() < 1e-4);
        t.feed("[download] Destination: /tmp/v.f251.webm");
        assert!((t.feed("KIRI_YTB|  0.0%|1000000|00:01").unwrap().fraction - 0.95).abs() < 1e-4);
        assert!((t.feed("KIRI_YTB| 50.0%|1000000|00:01").unwrap().fraction - 0.975).abs() < 1e-4);
        assert!((t.feed("KIRI_YTB|100.0%|1000000|00:00").unwrap().fraction - 1.0).abs() < 1e-4);
    }

    #[test]
    fn expected_streams_follows_options() {
        let video = JobOptions {
            format_id: Some("299".into()),
            preset: Preset::Original,
            subtitles: vec![],
            auto_subtitles: false,
            max_height: None,
        };
        assert_eq!(expected_streams(&video), 2);
        let audio = JobOptions {
            preset: Preset::Mp3,
            ..video.clone()
        };
        assert_eq!(expected_streams(&audio), 1);
        let audio_only = JobOptions {
            format_id: None,
            ..video
        };
        assert_eq!(expected_streams(&audio_only), 1);
    }
}
