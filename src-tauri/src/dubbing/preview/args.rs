//! Dựng argv ffmpeg cho từng chiến lược + danh sách phương án dự phòng (hàm thuần).

use std::path::Path;

use super::probe::MediaInfo;
use super::strategy::{preview_height, TranscodeStrategy};

/// Preset hợp lệ theo encoder GPU (NVENC dùng `p4`; QSV dùng tên preset riêng;
/// AMF **không** nhận `-preset` ⇒ bỏ hẳn).
fn gpu_preset(encoder: &str) -> Option<&'static str> {
    match encoder {
        "h264_nvenc" => Some("p4"),
        "h264_qsv" => Some("veryfast"),
        _ => None,
    }
}

/// Dựng argv ffmpeg cho 1 chiến lược (hàm thuần — test được).
///
/// ⚠️ KHÔNG bao giờ thêm `-level` (h264_nvenc fail exit -22) và KHÔNG thêm
/// `-hwaccel_output_format cuda` (fail exit -40 trên file AV1/WebM).
pub fn build_transcode_args(
    strategy: TranscodeStrategy,
    info: &MediaInfo,
    input: &Path,
    out: &Path,
    threads: u32,
    gpu_encoder: Option<&str>,
) -> Vec<String> {
    let encoder = gpu_encoder.unwrap_or("h264_nvenc");
    build_args_with(
        strategy,
        info,
        input,
        out,
        threads,
        encoder,
        // Chỉ NVENC dùng hwaccel cuda (đã đo thành công). QSV/AMF: bỏ hẳn.
        encoder == "h264_nvenc",
        true,
    )
}

/// Dựng argv có 2 cờ bật/tắt: `-hwaccel cuda` và `-vf scale`.
///
/// Bật/tắt riêng là cần thiết vì `-hwaccel cuda` + `-vf scale` **có thể** fail
/// ("Impossible to convert between the formats supported by the filter ...
/// src: cuda, dst: yuv420p" ⇒ exit -40) khi ffmpeg trả khung hình ở định dạng
/// CUDA ⇒ cần phương án dự phòng không scale.
fn build_args_with(
    strategy: TranscodeStrategy,
    info: &MediaInfo,
    input: &Path,
    out: &Path,
    threads: u32,
    gpu_encoder: &str,
    use_hwaccel: bool,
    use_scale: bool,
) -> Vec<String> {
    let in_s = input.to_string_lossy().to_string();
    let out_s = out.to_string_lossy().to_string();
    // `-2` = giữ tỉ lệ, chiều ngang là số chẵn; chiều cao luôn chẵn (yêu cầu H.264).
    let scale = format!("scale=-2:{}", preview_height(info.height) & !1);

    match strategy {
        TranscodeStrategy::NotNeeded => Vec::new(),
        TranscodeStrategy::Remux => vec![
            "-y".into(),
            "-i".into(),
            in_s,
            "-c".into(),
            "copy".into(),
            "-movflags".into(),
            "+faststart".into(),
            out_s,
        ],
        TranscodeStrategy::RemuxWithAudio => vec![
            "-y".into(),
            "-i".into(),
            in_s,
            "-c:v".into(),
            "copy".into(),
            "-c:a".into(),
            "aac".into(),
            "-b:a".into(),
            "128k".into(),
            "-movflags".into(),
            "+faststart".into(),
            out_s,
        ],
        TranscodeStrategy::GpuEncode => {
            let mut args: Vec<String> = vec!["-y".into()];
            if use_hwaccel {
                args.push("-hwaccel".into());
                args.push("cuda".into());
            }
            args.push("-i".into());
            args.push(in_s);
            if use_scale {
                args.push("-vf".into());
                args.push(scale);
            }
            args.push("-c:v".into());
            args.push(gpu_encoder.to_string());
            if let Some(preset) = gpu_preset(gpu_encoder) {
                args.push("-preset".into());
                args.push(preset.to_string());
            }
            args.push("-profile:v".into());
            args.push("baseline".into());
            args.push("-pix_fmt".into());
            args.push("yuv420p".into());
            args.push("-c:a".into());
            args.push("aac".into());
            args.push("-b:a".into());
            args.push("128k".into());
            args.push("-movflags".into());
            args.push("+faststart".into());
            args.push(out_s);
            args
        }
        TranscodeStrategy::CpuEncodeBounded => vec![
            "-y".into(),
            "-i".into(),
            in_s,
            "-vf".into(),
            scale,
            "-c:v".into(),
            "libx264".into(),
            "-preset".into(),
            "veryfast".into(),
            "-crf".into(),
            "24".into(),
            "-pix_fmt".into(),
            "yuv420p".into(),
            "-c:a".into(),
            "aac".into(),
            "-b:a".into(),
            "128k".into(),
            "-threads".into(),
            threads.to_string(),
            "-movflags".into(),
            "+faststart".into(),
            out_s,
        ],
    }
}

/// Danh sách argv **dự phòng** theo thứ tự ưu tiên (hàm thuần — test được).
///
/// Vì `-hwaccel cuda` + `-vf scale` có thể fail (exit -40) trên một số file
/// (đo được: "Impossible to convert between the formats supported by the filter
/// ... src: cuda, dst: yuv420p"), mỗi lần encode thử **một phương án** cho tới
/// khi cái nào thành công. Đo thật trên máy này (file AV1 1080p):
///
/// | # | Phương án | Đo được |
/// |---|---|---|
/// | 1 | `-hwaccel cuda` + `scale=-2:720` + `h264_nvenc` | 5,67× realtime, GPU ~31 % |
/// | 2 | `-hwaccel cuda` + `h264_nvenc` (không scale) | 4,98× realtime |
/// | 3 | `h264_nvenc` + `scale=-2:720` (giải mã CPU) | 2,05× realtime |
/// | 4 | `libx264` veryfast crf 24 `-threads N` | ~4,3× realtime (CPU) |
pub fn transcode_arg_variants(
    strategy: TranscodeStrategy,
    info: &MediaInfo,
    input: &Path,
    out: &Path,
    threads: u32,
    gpu_encoder: Option<&str>,
) -> Vec<Vec<String>> {
    let encoder = gpu_encoder.unwrap_or("h264_nvenc");
    let mut variants: Vec<Vec<String>> = Vec::new();
    fn push_unique(args: Vec<String>, variants: &mut Vec<Vec<String>>) {
        if !args.is_empty() && !variants.contains(&args) {
            variants.push(args);
        }
    }

    match strategy {
        TranscodeStrategy::NotNeeded => {}
        TranscodeStrategy::Remux | TranscodeStrategy::RemuxWithAudio => {
            push_unique(
                build_transcode_args(strategy, info, input, out, threads, gpu_encoder),
                &mut variants,
            );
        }
        TranscodeStrategy::GpuEncode => {
            // 1) Nhanh nhất: giải mã CUDA + scale + encode NVENC (đã đo 5,67×).
            push_unique(
                build_args_with(strategy, info, input, out, threads, encoder, true, true),
                &mut variants,
            );
            // 2) CUDA + NVENC nhưng KHÔNG scale (tránh lỗi filter CUDA→yuv420p).
            push_unique(
                build_args_with(strategy, info, input, out, threads, encoder, true, false),
                &mut variants,
            );
            // 3) Encode GPU / giải mã CPU (bỏ -hwaccel) + scale.
            push_unique(
                build_args_with(strategy, info, input, out, threads, encoder, false, true),
                &mut variants,
            );
            // 4) CPU có kiểm soát (chậm hơn GPU nhưng vẫn nhanh hơn bản cũ nhiều).
            push_unique(
                build_transcode_args(
                    TranscodeStrategy::CpuEncodeBounded,
                    info,
                    input,
                    out,
                    threads,
                    None,
                ),
                &mut variants,
            );
        }
        TranscodeStrategy::CpuEncodeBounded => {
            push_unique(
                build_transcode_args(strategy, info, input, out, threads, None),
                &mut variants,
            );
        }
    }
    variants
}
