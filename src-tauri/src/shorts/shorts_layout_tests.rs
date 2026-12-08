//! Test thuần cho `shorts/layout.rs`.

use super::*;
use crate::shorts::spec::{OUT_H, OUT_W};

#[test]
fn contain_bon_ti_le_nguon() {
    assert_eq!(contain_size(1920, 1080, OUT_W, OUT_H), (1080, 608));
    assert_eq!(contain_size(1080, 1920, OUT_W, OUT_H), (1080, 1920));
    assert_eq!(contain_size(640, 480, OUT_W, OUT_H), (1080, 810));
    assert_eq!(contain_size(1080, 1080, OUT_W, OUT_H), (1080, 1080));
}

#[test]
fn contain_nguon_cao_khong_bi_meo() {
    let (w, h) = contain_size(1080, 2400, OUT_W, OUT_H);
    assert_eq!((w, h), (864, 1920));
    let err = (f64::from(w) / f64::from(h) - 1080.0 / 2400.0).abs();
    assert!(err < 0.01, "tỉ lệ lệch quá nhiều: {err}");
}

#[test]
fn contain_nguon_le_van_ra_so_chan() {
    let (w, h) = contain_size(1281, 721, OUT_W, OUT_H);
    assert_eq!(w % 2, 0);
    assert_eq!(h % 2, 0);
    assert!(w <= OUT_W && h <= OUT_H);
}

#[test]
fn cover_kich_thuoc_phu_kin_va_chan() {
    for (sw, sh) in [(1920, 1080), (1080, 1920), (640, 480), (1080, 1080)] {
        let (w, h) = cover_size(sw, sh, OUT_W, OUT_H);
        assert!(w >= OUT_W, "{sw}x{sh}: rộng {w} < {OUT_W}");
        assert!(h >= OUT_H, "{sw}x{sh}: cao {h} < {OUT_H}");
        assert_eq!(w % 2, 0);
        assert_eq!(h % 2, 0);
    }
}

#[test]
fn cover_16_9_scale_3414x1920() {
    assert_eq!(cover_size(1280, 720, OUT_W, OUT_H), (3414, 1920));
}

#[test]
fn cover_crop_16_9_o_giua() {
    let g = cover_crop(1280, 720, OUT_W, OUT_H, Focus::center());
    assert_eq!((g.scaled_w, g.scaled_h), (3414, 1920));
    assert_eq!((g.x, g.y, g.w, g.h), (1166, 0, 1080, 1920));
}

#[test]
fn cover_crop_tam_trai_va_tam_phai() {
    let left = cover_crop(1280, 720, OUT_W, OUT_H, Focus::new(0.0, 0.5));
    let right = cover_crop(1280, 720, OUT_W, OUT_H, Focus::new(1.0, 0.5));
    assert_eq!(left.x, 0);
    assert_eq!(right.x, 2334);
    assert_eq!(left.x % 2, 0);
    assert_eq!(right.x % 2, 0);
}

#[test]
fn cover_crop_9_16_khong_cat_ngang() {
    let g = cover_crop(1080, 1920, OUT_W, OUT_H, Focus::center());
    assert_eq!((g.scaled_w, g.scaled_h), (1080, 1920));
    assert_eq!((g.x, g.y), (0, 0));
}

#[test]
fn cover_crop_1_1_cat_hai_ben() {
    let g = cover_crop(1080, 1080, OUT_W, OUT_H, Focus::center());
    assert_eq!((g.scaled_w, g.scaled_h), (1920, 1920));
    assert_eq!((g.x, g.y), (420, 0));
}

#[test]
fn split_top_16_9_can_canh() {
    let r = split_top_region(1280, 720, Focus::center());
    assert_eq!((r.x, r.y, r.w, r.h), (352, 104, 576, 512));
}

#[test]
fn split_top_9_16_lay_nua_tren() {
    let r = split_top_region(1080, 1920, Focus::center());
    assert_eq!((r.x, r.y, r.w, r.h), (0, 480, 1080, 960));
}

#[test]
fn split_top_bon_ti_le_deu_dung_ti_le_va_trong_nguon() {
    for (sw, sh) in [(1280, 720), (1080, 1920), (640, 480), (1080, 1080)] {
        let r = split_top_region(sw, sh, Focus::center());
        assert!(r.w % 2 == 0 && r.h % 2 == 0, "{sw}x{sh}: {r:?}");
        assert!(r.x + r.w <= sw, "{sw}x{sh}: tràn ngang {r:?}");
        assert!(r.y + r.h <= sh, "{sw}x{sh}: tràn dọc {r:?}");
        let err = (f64::from(r.w) / f64::from(r.h) - 1.125).abs();
        assert!(err < 1e-9, "{sw}x{sh}: tỉ lệ lệch {err}");
    }
}

#[test]
fn split_bottom_9_16_thap_hon_top() {
    let top = split_top_region(1080, 1920, Focus::center());
    let bottom = split_bottom_crop(1080, 1920);
    assert_eq!(
        (bottom.x, bottom.y, bottom.w, bottom.h),
        (0, 690, 1080, 960)
    );
    assert!(bottom.y > top.y, "nửa dưới phải thấp hơn nửa trên");
}

#[test]
fn split_bottom_16_9_phu_kin() {
    let bottom = split_bottom_crop(1280, 720);
    assert_eq!((bottom.scaled_w, bottom.scaled_h), (1708, 960));
    assert_eq!(
        (bottom.x, bottom.y, bottom.w, bottom.h),
        (314, 0, 1080, 960)
    );
}

#[test]
fn blur_foreground_dat_giua() {
    let r = blur_foreground_rect(1280, 720);
    assert_eq!((r.x, r.y, r.w, r.h), (0, 656, 1080, 608));
    let tall = blur_foreground_rect(1080, 2400);
    assert_eq!((tall.x, tall.y, tall.w, tall.h), (108, 0, 864, 1920));
}

#[test]
fn blur_foreground_offset_chan() {
    let r = blur_foreground_rect(640, 480);
    assert_eq!(r.y % 2, 0, "offset dọc phải chẵn: {r:?}");
    assert_eq!(r.x % 2, 0);
}

#[test]
fn focus_tu_kep_ve_0_1() {
    let f = Focus::new(-1.0, 2.0);
    assert_eq!((f.x, f.y), (0.0, 1.0));
    let nan = Focus::new(f64::NAN, f64::INFINITY);
    assert_eq!((nan.x, nan.y), (0.5, 0.5));
}

#[test]
fn lam_tron_so_chan() {
    assert_eq!(even_ceil(0), 2);
    assert_eq!(even_ceil(3), 4);
    assert_eq!(even_ceil(4), 4);
    assert_eq!(even_floor(0), 2);
    assert_eq!(even_floor(3), 2);
    assert_eq!(even_floor(4), 4);
    assert_eq!(even_offset(0), 0);
    assert_eq!(even_offset(3), 2);
    assert_eq!(even_offset(4), 4);
}
