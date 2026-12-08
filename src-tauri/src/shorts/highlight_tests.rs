//! Test cho `shorts/highlight.rs` — fixture tổng hợp 20 phút, 3 đỉnh hành động.

use super::*;
use crate::lab::analysis_types::{LabAnalysis, LabJunkSegment, LabSource};
use crate::lab::cutscene::{SceneFeatures, SceneSegment};
use crate::lab::transcript::TranscriptLine;

const DURATION: f64 = 1200.0;
/// Ba đỉnh hành động; đỉnh giữa mạnh nhất.
const PEAKS: [(f64, f64); 3] = [(120.0, 160.0), (520.0, 560.0), (920.0, 960.0)];

fn features(silence: f64) -> SceneFeatures {
    SceneFeatures {
        letterbox_cover: 0.0,
        letterbox_strength: 0.0,
        hardsub_cover: 0.0,
        dialogue_density: 0.0,
        silence_cover: silence,
    }
}

fn scene(start: f64, end: f64, score: f64, silence: f64) -> SceneSegment {
    SceneSegment {
        source_idx: 0,
        start,
        end,
        score,
        features: features(silence),
    }
}

fn line(source_idx: usize, start: f64, end: f64) -> TranscriptLine {
    TranscriptLine {
        source_idx,
        start,
        end,
        text: "thoại".to_string(),
    }
}

fn clock(secs: f64) -> String {
    let total = secs.max(0.0) as u32;
    format!("{:02}:{:02}:{:02}", total / 3600, (total % 3600) / 60, total % 60)
}

fn junk(start: f64, end: f64) -> LabJunkSegment {
    LabJunkSegment {
        id: 1,
        kind: "Rác".to_string(),
        source_name: "fixture.mp4".to_string(),
        time_range: format!("{} - {}", clock(start), clock(end)),
        reason: "test".to_string(),
        restored: false,
    }
}

fn in_peak(t: f64) -> bool {
    PEAKS.iter().any(|(start, end)| t >= *start && t < *end)
}

fn fixture() -> (LabAnalysis, Vec<AudioEnergy>) {
    let mut scenes: Vec<SceneSegment> = Vec::new();
    let mut t = 0.0;
    while t < DURATION - 1e-6 {
        let peak = in_peak(t);
        let end = (t + if peak { 2.0 } else { 10.0 }).min(DURATION);
        scenes.push(scene(
            t,
            end,
            if peak { 0.90 } else { 0.15 },
            if peak { 0.03 } else { 0.45 },
        ));
        t = end;
    }

    let mut transcript: Vec<TranscriptLine> = Vec::new();
    for (start, end) in PEAKS {
        let mut cursor = start;
        while cursor + 1.5 <= end {
            transcript.push(line(0, cursor, cursor + 1.4));
            cursor += 2.0;
        }
    }
    let mut cursor = 0.0;
    while cursor + 1.0 < DURATION {
        if !in_peak(cursor) {
            transcript.push(line(0, cursor, cursor + 1.0));
        }
        cursor += 20.0;
    }
    transcript.sort_by(|a, b| a.start.total_cmp(&b.start));

    let mut values = vec![0.12; DURATION as usize];
    for (start, end) in PEAKS {
        for value in values.iter_mut().take(end as usize).skip(start as usize) {
            *value = 0.95;
        }
    }
    for value in values.iter_mut().take(560).skip(520) {
        *value = 0.99;
    }

    let analysis = LabAnalysis {
        sources: vec![LabSource {
            id: "s0".to_string(),
            path: "C:/fixture.mp4".to_string(),
            name: "fixture.mp4".to_string(),
            duration_sec: DURATION,
            ..LabSource::default()
        }],
        scenes,
        transcript,
        junk: vec![junk(0.0, 30.0), junk(1150.0, 1200.0)],
        ..LabAnalysis::default()
    };
    let audio = AudioEnergy {
        source_idx: 0,
        start_sec: 0.0,
        step_sec: 1.0,
        values,
    };
    (analysis, vec![audio])
}

fn assert_no_overlap(windows: &[HighlightWindow]) {
    for (i, a) in windows.iter().enumerate() {
        for b in windows.iter().skip(i + 1) {
            if a.clip.source_idx == b.clip.source_idx {
                assert!(
                    a.clip.end <= b.clip.start + 1e-6 || b.clip.end <= a.clip.start + 1e-6,
                    "hai cửa sổ chồng lấn: {:.1}-{:.1} và {:.1}-{:.1}",
                    a.clip.start, a.clip.end, b.clip.start, b.clip.end
                );
            }
        }
    }
}

fn assert_no_junk(window: &HighlightWindow) {
    for (start, end) in [(0.0, 30.0), (1150.0, 1200.0)] {
        assert!(
            !(window.clip.start < end - 1e-6 && start < window.clip.end - 1e-6),
            "cửa sổ chạm rác {start}-{end}: {:.1}-{:.1}",
            window.clip.start, window.clip.end
        );
    }
}

#[test]
fn shorts_highlight_top_3_dung_dinh_va_khong_trung() {
    let (analysis, audio) = fixture();
    let result = select_highlights(&analysis, &audio);

    assert_eq!(result.windows.len(), TOP_N);
    assert_no_overlap(&result.windows);
    for window in &result.windows {
        assert_no_junk(window);
        let len = window.clip.end - window.clip.start;
        assert!(
            (MIN_WINDOW_SEC - 1e-6..=MAX_WINDOW_SEC + 1e-6).contains(&len),
            "độ dài ngoài 15–45 giây: {len:.2}"
        );
        assert!(!window.clip.reasons.is_empty());
        assert!((0.0..=1.0).contains(&window.clip.score));
    }

    let starts: Vec<f64> = result
        .windows
        .iter()
        .map(|window| (window.clip.start * 10.0).round() / 10.0)
        .collect();
    for peak_start in [120.0, 520.0, 920.0] {
        assert!(
            starts.iter().any(|start| (*start - peak_start).abs() < 0.1),
            "thiếu cửa sổ ở đỉnh {peak_start}: {starts:?}"
        );
    }
}

#[test]
fn shorts_highlight_dinh_manh_nhat_dung_dau() {
    let (analysis, audio) = fixture();
    let result = select_highlights(&analysis, &audio);
    let top = result.windows.first().expect("phải có cửa sổ");
    assert!(
        (top.clip.start - 520.0).abs() < 0.1,
        "đỉnh mạnh nhất phải đứng đầu, nhận {:.1}–{:.1}",
        top.clip.start,
        top.clip.end
    );
    assert!(top.audio_energy > 0.9, "năng lượng đỉnh quá thấp");
    assert!(top.clip.reasons.iter().any(|r| r.contains("âm thanh")));
}

#[test]
fn shorts_highlight_quet_khong_qua_1_phan_10() {
    let (analysis, audio) = fixture();
    let result = select_highlights(&analysis, &audio);
    let budget = DURATION * SCAN_FRACTION;
    assert!(
        result.scanned_secs <= budget + 1e-6,
        "quét {:.1}s vượt 10% ({budget:.1}s)",
        result.scanned_secs
    );
}

#[test]
fn shorts_highlight_khong_audio_van_chay_va_co_ghi_chu() {
    let (analysis, _) = fixture();
    let result = select_highlights(&analysis, &[]);
    assert_eq!(result.windows.len(), TOP_N);
    assert!(result.notes.iter().any(|n| n.contains("phong bì")));
    assert_no_overlap(&result.windows);
}

#[test]
fn shorts_highlight_nguon_ngan_bao_vuot_10_phan_tram() {
    let analysis = LabAnalysis {
        sources: vec![LabSource {
            id: "s0".to_string(),
            name: "ngan.mp4".to_string(),
            duration_sec: 300.0,
            ..LabSource::default()
        }],
        scenes: (0..30)
            .map(|i| scene(i as f64 * 10.0, (i + 1) as f64 * 10.0, 0.2, 0.4))
            .collect(),
        ..LabAnalysis::default()
    };
    let result = select_highlights(&analysis, &[]);
    assert_eq!(result.windows.len(), TOP_N);
    assert!(result.scanned_secs > 300.0 * SCAN_FRACTION);
    assert!(result.notes.iter().any(|n| n.contains("Video ngắn")));
}
