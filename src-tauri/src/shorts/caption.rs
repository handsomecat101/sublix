//! TSK-SHORTS-01/03 — lớp phụ đề ASS cho khung dọc.
//!
//! Tái dùng `subtitles` (3 mẫu nhảy chữ, chia thời gian theo âm tiết) và
//! `dubbing::subtitle_burn::escape_filter_path` (escape đường dẫn Windows).
//! `build_ass_content` giữ đường cũ cho cue 1 dòng; `build_ass_content_wrapped`
//! chia cue 2 dòng và giữ `\N` khi burn. File này **thuần**; ghi file ở [`write_ass`].

use std::path::Path;

use crate::dubbing::subtitle_burn::escape_filter_path;
use crate::subtitles::ass_effects::{highlight_line, karaoke_line};
use crate::subtitles::ass_style::ass_color;
use crate::subtitles::kinetic_timing::{split_tokens, time_words, TimedWord};
use crate::subtitles::{build_ass, AssStyle, KineticPreset, SubMode};

use super::caption_layout::{layout_cues, style_for, CaptionLayoutOptions, CaptionPreset};
use super::spec::{OUT_H, OUT_W};

/// Một cue phụ đề (giây, tính từ đầu clip).
#[derive(Debug, Clone, PartialEq)]
pub struct CaptionCue {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

impl CaptionCue {
    pub fn new(start: f64, end: f64, text: impl Into<String>) -> Self {
        Self {
            start,
            end,
            text: text.into(),
        }
    }
}

/// Sinh nội dung ASS 1080×1920 với kiểu chữ nhảy.
pub fn build_ass_content(cues: &[CaptionCue], style: &AssStyle) -> String {
    let segments: Vec<(f64, f64, String)> = cues
        .iter()
        .map(|cue| (cue.start, cue.end, cue.text.clone()))
        .collect();
    build_ass(&segments, SubMode::Kinetic, style, OUT_W, OUT_H, None)
}

fn seconds_to_cs(seconds: f64) -> u64 {
    if !seconds.is_finite() {
        return 0;
    }
    (seconds.max(0.0) * 100.0).round() as u64
}

fn ass_time(cs: u64) -> String {
    format!(
        "{}:{:02}:{:02}.{:02}",
        cs / 360_000,
        (cs / 6_000) % 60,
        (cs / 100) % 60,
        cs % 100
    )
}

fn push_dialogue(out: &mut String, start_cs: u64, end_cs: u64, text: &str) {
    out.push_str(&format!(
        "Dialogue: 0,{},{},Default,,0,0,0,,",
        ass_time(start_cs),
        ass_time(end_cs)
    ));
    out.push_str(text);
    out.push('\n');
}

fn line_separator(line: &str) -> &'static str {
    if line.chars().any(char::is_whitespace) {
        " "
    } else {
        ""
    }
}

/// Chia thời lượng cue cho từng dòng theo số token, trả offset tính từ đầu cue.
fn timed_lines(cue_start_cs: u64, cue_end_cs: u64, lines: &[&str]) -> Vec<Vec<TimedWord>> {
    let counts: Vec<usize> = lines
        .iter()
        .map(|line| split_tokens(line).len())
        .collect();
    let total_tokens: usize = counts.iter().sum();
    if total_tokens == 0 || cue_end_cs <= cue_start_cs {
        return Vec::new();
    }

    let total_cs = cue_end_cs - cue_start_cs;
    let mut cursor = 0u64;
    let mut out: Vec<Vec<TimedWord>> = Vec::with_capacity(lines.len());
    for (index, line) in lines.iter().enumerate() {
        let line_cs = if index + 1 == lines.len() {
            total_cs.saturating_sub(cursor)
        } else {
            total_cs * counts[index] as u64 / total_tokens as u64
        };
        let start_sec = (cue_start_cs + cursor) as f64 / 100.0;
        let end_sec = (cue_start_cs + cursor + line_cs) as f64 / 100.0;
        let mut words = time_words(line, start_sec, end_sec);
        let global_offset = cursor.min(u64::from(u32::MAX)) as u32;
        for word in &mut words {
            word.offset_cs = word.offset_cs.saturating_add(global_offset);
        }
        out.push(words);
        cursor = cursor.saturating_add(line_cs);
    }
    out
}

/// Sinh ASS cho cue có tối đa 2 dòng, giữ nguyên `\N` của từng dòng.
fn build_ass_lines(cues: &[CaptionCue], style: &AssStyle) -> String {
    let primary = ass_color(&style.primary);
    let highlight = ass_color(&style.highlight);
    let outline = ass_color(&style.outline);
    let bold = if style.bold { -1 } else { 0 };

    let mut out = String::with_capacity(1024 + cues.len() * 256);
    out.push_str("[Script Info]\n");
    out.push_str("; Sublix — phụ đề sinh tự động (ASS)\n");
    out.push_str("ScriptType: v4.00+\n");
    out.push_str("WrapStyle: 0\n");
    out.push_str("ScaledBorderAndShadow: yes\n");
    out.push_str("YCbCr Matrix: TV.709\n");
    out.push_str(&format!("PlayResX: {OUT_W}\nPlayResY: {OUT_H}\n\n"));
    out.push_str("[V4+ Styles]\n");
    out.push_str(concat!(
        "Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, ",
        "BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, ",
        "BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n"
    ));
    out.push_str(&format!(
        "Style: Default,{font},{size},{primary},{highlight},{outline},&H64000000,{bold},0,0,0,\
         100,100,0,0,1,{outline_w:.1},0,2,{margin_l},{margin_r},{margin_v},1\n\n",
        font = style.font,
        size = style.size,
        outline_w = style.outline_w,
        margin_l = style.margin_l,
        margin_r = style.margin_r,
        margin_v = style.margin_v,
    ));
    out.push_str("[Events]\n");
    out.push_str(
        "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
    );

    for cue in cues {
        let lines: Vec<&str> = cue
            .text
            .split('\n')
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        if lines.is_empty() {
            continue;
        }
        let start_cs = seconds_to_cs(cue.start);
        let end_cs = seconds_to_cs(cue.end);
        if end_cs <= start_cs {
            continue;
        }
        let timed = timed_lines(start_cs, end_cs, &lines);
        if timed.iter().all(|words| words.is_empty()) {
            continue;
        }

        if style.preset == KineticPreset::KaraokeCyan {
            let mut parts: Vec<String> = Vec::new();
            for (index, words) in timed.iter().enumerate() {
                if words.is_empty() {
                    continue;
                }
                parts.push(karaoke_line(
                    words,
                    line_separator(lines[index]),
                    &primary,
                    &highlight,
                ));
            }
            if !parts.is_empty() {
                push_dialogue(&mut out, start_cs, end_cs, &parts.join("\\N"));
            }
            continue;
        }

        for (line_index, words) in timed.iter().enumerate() {
            for (word_index, word) in words.iter().enumerate() {
                let mut parts: Vec<String> = Vec::new();
                for (index, line_words) in timed.iter().enumerate() {
                    if line_words.is_empty() {
                        continue;
                    }
                    let current = if index == line_index {
                        word_index
                    } else {
                        line_words.len() + 1
                    };
                    parts.push(highlight_line(
                        line_words,
                        current,
                        style.preset,
                        &primary,
                        &highlight,
                        line_separator(lines[index]),
                        u32::from(word.dur_cs) * 10,
                    ));
                }
                let event_start = start_cs.saturating_add(u64::from(word.offset_cs));
                let event_end = event_start.saturating_add(u64::from(word.dur_cs));
                if event_end > event_start && !parts.is_empty() {
                    push_dialogue(&mut out, event_start, event_end, &parts.join("\\N"));
                }
            }
        }
    }
    out
}

/// Sinh ASS sau khi chia cue 2 dòng/14–18 ký tự (mặc định).
pub fn build_ass_content_wrapped(
    cues: &[CaptionCue],
    style: &AssStyle,
    options: CaptionLayoutOptions,
) -> String {
    let laid_out = layout_cues(cues, options);
    build_ass_lines(&laid_out, style)
}

/// Sinh ASS với 1 trong 3 preset (vàng nảy / karaoke xanh / hiện dần).
pub fn build_ass_content_preset(
    cues: &[CaptionCue],
    preset: CaptionPreset,
    options: CaptionLayoutOptions,
) -> String {
    build_ass_content_wrapped(cues, &style_for(preset), options)
}

/// Ghi file `.ass` đã chia cue; dùng cho render.
pub fn write_ass_with_layout(
    path: &Path,
    cues: &[CaptionCue],
    style: &AssStyle,
    options: CaptionLayoutOptions,
) -> std::io::Result<()> {
    std::fs::write(path, build_ass_content_wrapped(cues, style, options))
}

/// Ghi file `.ass` với preset chọn trước.
pub fn write_ass_preset(
    path: &Path,
    cues: &[CaptionCue],
    preset: CaptionPreset,
    options: CaptionLayoutOptions,
) -> std::io::Result<()> {
    write_ass_with_layout(path, cues, &style_for(preset), options)
}

/// Ghi file `.ass` để ffmpeg burn (mặc định vàng nảy + chia cue).
pub fn write_ass(path: &Path, cues: &[CaptionCue], style: &AssStyle) -> std::io::Result<()> {
    write_ass_with_layout(path, cues, style, CaptionLayoutOptions::default())
}

/// Filter `ass=...` (kèm `fontsdir` nếu có) để ghép vào `-filter_complex`.
pub fn ass_filter(ass_path: &Path, fonts_dir: Option<&Path>) -> String {
    let mut filter = format!("ass=filename='{}'", escape_filter_path(ass_path));
    if let Some(dir) = fonts_dir {
        filter.push_str(&format!(":fontsdir='{}'", escape_filter_path(dir)));
    }
    filter
}

#[cfg(test)]
#[path = "caption_tests.rs"]
mod shorts_caption_tests;
