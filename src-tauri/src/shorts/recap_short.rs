//! TSK-SHORTS-09 — recap/phim/truyện/game 60–90 giây.
//!
//! Nhận `LabAnalysis` + các câu lời bình đã có `tts_secs` (đo thật hoặc giả
//! trong test), khớp cảnh bằng `lab::draft_plan` (allocate + scenes), rồi dựng
//! `ShortPlan` nhiều đoạn: trim → concat → canvas dọc → phụ đề → hook/overlay.
//!
//! **Thuần**: không chạy TTS/Whisper/GPU, không đọc/ghi file. Nơi gọi ghi hai
//! chuỗi ASS rồi dùng `ShortPlan::to_render_plan()`.

use std::path::{Path, PathBuf};

use crate::lab::analysis_types::LabAnalysis;
use crate::lab::draft::DraftOptions;
use crate::lab::draft_plan::plan_draft;
use crate::lab::narration::split_sentences;
use crate::lab::recap_script::{RecapItem, RecapScript};

use super::canvas;
use super::caption::{self, CaptionCue};
use super::caption_layout::{style_for, CaptionLayoutOptions, CaptionPreset};
use super::overlay::{self, OverlayOptions};
use super::plan::{self, CanvasInput, ShortPlan};

/// Từ tiếng Việt cho 60 giây.
pub const WORDS_60: (usize, usize) = (120, 200);
/// Từ tiếng Việt cho 90 giây.
pub const WORDS_90: (usize, usize) = (180, 260);

/// Chọn mốc 60 hoặc 90 giây; mốc khác làm tròn về gần hơn.
pub fn normalize_target(target_secs: f64) -> f64 {
    if target_secs.is_finite() && target_secs >= 75.0 {
        90.0
    } else {
        60.0
    }
}

/// Khoảng số từ cho mốc đã chuẩn hoá.
pub fn word_budget(target_secs: f64) -> (usize, usize) {
    if normalize_target(target_secs) >= 90.0 {
        WORDS_90
    } else {
        WORDS_60
    }
}

/// Khoảng thời lượng TTS cho phép (±10 %).
pub fn tts_budget(target_secs: f64) -> (f64, f64) {
    let target = normalize_target(target_secs);
    (target * 0.9, target * 1.1)
}

/// Đếm từ tiếng Việt (tách theo khoảng trắng).
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Tuỳ chọn recap ngắn.
#[derive(Debug, Clone, PartialEq)]
pub struct RecapShortOptions {
    pub target_secs: f64,
    /// Hook hiện 3 giây; rỗng thì lấy câu đầu của lời bình.
    pub hook_text: String,
    pub caption_preset: CaptionPreset,
    pub canvas: CanvasInput,
}

impl Default for RecapShortOptions {
    fn default() -> Self {
        Self {
            target_secs: 60.0,
            hook_text: String::new(),
            caption_preset: CaptionPreset::PopAmber,
            canvas: CanvasInput::default(),
        }
    }
}

/// Đầu vào thuần của một recap ngắn.
pub struct RecapShortInput<'a> {
    pub analysis: &'a LabAnalysis,
    pub items: &'a [RecapItem],
    /// File giọng đọc (TTS thật hoặc file test tự sinh).
    pub voice_path: &'a Path,
    pub output: &'a Path,
    pub captions_ass: &'a Path,
    pub hook_ass: &'a Path,
    pub options: &'a RecapShortOptions,
}

/// Kết quả: plan render + script đã khớp cảnh + ASS.
#[derive(Debug, Clone, PartialEq)]
pub struct RecapShortPlan {
    pub plan: ShortPlan,
    pub script: RecapScript,
    pub captions_ass: String,
    pub hook_ass: String,
    pub total_sec: f64,
    pub hook: String,
    pub notes: Vec<String>,
}

fn parse_resolution(text: &str) -> Option<(u32, u32)> {
    let (w, h) = text.trim().split_once('x')?;
    let w = w.trim().parse::<u32>().ok()?;
    let h = h.trim().parse::<u32>().ok()?;
    (w >= 2 && h >= 2).then_some((w, h))
}

fn first_sentence(text: &str) -> String {
    split_sentences(text)
        .into_iter()
        .next()
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn voice_filter(voice_index: usize, total: f64) -> String {
    let total = plan::fmt_secs(total);
    format!(
        "[{voice_index}:a]atrim=start=0:end={total},asetpts=PTS-STARTPTS,apad,atrim=0:{total},asetpts=PTS-STARTPTS[aout]"
    )
}

/// Dựng recap 60/90 giây từ các câu lời bình đã có thời lượng TTS.
pub fn build_recap_short_plan(input: &RecapShortInput<'_>) -> Result<RecapShortPlan, String> {
    if input.items.is_empty() {
        return Err("chưa có câu lời bình nào".to_string());
    }
    if input.analysis.sources.is_empty() {
        return Err("chưa có video nguồn".to_string());
    }
    let target = normalize_target(input.options.target_secs);
    let (min_words, max_words) = word_budget(target);
    let words: usize = input.items.iter().map(|item| word_count(&item.narration)).sum();
    if words < min_words || words > max_words {
        return Err(format!(
            "lời bình có {words} từ, cần {min_words}–{max_words} từ cho {target:.0} giây"
        ));
    }
    let mut total_tts = 0.0;
    for item in input.items {
        match item.tts_secs {
            Some(secs) if secs.is_finite() && secs > 0.0 => total_tts += secs,
            _ => return Err(format!("câu #{} chưa có tts_secs đo thật", item.id)),
        }
    }
    let (min_tts, max_tts) = tts_budget(target);
    if total_tts < min_tts || total_tts > max_tts {
        return Err(format!(
            "tổng TTS {total_tts:.1}s ngoài ngân sách {min_tts:.0}–{max_tts:.0}s"
        ));
    }

    let hook = if input.options.hook_text.trim().is_empty() {
        first_sentence(&input.items[0].narration)
    } else {
        input.options.hook_text.trim().to_string()
    };
    if hook.is_empty() {
        return Err("chưa có hook mở đầu".to_string());
    }

    let draft = plan_draft(
        input.analysis,
        input.items,
        &DraftOptions {
            original_ratio: 0.0,
            ..DraftOptions::default()
        },
    );
    if !draft.unplaced.is_empty() {
        return Err(format!("có câu chưa khớp cảnh: {}", draft.unplaced.join("; ")));
    }
    if !draft.violations.is_empty() {
        return Err(format!("vi phạm luật dựng: {}", draft.violations.join("; ")));
    }
    if draft.script.items.is_empty() {
        return Err("không dựng được kịch bản recap".to_string());
    }

    let (width, height) = parse_resolution(&input.analysis.sources[0].resolution)
        .ok_or_else(|| "độ phân giải nguồn không hợp lệ".to_string())?;
    let source_paths: Vec<PathBuf> = input
        .analysis
        .sources
        .iter()
        .map(|source| PathBuf::from(&source.path))
        .collect();
    if source_paths.iter().any(|path| path.as_os_str().is_empty()) {
        return Err("nguồn thiếu đường dẫn video".to_string());
    }
    let voice_index = source_paths.len();
    let mut inputs = source_paths.clone();
    inputs.push(input.voice_path.to_path_buf());

    let mut cursor = 0.0;
    let mut cues: Vec<CaptionCue> = Vec::new();
    let mut video_parts: Vec<String> = Vec::new();
    for (index, item) in draft.script.items.iter().enumerate() {
        let tts = item
            .tts_secs
            .filter(|secs| secs.is_finite() && *secs > 0.0)
            .ok_or_else(|| format!("câu #{} thiếu tts_secs", item.id))?;
        let clip_len = (item.end - item.start).max(0.0);
        let pad = (tts - clip_len).max(0.0);
        let end = if pad > 0.0 { item.end } else { item.start + tts };
        let mut chain = format!(
            "[{}:v]trim=start={}:end={},setpts=PTS-STARTPTS",
            item.source_idx,
            plan::fmt_secs(item.start),
            plan::fmt_secs(end)
        );
        if pad > 0.0 {
            chain.push_str(&format!(
                ",tpad=stop_mode=clone:stop_duration={}",
                plan::fmt_secs(pad)
            ));
        }
        chain.push_str(&format!(
            ",trim=start=0:end={},setpts=PTS-STARTPTS[rv{index}]",
            plan::fmt_secs(tts)
        ));
        video_parts.push(chain);
        cues.push(CaptionCue::new(cursor, cursor + tts, item.narration.clone()));
        cursor += tts;
    }
    let total = cursor;
    if total <= 0.0 {
        return Err("tổng thời lượng recap bằng 0".to_string());
    }

    let concat_inputs: String = (0..draft.script.items.len())
        .map(|index| format!("[rv{index}]"))
        .collect();
    let concat = if draft.script.items.len() == 1 {
        "[rv0]null[vcat]".to_string()
    } else {
        format!(
            "{concat_inputs}concat=n={}:v=1:a=0[vcat]",
            draft.script.items.len()
        )
    };
    let canvas_filter = canvas::build_canvas_filter(
        width,
        height,
        input.options.canvas.to_mode(),
    )
    .replace("[0:v]", "[vcat]");
    let cap_filter = caption::ass_filter(input.captions_ass, None);
    let hook_filter = caption::ass_filter(input.hook_ass, None);
    let overlay_options = OverlayOptions {
        hook_text: hook.clone(),
        hook_secs: overlay::HOOK_SECS,
        show_progress: true,
        logo: None,
    };
    let overlay_filter = overlay::build_overlay_filter(
        &overlay_options,
        total,
        "vhook",
        "vout",
        None,
    );
    let audio = voice_filter(voice_index, total);
    let filter_complex = format!(
        "{};{concat};{canvas_filter};[vcanvas]{cap_filter}[vcap];[vcap]{hook_filter}[vhook];{overlay_filter};{audio}",
        video_parts.join(";")
    );

    let style = style_for(input.options.caption_preset);
    let captions_ass = caption::build_ass_content_wrapped(
        &cues,
        &style,
        CaptionLayoutOptions::default(),
    );
    let hook_ass = overlay::build_hook_ass(&overlay_options);

    Ok(RecapShortPlan {
        plan: ShortPlan {
            source: source_paths[0].clone(),
            start: 0.0,
            end: total,
            duration_sec: total,
            output: input.output.to_path_buf(),
            inputs,
            filter_complex,
        },
        script: draft.script,
        captions_ass,
        hook_ass,
        total_sec: total,
        hook,
        notes: draft.notes,
    })
}
#[cfg(test)]
#[path = "recap_short_tests.rs"]
mod shorts_recap_tests;
