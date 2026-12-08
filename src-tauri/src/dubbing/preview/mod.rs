//! TSK-PERF-DROP — Pipeline "bản xem trước" (preview) cho Studio.
//!
//! Vấn đề gốc: `transcode_for_preview` chạy **đồng bộ trên main thread** với
//! `libx264` ở **độ phân giải gốc** trên **toàn bộ** file ⇒ kéo thả 1 video vào
//! timeline làm CPU 100 % và treo UI ~25 phút (file 1 giờ). Thêm nữa tên file
//! output có **nonce** ⇒ không cache ⇒ thả lại là làm lại từ đầu.
//!
//! Module này thay bằng 3 tầng:
//! 1. `probe_media_info` — ffprobe **1 lần** (rẻ) để biết codec/duration/kích thước.
//! 2. `choose_strategy` — H264+AAC ⇒ remux; codec WebView2 không phát ⇒ GPU
//!    (NVENC) trước, không có GPU ⇒ CPU **giới hạn luồng** + scale 720p;
//!    codec WebView2 **đã phát được** ⇒ KHÔNG transcode (tiết kiệm 9 phút GPU).
//! 3. Job manager nền: huỷ được (PID registry **riêng**, KHÔNG đụng job dubbing),
//!    có **cache** theo (path, size, mtime) ⇒ thả lại file cũ là cache hit.
//!
//! ⚠️ 3 bẫy ffmpeg đã vấp (đo thật trên máy này) — KHÔNG dùng lại:
//!   - `-hwaccel_output_format cuda` ⇒ exit -40 ("Error reinitializing filters").
//!   - `-level 3.0` với `h264_nvenc` ⇒ exit -22 ("Could not open encoder before EOF").
//!   - `-hwaccel cuvid` trên file AV1/WebM ⇒ exit -40.
//!
//! Lệnh đã chạy thật & thành công (6,4× realtime, GPU ~31 %, CPU ~0 %):
//!   `ffmpeg -y -hwaccel cuda -i IN -vf scale=-2:720 -c:v h264_nvenc -preset p4
//!    -profile:v baseline -pix_fmt yuv420p -c:a aac -b:a 128k -movflags +faststart OUT.mp4`

mod args;
mod cache;
mod ffmpeg;
mod gpu;
mod job;
mod media;
mod media_extract;
mod probe;
mod process;
mod strategy;
mod transcode;

pub use args::{build_transcode_args, transcode_arg_variants};
pub use cache::{cache_key_string, preview_cache_key, preview_output_path, PREVIEW_DIR_NAME};
pub use ffmpeg::parse_progress_time;
pub use gpu::gpu_encoder_available;
pub use job::{
    cancel_transcode, start_transcode, transcode_progress, wait_for_transcode, TranscodeProgress,
};
pub use media::extract_media_preview_cached;
pub use probe::{
    find_ffprobe, parse_audio_codec_json, parse_media_info_json, probe_media_info, MediaInfo,
};
pub use strategy::{
    available_cores, choose_strategy, choose_strategy_for_file, cpu_thread_budget,
    is_webview2_compatible, preview_height, TranscodeStrategy,
};

#[cfg(test)]
mod args_tests;
#[cfg(test)]
mod cache_tests;
#[cfg(test)]
mod probe_tests;
#[cfg(test)]
mod progress_tests;
#[cfg(test)]
mod strategy_tests;
