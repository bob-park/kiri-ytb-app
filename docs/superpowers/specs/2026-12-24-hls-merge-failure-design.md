# HLS 포맷 선택으로 인한 병합 실패 수정

## 의도

`https://www.youtube.com/watch?v=NM4_okFSHAY` 다운로드가 실패한다. 받기는 끝나지만
영상과 음성을 합치는 단계에서 yt-dlp가 `ERROR: Postprocessing: Conversion failed!`로 끝난다.

## 원인

- 이 영상은 같은 해상도를 일반(DASH, `protocol: https`)과 HLS(`protocol: m3u8_native`) 두 종류로 제공한다.
- `parse_probe`(`crates/kiri-ytb-core/src/ytdlp.rs`)는 (height, fps)마다 `tbr`가 가장 큰 포맷을 고른다.
- HLS의 `tbr`는 선언된 최대 비트레이트라 부풀려져 있다(1080p: HLS `270` 5449 vs DASH `137` 2389,
  실제 받은 파일은 2467kb/s). 그래서 HLS가 선택된다.
- HLS로 받은 파일은 MPEG-TS이고 일부 패킷에 타임스탬프가 없다. opus 음성과 mkv로 합치면
  ffmpeg 9.1이 `Can't write packet with unknown timestamp`로 거부한다.

## 목표 / 비목표

- 목표: DASH 포맷이 있는 화질은 DASH를 고른다. 위 링크가 받아진다.
- 비목표: HLS로만 제공되는 화질의 병합 실패(확인하지 않음). "원본" 프리셋의 컨테이너 변경.

## 접근

1. **(선택) HLS가 아닌 포맷 우선.** 같은 (height, fps)에서 `protocol`이 `m3u8`로 시작하지 않는
   포맷을 먼저 고르고, 그 안에서 `tbr`가 높은 것을 고른다. HLS는 다른 선택지가 없을 때만 쓴다.
   변경은 `parse_probe` 한 곳. HLS에는 파일 크기가 없어서 예상 용량도 표시되게 된다.
2. `-fflags +genpts`를 Merger에 전달: 직접 실행해 봤고 같은 오류로 실패한다.
3. `--merge-output-format mp4`: 이 영상은 성공하지만 "원본" 프리셋 결과가 모든 영상에서
   mkv/webm에서 mp4로 바뀐다.

## 설계

- `parse_probe`의 "더 좋은 포맷" 비교를 `(HLS 아님, tbr)` 순으로 바꾼다.
- `tests/fixtures/probe.json`에 기존 DASH 포맷보다 `tbr`가 큰 m3u8 포맷을 추가하고,
  기존 테스트의 기대값(`299`, `136`, `18`)이 그대로인지로 검증한다. HLS만 있는 화질은 HLS가
  선택되는 것도 한 줄 확인한다.
- 브랜치: `hotfix/hls-merge-failure`.

## 남는 위험

HLS로만 제공되는 화질(일부 4K 등)은 같은 병합 오류가 날 수 있다. 별도 작업으로 둔다.
