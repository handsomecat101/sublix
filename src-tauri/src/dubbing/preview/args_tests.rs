use super::*;
use std::path::Path;

fn info(video_codec: &str, audio_codec: &str) -> MediaInfo {
    MediaInfo {
        duration_s: 100.0,
        width: 1920,
        height: 1080,
        video_codec: video_codec.to_string(),
        audio_codec: audio_codec.to_string(),
        // container chưa biết ⇒ coi như KHÔNG tương thích ⇒ vẫn phải encode.
        container_ext: String::new(),
    }
}

#[test]
fn build_args_gpu_dung_argv_da_do() {
    let args = build_transcode_args(
        TranscodeStrategy::GpuEncode,
        &info("av1", "opus"),
        Path::new("IN.webm"),
        Path::new("OUT.mp4"),
        4,
        Some("h264_nvenc"),
    );
    assert!(args.windows(2).any(|w| w == ["-hwaccel", "cuda"]));
    assert!(args.windows(2).any(|w| w == ["-c:v", "h264_nvenc"]));
    assert!(args.windows(2).any(|w| w == ["-vf", "scale=-2:720"]));
    assert!(args.windows(2).any(|w| w == ["-preset", "p4"]));
    assert!(args.windows(2).any(|w| w == ["-profile:v", "baseline"]));
    assert!(args.windows(2).any(|w| w == ["-pix_fmt", "yuv420p"]));
    assert!(args.windows(2).any(|w| w == ["-movflags", "+faststart"]));
    assert_eq!(args.first().map(|s| s.as_str()), Some("-y"));
    assert_eq!(args.last().map(|s| s.as_str()), Some("OUT.mp4"));
}

#[test]
fn build_args_cpu_co_threads_va_khong_co_libx264_trong_remux() {
    let cpu = build_transcode_args(
        TranscodeStrategy::CpuEncodeBounded,
        &info("av1", "opus"),
        Path::new("IN.webm"),
        Path::new("OUT.mp4"),
        4,
        None,
    );
    assert!(cpu.windows(2).any(|w| w == ["-c:v", "libx264"]));
    assert!(cpu.windows(2).any(|w| w == ["-threads", "4"]));
    assert!(cpu.windows(2).any(|w| w == ["-crf", "24"]));

    let remux = build_transcode_args(
        TranscodeStrategy::Remux,
        &info("h264", "aac"),
        Path::new("IN.mp4"),
        Path::new("OUT.mp4"),
        4,
        None,
    );
    assert!(remux.windows(2).any(|w| w == ["-c", "copy"]));
    assert!(!remux.iter().any(|a| a == "libx264"));
    assert!(!remux.iter().any(|a| a == "scale=-2:720"));
}

#[test]
fn build_args_khong_dung_3_bay_ffmpeg() {
    // BẪY 1: -hwaccel_output_format cuda ⇒ exit -40.
    // BẪY 2: -level với h264_nvenc ⇒ exit -22.
    // BẪY 3: -hwaccel cuvid trên file AV1 ⇒ exit -40.
    for strategy in [
        TranscodeStrategy::Remux,
        TranscodeStrategy::RemuxWithAudio,
        TranscodeStrategy::GpuEncode,
        TranscodeStrategy::CpuEncodeBounded,
    ] {
        for encoder in [Some("h264_nvenc"), Some("h264_qsv"), Some("h264_amf"), None] {
            let args = build_transcode_args(
                strategy,
                &info("av1", "opus"),
                Path::new("IN.webm"),
                Path::new("OUT.mp4"),
                4,
                encoder,
            );
            assert!(!args.iter().any(|a| a == "-level"), "không được có -level");
            assert!(
                !args.iter().any(|a| a == "-hwaccel_output_format"),
                "không được có -hwaccel_output_format"
            );
            assert!(!args.iter().any(|a| a == "cuvid"), "không được có cuvid");
        }
    }
}

#[test]
fn transcode_arg_variants_co_nhieu_phuong_an_dung_thu_tu() {
    let variants = transcode_arg_variants(
        TranscodeStrategy::GpuEncode,
        &info("av1", "opus"),
        Path::new("IN.webm"),
        Path::new("OUT.mp4"),
        4,
        Some("h264_nvenc"),
    );
    assert!(variants.len() >= 2, "GPU phải có ≥ 2 phương án dự phòng");
    // 1) CUDA + scale (nhanh nhất, đã đo 5,67×).
    assert!(variants[0].windows(2).any(|w| w == ["-hwaccel", "cuda"]));
    assert!(variants[0].windows(2).any(|w| w == ["-vf", "scale=-2:720"]));
    assert!(variants[0].windows(2).any(|w| w == ["-c:v", "h264_nvenc"]));
    // 2) CUDA nhưng KHÔNG scale.
    assert!(variants[1].windows(2).any(|w| w == ["-hwaccel", "cuda"]));
    assert!(!variants[1].iter().any(|a| a.starts_with("scale=")));
    // 3) Encode GPU / giải mã CPU (không -hwaccel) + scale.
    assert!(!variants[2].iter().any(|a| a == "-hwaccel"));
    assert!(variants[2].windows(2).any(|w| w == ["-vf", "scale=-2:720"]));
    assert!(variants[2].windows(2).any(|w| w == ["-c:v", "h264_nvenc"]));
    // 4) CPU có kiểm soát.
    assert!(variants
        .iter()
        .any(|v| v.windows(2).any(|w| w == ["-c:v", "libx264"])));
}

#[test]
fn transcode_arg_variants_khong_chua_bay_nguy_hiem() {
    for strategy in [
        TranscodeStrategy::Remux,
        TranscodeStrategy::RemuxWithAudio,
        TranscodeStrategy::GpuEncode,
        TranscodeStrategy::CpuEncodeBounded,
    ] {
        for encoder in [Some("h264_nvenc"), Some("h264_qsv"), Some("h264_amf"), None] {
            let variants = transcode_arg_variants(
                strategy,
                &info("av1", "opus"),
                Path::new("IN.webm"),
                Path::new("OUT.mp4"),
                4,
                encoder,
            );
            for args in &variants {
                assert!(!args.iter().any(|a| a == "-level"), "không được có -level");
                assert!(
                    !args.iter().any(|a| a == "-hwaccel_output_format"),
                    "không được có -hwaccel_output_format"
                );
                assert!(!args.iter().any(|a| a == "cuvid"), "không được có cuvid");
            }
        }
    }
}
