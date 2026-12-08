//! TSK-SHORTS-06 — render nhiều clip tuần tự, đặt tên ổn định, ghi manifest.
//!
//! Mỗi clip dùng `plan::build_short_plan`; ASS được ghi vào thư mục tạm riêng
//! rồi dọn sau khi render thành công. Manifest nằm trong thư mục đầu ra.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

use super::caption::{self, CaptionCue};
use super::caption_layout::{style_for, CaptionLayoutOptions, CaptionPreset};
use super::overlay::{self, OverlayOptions};
use super::plan::{self, CanvasInput, ShortPlanInput};
use super::qa::{self, QaExpectations, QaReport};
use super::render::{self, RenderOptions};
use super::select::ClipWindow;
use super::spec::{OUT_H, OUT_W};

/// Một clip trong manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipManifest {
    /// Thứ tự 1-based.
    pub index: usize,
    /// Đường dẫn file MP4.
    pub file: String,
    /// Đường dẫn nguồn.
    pub source: String,
    pub start: f64,
    pub end: f64,
    pub duration_sec: f64,
    pub score: f64,
    pub reasons: Vec<String>,
    /// Kết quả QA sau render; `None` với manifest cũ chưa có QA.
    #[serde(default)]
    pub qa: Option<QaReport>,
}

/// Manifest của cả lượt render.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchManifest {
    pub source: String,
    pub width: u32,
    pub height: u32,
    pub profile: String,
    pub clips: Vec<ClipManifest>,
}

/// Tuỳ chọn dùng chung cho batch.
#[derive(Debug, Clone, PartialEq)]
pub struct BatchOptions {
    pub canvas: CanvasInput,
    pub captions: Vec<CaptionCue>,
    pub caption_preset: CaptionPreset,
    pub overlay: OverlayOptions,
    pub render: RenderOptions,
}

impl Default for BatchOptions {
    fn default() -> Self {
        Self {
            canvas: CanvasInput::default(),
            captions: Vec::new(),
            caption_preset: CaptionPreset::PopAmber,
            overlay: OverlayOptions::default(),
            render: RenderOptions::default(),
        }
    }
}

/// Đầu vào một lượt render.
#[derive(Debug, Clone, PartialEq)]
pub struct BatchInput {
    pub source: PathBuf,
    pub source_width: u32,
    pub source_height: u32,
    pub windows: Vec<ClipWindow>,
    pub output_dir: PathBuf,
    pub work_dir: PathBuf,
    pub options: BatchOptions,
}

/// Kết quả một lượt render.
#[derive(Debug, Clone, PartialEq)]
pub struct BatchResult {
    pub manifest_path: PathBuf,
    pub manifest: BatchManifest,
}

fn millis(seconds: f64) -> u64 {
    if seconds.is_finite() {
        (seconds.max(0.0) * 1000.0).round() as u64
    } else {
        0
    }
}

/// Tên file ổn định: `short_01_002000-017000.mp4`.
pub fn make_output_name(index: usize, start: f64, end: f64) -> String {
    format!("short_{:02}_{:07}-{:07}.mp4", index + 1, millis(start), millis(end))
}

/// Tiêu chí QA cho clip: đúng khung dọc, thời lượng ±0,35 s so với kế hoạch.
fn qa_expectations(duration_sec: f64) -> QaExpectations {
    let tolerance = 0.35;
    QaExpectations {
        width: OUT_W,
        height: OUT_H,
        min_duration_s: (duration_sec - tolerance).max(0.0),
        max_duration_s: duration_sec + tolerance,
        ..QaExpectations::default()
    }
}

/// Cắt các cue giao với cửa sổ và đổi về thời gian tương đối của clip.
pub fn cues_for_window(cues: &[CaptionCue], start: f64, end: f64) -> Vec<CaptionCue> {
    let mut out: Vec<CaptionCue> = cues
        .iter()
        .filter_map(|cue| {
            if !cue.start.is_finite() || !cue.end.is_finite() {
                return None;
            }
            let from = cue.start.max(start);
            let to = cue.end.min(end);
            if to <= from || cue.text.trim().is_empty() {
                return None;
            }
            Some(CaptionCue::new(from - start, to - start, cue.text.clone()))
        })
        .collect();
    out.sort_by(|a, b| a.start.total_cmp(&b.start));
    out
}

/// Render N clip tuần tự; `emit(stage, percent, message)`.
pub fn render_batch(
    input: &BatchInput,
    cancel: &AtomicBool,
    emit: &mut dyn FnMut(&str, u32, String),
) -> Result<BatchResult, String> {
    if input.windows.is_empty() {
        return Err("không có cửa sổ clip nào để render".to_string());
    }
    std::fs::create_dir_all(&input.output_dir)
        .map_err(|err| format!("tạo thư mục đầu ra: {err}"))?;
    std::fs::create_dir_all(&input.work_dir)
        .map_err(|err| format!("tạo thư mục làm việc: {err}"))?;

    let mut clips: Vec<ClipManifest> = Vec::new();
    let total = input.windows.len();

    for (index, window) in input.windows.iter().enumerate() {
        if cancel.load(Ordering::SeqCst) {
            return Err("Đã huỷ render video ngắn.".to_string());
        }
        let label = format!("clip {}/{}", index + 1, total);
        emit(
            "prepare",
            (index as u32 * 100 / total as u32).min(99),
            format!("Chuẩn bị {label}…"),
        );

        let clip_dir = input.work_dir.join(format!("clip_{:02}", index + 1));
        std::fs::create_dir_all(&clip_dir)
            .map_err(|err| format!("tạo thư mục {label}: {err}"))?;
        let caption_path = clip_dir.join("captions.ass");
        let hook_path = clip_dir.join("hook.ass");
        let log_path = clip_dir.join("ffmpeg.log");
        let cues = cues_for_window(&input.options.captions, window.start, window.end);
        let style = style_for(input.options.caption_preset);
        caption::write_ass_with_layout(
            &caption_path,
            &cues,
            &style,
            CaptionLayoutOptions::default(),
        )
        .map_err(|err| format!("ghi ASS phụ đề {label}: {err}"))?;
        std::fs::write(&hook_path, overlay::build_hook_ass(&input.options.overlay))
            .map_err(|err| format!("ghi ASS hook {label}: {err}"))?;

        let output = input
            .output_dir
            .join(make_output_name(index, window.start, window.end));
        let plan = plan::build_short_plan(&ShortPlanInput {
            source: &input.source,
            source_width: input.source_width,
            source_height: input.source_height,
            start: window.start,
            end: window.end,
            output: &output,
            captions_ass: &caption_path,
            hook_ass: &hook_path,
            canvas: input.options.canvas.clone(),
            overlay: &input.options.overlay,
        })?;
        let mut render_options = input.options.render.clone();
        render_options.start_sec = 0.0;
        render_options.duration_sec = plan.duration_sec;
        let render_plan = plan.to_render_plan();

        emit(
            "render",
            (index as u32 * 100 / total as u32).min(99),
            format!("Đang render {label}…"),
        );
        render::run_render(&render_plan, &render_options, cancel, &log_path)?;
        if cancel.load(Ordering::SeqCst) {
            return Err("Đã huỷ render video ngắn.".to_string());
        }

        emit(
            "qa",
            ((index + 1) as u32 * 100 / total as u32).min(99),
            format!("Đang kiểm QA {label}…"),
        );
        let qa = qa::check_output_with(&output, &qa_expectations(plan.duration_sec));
        if !qa.ok {
            tracing::warn!(
                file = %output.display(),
                errors = ?qa.errors,
                "shorts: QA đánh dấu clip lỗi (vẫn giữ file)"
            );
        }

        clips.push(ClipManifest {
            index: index + 1,
            file: output.to_string_lossy().to_string(),
            source: input.source.to_string_lossy().to_string(),
            start: window.start,
            end: window.end,
            duration_sec: plan.duration_sec,
            score: window.score,
            reasons: window.reasons.clone(),
            qa: Some(qa),
        });
        if let Err(err) = std::fs::remove_dir_all(&clip_dir) {
            tracing::warn!("shorts: không dọn được {}: {err}", clip_dir.display());
        }
        emit(
            "render",
            ((index + 1) as u32 * 100 / total as u32).min(100),
            format!("Xong {label}"),
        );
    }

    let manifest = BatchManifest {
        source: input.source.to_string_lossy().to_string(),
        width: input.source_width,
        height: input.source_height,
        profile: "1080x1920@30".to_string(),
        clips,
    };
    let manifest_path = input.output_dir.join("manifest.json");
    let json = serde_json::to_string_pretty(&manifest)
        .map_err(|err| format!("tạo manifest: {err}"))?;
    std::fs::write(&manifest_path, json)
        .map_err(|err| format!("ghi manifest {}: {err}", manifest_path.display()))?;
    let _ = std::fs::remove_dir(&input.work_dir);

    emit("done", 100, "Đã render xong.".to_string());
    Ok(BatchResult {
        manifest_path,
        manifest,
    })
}
