//! Test thuần cho `shorts/commands.rs`, `plan.rs`, `batch.rs` (TSK-SHORTS-06).

use std::path::{Path, PathBuf};

use crate::shorts::batch::{self, BatchManifest};
use crate::shorts::caption::CaptionCue;
use crate::shorts::plan::{self, CanvasInput, ShortPlanInput};
use crate::shorts::qa::{QaInfo, QaReport};

fn overlay_off() -> crate::shorts::overlay::OverlayOptions {
    crate::shorts::overlay::OverlayOptions {
        hook_text: String::new(),
        hook_secs: 3.0,
        show_progress: false,
        logo: None,
    }
}

#[test]
fn golden_plan_blur_16_9() {
    let input = ShortPlanInput {
        source: Path::new("source.mp4"),
        source_width: 1280,
        source_height: 720,
        start: 10.0,
        end: 25.0,
        output: Path::new("out.mp4"),
        captions_ass: Path::new("captions.ass"),
        hook_ass: Path::new("hook.ass"),
        canvas: CanvasInput::default(),
        overlay: &overlay_off(),
    };
    let plan = plan::build_short_plan(&input).expect("plan hợp lệ");
    assert_eq!(plan.duration_sec, 15.0);
    assert_eq!(plan.inputs, vec![PathBuf::from("source.mp4")]);
    assert!(plan.filter_complex.contains("[vcanvas]"));
    assert!(plan.filter_complex.contains("ass=filename='captions.ass'"));
    assert!(plan.filter_complex.contains("ass=filename='hook.ass'"));
    assert!(plan.filter_complex.contains("[vout]"));
    assert!(plan.filter_complex.contains("atrim=start=10:end=25"));
    assert!(plan.filter_complex.contains("atrim=0:15"));
    assert!(plan.filter_complex.contains("[aout]"));
    assert!(plan.filter_complex.contains("boxblur="));
}

#[test]
fn plan_crop_co_crop_va_tam() {
    let input = ShortPlanInput {
        source: Path::new("source.mp4"),
        source_width: 1280,
        source_height: 720,
        start: 0.0,
        end: 20.0,
        output: Path::new("out.mp4"),
        captions_ass: Path::new("c.ass"),
        hook_ass: Path::new("h.ass"),
        canvas: CanvasInput {
            mode: "crop".to_string(),
            focus_x: 0.25,
            focus_y: 0.5,
        },
        overlay: &overlay_off(),
    };
    let plan = plan::build_short_plan(&input).expect("plan crop");
    assert!(plan.filter_complex.contains("crop="));
    assert!(plan.filter_complex.contains("setsar=1"));
    assert!(plan.filter_complex.contains("[vcanvas]"));
}

#[test]
fn plan_co_thanh_tien_trinh_khi_bat() {
    let overlay = crate::shorts::overlay::OverlayOptions {
        hook_text: "Hook".to_string(),
        show_progress: true,
        ..overlay_off()
    };
    let input = ShortPlanInput {
        source: Path::new("source.mp4"),
        source_width: 1280,
        source_height: 720,
        start: 2.0,
        end: 22.0,
        output: Path::new("out.mp4"),
        captions_ass: Path::new("c.ass"),
        hook_ass: Path::new("h.ass"),
        canvas: CanvasInput::default(),
        overlay: &overlay,
    };
    let plan = plan::build_short_plan(&input).expect("plan progress");
    assert!(plan.filter_complex.contains("drawbox="));
    assert!(plan.filter_complex.contains("y=296"));
}

#[test]
fn plan_tu_choi_cua_so_nguoc() {
    let input = ShortPlanInput {
        source: Path::new("source.mp4"),
        source_width: 1280,
        source_height: 720,
        start: 20.0,
        end: 10.0,
        output: Path::new("out.mp4"),
        captions_ass: Path::new("c.ass"),
        hook_ass: Path::new("h.ass"),
        canvas: CanvasInput::default(),
        overlay: &overlay_off(),
    };
    assert!(plan::build_short_plan(&input).is_err());
}

#[test]
fn cue_duoc_cat_theo_cua_so() {
    let cues = vec![
        CaptionCue::new(5.0, 10.0, "trước"),
        CaptionCue::new(12.0, 20.0, "trong"),
        CaptionCue::new(30.0, 40.0, "sau"),
    ];
    let out = batch::cues_for_window(&cues, 8.0, 15.0);
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].text, "trước");
    assert_eq!((out[0].start, out[0].end), (0.0, 2.0));
    assert_eq!(out[1].text, "trong");
    assert_eq!((out[1].start, out[1].end), (4.0, 7.0));
}

#[test]
fn ten_file_on_dinh() {
    assert_eq!(
        batch::make_output_name(0, 2.0, 17.0),
        "short_01_0002000-0017000.mp4"
    );
    assert_eq!(
        batch::make_output_name(9, 100.0, 130.5),
        "short_10_0100000-0130500.mp4"
    );
}

#[test]
fn manifest_serialize_co_duong_dan_va_ly_do() {
    let manifest = BatchManifest {
        source: "source.mp4".to_string(),
        width: 1280,
        height: 720,
        profile: "1080x1920@30".to_string(),
        clips: vec![batch::ClipManifest {
            index: 1,
            file: "short_01_0002000-0017000.mp4".to_string(),
            source: "source.mp4".to_string(),
            start: 2.0,
            end: 17.0,
            duration_sec: 15.0,
            score: 0.9,
            reasons: vec!["lý do".to_string()],
            qa: Some(QaReport {
                ok: false,
                errors: vec!["Loudness lệch mục tiêu".to_string()],
                warnings: Vec::new(),
                info: QaInfo {
                    width: 1080,
                    height: 1920,
                    ..QaInfo::default()
                },
            }),
        }],
    };
    let json = serde_json::to_string(&manifest).expect("serialize manifest");
    assert!(json.contains("short_01_0002000-0017000.mp4"));
    assert!(json.contains("lý do"));
    assert!(json.contains("Loudness lệch mục tiêu"));
}

#[test]
fn manifest_giu_file_va_danh_dau_qa_loi() {
    let manifest = BatchManifest {
        source: "source.mp4".to_string(),
        width: 1080,
        height: 1920,
        profile: "1080x1920@30".to_string(),
        clips: vec![batch::ClipManifest {
            index: 2,
            file: "short_02_0002000-0017000.mp4".to_string(),
            source: "source.mp4".to_string(),
            start: 2.0,
            end: 17.0,
            duration_sec: 15.0,
            score: 0.5,
            reasons: vec!["test".to_string()],
            qa: Some(QaReport {
                ok: false,
                errors: vec!["Toàn bộ khung kiểm tra đều đen".to_string()],
                ..QaReport::default()
            }),
        }],
    };
    let json = serde_json::to_string(&manifest).expect("serialize manifest");
    assert!(json.contains("\"ok\":false"));
    assert!(json.contains("short_02_0002000-0017000.mp4"));
    assert!(json.contains("Toàn bộ khung kiểm tra đều đen"));
}
