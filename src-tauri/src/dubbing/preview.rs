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

use anyhow::{Context, Result};
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tracing::{error, info, warn};

use super::{extract_audio_peaks, find_ffmpeg, FilmstripThumb, MediaPreviewPayload};

/// Tên folder cache preview trong `%TEMP%`.
pub const PREVIEW_DIR_NAME: &str = "sublix_preview";
/// Số entry tối đa của cache media-preview (LRU).
const MEDIA_PREVIEW_CACHE_MAX: usize = 8;
/// Số luồng CPU tối đa cho nhánh encode CPU (tránh chiếm hết máy).
const MAX_CPU_THREADS: u32 = 8;
/// Chiều cao mục tiêu của bản xem trước (720p là đủ, nhẹ hơn nhiều).
const PREVIEW_MAX_HEIGHT: u32 = 720;

// ===========================================================================
// 1. PROBE MEDIA (ffprobe) — rẻ, chạy 1 lần
// ===========================================================================

/// Thông tin media tối thiểu, đủ để chọn chiến lược preview.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MediaInfo {
    pub duration_s: f64,
    pub width: u32,
    pub height: u32,
    pub video_codec: String,
    pub audio_codec: String,
    /// Đuôi file (không có dấu chấm). Rỗng = chưa biết ⇒ coi như KHÔNG tương thích
    /// ⇒ vẫn phải encode (an toàn).
    #[serde(default)]
    pub container_ext: String,
}

/// Tìm ffprobe (cùng thư mục với ffmpeg của app, không thì dùng PATH).
pub fn find_ffprobe() -> PathBuf {
    let name = if cfg!(windows) { "ffprobe.exe" } else { "ffprobe" };
    let p = find_ffmpeg().with_file_name(name);
    if p.exists() {
        return p;
    }
    PathBuf::from("ffprobe")
}

/// Probe codec/kích thước/duration. Trả `None` khi ffprobe lỗi hoặc JSON hỏng.
pub fn probe_media_info(path: &Path) -> Option<MediaInfo> {
    let ffprobe = find_ffprobe();
    let out = Command::new(&ffprobe)
        .arg("-v")
        .arg("error")
        .arg("-select_streams")
        .arg("v:0")
        .arg("-show_entries")
        .arg("stream=codec_name,width,height")
        .arg("-show_entries")
        .arg("format=duration")
        .arg("-of")
        .arg("json")
        .arg(path)
        .output()
        .ok()?;
    if !out.status.success() {
        warn!("[preview] ffprobe thất bại cho {}", path.display());
        return None;
    }
    let mut info = parse_media_info_json(&String::from_utf8_lossy(&out.stdout))?;
    info.audio_codec = probe_audio_codec(&ffprobe, path);
    info.container_ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .trim_start_matches('.')
        .to_ascii_lowercase();
    Some(info)
}

/// Probe riêng stream audio đầu tiên (không chạm video).
fn probe_audio_codec(ffprobe: &Path, path: &Path) -> String {
    let out = match Command::new(ffprobe)
        .arg("-v")
        .arg("error")
        .arg("-select_streams")
        .arg("a:0")
        .arg("-show_entries")
        .arg("stream=codec_name")
        .arg("-of")
        .arg("json")
        .arg(path)
        .output()
    {
        Ok(o) => o,
        Err(_) => return String::new(),
    };
    if !out.status.success() {
        return String::new();
    }
    parse_audio_codec_json(&String::from_utf8_lossy(&out.stdout)).unwrap_or_default()
}

#[derive(Debug, Default, Deserialize)]
struct FfprobeStream {
    #[serde(default)]
    codec_name: Option<String>,
    #[serde(default)]
    width: Option<u32>,
    #[serde(default)]
    height: Option<u32>,
}

#[derive(Debug, Default, Deserialize)]
struct FfprobeFormat {
    #[serde(default)]
    duration: Option<serde_json::Value>,
}

#[derive(Debug, Default, Deserialize)]
struct FfprobeJson {
    #[serde(default)]
    streams: Vec<FfprobeStream>,
    #[serde(default)]
    format: Option<FfprobeFormat>,
}

/// Parse JSON ffprobe (hàm thuần — test được).
/// JSON hỏng ⇒ `None`. JSON hợp lệ nhưng không có stream video ⇒ `video_codec` rỗng.
pub fn parse_media_info_json(json: &str) -> Option<MediaInfo> {
    let parsed: FfprobeJson = serde_json::from_str(json).ok()?;
    let stream = parsed.streams.first();
    let duration_s = parsed
        .format
        .as_ref()
        .map(|f| json_number_to_f64(f.duration.as_ref()))
        .unwrap_or(0.0);
    Some(MediaInfo {
        duration_s,
        width: stream.and_then(|s| s.width).unwrap_or(0),
        height: stream.and_then(|s| s.height).unwrap_or(0),
        video_codec: stream
            .and_then(|s| s.codec_name.clone())
            .unwrap_or_default(),
        audio_codec: String::new(),
        container_ext: String::new(),
    })
}

/// Parse JSON ffprobe cho stream audio (hàm thuần — test được).
pub fn parse_audio_codec_json(json: &str) -> Option<String> {
    let parsed: FfprobeJson = serde_json::from_str(json).ok()?;
    parsed
        .streams
        .first()
        .and_then(|s| s.codec_name.clone())
}

/// ffprobe trả duration dạng chuỗi ("3370.123456") hoặc số tuỳ phiên bản.
fn json_number_to_f64(v: Option<&serde_json::Value>) -> f64 {
    match v {
        Some(serde_json::Value::String(s)) => s.trim().parse::<f64>().unwrap_or(0.0),
        Some(serde_json::Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        _ => 0.0,
    }
}

// ===========================================================================
// 2. CHIẾN LƯỢC + NGÂN SÁCH LUỒNG (hàm thuần — test được)
// ===========================================================================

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

// ===========================================================================
// 3. DỰNG ARGV FFMPEG (hàm thuần — test được)
// ===========================================================================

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

// ===========================================================================
// 4. PHÁT HIỆN ENCODER GPU (cache 1 lần)
// ===========================================================================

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

// ===========================================================================
// 5. CACHE KEY + ĐƯỜNG DẪN OUTPUT
// ===========================================================================

/// Cache key = (đường dẫn, size, mtime). `None` khi đọc metadata lỗi.
pub fn preview_cache_key(path: &Path) -> Option<(String, u64, u64)> {
    let meta = fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Some((path.to_string_lossy().to_string(), meta.len(), mtime))
}

/// Khoá cache dạng chuỗi để so sánh nhanh.
pub fn cache_key_string(path: &str, size: u64, mtime: u64) -> String {
    format!("{path}|{size}|{mtime}")
}

/// Tên file output **có cache** (KHÔNG nonce): `{stem}_{size}_{mtime}.mp4`.
pub fn preview_output_path(path: &Path, size: u64, mtime: u64) -> PathBuf {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("preview")
        .chars()
        .take(32)
        .collect::<String>();
    std::env::temp_dir()
        .join(PREVIEW_DIR_NAME)
        .join(format!("{stem}_{size}_{mtime}.mp4"))
}

// ===========================================================================
// 6. JOB MANAGER: nền, huỷ được, single-flight, có cache
// ===========================================================================

/// Trạng thái job transcode (payload cho frontend).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscodeProgress {
    /// "running" | "done" | "cancelled" | "error"
    pub state: String,
    /// 0.0 ..= 100.0
    pub percent: f32,
    pub input_path: String,
    pub output_path: Option<String>,
}

struct TranscodeJob {
    id: u64,
    key: String,
    input_path: String,
    output_path: Option<String>,
    state: String,
    percent: f32,
    pid: u32,
    cancel: Arc<AtomicBool>,
}

static JOB_ID_SEQ: AtomicU64 = AtomicU64::new(1);
static JOB: LazyLock<Mutex<Option<TranscodeJob>>> = LazyLock::new(|| Mutex::new(None));
/// Số job transcode đang chạy (để chờ job cũ thoát trước khi spawn job mới).
static RUNNING_JOBS: AtomicU64 = AtomicU64::new(0);
/// PID tiến trình con của **phần trích xuất media** (peaks/filmstrip).
///
/// ⚠️ Registry RIÊNG, cố ý KHÔNG dùng `dubbing::ACTIVE_CHILD_PID`: huỷ bản xem
/// trước không được giết job dubbing đang chạy (và ngược lại).
static PREVIEW_CHILD_PID: AtomicU32 = AtomicU32::new(0);

/// Bắt đầu (hoặc tái sử dụng) 1 job transcode preview. Trả về đường dẫn output.
///
/// - File output đã tồn tại ⇒ **cache hit**, KHÔNG spawn ffmpeg.
/// - Job đang chạy cho **cùng** key ⇒ single-flight, trả cùng đường dẫn.
/// - Job đang chạy cho **key khác** ⇒ huỷ job cũ (kill tiến trình con) rồi mới chạy.
pub fn start_transcode(input_path: &str) -> Result<String, String> {
    let input = Path::new(input_path);
    if !input.exists() {
        return Err(format!("Input file not found: {input_path}"));
    }
    let (key_path, size, mtime) = preview_cache_key(input)
        .ok_or_else(|| format!("Không đọc được metadata file: {input_path}"))?;
    let key = cache_key_string(&key_path, size, mtime);
    let out_path = preview_output_path(input, size, mtime);
    let out_str = out_path.to_string_lossy().to_string();

    // 1) CACHE HIT — file output đã tồn tại (size > 0) ⇒ không spawn ffmpeg.
    if let Ok(meta) = fs::metadata(&out_path) {
        if meta.len() > 0 {
            info!("[preview] cache hit: {out_str}");
            // Nếu đang có job cho file KHÁC ⇒ huỷ nó (không để 2 ffmpeg chạy song song).
            if let Ok(mut guard) = JOB.lock() {
                if let Some(job) = guard.as_mut() {
                    if job.key != key && job.state == "running" {
                        cancel_job(job);
                    }
                }
            }
            mark_job_done(&key, input_path, &out_str);
            return Ok(out_str);
        }
    }

    // 2) SINGLE-FLIGHT / huỷ job khác.
    {
        let mut guard = JOB
            .lock()
            .map_err(|_| "[preview] job lock poisoned".to_string())?;
        if let Some(job) = guard.as_mut() {
            if job.key == key {
                info!("[preview] single-flight: job đang chạy cho cùng file");
                return Ok(out_str);
            }
            cancel_job(job);
        }
    }
    // Chờ job cũ thoát (ngắn) để không chạy 2 ffmpeg cùng lúc trên máy.
    wait_no_running_jobs(Duration::from_secs(5));

    // 3) Đăng ký job mới + chạy nền.
    let id = JOB_ID_SEQ.fetch_add(1, Ordering::SeqCst);
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut guard = JOB
            .lock()
            .map_err(|_| "[preview] job lock poisoned".to_string())?;
        *guard = Some(TranscodeJob {
            id,
            key: key.clone(),
            input_path: input_path.to_string(),
            output_path: Some(out_str.clone()),
            state: "running".to_string(),
            percent: 0.0,
            pid: 0,
            cancel: cancel.clone(),
        });
    }

    let input_owned = input.to_path_buf();
    let out_owned = out_path.clone();
    std::thread::Builder::new()
        .name("sublix-transcode".to_string())
        .spawn(move || run_transcode_job(id, input_owned, out_owned, cancel))
        .map_err(|e| format!("Không spawn được thread transcode: {e}"))?;

    Ok(out_str)
}

/// Chờ job transcode hiện tại kết thúc; trả đường dẫn output khi "done".
pub fn wait_for_transcode(timeout: Duration) -> Result<String, String> {
    let start = Instant::now();
    loop {
        let snapshot = {
            let guard = JOB
                .lock()
                .map_err(|_| "[preview] job lock poisoned".to_string())?;
            guard.as_ref().map(|j| (j.state.clone(), j.output_path.clone()))
        };
        match snapshot {
            Some((state, out)) if state != "running" => {
                return match state.as_str() {
                    "done" => out.ok_or_else(|| "[preview] job xong nhưng thiếu file output".to_string()),
                    "cancelled" => Err("[preview] Transcode đã bị huỷ".to_string()),
                    other => Err(format!("[preview] Transcode thất bại (state={other})")),
                };
            }
            Some(_) => {}
            None => return Err("[preview] Không có job transcode nào".to_string()),
        }
        if start.elapsed() > timeout {
            return Err("[preview] Transcode quá thời gian cho phép".to_string());
        }
        std::thread::sleep(Duration::from_millis(120));
    }
}

/// Huỷ job transcode preview đang chạy (và tiến trình trích xuất media).
pub fn cancel_transcode() -> bool {
    let mut cancelled = false;
    if let Ok(mut guard) = JOB.lock() {
        if let Some(job) = guard.as_mut() {
            if job.state == "running" {
                cancel_job(job);
                cancelled = true;
            }
        }
    }
    let pid = PREVIEW_CHILD_PID.load(Ordering::SeqCst);
    if pid > 0 {
        kill_pid_tree(pid);
        cancelled = true;
    }
    if let Ok(map) = MEDIA_INFLIGHT.lock() {
        for flight in map.values() {
            flight.cancel.store(true, Ordering::SeqCst);
        }
    }
    if cancelled {
        info!("[preview] Đã huỷ job preview");
    }
    cancelled
}

/// Trạng thái job transcode hiện tại (None nếu chưa có job nào).
pub fn transcode_progress() -> Option<TranscodeProgress> {
    let guard = JOB.lock().ok()?;
    let job = guard.as_ref()?;
    Some(TranscodeProgress {
        state: job.state.clone(),
        percent: job.percent,
        input_path: job.input_path.clone(),
        output_path: job.output_path.clone(),
    })
}

fn cancel_job(job: &mut TranscodeJob) {
    job.cancel.store(true, Ordering::SeqCst);
    if job.pid > 0 {
        kill_pid_tree(job.pid);
    }
    job.state = "cancelled".to_string();
}

fn mark_job_done(key: &str, input_path: &str, output_path: &str) {
    if let Ok(mut guard) = JOB.lock() {
        *guard = Some(TranscodeJob {
            id: JOB_ID_SEQ.fetch_add(1, Ordering::SeqCst),
            key: key.to_string(),
            input_path: input_path.to_string(),
            output_path: Some(output_path.to_string()),
            state: "done".to_string(),
            percent: 100.0,
            pid: 0,
            cancel: Arc::new(AtomicBool::new(false)),
        });
    }
}

/// Cập nhật job nếu `id` vẫn là job hiện hành (tránh job cũ ghi đè job mới).
fn update_job<F: FnOnce(&mut TranscodeJob)>(id: u64, f: F) {
    if let Ok(mut guard) = JOB.lock() {
        if let Some(job) = guard.as_mut() {
            if job.id == id {
                f(job);
            }
        }
    }
}

fn wait_no_running_jobs(timeout: Duration) {
    let start = Instant::now();
    while RUNNING_JOBS.load(Ordering::SeqCst) > 0 && start.elapsed() < timeout {
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Kill 1 tiến trình con + cây tiến trình (Windows: taskkill /T /F).
fn kill_pid_tree(pid: u32) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
    }
}

// ===========================================================================
// 7. THỰC THI TRANSCODE (thread nền)
// ===========================================================================

fn run_transcode_job(id: u64, input: PathBuf, out: PathBuf, cancel: Arc<AtomicBool>) {
    RUNNING_JOBS.fetch_add(1, Ordering::SeqCst);
    let result = transcode_inner(id, &input, &out, &cancel);
    match result {
        Ok(final_path) => {
            info!("[preview] transcode xong: {final_path}");
            update_job(id, |job| {
                job.state = "done".to_string();
                job.percent = 100.0;
                job.output_path = Some(final_path);
                job.pid = 0;
            });
        }
        Err(err) => {
            if cancel.load(Ordering::SeqCst) {
                info!("[preview] transcode đã bị huỷ");
                update_job(id, |job| {
                    job.state = "cancelled".to_string();
                    job.pid = 0;
                });
            } else {
                error!("[preview] transcode thất bại: {err}");
                update_job(id, |job| {
                    job.state = "error".to_string();
                    job.pid = 0;
                });
            }
        }
    }
    RUNNING_JOBS.fetch_sub(1, Ordering::SeqCst);
}

fn transcode_inner(
    id: u64,
    input: &Path,
    out: &Path,
    cancel: &Arc<AtomicBool>,
) -> Result<String> {
    let ext = input
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_string();
    let probed = probe_media_info(input);
    let probe_failed = probed.is_none();
    let info = probed.unwrap_or_else(|| {
        warn!(
            "[preview] ffprobe không đọc được {} ⇒ dùng mặc định",
            input.display()
        );
        MediaInfo {
            duration_s: 0.0,
            width: 0,
            height: 0,
            video_codec: String::new(),
            audio_codec: String::new(),
            container_ext: String::new(),
        }
    });
    let gpu = gpu_encoder_available();
    let mut strategy = choose_strategy_for_file(&info, &ext, gpu.is_some());
    if probe_failed {
        // Probe lỗi ⇒ không biết codec: ưu tiên GPU (nhanh), fallback CPU.
        strategy = if gpu.is_some() {
            TranscodeStrategy::GpuEncode
        } else {
            TranscodeStrategy::CpuEncodeBounded
        };
    }

    if strategy == TranscodeStrategy::NotNeeded {
        // WebView2 phát được native ⇒ KHÔNG transcode (tiết kiệm 6–13 phút GPU).
        let native = input.to_string_lossy().to_string();
        info!("[preview] không cần transcode (phát native): {native}");
        return Ok(native);
    }

    if let Some(parent) = out.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let threads = cpu_thread_budget(available_cores());
    let variants = transcode_arg_variants(strategy, &info, input, out, threads, gpu);
    if variants.is_empty() {
        anyhow::bail!("Không có phương án encode nào khả dụng cho {}", input.display());
    }

    // Thử từng phương án theo thứ tự ưu tiên, dừng khi cái nào thành công.
    let mut last_err: Option<anyhow::Error> = None;
    for (idx, args) in variants.iter().enumerate() {
        match run_ffmpeg_transcode(id, args, out, info.duration_s, cancel) {
            Ok(()) => return Ok(out.to_string_lossy().to_string()),
            Err(err) => {
                if cancel.load(Ordering::SeqCst) {
                    return Err(err);
                }
                warn!(
                    "[preview] phương án {}/{} thất bại: {err:#} ⇒ thử phương án tiếp theo",
                    idx + 1,
                    variants.len()
                );
                last_err = Some(err);
            }
        }
    }
    Err(last_err.unwrap_or_else(|| anyhow::anyhow!("Transcode thất bại")))
}

/// Chạy ffmpeg 1 lần (ghi ra file tạm rồi đổi tên sang tên cache khi xong).
fn run_ffmpeg_transcode(
    id: u64,
    args: &[String],
    out: &Path,
    duration_s: f64,
    cancel: &Arc<AtomicBool>,
) -> Result<()> {
    // Ghi ra file tạm để file cache không bị "xem như đã xong" khi job bị huỷ.
    let tmp_out = out.with_file_name(format!(
        "{}.tmp{}.mp4",
        out.file_stem().and_then(|s| s.to_str()).unwrap_or("preview"),
        id
    ));
    let log_path = tmp_out.with_extension("ffmpeg.log");
    let _ = fs::remove_file(&tmp_out);

    let mut argv: Vec<String> = vec![
        "-hide_banner".to_string(),
        "-nostats".to_string(),
        "-progress".to_string(),
        "pipe:1".to_string(),
    ];
    argv.extend(args.iter().cloned());
    // Thay output cuối cùng bằng file tạm.
    if let Some(last) = argv.last_mut() {
        *last = tmp_out.to_string_lossy().to_string();
    }

    // Đã bị huỷ trước khi spawn ⇒ không gọi ffmpeg nữa.
    if cancel.load(Ordering::SeqCst) {
        anyhow::bail!("Đã dừng tiến trình theo yêu cầu của bạn.");
    }

    let ffmpeg = find_ffmpeg();
    let mut cmd = Command::new(&ffmpeg);
    cmd.args(&argv);
    cmd.stdout(Stdio::piped());
    match fs::File::create(&log_path) {
        Ok(file) => {
            cmd.stderr(Stdio::from(file));
        }
        Err(_) => {
            cmd.stderr(Stdio::null());
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .context("Không khởi chạy được ffmpeg (thiếu file ffmpeg?)")?;
    let pid = child.id();
    update_job(id, |job| job.pid = pid);

    // Đọc stdout (-progress pipe:1) để tính % hoàn thành.
    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            let line = match line {
                Ok(l) => l,
                Err(_) => break,
            };
            if cancel.load(Ordering::SeqCst) {
                // Giết ngay (phòng khi lệnh huỷ tới muộn, chưa kịp kill PID).
                kill_pid_tree(pid);
                break;
            }
            if let Some(seconds) = parse_progress_time(&line) {
                let percent = if duration_s > 0.0 {
                    ((seconds / duration_s) * 100.0).clamp(0.0, 99.0)
                } else {
                    0.0
                };
                update_job(id, |job| job.percent = percent as f32);
            }
        }
    }

    let status = child
        .wait()
        .context("Không chờ được tiến trình ffmpeg")?;
    update_job(id, |job| job.pid = 0);

    if cancel.load(Ordering::SeqCst) {
        let _ = fs::remove_file(&tmp_out);
        anyhow::bail!("Đã dừng tiến trình theo yêu cầu của bạn.");
    }
    if !status.success() {
        let tail = read_log_tail(&log_path, 6);
        let _ = fs::remove_file(&tmp_out);
        anyhow::bail!(
            "ffmpeg thất bại (exit {:?}){}\n{}",
            status.code(),
            if tail.is_empty() { "" } else { ": " },
            tail
        );
    }

    // ⚠️ Đo được: lệnh fail VẪN tạo ra file 0 byte ⇒ chỉ kiểm exit code/exists
    // là sẽ trả về file rỗng ⇒ WebView2 không phát được ⇒ đúng triệu chứng PO.
    // ⇒ Bắt buộc kiểm tra size > 0.
    let written = fs::metadata(&tmp_out).map(|m| m.len()).unwrap_or(0);
    if written == 0 {
        let tail = read_log_tail(&log_path, 6);
        let _ = fs::remove_file(&tmp_out);
        anyhow::bail!(
            "ffmpeg không ghi ra video (file 0 byte){}\n{}",
            if tail.is_empty() { "" } else { ": " },
            tail
        );
    }

    // Đổi tên file tạm → tên cache (xoá bản cũ trước vì Windows rename không ghi đè).
    if out.exists() {
        let _ = fs::remove_file(out);
    }
    fs::rename(&tmp_out, out).with_context(|| {
        format!(
            "Không đổi tên được file preview tạm {} → {}",
            tmp_out.display(),
            out.display()
        )
    })?;
    let _ = fs::remove_file(&log_path);
    Ok(())
}

/// Parse 1 dòng `-progress` của ffmpeg ⇒ thời gian đã encode (giây).
/// `out_time` = HH:MM:SS.micro; `out_time_us` = micro giây (ffmpeg hay đặt tên
/// `out_time_ms` nhưng thực tế là micro giây ⇒ dùng `out_time`/`out_time_us`).
pub fn parse_progress_time(line: &str) -> Option<f64> {
    let line = line.trim();
    if let Some(v) = line.strip_prefix("out_time=") {
        return parse_hhmmss(v);
    }
    if let Some(v) = line.strip_prefix("out_time_us=") {
        return v.trim().parse::<f64>().ok().map(|us| us / 1_000_000.0);
    }
    None
}

fn parse_hhmmss(value: &str) -> Option<f64> {
    let mut parts = value.trim().split(':');
    let hours: f64 = parts.next()?.trim().parse().ok()?;
    let minutes: f64 = parts.next()?.trim().parse().ok()?;
    let seconds: f64 = parts.next()?.trim().parse().ok()?;
    Some(hours * 3600.0 + minutes * 60.0 + seconds)
}

fn read_log_tail(path: &Path, lines: usize) -> String {
    let content = fs::read_to_string(path).unwrap_or_default();
    let tail: Vec<&str> = content.lines().rev().take(lines).collect();
    tail.into_iter()
        .rev()
        .collect::<Vec<&str>>()
        .join(" | ")
}

// ===========================================================================
// 8. MEDIA PREVIEW (peaks + filmstrip): cache LRU + single-flight
// ===========================================================================

struct Inflight {
    result: Mutex<Option<Result<MediaPreviewPayload, String>>>,
    cv: Condvar,
    cancel: Arc<AtomicBool>,
}

static MEDIA_CACHE: LazyLock<Mutex<Vec<(String, MediaPreviewPayload)>>> =
    LazyLock::new(|| Mutex::new(Vec::new()));
static MEDIA_INFLIGHT: LazyLock<Mutex<HashMap<String, Arc<Inflight>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Trích xuất peaks + filmstrip, có cache LRU + single-flight.
///
/// `duration_sec = None` ⇒ tự probe duration ⇒ trả về **cả** peaks **và**
/// filmstrip trong **1 lần gọi** (trước đây lần 1 không có filmstrip, lần 2 phải
/// chạy lại ⇒ giải mã audio 2 lần).
pub fn extract_media_preview_cached(
    input_path: &str,
    duration_sec: Option<f64>,
) -> Result<MediaPreviewPayload> {
    let input = Path::new(input_path);
    if !input.exists() {
        return Err(anyhow::anyhow!("File không tồn tại: {}", input_path));
    }
    let (key_path, size, mtime) = preview_cache_key(input)
        .ok_or_else(|| anyhow::anyhow!("Không đọc được metadata file: {}", input_path))?;
    let key = cache_key_string(&key_path, size, mtime);

    // 1) Cache hit (LRU 8 entry).
    if let Some(payload) = cache_get(&key) {
        info!("[preview] media preview cache hit: {key}");
        return Ok(payload);
    }

    // 2) Single-flight: cùng key đang chạy ⇒ chờ, KHÔNG spawn thêm bộ ffmpeg.
    let (flight, owner) = {
        // `unwrap_or_else(|e| e.into_inner())` thay cho `?`: không panic khi lock
        // bị poisoned (production code không dùng `unwrap()`).
        let mut map = MEDIA_INFLIGHT.lock().unwrap_or_else(|e| e.into_inner());
        match map.get(&key) {
            Some(existing) => (existing.clone(), false),
            None => {
                // File mới ⇒ huỷ job preview cũ (không chạy 2 bộ ffmpeg song song).
                for (other_key, other) in map.iter() {
                    if other_key != &key {
                        other.cancel.store(true, Ordering::SeqCst);
                    }
                }
                let created = Arc::new(Inflight {
                    result: Mutex::new(None),
                    cv: Condvar::new(),
                    cancel: Arc::new(AtomicBool::new(false)),
                });
                map.insert(key.clone(), created.clone());
                (created, true)
            }
        }
    };

    if !owner {
        let deadline = Instant::now() + Duration::from_secs(180);
        let mut guard = flight.result.lock().unwrap_or_else(|e| e.into_inner());
        while guard.is_none() {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            let wait_for = remaining.min(Duration::from_millis(500));
            match flight.cv.wait_timeout(guard, wait_for) {
                Ok((g, _)) => guard = g,
                Err(poisoned) => {
                    guard = poisoned.into_inner().0;
                    break;
                }
            }
        }
        return match guard.as_ref() {
            Some(Ok(payload)) => Ok(payload.clone()),
            Some(Err(err)) => Err(anyhow::anyhow!("{err}")),
            None => Ok(MediaPreviewPayload {
                peaks: Vec::new(),
                filmstrip_thumbs: Vec::new(),
            }),
        };
    }

    // 3) Chủ job: chạy việc nặng.
    let outcome = compute_media_preview(&key, input, duration_sec, &flight.cancel);
    {
        let mut guard = flight.result.lock().unwrap_or_else(|e| e.into_inner());
        *guard = Some(outcome.clone());
    }
    flight.cv.notify_all();
    if let Ok(mut map) = MEDIA_INFLIGHT.lock() {
        map.remove(&key);
    }
    outcome.map_err(|e| anyhow::anyhow!("{e}"))
}

/// Phần nặng: giải mã audio (peaks) + seek 10 khung hình (filmstrip).
fn compute_media_preview(
    key: &str,
    input: &Path,
    duration_sec: Option<f64>,
    cancel: &Arc<AtomicBool>,
) -> Result<MediaPreviewPayload, String> {
    let ffmpeg_bin = find_ffmpeg();
    let duration = match duration_sec {
        Some(d) if d > 0.0 => d,
        _ => probe_media_info(input)
            .map(|i| i.duration_s)
            .filter(|d| *d > 0.0)
            .unwrap_or(0.0),
    };

    let temp_dir = std::env::temp_dir().join(format!("sublix_prev_{}", unique_id()));
    fs::create_dir_all(&temp_dir).map_err(|e| e.to_string())?;
    let temp_wav = temp_dir.join("preview.wav");

    // Sóng âm: CHỈ giải mã audio (`-map 0:a:0?` để không đụng stream khác).
    // TUYỆT ĐỐI không giải mã video.
    let mut extract_cmd = Command::new(&ffmpeg_bin);
    extract_cmd
        .arg("-y")
        .arg("-i")
        .arg(input)
        .arg("-map")
        .arg("0:a:0?")
        .arg("-vn")
        .arg("-ar")
        .arg("8000")
        .arg("-ac")
        .arg("1")
        .arg("-c:a")
        .arg("pcm_s16le")
        .arg(&temp_wav);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        extract_cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let status = run_preview_child(extract_cmd, cancel).map_err(|e| e.to_string())?;
    let peaks = if status.success() && temp_wav.exists() {
        extract_audio_peaks(&temp_wav, 800).unwrap_or_default()
    } else {
        Vec::new()
    };
    let _ = fs::remove_file(&temp_wav);

    if cancel.load(Ordering::SeqCst) {
        let _ = fs::remove_dir_all(&temp_dir);
        return Err("Đã dừng tiến trình theo yêu cầu của bạn.".to_string());
    }

    // Filmstrip: seek (`-ss` trước `-i`) + `-frames:v 1` — KHÔNG dùng `fps=1/N`
    // (bản cũ giải mã cả video ⇒ ~35 phút với file 1 giờ).
    let filmstrip_thumbs = if duration > 0.0 {
        extract_preview_filmstrip(&ffmpeg_bin, input, duration, 10, cancel)
    } else {
        Vec::new()
    };

    let _ = fs::remove_dir_all(&temp_dir);
    let payload = MediaPreviewPayload {
        peaks,
        filmstrip_thumbs,
    };
    cache_put(key, payload.clone());
    Ok(payload)
}

fn cache_get(key: &str) -> Option<MediaPreviewPayload> {
    let mut cache = MEDIA_CACHE.lock().ok()?;
    let index = cache.iter().position(|(k, _)| k == key)?;
    let entry = cache.remove(index);
    let payload = entry.1.clone();
    cache.push(entry);
    Some(payload)
}

fn cache_put(key: &str, payload: MediaPreviewPayload) {
    if let Ok(mut cache) = MEDIA_CACHE.lock() {
        cache.retain(|(k, _)| k != key);
        cache.push((key.to_string(), payload));
        while cache.len() > MEDIA_PREVIEW_CACHE_MAX {
            cache.remove(0);
        }
    }
}

/// Chạy 1 tiến trình con ffmpeg cho phần preview, có huỷ được (PID riêng).
fn run_preview_child(
    mut cmd: Command,
    cancel: &AtomicBool,
) -> Result<std::process::ExitStatus> {
    let mut child = cmd
        .spawn()
        .context("Không thể khởi chạy tiến trình con (ffmpeg)")?;
    let pid = child.id();
    PREVIEW_CHILD_PID.store(pid, Ordering::SeqCst);
    loop {
        if cancel.load(Ordering::SeqCst) {
            PREVIEW_CHILD_PID.compare_exchange(pid, 0, Ordering::SeqCst, Ordering::SeqCst).ok();
            kill_pid_tree(pid);
            let _ = child.wait();
            anyhow::bail!("Đã dừng tiến trình theo yêu cầu của bạn.");
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                PREVIEW_CHILD_PID
                    .compare_exchange(pid, 0, Ordering::SeqCst, Ordering::SeqCst)
                    .ok();
                return Ok(status);
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(80)),
            Err(err) => {
                PREVIEW_CHILD_PID
                    .compare_exchange(pid, 0, Ordering::SeqCst, Ordering::SeqCst)
                    .ok();
                return Err(anyhow::anyhow!("Lỗi chờ tiến trình con: {err}"));
            }
        }
    }
}

/// Filmstrip bằng seek nhanh (mỗi mốc chỉ giải mã 1 khung).
fn extract_preview_filmstrip(
    ffmpeg_bin: &Path,
    video_path: &Path,
    duration_sec: f64,
    count: usize,
    cancel: &Arc<AtomicBool>,
) -> Vec<FilmstripThumb> {
    if duration_sec <= 0.0 || count == 0 {
        return Vec::new();
    }
    let temp_dir = std::env::temp_dir().join(format!("sublix_thumbs_{}", unique_id()));
    let _ = fs::create_dir_all(&temp_dir);

    let num_thumbs = count.clamp(4, 16);
    let interval = (duration_sec / num_thumbs as f64).max(1.0);

    for idx in 0..num_thumbs {
        if cancel.load(Ordering::SeqCst) {
            break;
        }
        let at = (idx as f64 * interval).min((duration_sec - 0.5).max(0.0));
        let mut cmd = Command::new(ffmpeg_bin);
        cmd.arg("-y")
            .arg("-ss")
            .arg(format!("{at:.3}"))
            .arg("-i")
            .arg(video_path)
            .arg("-frames:v")
            .arg("1")
            .arg("-vf")
            .arg("scale=120:68:force_original_aspect_ratio=decrease")
            .arg("-q:v")
            .arg("5")
            .arg(temp_dir.join(format!("thumb_{:03}.jpg", idx + 1)));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        match run_preview_child(cmd, cancel) {
            Ok(status) if status.success() => {}
            _ => break,
        }
    }

    let mut thumbs = Vec::new();
    if let Ok(entries) = fs::read_dir(&temp_dir) {
        let mut jpgs: Vec<_> = entries
            .flatten()
            .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("jpg"))
            .collect();
        jpgs.sort_by_key(|e| e.path());
        for (idx, entry) in jpgs.into_iter().enumerate() {
            if idx >= num_thumbs {
                break;
            }
            if let Ok(bytes) = fs::read(entry.path()) {
                let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
                thumbs.push(FilmstripThumb {
                    time_sec: idx as f64 * interval,
                    data_uri: format!("data:image/jpeg;base64,{b64}"),
                });
            }
        }
    }
    let _ = fs::remove_dir_all(&temp_dir);
    thumbs
}

fn unique_id() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

// ===========================================================================
// 9. TEST — chỉ logic thuần (không cần ffmpeg / GPU)
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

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

    fn info_in(video_codec: &str, audio_codec: &str, ext: &str) -> MediaInfo {
        MediaInfo {
            container_ext: ext.to_string(),
            ..info(video_codec, audio_codec)
        }
    }

    #[test]
    fn choose_strategy_h264_aac_la_remux() {
        assert_eq!(
            choose_strategy(&info("h264", "aac"), true),
            TranscodeStrategy::Remux
        );
        assert_eq!(
            choose_strategy(&info("avc1", "aac"), false),
            TranscodeStrategy::Remux
        );
    }

    #[test]
    fn choose_strategy_h264_opus_la_remux_with_audio() {
        assert_eq!(
            choose_strategy(&info("h264", "opus"), true),
            TranscodeStrategy::RemuxWithAudio
        );
        assert_eq!(
            choose_strategy(&info("h264", "vorbis"), false),
            TranscodeStrategy::RemuxWithAudio
        );
    }

    #[test]
    fn choose_strategy_codec_lai_can_gpu_hoac_cpu() {
        assert_eq!(
            choose_strategy(&info("av1", "opus"), true),
            TranscodeStrategy::GpuEncode
        );
        assert_eq!(
            choose_strategy(&info("av1", "opus"), false),
            TranscodeStrategy::CpuEncodeBounded
        );
        assert_eq!(
            choose_strategy(&info("hevc", "aac"), false),
            TranscodeStrategy::CpuEncodeBounded
        );
        assert_eq!(
            choose_strategy(&info("h265", "aac"), true),
            TranscodeStrategy::GpuEncode
        );
        assert_eq!(
            choose_strategy(&info("vp9", "opus"), true),
            TranscodeStrategy::GpuEncode
        );
    }

    #[test]
    fn choose_strategy_khong_co_video_la_not_needed() {
        assert_eq!(
            choose_strategy(&info("", ""), true),
            TranscodeStrategy::NotNeeded
        );
    }

    #[test]
    fn choose_strategy_for_file_bỏ_transcode_khi_webview2_phat_duoc() {
        // AV1 trong webm ⇒ WebView2 phát native ⇒ không transcode.
        assert_eq!(
            choose_strategy_for_file(&info("av1", "opus"), "webm", true),
            TranscodeStrategy::NotNeeded
        );
        // AV1 trong mkv ⇒ container không hỗ trợ ⇒ vẫn phải encode.
        assert_eq!(
            choose_strategy_for_file(&info("av1", "opus"), "mkv", true),
            TranscodeStrategy::GpuEncode
        );
        // H.264 trong mp4 ⇒ phát native ⇒ không transcode (tiết kiệm hẳn 1 lần encode).
        assert_eq!(
            choose_strategy_for_file(&info("h264", "aac"), "mp4", true),
            TranscodeStrategy::NotNeeded
        );
        // H.264 trong mkv ⇒ container lạ ⇒ remux sang mp4.
        assert_eq!(
            choose_strategy_for_file(&info("h264", "aac"), "mkv", true),
            TranscodeStrategy::Remux
        );
    }

    #[test]
    fn choose_strategy_container_hop_le_tra_not_needed() {
        // Codec + container đều phát được native ⇒ NotNeeded (không tốn GPU).
        assert_eq!(
            choose_strategy(&info_in("av1", "opus", "webm"), true),
            TranscodeStrategy::NotNeeded
        );
        assert_eq!(
            choose_strategy(&info_in("vp9", "opus", "webm"), true),
            TranscodeStrategy::NotNeeded
        );
        assert_eq!(
            choose_strategy(&info_in("h264", "aac", "mp4"), true),
            TranscodeStrategy::NotNeeded
        );
        // Codec lạ trong container lạ ⇒ vẫn phải encode.
        assert_eq!(
            choose_strategy(&info_in("hevc", "aac", "mkv"), true),
            TranscodeStrategy::GpuEncode
        );
        assert_eq!(
            choose_strategy(&info_in("hevc", "aac", "mkv"), false),
            TranscodeStrategy::CpuEncodeBounded
        );
    }

    #[test]
    fn cpu_thread_budget_dung_ngân_sách() {
        assert_eq!(cpu_thread_budget(16), 4);
        assert_eq!(cpu_thread_budget(4), 2);
        assert_eq!(cpu_thread_budget(64), 8);
        assert_eq!(cpu_thread_budget(1), 2);
    }

    #[test]
    fn preview_height_khong_vuot_qua_720() {
        assert_eq!(preview_height(1080), 720);
        assert_eq!(preview_height(2160), 720);
        assert_eq!(preview_height(480), 480);
        assert_eq!(preview_height(0), 720);
    }

    #[test]
    fn is_webview2_compatible_theo_codec_va_container() {
        assert!(is_webview2_compatible("h264", "mp4"));
        assert!(is_webview2_compatible("avc1", "MP4"));
        assert!(is_webview2_compatible("av1", "webm"));
        assert!(is_webview2_compatible("vp9", "webm"));
        assert!(!is_webview2_compatible("hevc", "mp4"));
        assert!(!is_webview2_compatible("h264", "mkv"));
        assert!(!is_webview2_compatible("mpeg4", "avi"));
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

    #[test]
    fn parse_media_info_json_doc_dung_gia_tri() {
        let json = r#"{
            "streams": [{"codec_name": "av1", "width": 1920, "height": 1080}],
            "format": {"duration": "3370.123456"}
        }"#;
        let parsed = parse_media_info_json(json).expect("phải parse được");
        assert_eq!(parsed.video_codec, "av1");
        assert_eq!(parsed.width, 1920);
        assert_eq!(parsed.height, 1080);
        assert!((parsed.duration_s - 3370.123456).abs() < 0.001);
    }

    #[test]
    fn parse_media_info_json_duration_dang_so_va_khong_co_video() {
        let json = r#"{"streams": [], "format": {"duration": 12.5}}"#;
        let parsed = parse_media_info_json(json).expect("phải parse được");
        assert_eq!(parsed.video_codec, "");
        assert!((parsed.duration_s - 12.5).abs() < 0.001);
    }

    #[test]
    fn parse_media_info_json_hong_tra_none() {
        assert!(parse_media_info_json("{not json").is_none());
        assert!(parse_media_info_json("").is_none());
    }

    #[test]
    fn parse_audio_codec_json_doc_dung() {
        let json = r#"{"streams": [{"codec_name": "opus"}]}"#;
        assert_eq!(parse_audio_codec_json(json), Some("opus".to_string()));
        assert!(parse_audio_codec_json("broken").is_none());
    }

    #[test]
    fn preview_cache_key_dung_va_khac_khi_mtime_khac() {
        let dir = std::env::temp_dir().join(format!("sublix_preview_test_{}", unique_id()));
        std::fs::create_dir_all(&dir).expect("tạo thư mục test");
        let file = dir.join("sample.bin");
        std::fs::write(&file, b"0123456789").expect("ghi file test");

        let key_a = preview_cache_key(&file).expect("phải đọc được metadata");
        assert_eq!(key_a.1, 10, "size phải khớp");
        assert!(key_a.0.contains("sample.bin"));

        // Cùng (path, size, mtime) ⇒ cùng khoá cache.
        let key_b = preview_cache_key(&file).expect("phải đọc được metadata");
        assert_eq!(key_a, key_b);
        assert_eq!(
            cache_key_string(&key_a.0, key_a.1, key_a.2),
            cache_key_string(&key_b.0, key_b.1, key_b.2)
        );

        // mtime khác ⇒ khoá cache khác (và tên file output khác).
        let key_c = cache_key_string(&key_a.0, key_a.1, key_a.2 + 1);
        assert_ne!(cache_key_string(&key_a.0, key_a.1, key_a.2), key_c);
        let out_a = preview_output_path(&file, key_a.1, key_a.2);
        let out_c = preview_output_path(&file, key_a.1, key_a.2 + 1);
        assert_ne!(out_a, out_c);
        assert!(out_a.to_string_lossy().contains("sublix_preview"));

        let _ = std::fs::remove_dir_all(&dir);
    }


    #[test]
    fn parse_progress_time_doc_dung() {
        assert!((parse_progress_time("out_time=00:01:30.500000").unwrap() - 90.5).abs() < 0.001);
        assert!((parse_progress_time("out_time_us=2000000").unwrap() - 2.0).abs() < 0.001);
        assert!(parse_progress_time("frame=120").is_none());
    }
}
