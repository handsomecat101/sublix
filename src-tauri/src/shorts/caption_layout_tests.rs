//! Test cho `shorts/caption_layout.rs` — bảng ngắt câu tiếng Việt + chia cue.

use super::*;
use crate::shorts::caption::CaptionCue;
use crate::subtitles::KineticPreset;

#[test]
fn wrap_cau_ngan_giu_mot_dong() {
    assert_eq!(wrap_lines("Xin chào", 16, 8), vec!["Xin chào"]);
}

#[test]
fn wrap_cau_dai_khong_qua_so_ky_tu() {
    let text = "Đây là một câu rất dài để kiểm tra việc ngắt dòng phụ đề cho video dọc";
    let lines = wrap_lines(text, 16, 8);
    assert!(lines.len() >= 2, "câu dài phải ngắt nhiều dòng: {lines:?}");
    for line in &lines {
        assert!(!line.is_empty());
        assert!(
            line.chars().count() <= 16,
            "dòng vượt 16 ký tự: {line:?} ({} ký tự)",
            line.chars().count()
        );
    }
}

#[test]
fn wrap_uu_tien_ngat_o_dau_cau() {
    let lines = wrap_lines("Anh ấy nói: hãy bình tĩnh, rồi bước ra ngoài.", 16, 8);
    assert!(
        lines.iter().any(|line| line.ends_with(':') || line.ends_with(',')),
        "phải ưu tiên dấu câu: {lines:?}"
    );
}

#[test]
fn wrap_khong_ket_thuc_bang_hu_tu() {
    let lines = wrap_lines("Tôi đi đến cửa hàng và mua một ít trái cây", 14, 8);
    for line in &lines {
        let last = line.split_whitespace().last().unwrap_or("");
        assert!(
            !BAD_LINE_END.contains(&last.to_lowercase().as_str()),
            "dòng kết thúc bằng hư từ: {line:?}"
        );
    }
}

#[test]
fn wrap_tu_qua_dai_van_bi_cat_vua_max() {
    let lines = wrap_lines("abcdefghijklmnopqrstuvwxyz", 14, 8);
    assert!(lines.len() >= 2);
    for line in &lines {
        assert!(line.chars().count() <= 14, "dòng quá dài: {line:?}");
    }
}

#[test]
fn layout_chia_cue_toi_da_2_dong() {
    let cues = vec![CaptionCue::new(
        0.0,
        9.0,
        "Đây là một câu rất dài để kiểm tra việc chia thành nhiều cue phụ đề cho video dọc 1080x1920",
    )];
    let out = layout_cues(&cues, CaptionLayoutOptions::default());
    assert!(out.len() >= 2, "phải chia thành nhiều cue: {out:?}");
    for cue in &out {
        assert!(
            cue.text.lines().count() <= 2,
            "cue quá 2 dòng: {:?}",
            cue.text
        );
        for line in cue.text.lines() {
            assert!(line.chars().count() <= 18, "dòng quá dài: {line:?}");
        }
    }
}

#[test]
fn layout_giu_tong_thoi_luong_va_khong_chong() {
    let cues = vec![CaptionCue::new(
        2.0,
        11.0,
        "Một câu dài cần được chia thời gian theo trọng số ký tự để phụ đề không bị lệch",
    )];
    let out = layout_cues(&cues, CaptionLayoutOptions::default());
    assert!(out.len() >= 2);
    assert!((out[0].start - 2.0).abs() < 1e-9);
    assert!((out.last().map(|c| c.end).unwrap_or(0.0) - 11.0).abs() < 1e-9);
    for pair in out.windows(2) {
        assert!(
            (pair[0].end - pair[1].start).abs() < 1e-9,
            "cue bị chồng/hở: {:?}",
            pair
        );
    }
}

#[test]
fn layout_bo_cue_rong_va_cue_sai_thoi_gian() {
    let cues = vec![
        CaptionCue::new(0.0, 2.0, "   "),
        CaptionCue::new(3.0, 2.0, "ngược thời gian"),
        CaptionCue::new(4.0, 6.0, "hợp lệ"),
    ];
    let out = layout_cues(&cues, CaptionLayoutOptions::default());
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].text, "hợp lệ");
}

#[test]
fn layout_max_1_dong_khong_co_xuong_dong() {
    let cues = vec![CaptionCue::new(
        0.0,
        5.0,
        "Một câu khá dài để kiểm tra chế độ chỉ một dòng cho mỗi cue phụ đề",
    )];
    let options = CaptionLayoutOptions {
        max_lines_per_cue: 1,
        ..CaptionLayoutOptions::default()
    };
    let out = layout_cues(&cues, options);
    assert!(out.len() >= 2);
    assert!(out.iter().all(|cue| !cue.text.contains('\n')));
}

#[test]
fn ba_preset_va_mac_dinh_vang_nay() {
    assert_eq!(CaptionPreset::ALL.len(), 3);
    assert_eq!(CaptionPreset::default(), CaptionPreset::PopAmber);
    assert_eq!(CaptionPreset::PopAmber.id(), "pop-amber");
    assert_eq!(CaptionPreset::KaraokeCyan.id(), "karaoke-cyan");
    assert_eq!(CaptionPreset::Reveal.id(), "reveal");
}

#[test]
fn style_preset_giu_le_va_dung_kieu() {
    let pop = style_for(CaptionPreset::PopAmber);
    assert_eq!(pop.preset, KineticPreset::PopAmber);
    assert_eq!(pop.margin_v, 672);
    assert_eq!(pop.margin_l, 72);
    assert_eq!(pop.margin_r, 192);
    assert_eq!(pop.size, 82);

    let karaoke = style_for(CaptionPreset::KaraokeCyan);
    assert_eq!(karaoke.preset, KineticPreset::KaraokeCyan);
    assert_eq!(karaoke.margin_v, 672);

    let reveal = style_for(CaptionPreset::Reveal);
    assert_eq!(reveal.preset, KineticPreset::Reveal);
    assert_eq!(reveal.margin_r, 192);
}
