//! TSK-SHORTS-11 — kiểm chất lượng (QA) một file Shorts/Reels đầu ra.
//!
//! Kiểm: ffprobe (1080×1920, h264, có audio, thời lượng trong khoảng), loudness
//! bằng `ebur128` (mục tiêu §1.3: −14 LUFS, true peak ≤ −1 dBTP) và trích 3 khung
//! để bắt video tối/đen. Trả báo cáo lỗi/cảnh báo tiếng Việt, không tự sửa file.
//!
//! Phần I/O duy nhất: gọi ffprobe/ffmpeg. Hàm parse/khung thời gian là thuần.

use std::path::Path;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::dubbing::find_ffmpeg;
use crate::dubbing::preview::probe_media_info;

/// Loudness tích hợp mục tiêu (LUFS) theo kế hoạch §1.3.
pub const TARGET_LUFS: f64 = -14.0;
/// Dung sai loudness mặc định (LU).
pub const LOUDNESS_TOLERANCE_LU: f64 = 2.0;
/// True peak tối đa (dBTP).
pub const MAX_TRUE_PEAK_DBTP: f64 = -1.0;
/// Ngưỡng luma trung bình (0–255) coi là khung đen.
pub const BLACK_LUMA_THRESHOLD: f64 = 12.0;

/// Tiêu chí QA cho một đầu ra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QaExpectations {
    pub width: u32,
    pub height: u32,
    pub min_duration_s: f64,
    pub max_duration_s: f64,
    pub target_lufs: f64,
    pub loudness_tolerance_lu: f64,
    pub max_true_peak_dbtp: f64,
    pub black_luma_threshold: f64,
}

impl Default for QaExpectations {
    fn default() -> Self {
        Self {
            width: 1080,
            height: 1920,
            min_duration_s: 15.0,
            max_duration_s: 45.0,
            target_lufs: TARGET_LUFS,
            loudness_tolerance_lu: LOUDNESS_TOLERANCE_LU,
            max_true_peak_dbtp: MAX_TRUE_PEAK_DBTP,
            black_luma_threshold: BLACK_LUMA_THRESHOLD,
        }
    }
}

/// Số đo thu được từ file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QaInfo {
    pub width: u32,
    pub height: u32,
    pub video_codec: String,
    pub audio_codec: String,
    pub duration_s: f64,
    pub integrated_lufs: Option<f64>,
    pub true_peak_dbtp: Option<f64>,
    pub min_luma: Option<f64>,
    pub black_samples: u32,
}

/// Báo cáo QA. `ok = errors.is_empty()`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QaReport {
    pub ok: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub info: QaInfo,
}

/// Kiểm file với tiêu chí mặc định (Shorts/Reels 15–45 s).
pub fn check_output(path: &Path) -> QaReport {
    check_output_with(path, &QaExpectations::default())
}

/// Kiểm file với tiêu chí tuỳ chỉnh.
pub fn check_output_with(path: &Path, expect: &QaExpectations) -> QaReport {
    let mut report = QaReport::default();
    if !path.is_file() {
        report.errors.push(format!("Không tìm thấy file: {}", path.display()));
        return report;
    }
    let Some(media) = probe_media_info(path) else {
        report.errors.push(format!("ffprobe không đọc được file: {}", path.display()));
        return report;
    };
    report.info = QaInfo {
        width: media.width,
        height: media.height,
        video_codec: media.video_codec.clone(),
        audio_codec: media.audio_codec.clone(),
        duration_s: media.duration_s,
        ..QaInfo::default()
    };

    if media.width != expect.width || media.height != expect.height {
        report.errors.push(format!(
            "Sai kích thước: {}×{}, cần {}×{}.",
            media.width, media.height, expect.width, expect.height
        ));
    }
    if media.video_codec != "h264" {
        report.errors.push(format!(
            "Codec video '{}', cần h264.",
            media.video_codec
        ));
    }
    if media.duration_s < expect.min_duration_s || media.duration_s > expect.max_duration_s {
        report.errors.push(format!(
            "Thời lượng {:.1}s ngoài khoảng {:.0}–{:.0}s.",
            media.duration_s, expect.min_duration_s, expect.max_duration_s
        ));
    }
    if media.audio_codec.is_empty() {
        report.errors.push("Thiếu audio.".to_string());
    } else {
        let (lufs, peak) = measure_loudness(path);
        report.info.integrated_lufs = lufs;
        report.info.true_peak_dbtp = peak;
        if let Some(value) = lufs {
            if (value - expect.target_lufs).abs() > expect.loudness_tolerance_lu {
                report.errors.push(format!(
                    "Loudness {value:.1} LUFS lệch mục tiêu {:.1} ±{:.1} LU.",
                    expect.target_lufs, expect.loudness_tolerance_lu
                ));
            }
        } else {
            report.warnings.push("Không đo được loudness bằng ebur128.".to_string());
        }
        if let Some(value) = peak {
            if value > expect.max_true_peak_dbtp + 0.05 {
                report.errors.push(format!(
                    "True peak {value:.1} dBTP vượt giới hạn {:.1} dBTP.",
                    expect.max_true_peak_dbtp
                ));
            }
        } else {
            report.warnings.push("Không đo được true peak.".to_string());
        }
    }

    let (samples, black, min_luma) =
        black_samples(path, media.duration_s, expect.black_luma_threshold);
    report.info.black_samples = samples;
    report.info.min_luma = min_luma;
    if samples == 0 {
        report.warnings.push("Không trích được khung để kiểm độ đen.".to_string());
    } else if black == samples {
        report.errors.push(format!(
            "Toàn bộ {samples} khung kiểm tra đều đen (luma ≤ {:.0}).",
            expect.black_luma_threshold
        ));
    } else if black > 0 {
        report.warnings.push(format!(
            "{}/{} khung kiểm tra tối (luma ≤ {:.0}).",
            black, samples, expect.black_luma_threshold
        ));
    }

    report.ok = report.errors.is_empty();
    report
}

/// Đo loudness + true peak bằng `ebur128` (một lượt ffmpeg).
fn measure_loudness(path: &Path) -> (Option<f64>, Option<f64>) {
    let output = Command::new(find_ffmpeg())
        .arg("-hide_banner")
        .arg("-nostats")
        .arg("-i")
        .arg(path)
        .arg("-map")
        .arg("0:a:0")
        .arg("-af")
        .arg("ebur128=peak=true")
        .arg("-f")
        .arg("null")
        .arg("-")
        .stdin(Stdio::null())
        .output();
    let Ok(output) = output else {
        return (None, None);
    };
    if !output.status.success() {
        return (None, None);
    }
    let text = String::from_utf8_lossy(&output.stderr);
    let mut lufs = None;
    let mut peak = None;
    for line in text.lines() {
        let line = line.trim();
        if lufs.is_none() && line.starts_with("I:") && line.ends_with("LUFS") {
            lufs = parse_number(line, "I:", "LUFS");
        }
        if peak.is_none() && line.starts_with("Peak:") && line.ends_with("dBFS") {
            peak = parse_number(line, "Peak:", "dBFS");
        }
    }
    (lufs, peak)
}

/// Lấy số giữa tiền tố và hậu tố (không dùng regex).
fn parse_number(line: &str, prefix: &str, suffix: &str) -> Option<f64> {
    line.strip_prefix(prefix)?
        .strip_suffix(suffix)?
        .trim()
        .replace(',', ".")
        .parse()
        .ok()
}

/// Mẫu thời điểm kiểm khung: 1 s, 5 s và giữa clip; clip ngắn lấy sát hai mép.
fn sample_times(duration: f64) -> Vec<f64> {
    let mut times = if duration >= 6.0 {
        vec![1.0, 5.0, duration / 2.0]
    } else {
        vec![0.2, duration / 2.0, (duration - 0.2).max(0.0)]
    };
    times.retain(|t| t.is_finite() && *t >= 0.0 && *t < duration - 0.05);
    times.sort_by(|a, b| a.total_cmp(b));
    times.dedup_by(|a, b| (*a - *b).abs() < 0.1);
    times
}

/// Trả (số khung đo được, số khung đen, luma nhỏ nhất).
fn black_samples(path: &Path, duration: f64, threshold: f64) -> (u32, u32, Option<f64>) {
    let ffmpeg = find_ffmpeg();
    let mut measured = 0u32;
    let mut black = 0u32;
    let mut min_luma: Option<f64> = None;
    for at in sample_times(duration) {
        let Some(luma) = mean_luma(&ffmpeg, path, at) else {
            continue;
        };
        measured += 1;
        if luma <= threshold {
            black += 1;
        }
        min_luma = Some(min_luma.map_or(luma, |old| old.min(luma)));
    }
    (measured, black, min_luma)
}

/// Luma trung bình 0–255 của một khung tại `at` giây (ffmpeg → raw gray 64×64).
fn mean_luma(ffmpeg: &Path, path: &Path, at: f64) -> Option<f64> {
    let output = Command::new(ffmpeg)
        .arg("-hide_banner")
        .arg("-v")
        .arg("error")
        .arg("-ss")
        .arg(format!("{at:.3}"))
        .arg("-i")
        .arg(path)
        .arg("-frames:v")
        .arg("1")
        .arg("-vf")
        .arg("scale=64:64,format=gray")
        .arg("-f")
        .arg("rawvideo")
        .arg("-")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() || output.stdout.is_empty() {
        return None;
    }
    let sum: u64 = output.stdout.iter().map(|v| u64::from(*v)).sum();
    Some(sum as f64 / output.stdout.len() as f64)
}

#[cfg(test)]
#[path = "qa_tests.rs"]
mod qa_tests;
