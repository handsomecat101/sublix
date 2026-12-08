//! Test cho 3 chế độ canvas: golden filter, ma trận tỉ lệ, render thật.
//!
//! Test render nằm sau `#[ignore]` vì gọi ffmpeg; chạy bằng:
//! `cargo test --lib shorts_canvas -- --ignored --nocapture`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;

use super::*;
use crate::dubbing::preview::{find_ffprobe, probe_media_info, MediaInfo};
use crate::shorts::render::{self, RenderOptions, RenderPlan};

const SOURCES: [(u32, u32); 4] = [(1920, 1080), (1080, 1920), (640, 480), (1080, 1080)];

#[test]
fn golden_filter_crop_16_9() {
    let actual = build_crop_filter(1280, 720, Focus::center());
    let expected = concat!(
        "[0:v]setsar=1,scale=3414:1920:flags=lanczos,",
        "crop=1080:1920:1166:0,setsar=1,format=yuv420p[vcanvas]"
    );
    assert_eq!(actual, expected);
}
#[test]
fn golden_filter_crop_4_3() {
    let actual = build_crop_filter(640, 480, Focus::center());
    let expected = concat!(
        "[0:v]setsar=1,scale=2560:1920:flags=lanczos,",
        "crop=1080:1920:740:0,setsar=1,format=yuv420p[vcanvas]"
    );
    assert_eq!(actual, expected);
}
#[test]
fn golden_filter_split_16_9() {
    let actual = build_split_filter(1280, 720, Focus::center());
    let expected = concat!(
        "[0:v]setsar=1,split=2[topin][botin];",
        "[topin]crop=576:512:352:104,scale=1080:960:flags=lanczos,setsar=1[top];",
        "[botin]scale=1708:960:flags=lanczos,",
        "crop=1080:960:314:0,setsar=1[bot];",
        "[top][bot]vstack=inputs=2,format=yuv420p,setsar=1[vcanvas]"
    );
    assert_eq!(actual, expected);
}
#[test]
fn golden_filter_split_9_16() {
    let actual = build_split_filter(1080, 1920, Focus::center());
    let expected = concat!(
        "[0:v]setsar=1,split=2[topin][botin];",
        "[topin]crop=1080:960:0:480,scale=1080:960:flags=lanczos,setsar=1[top];",
        "[botin]scale=1080:1920:flags=lanczos,",
        "crop=1080:960:0:690,setsar=1[bot];",
        "[top][bot]vstack=inputs=2,format=yuv420p,setsar=1[vcanvas]"
    );
    assert_eq!(actual, expected);
}

/// Lấy mọi cặp (rộng, cao) trong `scale=` và `crop=` để kiểm số chẵn.
fn kich_thuoc_trong_filter(filter: &str) -> Vec<(u32, u32)> {
    let mut sizes = Vec::new();
    for marker in ["scale=", "crop="] {
        let mut rest = filter;
        while let Some(index) = rest.find(marker) {
            let after = &rest[index + marker.len()..];
            let end = after
                .find(|c: char| !(c.is_ascii_digit() || c == ':'))
                .unwrap_or(after.len());
            let numbers: Vec<u32> = after[..end]
                .split(':')
                .filter_map(|part| part.parse().ok())
                .collect();
            if numbers.len() >= 2 {
                sizes.push((numbers[0], numbers[1]));
            }
            rest = &after[end..];
        }
    }
    sizes
}
#[test]
fn ba_che_do_bon_ti_le_nguon_deu_chan_va_co_nhan() {
    for mode in [
        CanvasMode::Blur,
        CanvasMode::Crop(Focus::center()),
        CanvasMode::Split(Focus::center()),
    ] {
        for (src_w, src_h) in SOURCES {
            let filter = build_canvas_filter(src_w, src_h, mode);
            assert!(
                filter.contains("[vcanvas]"),
                "{mode:?} {src_w}x{src_h}: {filter}"
            );
            assert!(filter.contains("setsar=1"), "{mode:?}: {filter}");
            assert!(filter.contains("format=yuv420p"), "{mode:?}: {filter}");
            for (w, h) in kich_thuoc_trong_filter(&filter) {
                assert_eq!(w % 2, 0, "{mode:?} {src_w}x{src_h}: rộng lẻ {w}: {filter}");
                assert_eq!(h % 2, 0, "{mode:?} {src_w}x{src_h}: cao lẻ {h}: {filter}");
            }
        }
    }
}
#[test]
fn crop_doi_tam_thi_doi_offset() {
    let left = build_crop_filter(1280, 720, Focus::new(0.0, 0.5));
    let right = build_crop_filter(1280, 720, Focus::new(1.0, 0.5));
    assert!(left.contains("crop=1080:1920:0:0"), "{left}");
    assert!(right.contains("crop=1080:1920:2334:0"), "{right}");
}
#[test]
fn split_9_16_hai_nua_khac_nhau() {
    let filter = build_split_filter(1080, 1920, Focus::center());
    assert!(filter.contains("crop=1080:960:0:480,scale"), "{filter}");
    assert!(filter.contains("crop=1080:960:0:690"), "{filter}");
}
#[test]
fn canvas_blur_bang_filter_blur_cu() {
    assert_eq!(
        build_canvas_filter(1280, 720, CanvasMode::Blur),
        build_blur_filter(1280, 720)
    );
}
#[test]
fn foreground_nguon_cao_khong_meo() {
    let fg = foreground_size(1080, 2400);
    assert_eq!((fg.width, fg.height), (864, 1920));
}

fn unique_suffix() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

#[rustfmt::skip]
fn make_source(ffmpeg: &Path, path: &Path, width: u32, height: u32) -> Result<(), String> {
    let video = format!("testsrc2=size={width}x{height}:rate=30:duration=4");
    let status = Command::new(ffmpeg)
        .args(["-y", "-hide_banner", "-loglevel", "error", "-f", "lavfi", "-i"]).arg(video)
        .args(["-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=4"])
        .args(["-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "128k", "-shortest"])
        .arg(path).status().map_err(|err| format!("không chạy được ffmpeg tạo nguồn: {err}"))?;
    if !status.success() { return Err(format!("ffmpeg tạo nguồn thất bại: {status:?}")); }
    Ok(())
}

#[rustfmt::skip]
fn extract_frame(ffmpeg: &Path, video: &Path, png: &Path) -> Result<(), String> {
    let status = Command::new(ffmpeg)
        .args(["-y", "-hide_banner", "-loglevel", "error", "-ss", "1", "-i"]).arg(video)
        .args(["-frames:v", "1"]).arg(png).status()
        .map_err(|err| format!("không chạy được ffmpeg trích khung: {err}"))?;
    if !status.success() { return Err(format!("ffmpeg trích khung thất bại: {status:?}")); }
    Ok(())
}

fn json_field(json: &str, key: &str) -> String {
    let marker = format!("\"{key}\"");
    let Some(start) = json.find(&marker) else {
        return String::new();
    };
    let after_key = &json[start + marker.len()..];
    let Some(colon) = after_key.find(':') else {
        return String::new();
    };
    let after_colon = &after_key[colon + 1..];
    let Some(open_quote) = after_colon.find('"') else {
        return String::new();
    };
    let value = &after_colon[open_quote + 1..];
    let end = value.find('"').unwrap_or(0);
    value[..end].to_string()
}

/// Đọc SAR/DAR để chắc chắn khung không bị kéo giãn.
fn probe_aspect(path: &Path) -> (String, String) {
    let output = Command::new(find_ffprobe())
        .arg("-v")
        .arg("error")
        .arg("-select_streams")
        .arg("v:0")
        .arg("-show_entries")
        .arg("stream=sample_aspect_ratio,display_aspect_ratio")
        .arg("-of")
        .arg("json")
        .arg(path)
        .output()
        .expect("chạy ffprobe đọc tỉ lệ");
    let json = String::from_utf8_lossy(&output.stdout);
    (
        json_field(&json, "sample_aspect_ratio"),
        json_field(&json, "display_aspect_ratio"),
    )
}

fn render_mode(
    mode: CanvasMode,
    src_w: u32,
    src_h: u32,
    tag: &str,
) -> (MediaInfo, PathBuf, PathBuf) {
    let ffmpeg = crate::dubbing::find_ffmpeg();
    let dir = std::env::temp_dir().join(format!("sublix-shorts-canvas-{tag}-{}", unique_suffix()));
    std::fs::create_dir_all(&dir).expect("tạo thư mục tạm");

    let source = dir.join(format!("source_{src_w}x{src_h}.mp4"));
    let output = dir.join(format!("short_{tag}.mp4"));
    let frame = dir.join(format!("short_{tag}.png"));
    let log = dir.join("ffmpeg-canvas.log");

    make_source(&ffmpeg, &source, src_w, src_h).expect("tạo clip nguồn");

    let canvas_filter = build_canvas_filter(src_w, src_h, mode);
    let audio_filter = format!(
        "[0:a]atrim=start=0:end=4,asetpts=PTS-STARTPTS,apad,\
         atrim=0:4,asetpts=PTS-STARTPTS[{}]",
        render::AUDIO_OUT
    );
    let plan = RenderPlan {
        inputs: vec![source],
        filter_complex: format!(
            "{canvas_filter};[{}]null[{}];{audio_filter}",
            CANVAS_LABEL,
            render::VIDEO_OUT
        ),
        output: output.clone(),
        duration_sec: 4.0,
    };
    let options = RenderOptions {
        duration_sec: 4.0,
        preset: "veryfast".to_string(),
        ..RenderOptions::default()
    };
    let cancel = AtomicBool::new(false);
    render::run_render(&plan, &options, &cancel, &log).expect("render canvas");

    let info = probe_media_info(&output).expect("ffprobe đọc được video ra");
    assert_eq!(
        (info.width, info.height),
        (1080, 1920),
        "{tag}: sai kích thước"
    );
    assert!(
        (info.duration_s - 4.0).abs() <= 0.35,
        "{tag}: thời lượng lệch {:.3}",
        info.duration_s
    );
    assert_eq!(info.video_codec, "h264", "{tag}: codec video");
    assert!(!info.audio_codec.is_empty(), "{tag}: thiếu audio");

    let (sar, dar) = probe_aspect(&output);
    assert_eq!(sar, "1:1", "{tag}: SAR {sar} (khung bị méo)");
    assert_eq!(dar, "9:16", "{tag}: DAR {dar}");

    extract_frame(&ffmpeg, &output, &frame).expect("trích khung");
    let frame_size = std::fs::metadata(&frame).expect("đọc metadata khung").len();
    assert!(frame_size > 0, "{tag}: khung PNG rỗng");

    println!(
        "shorts_canvas_{tag} ffprobe: {}x{} duration={:.2}s video={} audio={} SAR={} DAR={}",
        info.width, info.height, info.duration_s, info.video_codec, info.audio_codec, sar, dar
    );
    println!("MP4: {}", output.display());
    println!("PNG: {}", frame.display());
    println!("LOG: {}", log.display());

    (info, output, frame)
}
#[test]
#[ignore = "chạy thật bằng: cargo test --lib shorts_canvas_blur_render -- --ignored --nocapture"]
fn shorts_canvas_blur_render() {
    let _ = render_mode(CanvasMode::Blur, 1280, 720, "blur");
}
#[test]
#[ignore = "chạy thật bằng: cargo test --lib shorts_canvas_crop_render -- --ignored --nocapture"]
fn shorts_canvas_crop_render() {
    let _ = render_mode(CanvasMode::Crop(Focus::new(0.35, 0.45)), 640, 480, "crop");
}
#[test]
#[ignore = "chạy thật bằng: cargo test --lib shorts_canvas_split_render -- --ignored --nocapture"]
fn shorts_canvas_split_render() {
    let _ = render_mode(
        CanvasMode::Split(Focus::new(0.5, 0.35)),
        1080,
        1080,
        "split",
    );
}
