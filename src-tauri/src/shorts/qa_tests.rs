//! Test cho `shorts/qa.rs` — sinh clip thật bằng ffmpeg lavfi trong thư mục tạm.

use super::*;
use std::path::{Path, PathBuf};
use std::process::Command;

fn temp_dir(tag: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("sublix-shorts-qa-{tag}-{stamp}"));
    std::fs::create_dir_all(&dir).expect("tạo thư mục tạm");
    dir
}

fn run_ffmpeg(args: &[String]) -> Result<(), String> {
    let status = Command::new(crate::dubbing::find_ffmpeg())
        .args(args)
        .status()
        .map_err(|err| format!("không chạy được ffmpeg: {err}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("ffmpeg lỗi: {status:?}"))
    }
}

/// Sinh clip testsrc2 (hoặc nền đen) + audio sine; `loudnorm` tuỳ chọn.
fn make_clip(
    dir: &Path,
    name: &str,
    width: u32,
    height: u32,
    duration: f64,
    audio: bool,
    loudnorm: bool,
    volume: Option<f64>,
) -> PathBuf {
    let output = dir.join(name);
    let video = if name.contains("black") {
        format!("color=c=black:s={width}x{height}:r=30:d={duration}")
    } else {
        format!("testsrc2=size={width}x{height}:rate=30:duration={duration}")
    };
    let mut args: Vec<String> = vec![
        "-y".into(),
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
        "-f".into(),
        "lavfi".into(),
        "-i".into(),
        video,
    ];
    if audio {
        args.extend([
            "-f".into(),
            "lavfi".into(),
            "-i".into(),
            format!("sine=frequency=440:sample_rate=48000:duration={duration}"),
        ]);
        if let Some(value) = volume {
            args.extend(["-af".into(), format!("volume={value}")]);
        } else if loudnorm {
            args.extend([
                "-af".into(),
                "loudnorm=I=-14:TP=-1.5:LRA=7".into(),
            ]);
        }
        args.extend(["-c:a".into(), "aac".into(), "-b:a".into(), "192k".into()]);
    }
    args.extend([
        "-c:v".into(),
        "libx264".into(),
        "-preset".into(),
        "ultrafast".into(),
        "-pix_fmt".into(),
        "yuv420p".into(),
        "-shortest".into(),
        output.to_string_lossy().to_string(),
    ]);
    run_ffmpeg(&args).expect("sinh clip test");
    output
}

fn expect(width: u32, height: u32, min_duration_s: f64, max_duration_s: f64) -> QaExpectations {
    QaExpectations {
        width,
        height,
        min_duration_s,
        max_duration_s,
        ..QaExpectations::default()
    }
}

#[test]
fn shorts_qa_file_dung_qua() {
    let dir = temp_dir("ok");
    let file = make_clip(&dir, "ok.mp4", 1080, 1920, 3.0, true, true, None);
    let report = check_output_with(&file, &expect(1080, 1920, 2.0, 8.0));

    assert!(report.ok, "file đúng bị báo lỗi: {:?}", report.errors);
    assert!(report.errors.is_empty());
    assert_eq!((report.info.width, report.info.height), (1080, 1920));
    assert_eq!(report.info.video_codec, "h264");
    assert!(!report.info.audio_codec.is_empty());
    assert!(report.info.integrated_lufs.is_some());
    assert!(report.info.true_peak_dbtp.is_some());
    assert!(report.info.min_luma.unwrap_or(255.0) > BLACK_LUMA_THRESHOLD);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn shorts_qa_bat_sai_kich_thuoc() {
    let dir = temp_dir("size");
    let file = make_clip(&dir, "size.mp4", 1280, 720, 2.0, true, false, None);
    let report = check_output_with(&file, &expect(1080, 1920, 1.0, 5.0));

    assert!(!report.ok);
    assert!(
        report.errors.iter().any(|e| e.contains("Sai kích thước")),
        "không bắt lỗi kích thước: {:?}",
        report.errors
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn shorts_qa_bat_thieu_audio() {
    let dir = temp_dir("noaudio");
    let file = make_clip(&dir, "noaudio.mp4", 1080, 1920, 2.0, false, false, None);
    let report = check_output_with(&file, &expect(1080, 1920, 1.0, 5.0));

    assert!(!report.ok);
    assert!(
        report.errors.iter().any(|e| e.contains("Thiếu audio")),
        "không bắt lỗi thiếu audio: {:?}",
        report.errors
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn shorts_qa_bat_loudness_lech() {
    let dir = temp_dir("loud");
    let file = make_clip(&dir, "loud.mp4", 1080, 1920, 2.0, true, false, Some(0.02));
    let report = check_output_with(&file, &expect(1080, 1920, 1.0, 5.0));

    assert!(!report.ok);
    assert!(
        report.errors.iter().any(|e| e.contains("Loudness")),
        "không bắt lỗi loudness: {:?}",
        report.errors
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn shorts_qa_bat_toan_den() {
    let dir = temp_dir("black");
    let file = make_clip(&dir, "black.mp4", 1080, 1920, 3.0, true, true, None);
    let report = check_output_with(&file, &expect(1080, 1920, 2.0, 8.0));

    assert!(!report.ok);
    assert!(
        report.errors.iter().any(|e| e.contains("đều đen")),
        "không bắt lỗi toàn đen: {:?}",
        report.errors
    );
    assert_eq!(report.info.black_samples, 3);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn shorts_qa_bao_file_khong_ton_tai() {
    let report = check_output(Path::new("C:/khong-ton-tai-shorts-qa.mp4"));
    assert!(!report.ok);
    assert!(report.errors.iter().any(|e| e.contains("Không tìm thấy")));
}
