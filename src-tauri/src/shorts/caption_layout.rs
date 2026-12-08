//! TSK-SHORTS-03 — chia câu thành cue phụ đề dọc.
//!
//! Mục tiêu: mỗi cue tối đa **2 dòng**, mỗi dòng **14–18 ký tự** (mặc định 16),
//! ngắt ưu tiên dấu câu rồi đến khoảng trắng, tránh kết dòng bằng hư từ tiếng
//! Việt thường bị lửng nghĩa ("và", "của", "cho"…).
//!
//! File này **thuần**: không gọi ffmpeg, không đọc/ghi file. `caption.rs` dùng
//! kết quả để sinh ASS cho khung 1080×1920.

use crate::subtitles::AssStyle;

use super::caption::CaptionCue;
use super::spec;

/// Kiểu phụ đề người dùng chọn (ánh xạ 1-1 với 3 mẫu có sẵn của `subtitles`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptionPreset {
    /// Vàng nảy (mặc định): từ đang nói vàng + phóng 118 %.
    PopAmber,
    /// Karaoke xanh: quét màu bằng `\kf`.
    KaraokeCyan,
    /// Hiện dần: từ chưa nói ẩn, tới lượt thì hiện.
    Reveal,
}

impl Default for CaptionPreset {
    fn default() -> Self {
        Self::PopAmber
    }
}

impl CaptionPreset {
    /// Toàn bộ preset, đúng thứ tự hiển thị.
    pub const ALL: [Self; 3] = [Self::PopAmber, Self::KaraokeCyan, Self::Reveal];

    /// Id dùng chung với frontend (khớp `KineticPreset::id`).
    pub fn id(self) -> &'static str {
        match self {
            Self::PopAmber => "pop-amber",
            Self::KaraokeCyan => "karaoke-cyan",
            Self::Reveal => "reveal",
        }
    }

}

/// Số dòng/ký tự cho phép. Giá trị lạ được kẹp về miền hợp lệ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptionLayoutOptions {
    /// Số ký tự tối đa mỗi dòng (14–18).
    pub max_chars_per_line: usize,
    /// Số dòng tối đa mỗi cue (1–2).
    pub max_lines_per_cue: usize,
    /// Số ký tự tối thiểu mong muốn mỗi dòng (4–max).
    pub min_chars_per_line: usize,
}

impl Default for CaptionLayoutOptions {
    fn default() -> Self {
        Self {
            max_chars_per_line: 16,
            max_lines_per_cue: 2,
            // Mục tiêu 14–18; câu ngắn hơn thì một dòng vẫn hợp lệ.
            min_chars_per_line: 12,
        }
    }
}

impl CaptionLayoutOptions {
    /// Kẹp tham số về miền an toàn.
    pub fn sanitized(self) -> Self {
        let max = self.max_chars_per_line.clamp(14, 18);
        Self {
            max_chars_per_line: max,
            max_lines_per_cue: self.max_lines_per_cue.clamp(1, 2),
            min_chars_per_line: self.min_chars_per_line.clamp(4, max),
        }
    }
}

/// Trả kiểu ASS theo preset, luôn áp lề/vùng an toàn của engine.
pub fn style_for(preset: CaptionPreset) -> AssStyle {
    let mut style = match preset {
        CaptionPreset::PopAmber => AssStyle::pop_amber(),
        CaptionPreset::KaraokeCyan => AssStyle::karaoke_cyan(),
        CaptionPreset::Reveal => AssStyle::reveal(),
    };
    style.size = spec::CAPTION_FONT_SIZE;
    style.outline_w = spec::CAPTION_OUTLINE;
    style.margin_v = spec::CAPTION_MARGIN_V;
    style.margin_l = spec::CAPTION_MARGIN_L;
    style.margin_r = spec::CAPTION_MARGIN_R;
    style
}

/// Chuẩn hoá khoảng trắng: mọi loại xuống dòng/tab thành một dấu cách.
fn normalize_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Dấu câu được ưu tiên ngắt dòng (gồm cả dấu CJK để dùng lại sau này).
fn is_punctuation(ch: char) -> bool {
    matches!(
        ch,
        ',' | '.' | '!' | '?' | ';' | ':' | '…' | '，' | '。' | '！' | '？' | '；' | '：' | '、'
    )
}

/// Hư từ thường không nên đứng cuối dòng.
const BAD_LINE_END: [&str; 21] = [
    "và", "hoặc", "nhưng", "của", "cho", "với", "là", "thì", "mà", "để", "từ", "trong",
    "ngoài", "trên", "dưới", "khi", "nếu", "vì", "nên", "rằng", "đang",
];

fn is_bad_line_end(word: &str) -> bool {
    let cleaned = word
        .trim_matches(|ch: char| is_punctuation(ch) || ch == '"' || ch == '\'' || ch == ')' || ch == '(')
        .to_lowercase();
    !cleaned.is_empty() && BAD_LINE_END.contains(&cleaned.as_str())
}

/// Chọn điểm ngắt trong `[start + min, start + max]`.
///
/// Trả index **exclusive** (ký tự cuối dòng là `index - 1`).
fn choose_break(chars: &[char], start: usize, max: usize, min: usize) -> Option<usize> {
    let limit = (start + max).min(chars.len());
    if limit <= start + min {
        return None;
    }

    // 1) Ưu tiên dấu câu, miễn là sau dấu câu là khoảng trắng hoặc hết câu.
    for index in (start + min..=limit).rev() {
        if index == 0 || index > chars.len() {
            continue;
        }
        let punctuation = chars[index - 1];
        let next_is_space = index == chars.len() || chars[index].is_whitespace();
        if is_punctuation(punctuation) && next_is_space {
            return Some(index);
        }
    }

    // 2) Ngắt ở khoảng trắng; ưu tiên điểm không kết thúc bằng hư từ.
    let mut fallback = None;
    for index in (start + min..=limit).rev() {
        if index >= chars.len() || !chars[index].is_whitespace() {
            continue;
        }
        fallback = Some(index);
        let line: String = chars[start..index].iter().collect();
        let last = line.split_whitespace().last().unwrap_or("");
        if !is_bad_line_end(last) {
            return Some(index);
        }
    }
    fallback
}

/// Nếu dòng cuối còn quá ngắn, thử chia đôi phần còn lại để hai dòng cân hơn.
fn balance_break(chars: &[char], start: usize, max: usize, min: usize) -> Option<usize> {
    let remaining = chars.len().saturating_sub(start);
    if remaining <= max || remaining > max.saturating_mul(2) {
        return None;
    }
    let target = start + remaining / 2;
    let limit = (start + max).min(chars.len());
    for index in target..=limit {
        if index < chars.len() && chars[index].is_whitespace() && index >= start + min {
            return Some(index);
        }
    }
    for index in (start + min..target).rev() {
        if index < chars.len() && chars[index].is_whitespace() {
            return Some(index);
        }
    }
    None
}

/// Ngắt một câu thành các dòng, mỗi dòng ≤ `max_chars` ký tự.
pub fn wrap_lines(text: &str, max_chars: usize, min_chars: usize) -> Vec<String> {
    let options = CaptionLayoutOptions {
        max_chars_per_line: max_chars,
        max_lines_per_cue: 2,
        min_chars_per_line: min_chars,
    }
    .sanitized();
    wrap_lines_with(text, options)
}

fn wrap_lines_with(text: &str, options: CaptionLayoutOptions) -> Vec<String> {
    let normalized = normalize_text(text);
    if normalized.is_empty() {
        return Vec::new();
    }
    let chars: Vec<char> = normalized.chars().collect();
    let max = options.max_chars_per_line;
    let min = options.min_chars_per_line;
    let mut lines: Vec<String> = Vec::new();
    let mut start = 0usize;

    while start < chars.len() {
        while start < chars.len() && chars[start].is_whitespace() {
            start += 1;
        }
        if start >= chars.len() {
            break;
        }
        let remaining = chars.len() - start;
        if remaining <= max {
            let line: String = chars[start..].iter().collect();
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                lines.push(trimmed.to_string());
            }
            break;
        }

        let mut break_at = choose_break(&chars, start, max, min)
            .or_else(|| balance_break(&chars, start, max, min))
            .unwrap_or((start + max).min(chars.len()));
        let tail = chars.len().saturating_sub(break_at);
        if tail < min {
            if let Some(balanced) = balance_break(&chars, start, max, min) {
                break_at = balanced;
            }
        }

        let line: String = chars[start..break_at].iter().collect();
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            lines.push(trimmed.to_string());
        }
        start = break_at;
    }
    lines
}

/// Ghép các dòng thành cue, mỗi cue tối đa `max_lines` dòng.
fn chunk_lines(lines: &[String], max_lines: usize) -> Vec<Vec<String>> {
    lines
        .chunks(max_lines.max(1))
        .map(|chunk| chunk.to_vec())
        .collect()
}

fn text_weight(text: &str) -> usize {
    text.chars().filter(|ch| !ch.is_whitespace()).count()
}

/// Chia cue gốc thành các cue mới, giữ nguyên tổng thời lượng và thứ tự.
pub fn layout_cues(cues: &[CaptionCue], options: CaptionLayoutOptions) -> Vec<CaptionCue> {
    let options = options.sanitized();
    let mut out: Vec<CaptionCue> = Vec::new();

    for cue in cues {
        if !cue.start.is_finite() || !cue.end.is_finite() || cue.end <= cue.start {
            continue;
        }
        let lines = wrap_lines_with(&cue.text, options);
        if lines.is_empty() {
            continue;
        }
        let groups = chunk_lines(&lines, options.max_lines_per_cue);
        let weights: Vec<usize> = groups
            .iter()
            .map(|group| text_weight(&group.join(" ")))
            .collect();
        let total_weight: usize = weights.iter().sum();
        if total_weight == 0 {
            continue;
        }

        let mut cursor = cue.start;
        for (index, group) in groups.iter().enumerate() {
            let text = group.join("\n");
            let end = if index + 1 == groups.len() {
                cue.end
            } else {
                let fraction = weights[index] as f64 / total_weight as f64;
                (cursor + (cue.end - cue.start) * fraction).min(cue.end)
            };
            if end > cursor {
                out.push(CaptionCue::new(cursor, end, text));
            }
            cursor = end;
        }
    }
    out
}

#[cfg(test)]
#[path = "caption_layout_tests.rs"]
mod shorts_caption_layout_tests;
