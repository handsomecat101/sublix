//! Test cho `shorts/overlay.rs`.
//!
//! - Test thuần: ASS hook, filter tiến trình, logo, trường hợp tắt overlay.
//! - `shorts_overlay_render` (`#[ignore]`): render 12 giây, trích 2 khung PNG
//!   (giây 1 có hook, giây 10 có thanh tiến trình + phụ đề).

use std::path::Path;
use std::process::Command;
use std::sync::atomic::AtomicBool;

use super::*;
use crate::shorts::canvas;
use crate::shorts::caption::{self, CaptionCue};
use crate::shorts::render::{self, RenderOptions, RenderPlan};
use crate::shorts::spec;

fn base_options() -> OverlayOptions {
    OverlayOptions {
        hook_text: "Bí mật".to_string(),
        hook_secs: 3.0,
        show_progress: true,
        logo: None,
    }
}

#[test]
fn hook_ass_co_dung_playres_style_va_thoi_gian() {
    let ass = build_hook_ass(&base_options());
    assert!(ass.contains("PlayResX: 1080"), "{ass}");
    assert!(ass.contains("PlayResY: 1920"), "{ass}");
    assert!(ass.contains("Style: Hook,Montserrat Black,104"), "{ass}");
    assert!(ass.contains("\\an8\\pos(540,360)"), "{ass}");
    assert!(ass.contains("0:00:00.00"), "{ass}");
    assert!(ass.contains("0:00:03.00"), "{ass}");
    assert!(ass.contains("Bí mật"), "{ass}");
}

#[test]
fn hook_rong_khong_sinh_dialogue() {
    let options = OverlayOptions {
        hook_text: "   ".to_string(),
        ..base_options()
    };
    let ass = build_hook_ass(&options);
    assert!(!ass.lines().any(|line| line.starts_with("Dialogue:")));
}

#[test]
fn hook_dai_chi_toi_da_2_dong_14_ky_tu() {
    let options = OverlayOptions {
        hook_text: "Một tiêu đề rất dài cần được ngắt thành hai dòng để kiểm tra".to_string(),
        ..base_options()
    };
    let lines = hook_text_lines(&options.hook_text);
    assert!(lines.len() <= 2, "hook quá 2 dòng: {lines:?}");
    for line in &lines {
        assert!(line.chars().count() <= 14, "hook quá rộng: {line:?}");
    }
}

#[test]
fn hook_escape_ky_tu_ass() {
    let options = OverlayOptions {
        hook_text: "A {B}".to_string(),
        ..base_options()
    };
    let ass = build_hook_ass(&options);
    assert!(ass.contains("A \\{B\\}"), "{ass}");
}

#[test]
fn thanh_tien_trinh_chay_het_clip() {
    let plan = build_overlay_plan(&base_options(), 12.0, "vin", "vout", None);
    assert!(plan.filter.contains("[vin]drawbox="), "{}", plan.filter);
    assert!(plan.filter.contains("y=296"), "{}", plan.filter);
    assert!(plan.filter.contains("enable='between(t,0.000,0.100)'"), "{}", plan.filter);
    assert!(plan.filter.contains("[vout]"), "{}", plan.filter);
    assert!(!plan.filter.contains("[vin]null"), "{}", plan.filter);
}

#[test]
fn tat_tien_trinh_va_khong_logo_thi_null() {
    let options = OverlayOptions {
        show_progress: false,
        ..base_options()
    };
    let filter = build_overlay_filter(&options, 12.0, "vin", "vout", None);
    assert_eq!(filter, "[vin]null[vout]");
}

#[test]
fn logo_duoc_scale_lam_chan_va_co_do_mo() {
    let options = OverlayOptions {
        logo: Some(LogoOptions {
            width: 121,
            x: 50,
            y: 60,
            opacity: 0.5,
        }),
        ..base_options()
    };
    let filter = build_overlay_filter(&options, 12.0, "vin", "vout", Some("1:v"));
    assert!(filter.contains("scale=120:-2"), "{filter}");
    assert!(filter.contains("colorchannelmixer=aa=0.50"), "{filter}");
    assert!(filter.contains("overlay=50:60"), "{filter}");
    assert!(filter.contains("[vout]"), "{filter}");
}

#[test]
fn plan_gom_hook_va_filter() {
    let plan = build_overlay_plan(&base_options(), 12.0, "vin", "vout", None);
    assert!(plan.hook_ass.contains("Style: Hook"));
    assert!(plan.filter.contains("drawbox="));
    assert_eq!(plan.duration_sec, 12.0);
}

fn unique_suffix() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

fn make_source(ffmpeg: &Path, path: &Path) -> Result<(), String> {
    let status = Command::new(ffmpeg)
        .arg("-y")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-f")
        .arg("lavfi")
        .arg("-i")
        .arg("testsrc2=size=1280x720:rate=30:duration=12")
        .arg("-f")
        .arg("lavfi")
        .arg("-i")
        .arg("sine=frequency=440:sample_rate=48000:duration=12")
        .arg("-c:v")
        .arg("libx264")
        .arg("-preset")
        .arg("ultrafast")
        .arg("-pix_fmt")
        .arg("yuv420p")
        .arg("-c:a")
        .arg("aac")
        .arg("-b:a")
        .arg("128k")
        .arg("-shortest")
        .arg(path)
        .status()
        .map_err(|err| format!("không chạy được ffmpeg tạo nguồn: {err}"))?;
    if !status.success() {
        return Err(format!("ffmpeg tạo nguồn thất bại: {status:?}"));
    }
    Ok(())
}

fn extract_frame(ffmpeg: &Path, video: &Path, at_sec: f64, png: &Path) -> Result<(), String> {
    let status = Command::new(ffmpeg)
        .arg("-y")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-ss")
        .arg(format!("{at_sec:.2}"))
        .arg("-i")
        .arg(video)
        .arg("-frames:v")
        .arg("1")
        .arg(png)
        .status()
        .map_err(|err| format!("không chạy được ffmpeg trích khung: {err}"))?;
    if !status.success() {
        return Err(format!("ffmpeg trích khung thất bại: {status:?}"));
    }
    Ok(())
}

#[test]
#[ignore = "chạy thật bằng: cargo test --lib shorts_overlay_render -- --ignored --nocapture"]
fn shorts_overlay_render() {
    let ffmpeg = crate::dubbing::find_ffmpeg();
    let dir = std::env::temp_dir().join(format!("sublix-shorts-overlay-{}", unique_suffix()));
    std::fs::create_dir_all(&dir).expect("tạo thư mục tạm");

    let source = dir.join("source_1280x720.mp4");
    let output = dir.join("short_overlay.mp4");
    let caption_ass = dir.join("captions.ass");
    let hook_ass = dir.join("hook.ass");
    let hook_png = dir.join("frame_hook_1s.png");
    let progress_png = dir.join("frame_progress_10s.png");
    let log_path = dir.join("ffmpeg-overlay.log");

    make_source(&ffmpeg, &source).expect("tạo clip nguồn");
    let source_info = crate::dubbing::preview::probe_media_info(&source)
        .expect("ffprobe đọc được clip nguồn");

    let cues = vec![
        CaptionCue::new(4.0, 7.0, "Phụ đề giữa clip"),
        CaptionCue::new(9.0, 12.0, "Phụ đề cuối clip"),
    ];
    caption::write_ass(&caption_ass, &cues, &spec::caption_style()).expect("ghi ASS phụ đề");

    let options = OverlayOptions {
        hook_text: "HOOK 3 GIÂY".to_string(),
        ..base_options()
    };
    std::fs::write(&hook_ass, build_hook_ass(&options)).expect("ghi ASS hook");

    let canvas_filter = canvas::build_blur_filter(source_info.width, source_info.height);
    let caption_filter = caption::ass_filter(&caption_ass, None);
    let hook_filter = caption::ass_filter(&hook_ass, None);
    let overlay_filter = build_overlay_filter(&options, 12.0, "vhook", "vout", None);
    let filter_complex = format!(
        "{canvas_filter};[vcanvas]{caption_filter}[vcap];[vcap]{hook_filter}[vhook];{overlay_filter};\
         [0:a]atrim=start=0:end=12,asetpts=PTS-STARTPTS,apad,atrim=0:12,asetpts=PTS-STARTPTS[aout]"
    );

    let plan = RenderPlan {
        inputs: vec![source.clone()],
        filter_complex,
        output: output.clone(),
        duration_sec: 12.0,
    };
    let render_options = RenderOptions {
        duration_sec: 12.0,
        preset: "veryfast".to_string(),
        ..RenderOptions::default()
    };
    let cancel = AtomicBool::new(false);
    render::run_render(&plan, &render_options, &cancel, &log_path).expect("render overlay");

    let info = crate::dubbing::preview::probe_media_info(&output)
        .expect("ffprobe đọc được video ra");
    assert_eq!((info.width, info.height), (1080, 1920));
    assert!((11.5..=12.5).contains(&info.duration_s), "duration={}", info.duration_s);
    assert!(!info.audio_codec.is_empty(), "video ra phải có audio");

    extract_frame(&ffmpeg, &output, 1.0, &hook_png).expect("trích khung hook");
    extract_frame(&ffmpeg, &output, 10.0, &progress_png).expect("trích khung progress");
    let hook_len = std::fs::metadata(&hook_png).expect("metadata hook").len();
    let progress_len = std::fs::metadata(&progress_png).expect("metadata progress").len();
    assert!(hook_len > 0, "khung hook rỗng");
    assert!(progress_len > 0, "khung progress rỗng");

    println!(
        "shorts_overlay ffprobe: {}x{} duration={:.2}s video={} audio={}",
        info.width, info.height, info.duration_s, info.video_codec, info.audio_codec
    );
    println!("MP4: {}", output.display());
    println!("PNG_HOOK: {}", hook_png.display());
    println!("PNG_PROGRESS: {}", progress_png.display());
    println!("ASS_HOOK: {}", hook_ass.display());
}
