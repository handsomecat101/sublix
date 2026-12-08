//! Test cho `shorts/select.rs` — dữ liệu tổng hợp + fixture JSON kiểu `LabAnalysis`.

use super::*;
use crate::lab::analysis_types::{LabAnalysis, LabJunkSegment, LabSource};
use crate::lab::cutscene::{SceneFeatures, SceneSegment};
use crate::lab::transcript::TranscriptLine;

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

fn line(start: f64, end: f64) -> TranscriptLine {
    TranscriptLine {
        source_idx: 0,
        start,
        end,
        text: "thoại".to_string(),
    }
}

fn analysis(duration: f64) -> LabAnalysis {
    LabAnalysis {
        sources: vec![LabSource {
            id: "s0".to_string(),
            path: "C:/video.mp4".to_string(),
            name: "video.mp4".to_string(),
            duration_sec: duration,
            ..LabSource::default()
        }],
        ..LabAnalysis::default()
    }
}

fn clock(secs: f64) -> String {
    let total = secs.max(0.0) as u32;
    format!("{:02}:{:02}:{:02}", total / 3600, (total % 3600) / 60, total % 60)
}

fn junk(source: &str, start: f64, end: f64) -> LabJunkSegment {
    LabJunkSegment {
        id: 1,
        kind: "Quảng cáo".to_string(),
        source_name: source.to_string(),
        time_range: format!("{} - {}", clock(start), clock(end)),
        reason: "test".to_string(),
        restored: false,
    }
}

fn assert_no_overlap(windows: &[ClipWindow]) {
    for (i, a) in windows.iter().enumerate() {
        for b in windows.iter().skip(i + 1) {
            if a.source_idx == b.source_idx {
                assert!(
                    a.end <= b.start + 1e-6 || b.end <= a.start + 1e-6,
                    "hai cửa sổ chồng lấn: {:.2}-{:.2} và {:.2}-{:.2}",
                    a.start,
                    a.end,
                    b.start,
                    b.end
                );
            }
        }
    }
}

fn assert_valid_shape(windows: &[ClipWindow]) {
    for window in windows {
        let len = window.end - window.start;
        assert!(
            (MIN_WINDOW_SEC - 1e-6..=MAX_WINDOW_SEC + 1e-6).contains(&len),
            "độ dài ngoài 15–45 giây: {len:.2}"
        );
        assert!(!window.reasons.is_empty(), "cửa sổ thiếu lý do chọn");
        assert!(
            (0.0..=1.0).contains(&window.score)
                && (0.0..=1.0).contains(&window.cutscene_score)
                && (0.0..=1.0).contains(&window.dialogue_ratio)
                && (0.0..=1.0).contains(&window.silence_ratio)
        );
    }
}

#[test]
fn shorts_select_ba_den_sau_cua_so_khong_trung() {
    let mut a = analysis(150.0);
    a.scenes = vec![
        scene(0.0, 50.0, 0.8, 0.05),
        scene(50.0, 100.0, 0.2, 0.45),
        scene(100.0, 150.0, 0.7, 0.1),
    ];
    a.transcript = (0..50).map(|i| line(i as f64 * 2.0, i as f64 * 2.0 + 1.8)).collect();

    let result = select_windows(&a);
    assert!(
        (MIN_WINDOWS..=MAX_WINDOWS).contains(&result.windows.len()),
        "cần 3–6 cửa sổ, nhận {}",
        result.windows.len()
    );
    assert!(result.considered >= result.windows.len());
    assert_valid_shape(&result.windows);
    assert_no_overlap(&result.windows);
}

#[test]
fn shorts_select_tranh_vung_rac_va_ghi_chu() {
    let mut a = analysis(90.0);
    a.scenes = vec![scene(0.0, 90.0, 0.6, 0.05)];
    a.transcript = vec![line(0.0, 90.0)];
    a.junk = vec![junk("video.mp4", 0.0, 60.0)];

    let result = select_windows(&a);
    assert_eq!(result.windows.len(), 1);
    let window = &result.windows[0];
    assert!(window.start >= 60.0 - 1e-6, "cửa sổ chạm vùng rác");
    assert!(window.end <= 90.0 + 1e-6);
    assert!(window.reasons.iter().any(|r| r.contains("vùng rác")));
    assert!(result.notes.iter().any(|n| n.contains("Chỉ chọn được")));
    assert_valid_shape(&result.windows);
}

#[test]
fn shorts_select_uu_tien_cutscene_va_thoai() {
    let mut a = analysis(90.0);
    a.scenes = vec![
        scene(0.0, 30.0, 0.15, 0.30),
        scene(30.0, 60.0, 0.95, 0.02),
        scene(60.0, 90.0, 0.10, 0.50),
    ];
    a.transcript = vec![line(30.0, 59.0)];

    let result = select_windows(&a);
    let top = result.windows.first().expect("phải có cửa sổ");
    assert!(
        (top.start - 30.0).abs() < 0.01,
        "cửa sổ tốt nhất phải bám cảnh 30–60, nhận {:.2}–{:.2}",
        top.start,
        top.end
    );
    assert!(top.cutscene_score > 0.8, "điểm cutscene quá thấp");
    assert!(top.dialogue_ratio > 0.3, "mật độ thoại quá thấp");
}

#[test]
fn shorts_select_im_lang_bi_xep_sau() {
    let mut a = analysis(60.0);
    a.scenes = vec![scene(0.0, 30.0, 0.8, 0.90), scene(30.0, 60.0, 0.8, 0.02)];

    let result = select_windows(&a);
    let top = result.windows.first().expect("phải có cửa sổ");
    assert!(
        (top.start - 30.0).abs() < 0.01,
        "cửa sổ ít im lặng phải đứng đầu, nhận {:.2}–{:.2}",
        top.start,
        top.end
    );
}

#[test]
fn shorts_select_nguon_ngan_co_ghi_chu() {
    let result = select_windows(&analysis(10.0));
    assert!(result.windows.is_empty());
    assert!(result.notes.iter().any(|n| n.contains("15")));
    assert_eq!(result.considered, 0);
}

#[test]
fn shorts_select_khong_co_scene_van_chon() {
    let mut a = analysis(90.0);
    a.transcript = vec![line(0.0, 90.0)];

    let result = select_windows(&a);
    assert!(result.windows.len() >= MIN_WINDOWS);
    assert!(result.notes.iter().any(|n| n.contains("Chưa phân cảnh")));
    assert_valid_shape(&result.windows);
    assert_no_overlap(&result.windows);
}

#[test]
fn shorts_select_toi_da_sau_cua_so() {
    let result = select_windows(&analysis(600.0));
    assert_eq!(result.windows.len(), MAX_WINDOWS);
    assert_valid_shape(&result.windows);
    assert_no_overlap(&result.windows);
}

#[test]
fn shorts_select_doc_duoc_fixture_lab_analysis() {
    let a: LabAnalysis = serde_json::from_str(FIXTURE).expect("fixture JSON đúng kiểu LabAnalysis");
    let result = select_windows(&a);
    assert!((MIN_WINDOWS..=MAX_WINDOWS).contains(&result.windows.len()));
    for window in &result.windows {
        assert!(!hits(window, 0.0, 10.0), "cửa sổ chạm rác đầu");
        assert!(!hits(window, 100.0, 110.0), "cửa sổ chạm rác giữa");
    }
    assert_valid_shape(&result.windows);
    assert_no_overlap(&result.windows);
}

fn hits(window: &ClipWindow, start: f64, end: f64) -> bool {
    window.start < end - 1e-6 && start < window.end - 1e-6
}

const FIXTURE: &str = r#"{
  "sources": [
    {"id":"s0","path":"C:/v.mp4","name":"v.mp4","durationSec":150.0,
     "sizeMb":120.0,"fps":30.0,"resolution":"1920x1080","hasSubtitles":true}
  ],
  "characters": [],
  "chapters": [],
  "junk": [
    {"id":1,"type":"Intro","sourceName":"v.mp4","timeRange":"00:00:00 - 00:00:10",
     "reason":"chào hỏi","restored":false},
    {"id":2,"type":"Quảng cáo","sourceName":"v.mp4","timeRange":"00:01:40 - 00:01:50",
     "reason":"sponsor","restored":false}
  ],
  "scenes": [
    {"sourceIdx":0,"start":10.0,"end":40.0,"score":0.9,
     "features":{"letterboxCover":0.0,"letterboxStrength":0.0,"hardsubCover":0.0,
                 "dialogueDensity":0.8,"silenceCover":0.05}},
    {"sourceIdx":0,"start":40.0,"end":70.0,"score":0.4,
     "features":{"letterboxCover":0.0,"letterboxStrength":0.0,"hardsubCover":0.0,
                 "dialogueDensity":0.2,"silenceCover":0.3}},
    {"sourceIdx":0,"start":70.0,"end":100.0,"score":0.7,
     "features":{"letterboxCover":0.0,"letterboxStrength":0.0,"hardsubCover":0.0,
                 "dialogueDensity":0.6,"silenceCover":0.1}},
    {"sourceIdx":0,"start":110.0,"end":150.0,"score":0.5,
     "features":{"letterboxCover":0.0,"letterboxStrength":0.0,"hardsubCover":0.0,
                 "dialogueDensity":0.3,"silenceCover":0.2}}
  ],
  "transcript": [
    {"sourceIdx":0,"start":10.0,"end":38.0,"text":"mở đầu"},
    {"sourceIdx":0,"start":70.0,"end":98.0,"text":"cao trào"},
    {"sourceIdx":0,"start":112.0,"end":148.0,"text":"kết"}
  ]
}"#;
