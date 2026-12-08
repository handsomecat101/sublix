//! Phát hiện encoder GPU khả dụng (cache 1 lần).

use std::process::Command;
use std::sync::OnceLock;
use tracing::{info, warn};

use crate::dubbing::find_ffmpeg;

static GPU_ENCODER: OnceLock<Option<&'static str>> = OnceLock::new();

/// Encoder GPU khả dụng: `h264_nvenc` → `h264_qsv` → `h264_amf` → `None`.
/// Chạy `ffmpeg -encoders` **một lần** rồi cache.
pub fn gpu_encoder_available() -> Option<&'static str> {
    *GPU_ENCODER.get_or_init(detect_gpu_encoder)
}

fn detect_gpu_encoder() -> Option<&'static str> {
    let out = Command::new(find_ffmpeg())
        .arg("-hide_banner")
        .arg("-encoders")
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    for encoder in ["h264_nvenc", "h264_qsv", "h264_amf"] {
        let found = text
            .lines()
            .any(|line| line.split_whitespace().any(|token| token == encoder));
        if found {
            info!("[preview] GPU encoder khả dụng: {encoder}");
            return Some(encoder);
        }
    }
    warn!("[preview] Không tìm thấy encoder GPU (nvenc/qsv/amf) ⇒ dùng CPU giới hạn luồng");
    None
}
