//! Probe media bằng ffprobe: codec, kích thước, duration (chạy 1 lần).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use tracing::warn;

use crate::dubbing::find_ffmpeg;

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
