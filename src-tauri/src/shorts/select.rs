//! TSK-SHORTS-02 — chọn cửa sổ clip ngắn từ kết quả phân tích Xưởng AI.
//!
//! **Thuần**: chỉ đọc `LabAnalysis`, không gọi ffmpeg, không đọc/ghi đĩa.
//! Trừ vùng rác → sinh cửa sổ 15–45 s → chấm điểm cutscene, mật độ thoại,
//! nhịp cắt cảnh, khoảng lặng → chọn tham lam không chồng lấn, tối đa 6 cửa sổ.
//! Mỗi cửa sổ trả kèm lý do tiếng Việt cho UI duyệt.

use serde::{Deserialize, Serialize};

use crate::lab::analysis_types::LabAnalysis;
use crate::lab::cutscene::SceneSegment;
use crate::lab::draft::parse_range;

/// Cửa sổ ngắn nhất / dài nhất / mục tiêu (giây).
pub const MIN_WINDOW_SEC: f64 = 15.0;
pub const MAX_WINDOW_SEC: f64 = 45.0;
pub const TARGET_WINDOW_SEC: f64 = 30.0;
/// Số cửa sổ tối đa và tối thiểu mong muốn.
pub const MAX_WINDOWS: usize = 6;
pub const MIN_WINDOWS: usize = 3;

const EPS: f64 = 1e-6;

/// Một cửa sổ clip đã chọn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipWindow {
    pub source_idx: usize,
    pub start: f64,
    pub end: f64,
    pub score: f64,
    pub cutscene_score: f64,
    pub dialogue_ratio: f64,
    pub cut_count: u32,
    pub silence_ratio: f64,
    /// Lý do chọn, tiếng Việt, hiển thị thẳng cho người dùng.
    pub reasons: Vec<String>,
}

/// Kết quả chọn cửa sổ.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    pub windows: Vec<ClipWindow>,
    pub considered: usize,
    pub notes: Vec<String>,
}

/// Chọn 3–6 cửa sổ 15–45 s từ kết quả phân tích.
pub fn select_windows(analysis: &LabAnalysis) -> Selection {
    let junk = junk_spans(analysis);
    let dialogue = dialogue_spans(analysis);
    let scenes = scenes_by_source(analysis);
    let empty: &[Span] = &[];
    let mut candidates: Vec<ClipWindow> = Vec::new();

    for (idx, source) in analysis.sources.iter().enumerate() {
        let duration = source.duration_sec;
        if !duration.is_finite() || duration < MIN_WINDOW_SEC {
            continue;
        }
        let junk_ranges = junk.get(idx).map(Vec::as_slice).unwrap_or(empty);
        let scene_list = scenes.get(idx).map(Vec::as_slice).unwrap_or(&[]);
        let talk_spans = dialogue.get(idx).map(Vec::as_slice).unwrap_or(empty);
        let junk_count = junk_ranges.len();

        for part in subtract_junk(0.0, duration, junk_ranges) {
            let part_len = part.end - part.start;
            if part_len + EPS < MIN_WINDOW_SEC {
                continue;
            }
            // Phần ngắn hơn 45 s thì lấy trọn; dài hơn thì cắt cửa sổ 30 s.
            let len = if part_len <= MAX_WINDOW_SEC {
                part_len
            } else {
                TARGET_WINDOW_SEC
            };
            let step = (len * 0.5).max(3.0);
            let mut start = part.start;
            while start + len <= part.end + EPS {
                let end = start + len;
                let (cutscene, cuts, silence) = scene_stats(scene_list, start, end);
                let talk = (coverage(talk_spans, start, end) / len).clamp(0.0, 1.0);
                let cut_ratio = (f64::from(cuts) / (len * 0.2).max(1.0)).min(1.0);
                let score = (0.40 * cutscene + 0.35 * talk + 0.15 * cut_ratio
                    + 0.10 * (1.0 - silence))
                    .clamp(0.0, 1.0);
                candidates.push(ClipWindow {
                    source_idx: idx,
                    start,
                    end,
                    score,
                    cutscene_score: cutscene,
                    dialogue_ratio: talk,
                    cut_count: cuts,
                    silence_ratio: silence,
                    reasons: build_reasons(cutscene, talk, cuts, silence, junk_count),
                });
                start += step;
            }
        }
    }

    candidates.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then(a.start.total_cmp(&b.start))
            .then(a.source_idx.cmp(&b.source_idx))
    });

    let mut windows: Vec<ClipWindow> = Vec::new();
    for candidate in &candidates {
        if windows.iter().any(|chosen| overlaps(chosen, candidate)) {
            continue;
        }
        windows.push(candidate.clone());
        if windows.len() >= MAX_WINDOWS {
            break;
        }
    }

    let mut notes: Vec<String> = Vec::new();
    if analysis.sources.is_empty() {
        notes.push("Chưa có video nguồn nào trong kết quả phân tích.".to_string());
    } else if candidates.is_empty() {
        notes.push(format!(
            "Không có đoạn sạch nào dài ≥ {MIN_WINDOW_SEC:.0} giây sau khi trừ vùng rác."
        ));
    } else if windows.len() < MIN_WINDOWS {
        notes.push(format!(
            "Chỉ chọn được {}/{} cửa sổ dài ≥ {MIN_WINDOW_SEC:.0} giây — nguồn quá ngắn hoặc quá nhiều đoạn rác.",
            windows.len(),
            MIN_WINDOWS
        ));
    }
    if analysis.scenes.is_empty() && !analysis.sources.is_empty() {
        notes.push("Chưa phân cảnh: dùng toàn bộ video làm vùng ứng viên.".to_string());
    }

    Selection {
        windows,
        considered: candidates.len(),
        notes,
    }
}

#[derive(Debug, Clone, Copy)]
struct Span {
    start: f64,
    end: f64,
}

fn junk_spans(analysis: &LabAnalysis) -> Vec<Vec<Span>> {
    let mut out: Vec<Vec<Span>> = vec![Vec::new(); analysis.sources.len()];
    for junk in &analysis.junk {
        let idx = analysis.sources.iter().position(|src| src.name == junk.source_name);
        if let (Some(idx), Some((start, end))) = (idx, parse_range(&junk.time_range)) {
            if end > start {
                out[idx].push(Span { start, end });
            }
        }
    }
    for list in &mut out {
        list.sort_by(|a, b| a.start.total_cmp(&b.start));
    }
    out
}

fn dialogue_spans(analysis: &LabAnalysis) -> Vec<Vec<Span>> {
    let mut out: Vec<Vec<Span>> = vec![Vec::new(); analysis.sources.len()];
    for line in &analysis.transcript {
        if let Some(list) = out.get_mut(line.source_idx) {
            if line.end > line.start {
                list.push(Span {
                    start: line.start,
                    end: line.end,
                });
            }
        }
    }
    for list in &mut out {
        list.sort_by(|a, b| a.start.total_cmp(&b.start));
    }
    out
}

fn scenes_by_source(analysis: &LabAnalysis) -> Vec<Vec<&SceneSegment>> {
    let mut out: Vec<Vec<&SceneSegment>> = vec![Vec::new(); analysis.sources.len()];
    for scene in &analysis.scenes {
        if let Some(list) = out.get_mut(scene.source_idx) {
            list.push(scene);
        }
    }
    for list in &mut out {
        list.sort_by(|a, b| a.start.total_cmp(&b.start));
    }
    out
}

fn subtract_junk(start: f64, end: f64, junk: &[Span]) -> Vec<Span> {
    let mut parts: Vec<Span> = Vec::new();
    let mut cursor = start;
    for span in junk {
        if span.end <= cursor {
            continue;
        }
        if span.start >= end {
            break;
        }
        if span.start > cursor {
            parts.push(Span { start: cursor, end: span.start.min(end) });
        }
        cursor = cursor.max(span.end);
        if cursor >= end {
            break;
        }
    }
    if cursor < end {
        parts.push(Span { start: cursor, end });
    }
    parts.retain(|part| part.end - part.start > 0.01);
    parts
}

fn scene_stats(scenes: &[&SceneSegment], start: f64, end: f64) -> (f64, u32, f64) {
    if end - start <= EPS || scenes.is_empty() {
        return (0.0, 0, 0.0);
    }
    let first = scenes.partition_point(|scene| scene.end <= start);
    let mut score = 0.0;
    let mut silence = 0.0;
    let mut covered = 0.0;
    let mut cuts = 0u32;
    for scene in &scenes[first..] {
        if scene.start >= end - EPS {
            break;
        }
        let overlap = overlap_secs(scene.start, scene.end, start, end);
        if overlap > EPS {
            score += scene.score * overlap;
            silence += scene.features.silence_cover * overlap;
            covered += overlap;
        }
        if scene.start > start + EPS && scene.start < end - EPS {
            cuts += 1;
        }
    }
    if covered <= EPS {
        return (0.0, cuts, 0.0);
    }
    ((score / covered).clamp(0.0, 1.0), cuts, (silence / covered).clamp(0.0, 1.0))
}

fn coverage(spans: &[Span], start: f64, end: f64) -> f64 {
    let first = spans.partition_point(|span| span.end <= start);
    spans[first..]
        .iter()
        .take_while(|span| span.start < end)
        .map(|span| overlap_secs(span.start, span.end, start, end))
        .sum()
}

fn overlap_secs(a_start: f64, a_end: f64, b_start: f64, b_end: f64) -> f64 {
    (a_end.min(b_end) - a_start.max(b_start)).max(0.0)
}

fn overlaps(a: &ClipWindow, b: &ClipWindow) -> bool {
    a.source_idx == b.source_idx && a.start < b.end - EPS && b.start < a.end - EPS
}

/// Sinh lý do chọn ngắn gọn, luôn có ít nhất một dòng.
fn build_reasons(
    cutscene: f64, talk: f64, cuts: u32, silence: f64, junk_count: usize,
) -> Vec<String> {
    let main = if cutscene >= 0.50 {
        format!("cutscene mạnh ({cutscene:.2})")
    } else if talk >= 0.30 {
        format!("thoại dày ({:.0}%)", talk * 100.0)
    } else if cuts >= 2 {
        format!("{cuts} nhịp cắt cảnh")
    } else if silence <= 0.15 {
        "ít khoảng lặng".to_string()
    } else {
        "cảnh liền mạch, tín hiệu yếu".to_string()
    };
    let mut reasons = vec![main];
    if junk_count > 0 {
        reasons.push(format!("đã né {junk_count} vùng rác"));
    }
    reasons
}

#[cfg(test)]
#[path = "select_tests.rs"]
mod select_tests;
