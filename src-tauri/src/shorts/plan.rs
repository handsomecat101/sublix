//! TSK-SHORTS-06 — ghép một cửa sổ clip thành `ShortPlan` + đồ thị ffmpeg.
//!
//! Hàm thuần: không đọc/ghi file, không gọi ffmpeg. `batch.rs` ghi ASS, gọi
//! `render::run_render`, rồi ghi manifest.
//!
//! Thứ tự filter: canvas dọc → phụ đề → hook → thanh tiến trình/logo → audio.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::canvas;
use super::caption;
use super::caption_layout::CaptionPreset;
use super::layout::{CanvasMode, Focus};
use super::overlay::{self, LogoOptions, OverlayOptions};
use super::render::RenderPlan;

/// Tuỳ chọn canvas từ JSON/UI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanvasInput {
    /// `blur` (mặc định), `crop`, `split`.
    #[serde(default = "default_mode")]
    pub mode: String,
    #[serde(default = "default_focus")]
    pub focus_x: f64,
    #[serde(default = "default_focus")]
    pub focus_y: f64,
}

fn default_mode() -> String {
    "blur".to_string()
}

fn default_focus() -> f64 {
    0.5
}

impl Default for CanvasInput {
    fn default() -> Self {
        Self {
            mode: default_mode(),
            focus_x: default_focus(),
            focus_y: default_focus(),
        }
    }
}

impl CanvasInput {
    /// Đổi sang enum của `layout`; mode lạ rơi về blur.
    pub fn to_mode(&self) -> CanvasMode {
        match self.mode.trim().to_ascii_lowercase().as_str() {
            "crop" => CanvasMode::Crop(Focus::new(self.focus_x, self.focus_y)),
            "split" => CanvasMode::Split(Focus::new(self.focus_x, self.focus_y)),
            _ => CanvasMode::Blur,
        }
    }
}

/// Một cue phụ đề trong JSON (giây, tính từ đầu clip gốc).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptionInput {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

impl From<&CaptionInput> for caption::CaptionCue {
    fn from(value: &CaptionInput) -> Self {
        caption::CaptionCue::new(value.start, value.end, value.text.clone())
    }
}

/// Logo từ JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogoInput {
    pub width: u32,
    pub x: u32,
    pub y: u32,
    pub opacity: f32,
}

impl From<&LogoInput> for LogoOptions {
    fn from(value: &LogoInput) -> Self {
        Self {
            width: value.width,
            x: value.x,
            y: value.y,
            opacity: value.opacity,
        }
    }
}

/// Đầu vào thuần của một clip.
pub struct ShortPlanInput<'a> {
    pub source: &'a Path,
    pub source_width: u32,
    pub source_height: u32,
    pub start: f64,
    pub end: f64,
    pub output: &'a Path,
    pub captions_ass: &'a Path,
    pub hook_ass: &'a Path,
    pub canvas: CanvasInput,
    pub overlay: &'a OverlayOptions,
}

/// Kế hoạch một clip (đã đủ để gọi `render::run_render`).
#[derive(Debug, Clone, PartialEq)]
pub struct ShortPlan {
    pub source: PathBuf,
    pub start: f64,
    pub end: f64,
    pub duration_sec: f64,
    pub output: PathBuf,
    pub inputs: Vec<PathBuf>,
    pub filter_complex: String,
}

impl ShortPlan {
    /// Chuyển sang kế hoạch render hiện có.
    pub fn to_render_plan(&self) -> RenderPlan {
        RenderPlan {
            inputs: self.inputs.clone(),
            filter_complex: self.filter_complex.clone(),
            output: self.output.clone(),
            duration_sec: self.duration_sec,
        }
    }
}

/// Số giây gọn cho filter (`0`, `18`, `18.5`).
pub fn fmt_secs(value: f64) -> String {
    if !value.is_finite() || value <= 0.0 {
        return "0".to_string();
    }
    let mut text = format!("{value:.3}");
    while text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    if text.is_empty() {
        "0".to_string()
    } else {
        text
    }
}

/// Dựng kế hoạch một clip. Lỗi khi cửa sổ/kích thước không hợp lệ.
pub fn build_short_plan(input: &ShortPlanInput<'_>) -> Result<ShortPlan, String> {
    if input.source_width < 2 || input.source_height < 2 {
        return Err("kích thước nguồn không hợp lệ".to_string());
    }
    if !input.start.is_finite() || !input.end.is_finite() || input.end <= input.start {
        return Err("cửa sổ clip không hợp lệ (end phải lớn hơn start)".to_string());
    }
    let duration = input.end - input.start;
    let start = fmt_secs(input.start);
    let end = fmt_secs(input.end);
    let dur = fmt_secs(duration);

    let canvas_filter = canvas::build_canvas_filter(
        input.source_width,
        input.source_height,
        input.canvas.to_mode(),
    );
    let cap_filter = caption::ass_filter(input.captions_ass, None);
    let hook_filter = caption::ass_filter(input.hook_ass, None);
    let overlay_filter = overlay::build_overlay_filter(
        input.overlay,
        duration,
        "vhook",
        "vout",
        None,
    );
    let audio_filter = format!(
        "[0:a]atrim=start={start}:end={end},asetpts=PTS-STARTPTS,apad,atrim=0:{dur},asetpts=PTS-STARTPTS[aout]"
    );
    let filter_complex = format!(
        "{canvas_filter};[vcanvas]{cap_filter}[vcap];[vcap]{hook_filter}[vhook];{overlay_filter};{audio_filter}"
    );

    Ok(ShortPlan {
        source: input.source.to_path_buf(),
        start: input.start,
        end: input.end,
        duration_sec: duration,
        output: input.output.to_path_buf(),
        inputs: vec![input.source.to_path_buf()],
        filter_complex,
    })
}

/// Ánh xạ preset từ chuỗi UI; lạ thì vàng nảy.
pub fn preset_from_str(value: &str) -> CaptionPreset {
    match value.trim().to_ascii_lowercase().as_str() {
        "karaoke-cyan" => CaptionPreset::KaraokeCyan,
        "reveal" => CaptionPreset::Reveal,
        _ => CaptionPreset::PopAmber,
    }
}
