//! Test cho `shorts/render.rs`.
//!
//! - Test thuần: kế hoạch có đủ nhãn, trim, canvas, ASS.
//! - `shorts_smoke` (`#[ignore]`): sinh clip ngang 1280×720 ~20 giây bằng
//!   ffmpeg lavfi, render 18 giây, ffprobe kiểm 1080×1920 + audio, trích 1 khung.
//!   Output nằm trong thư mục tạm, không ghi vào repo.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;

use super::*;
use crate::shorts::caption::{self, CaptionCue};
use crate::shorts::spec;

fn input_with_ass() -> RenderInput {
    RenderInput {
        source: PathBuf::from("in.mp4"),
        source_width: 1280,
        source_height: 720,
        ass_path: Some(PathBuf::from("captions.ass")),
        fonts_dir: None,
        output: PathBuf::from("out.mp4"),
    }
}

#[test]
fn plan_co_du_nhan_va_trim_dung_thoi_luong() {
    let plan = build_render_plan(&input_with_ass(), &RenderOptions::default());
    assert_eq!(plan.inputs, vec![PathBuf::from("in.mp4")]);
    assert_eq!(plan.output, PathBuf::from("out.mp4"));
    assert_eq!(plan.duration_sec, 18.0);
    for label in ["[vcanvas]", "[vout]", "[aout]"] {
        assert!(plan.filter_complex.contains(label), "thiếu {label}");
    }
    assert!(plan.filter_complex.contains("boxblur="));
    assert!(plan.filter_complex.contains("ass=filename='captions.ass'"));
    assert!(plan.filter_complex.contains("trim=start=0:end=18"));
    assert!(plan.filter_complex.contains("atrim=start=0:end=18"));
    assert!(plan.filter_complex.contains("atrim=0:18"));
}

#[test]
fn plan_khong_ass_van_noi_bang_null() {
    let mut input = input_with_ass();
    input.ass_path = None;
    let plan = build_render_plan(&input, &RenderOptions::default());
    assert!(plan.filter_complex.contains("[vcanvas]null[vout]"));
}

#[test]
fn plan_ton_trong_start_va_duration() {
    let options = RenderOptions {
        start_sec: 2.5,
        duration_sec: 12.0,
        ..RenderOptions::default()
    };
    let plan = build_render_plan(&input_with_ass(), &options);
    assert!(plan.filter_complex.contains("trim=start=2.5:end=14.5"));
    assert!(plan.filter_complex.contains("atrim=0:12"));
    assert_eq!(plan.duration_sec, 12.0);
}

#[test]
fn fmt_secs_gon_va_khong_am() {
    assert_eq!(fmt_secs(0.0), "0");
    assert_eq!(fmt_secs(-3.0), "0");
    assert_eq!(fmt_secs(18.0), "18");
    assert_eq!(fmt_secs(18.5), "18.5");
    assert_eq!(fmt_secs(18.250), "18.25");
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
        .arg("testsrc2=size=1280x720:rate=30:duration=20")
        .arg("-f")
        .arg("lavfi")
        .arg("-i")
        .arg("sine=frequency=440:sample_rate=48000:duration=20")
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

fn extract_frame(ffmpeg: &Path, video: &Path, png: &Path) -> Result<(), String> {
    let status = Command::new(ffmpeg)
        .arg("-y")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-ss")
        .arg("2")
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
#[ignore = "chạy thật bằng: cargo test --lib shorts_smoke -- --ignored --nocapture"]
fn shorts_smoke() {
    let ffmpeg = crate::dubbing::find_ffmpeg();
    let dir = std::env::temp_dir().join(format!("sublix-shorts-smoke-{}", unique_suffix()));
    std::fs::create_dir_all(&dir).expect("tạo thư mục tạm");

    let source = dir.join("source_1280x720.mp4");
    let output = dir.join("short_smoke.mp4");
    let ass_path = dir.join("short_smoke.ass");
    let frame_path = dir.join("short_smoke_frame.png");
    let log_path = dir.join("ffmpeg-shorts.log");

    make_source(&ffmpeg, &source).expect("tạo clip nguồn");
    let source_info = crate::dubbing::preview::probe_media_info(&source)
        .expect("ffprobe đọc được clip nguồn");
    assert_eq!((source_info.width, source_info.height), (1280, 720));

    let cues = vec![
        CaptionCue::new(0.5, 4.0, "Xin chào"),
        CaptionCue::new(5.0, 9.5, "Đây là video dọc đầu tiên"),
        CaptionCue::new(10.0, 14.0, "Khung 1080 x 1920"),
    ];
    caption::write_ass(&ass_path, &cues, &spec::caption_style()).expect("ghi file ASS");

    let input = RenderInput {
        source: source.clone(),
        source_width: source_info.width,
        source_height: source_info.height,
        ass_path: Some(ass_path.clone()),
        fonts_dir: None,
        output: output.clone(),
    };
    let options = RenderOptions {
        preset: "veryfast".to_string(),
        ..RenderOptions::default()
    };
    let plan = build_render_plan(&input, &options);
    let cancel = AtomicBool::new(false);
    let outcome = run_render(&plan, &options, &cancel, &log_path).expect("render smoke");
    assert_eq!(outcome.output, output);

    let info = crate::dubbing::preview::probe_media_info(&output)
        .expect("ffprobe đọc được video ra");
    assert_eq!((info.width, info.height), (1080, 1920));
    assert!(
        (spec::MIN_CLIP_SEC..=spec::MAX_CLIP_SEC).contains(&info.duration_s)
            || (info.duration_s >= 15.0 && info.duration_s <= 20.5),
        "thời lượng ngoài khoảng 15–20 giây: {:.3}",
        info.duration_s
    );
    assert!(!info.audio_codec.is_empty(), "video ra phải có audio");

    extract_frame(&ffmpeg, &output, &frame_path).expect("trích khung");
    let frame_size = std::fs::metadata(&frame_path)
        .expect("đọc metadata khung")
        .len();
    assert!(frame_size > 0, "khung PNG rỗng");

    println!(
        "shorts_smoke ffprobe: {}x{} duration={:.2}s video={} audio={}",
        info.width, info.height, info.duration_s, info.video_codec, info.audio_codec
    );
    println!("MP4: {}", output.display());
    println!("PNG: {}", frame_path.display());
    println!("ASS: {}", ass_path.display());
    println!("LOG: {}", log_path.display());
}
