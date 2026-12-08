//! Test thuần cho `shorts/caption.rs`.

use super::*;
use crate::shorts::caption_layout::{CaptionLayoutOptions, CaptionPreset};
use crate::shorts::spec::caption_style;

fn cues() -> Vec<CaptionCue> {
    vec![
        CaptionCue::new(0.5, 4.0, "Xin chào"),
        CaptionCue::new(5.0, 9.5, "Đây là video dọc đầu tiên"),
        CaptionCue::new(10.0, 14.0, "Khung 1080 x 1920"),
    ]
}

#[test]
fn ass_co_playres_1080x1920() {
    let ass = build_ass_content(&cues(), &caption_style());
    assert!(ass.contains("PlayResX: 1080"), "{ass}");
    assert!(ass.contains("PlayResY: 1920"), "{ass}");
}

#[test]
fn ass_co_margin_v_va_le_dung_vung_an_toan() {
    let ass = build_ass_content(&cues(), &caption_style());
    assert!(
        ass.contains(",7.0,0,2,72,192,672,1"),
        "style phải có lề 72/192/672: {ass}"
    );
}

#[test]
fn ass_kinetic_co_hieu_ung_va_du_event() {
    let ass = build_ass_content(&cues(), &caption_style());
    assert!(ass.contains("\\fscx118"), "thiếu hiệu ứng vàng nảy: {ass}");
    // Kinetic chèn thẻ ASS giữa các từ nên không thể so khớp cả câu liền;
    // kiểm từng từ để chắc nội dung cue có mặt.
    for word in ["Xin", "chào", "video", "dọc", "Khung"] {
        assert!(ass.contains(word), "thiếu từ {word}: {ass}");
    }
    let events = ass.lines().filter(|line| line.starts_with("Dialogue:")).count();
    assert!(events >= 3, "phải có ít nhất 1 event/cue, thực tế {events}");
}

#[test]
fn ass_wrapped_chia_dong_va_giu_vung_an_toan() {
    let long = CaptionCue::new(
        0.0,
        6.0,
        "Đây là một câu rất dài để kiểm tra việc chia thành hai dòng phụ đề",
    );
    let ass = build_ass_content_wrapped(
        &[long],
        &caption_style(),
        CaptionLayoutOptions::default(),
    );
    assert!(ass.contains("\\N"), "phải có xuống dòng ASS: {ass}");
    for event in ass.lines().filter(|line| line.starts_with("Dialogue:")) {
        assert!(
            event.matches("\\N").count() <= 1,
            "event quá 2 dòng: {event}"
        );
    }
    assert!(ass.contains("PlayResX: 1080"));
    assert!(ass.contains("PlayResY: 1920"));
    assert!(ass.contains(",7.0,0,2,72,192,672,1"));
}

#[test]
fn ba_preset_sinh_dung_the_ass() {
    let cues = vec![CaptionCue::new(0.0, 5.0, "Xin chào các bạn")];
    let options = CaptionLayoutOptions::default();

    let pop = build_ass_content_preset(&cues, CaptionPreset::PopAmber, options);
    assert!(pop.contains("\\fscx118"), "vàng nảy thiếu phóng chữ");

    let karaoke = build_ass_content_preset(&cues, CaptionPreset::KaraokeCyan, options);
    assert!(karaoke.contains("\\kf"), "karaoke thiếu quét màu");

    let reveal = build_ass_content_preset(&cues, CaptionPreset::Reveal, options);
    assert!(reveal.contains("\\alpha&HFF&"), "hiện dần thiếu alpha");
}

#[test]
fn cue_rong_khong_sinh_event() {
    let ass = build_ass_content(&[CaptionCue::new(0.0, 2.0, "   ")], &caption_style());
    let events = ass.lines().filter(|line| line.starts_with("Dialogue:")).count();
    assert_eq!(events, 0);
}

#[test]
fn filter_ass_co_duong_dan_va_fontsdir() {
    let f = ass_filter(Path::new("short.ass"), Some(Path::new("fonts")));
    assert_eq!(f, "ass=filename='short.ass':fontsdir='fonts'");
}

#[cfg(windows)]
#[test]
fn filter_ass_escape_o_dia_windows() {
    let f = ass_filter(Path::new(r"C:\tmp\short.ass"), None);
    assert_eq!(f, r"ass=filename='C\:/tmp/short.ass'");
}

#[test]
fn filter_ass_khong_fontsdir_van_hop_le() {
    let f = ass_filter(Path::new("short.ass"), None);
    assert_eq!(f, "ass=filename='short.ass'");
}
