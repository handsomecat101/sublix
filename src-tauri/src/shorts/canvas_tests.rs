//! Test thuần cho `shorts/canvas.rs`.

use super::*;

#[test]
fn foreground_16_9_ve_1080x608() {
    let fg = foreground_size(1920, 1080);
    assert_eq!(fg.width, 1080);
    assert_eq!(fg.height, 608);
    assert_eq!(fg.height % 2, 0);
}

#[test]
fn foreground_9_16_giu_nguyen_1080x1920() {
    let fg = foreground_size(1080, 1920);
    assert_eq!((fg.width, fg.height), (1080, 1920));
}

#[test]
fn foreground_4_3_ve_1080x810() {
    let fg = foreground_size(640, 480);
    assert_eq!(fg.height, 810);
    assert_eq!(fg.height % 2, 0);
}

#[test]
fn foreground_qua_cao_bi_kep_o_1920() {
    let fg = foreground_size(1080, 2400);
    assert_eq!(fg.height, 1920);
}

#[test]
fn kich_thuoc_khong_hop_le_van_ra_so_chan() {
    let fg = foreground_size(0, 0);
    assert!(fg.width > 0);
    assert!(fg.height >= 2);
    assert_eq!(fg.height % 2, 0);
}

#[test]
fn golden_filter_blur_16_9() {
    let actual = build_blur_filter(1280, 720);
    let expected = concat!(
        "[0:v]split=2[bg][fg];",
        "[bg]scale=540:960:force_original_aspect_ratio=increase,",
        "crop=540:960,",
        "boxblur=luma_radius=10:luma_power=2:chroma_radius=5:chroma_power=1,",
        "scale=1080:1920,setsar=1[bgblur];",
        "[fg]scale=1080:608:flags=lanczos,setsar=1[fgscaled];",
        "[bgblur][fgscaled]overlay=(W-w)/2:(H-h)/2:format=auto,",
        "format=yuv420p,setsar=1[vcanvas]"
    );
    assert_eq!(actual, expected);
}

#[test]
fn filter_co_du_nhan_va_khong_co_so_le() {
    let f = build_blur_filter(1280, 720);
    for label in ["[bg]", "[fg]", "[bgblur]", "[fgscaled]", "[vcanvas]"] {
        assert!(f.contains(label), "thiếu nhãn {label}: {f}");
    }
    assert!(f.contains("scale=540:960"));
    assert!(f.contains("scale=1080:608"));
    assert!(f.contains("boxblur="));
    assert!(f.contains("format=yuv420p"));
}
