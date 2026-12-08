//! Phần nặng của media preview: giải mã audio (peaks) + seek filmstrip.

use base64::Engine;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::dubbing::{extract_audio_peaks, find_ffmpeg, FilmstripThumb, MediaPreviewPayload};
use super::media::cache_put;
use super::probe::probe_media_info;
use super::process::run_preview_child;

/// Phần nặng: giải mã audio (peaks) + seek 10 khung hình (filmstrip).
pub(super) fn compute_media_preview(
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

pub(super) fn unique_id() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}
