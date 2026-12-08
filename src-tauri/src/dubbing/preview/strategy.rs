//! Chọn chiến lược phát preview + ngân sách luồng CPU (hàm thuần).

use super::probe::MediaInfo;

/// Số luồng CPU tối đa cho nhánh encode CPU (tránh chiếm hết máy).
const MAX_CPU_THREADS: u32 = 8;
/// Chiều cao mục tiêu của bản xem trước (720p là đủ, nhẹ hơn nhiều).
const PREVIEW_MAX_HEIGHT: u32 = 720;

/// Cách xử lý 1 file media để phát trong WebView2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscodeStrategy {
    /// Không cần transcode (không có video, hoặc WebView2 phát native được).
    NotNeeded,
    /// Copy nguyên stream (h264 + aac/mp3) sang mp4.
    Remux,
    /// Copy video, encode lại audio thành aac.
    RemuxWithAudio,
    /// Encode bằng GPU (NVENC/QSV/AMF).
    GpuEncode,
    /// Encode bằng CPU nhưng **giới hạn luồng** + scale 720p.
    CpuEncodeBounded,
}

/// Chọn chiến lược theo codec + container (hàm thuần).
///
/// - Không có stream video ⇒ `NotNeeded`.
/// - Codec **và** container đều phát được trên WebView2 (`h264/avc1/vp8/vp9/av1`
///   trong `mp4/m4v/mov/webm`) ⇒ `NotNeeded` (phát native, tiết kiệm 6–13 phút GPU!).
/// - `h264`/`avc1` + `aac`/`mp3` ⇒ `Remux`; `h264`/`avc1` + audio khác ⇒ `RemuxWithAudio`.
/// - Codec lạ (`av1`/`hevc`/`vp9`/`vp8`/`mpeg4`/`vc1`…) ⇒ `GpuEncode` nếu có GPU,
///   không thì `CpuEncodeBounded`.
pub fn choose_strategy(info: &MediaInfo, gpu_available: bool) -> TranscodeStrategy {
    let video = info.video_codec.trim().to_ascii_lowercase();
    if video.is_empty() {
        return TranscodeStrategy::NotNeeded;
    }
    // WebView2 phát được native ⇒ KHÔNG transcode.
    if is_webview2_compatible(&video, &info.container_ext) {
        return TranscodeStrategy::NotNeeded;
    }
    if video == "h264" || video == "avc1" {
        let audio = info.audio_codec.trim().to_ascii_lowercase();
        return if audio == "aac" || audio == "mp3" {
            TranscodeStrategy::Remux
        } else {
            TranscodeStrategy::RemuxWithAudio
        };
    }
    // Codec lạ (av1/hevc/vp9/vp8/mpeg4/vc1/...) ⇒ phải encode lại.
    if gpu_available {
        TranscodeStrategy::GpuEncode
    } else {
        TranscodeStrategy::CpuEncodeBounded
    }
}

/// Chiến lược có xét **container** tường minh (tiện cho test + cho code cũ).
pub fn choose_strategy_for_file(
    info: &MediaInfo,
    extension: &str,
    gpu_available: bool,
) -> TranscodeStrategy {
    let mut probe = info.clone();
    probe.container_ext = extension
        .trim()
        .trim_start_matches('.')
        .to_ascii_lowercase();
    choose_strategy(&probe, gpu_available)
}

/// WebView2/Chromium phát được codec nào trong container nào.
/// (1) codec ∈ h264|avc1|vp8|vp9|av1 **và** (2) container ∈ mp4|m4v|mov|webm.
pub fn is_webview2_compatible(video_codec: &str, extension: &str) -> bool {
    let codec = video_codec.trim().to_ascii_lowercase();
    let ext = extension.trim().trim_start_matches('.').to_ascii_lowercase();
    let codec_ok = matches!(codec.as_str(), "h264" | "avc1" | "vp8" | "vp9" | "av1");
    let container_ok = matches!(ext.as_str(), "mp4" | "m4v" | "mov" | "webm");
    codec_ok && container_ok
}

/// Ngân sách luồng CPU: `max(2, min(8, cores / 4))`.
pub fn cpu_thread_budget(cores: u32) -> u32 {
    (cores / 4).clamp(2, MAX_CPU_THREADS)
}

/// Chiều cao mục tiêu của bản xem trước (≤ 720, không upscale).
pub fn preview_height(src_height: u32) -> u32 {
    if src_height == 0 {
        PREVIEW_MAX_HEIGHT
    } else {
        src_height.min(PREVIEW_MAX_HEIGHT)
    }
}

/// Số core logic của máy (fallback 4 nếu không đọc được).
pub fn available_cores() -> u32 {
    std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(4)
}
