# 다운로드 중 받은 용량 / 전체 용량 표시

## 의도

다운로드 중인 작업이 퍼센트만 보여 줘서 실제로 얼마나 받았고 얼마나 남았는지 알 수 없다.
작업 행에 받은 용량과 전체 용량을 MB·GB 단위로 보여 준다.

## 목표 / 비목표

- 목표: 다운로드 단계의 작업 행에 `58.5 MB / 130.4 MB`를 보여 준다. 전체는 영상과 음성을 합친 작업 전체 기준이다.
- 목표: 전체 용량이 정확하지 않으면(HLS 등) 받은 용량만 보여 준다(`58.5 MB`). 틀린 전체 용량은 보여 주지 않는다.
- 비목표: 인코딩 단계, 로컬 파일 변환, CLI(`kiri-ytb status`/`list`) 출력, 트레이 메뉴.
- 비목표: 새 색상·토큰·문구. 숫자와 단위만 추가한다.

## 접근

1. **(선택) yt-dlp 진행 줄에서 바이트를 받아 엔진에서 합산.** 진행 템플릿에 받은 바이트와 전체 바이트를 추가하고,
   다운로드 시작 전에 yt-dlp가 알려 주는 작업 전체 용량(영상+음성 합)을 한 줄로 받는다.
   실제 실행으로 확인: `160+251`에서 시작 전 합계 10,804,411 = 4,502,286 + 6,302,125.
2. probe 때 계산한 `Quality.filesize`를 Job에 저장: 음성 전용·재시작·HLS에서 값이 없거나 달라지고, 저장 경로가 늘어난다.
3. 스트림별 용량만 표시(영상 다 받으면 음성으로 숫자가 다시 시작): 요청한 "전체 용량"과 다르다.

## 설계

### 엔진 (`crates/kiri-ytb-core`)

- `PROGRESS_TEMPLATE` 끝에 `%(progress.downloaded_bytes)s|%(progress.total_bytes)s`를 추가한다.
  `total_bytes_estimate`는 쓰지 않는다(HLS에서 오르내린다).
- `download_args`에 `--print before_dl:KIRI_YTB_TOTAL|%(filesize,filesize_approx)s`와 `--no-quiet`를 추가한다
  (`--print`는 조용한 모드를 켜는데, 진행 추적이 `[download] Destination:` 줄을 쓰기 때문이다).
- `Progress`에 `downloaded: Option<u64>`, `total: Option<u64>`를 추가한다.
- `ProgressTracker`가 합산한다.
  - 받은 용량 = 끝난 스트림의 바이트 합 + 현재 스트림의 받은 바이트. 자막 파일은 지금처럼 제외한다.
  - 전체 용량 = max(시작 전 합계, 지금까지 본 스트림들의 `total_bytes` 합).
    지금까지 본 스트림 중 하나라도 `total_bytes`가 없으면 전체는 `None`이다.
    (HLS 영상 + m4a에서는 시작 전 합계가 음성 용량만 담고 있어 틀리기 때문이다.)
  - 받은 용량은 줄어들지 않는다(기존 퍼센트와 같은 규칙).
- `pipeline::Report`와 `model::Job`에 `downloaded_bytes: Option<u64>`, `total_bytes: Option<u64>`를 추가한다
  (`#[serde(default)]`). `speed`/`eta`를 비우는 모든 곳에서 함께 비운다.

### 화면 (시안 B: 진행 막대 아래 전용 줄)

```
[썸네일] 제목…                                   [45%] ❚❚ ✕
         1080p · 원본
         ━━━━━━━━━━━━━━──────────────────
         58.5 MB / 130.4 MB          2.2 MB/s · 00:32
```

- 다운로드 중일 때만 막대 아래에 한 줄을 추가한다. 왼쪽은 용량, 오른쪽은 속도 · 남은 시간.
- 둘째 줄(`jobDetail`)에서 다운로드 중의 `퍼센트 · 속도 · 남은 시간`을 뺀다. 퍼센트는 오른쪽 칩에 이미 있다.
- 글자는 둘째 줄과 같은 스타일(`text-[10.5px] text-muted tabular-nums`)을 쓴다. 새 토큰 없음.
- 용량 단위는 기존 `formatBytes`(1024 단위, 소수 한 자리, B/KB/MB/GB)를 그대로 쓴다.
- 값이 아직 없으면(시작 직후) 그 자리는 비운다. 줄 자체는 다운로드 중이면 항상 있어 높이가 흔들리지 않는다.
- `src/domain/queue/apis/queue.dto.ts`의 `Job`에 두 필드를 추가한다.

### 테스트

- Rust: `parse_progress`(바이트 있음/`NA`), `ProgressTracker`(두 스트림 합산, 시작 전 합계 사용, HLS에서 전체 `None`,
  자막 제외, 줄어들지 않음), `download_args`(새 인자).
- TS(`node:test`): 용량 문구 함수(전체 있음 / 받은 용량만 / 둘 다 없음), `jobDetail`에서 다운로드 정보가 빠진 것.
- 실행 확인: 개발 앱에서 실제 다운로드. 라이트/다크, 한국어/English.

## 내가 정한 것

- 전체 용량은 작업 전체(영상+음성) 기준.
- 전체를 정확히 모르면 받은 용량만 표시.
- 브랜치 `feature/download-size-progress`, `master`에서 분기.

## 알려진 한계

- `formatBytes`는 1024 단위인데 속도(`MB/s`)는 1,000,000 단위다. 기존 동작이고 이번에 바꾸지 않는다.
