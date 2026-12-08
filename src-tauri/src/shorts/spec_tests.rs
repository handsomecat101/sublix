//! Test thuần cho `shorts/spec.rs`.

use super::*;
use crate::subtitles::KineticPreset;

#[test]
fn profile_mac_dinh_1080x1920_30fps() {
    let profile = OutputProfile::shorts();
    assert_eq!(profile.width, 1080);
    assert_eq!(profile.height, 1920);
    assert_eq!(profile.fps, 30);
    assert_eq!(profile.width % 2, 0);
    assert_eq!(profile.height % 2, 0);
}

#[test]
fn hop_an_toan_giao_shorts_reels() {
    let b = safe_box();
    assert_eq!((b.x, b.y), (65, 288));
    assert_eq!((b.w, b.h), (823, 960));
    // Mép phải/đáy phải nằm trong khung.
    assert_eq!(b.x + b.w, 888);
    assert_eq!(b.y + b.h, 1248);
}

#[test]
fn phu_de_nam_trong_vung_an_toan() {
    let style = caption_style();
    assert_eq!(style.margin_v, 672);
    assert_eq!(style.margin_l, 72);
    assert_eq!(style.margin_r, 192);
    assert_eq!(style.size, 82);
    assert_eq!(style.preset, KineticPreset::PopAmber);
}

#[test]
fn thoi_luong_smoke_nam_trong_khoang_15_20_giay() {
    assert!(MIN_CLIP_SEC >= 15.0);
    assert!(MAX_CLIP_SEC <= 20.0);
    assert!(MIN_CLIP_SEC < MAX_CLIP_SEC);
}
