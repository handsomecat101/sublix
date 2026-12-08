//! TSK-SHORTS-10 — chấm highlight pha hành động cho mẫu Reel (D).
//! **Thuần**: chỉ đọc `LabAnalysis` + phong bì âm lượng đã đo sẵn, không gọi ffmpeg.
//! Tín hiệu: năng lượng âm thanh, mật độ cắt, thoại dồn dập, khoảng lặng. Trả tối
//! đa 3 cửa sổ 15–45 s, không trùng, không chạm rác; âm thanh chỉ đọc trong các
//! cửa sổ ứng viên, tổng ≤ 10 % độ dài nguồn. Dùng lại `ClipWindow` của `select.rs`.

use serde::{Deserialize, Serialize};

use super::select::{ClipWindow, MAX_WINDOW_SEC, MIN_WINDOW_SEC};
use crate::lab::analysis_types::LabAnalysis;
use crate::lab::cutscene::SceneSegment;
use crate::lab::draft::parse_range;

pub const TOP_N: usize = 3;
pub const SCAN_FRACTION: f64 = 0.1;

const EPS: f64 = 1e-6;
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioEnergy {
    pub source_idx: usize,
    pub start_sec: f64,
    pub step_sec: f64,
    pub values: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HighlightWindow {
    pub clip: ClipWindow,
    pub audio_energy: f64,
    pub audio_peak: f64,
    pub cut_rate: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HighlightSelection {
    pub windows: Vec<HighlightWindow>,
    pub scanned_secs: f64,
    pub notes: Vec<String>,
}
struct Candidate {
    source_idx: usize,
    start: f64,
    end: f64,
    cut_rate: f64,
    talk: f64,
    silence: f64,
    cuts: u32,
    pre_score: f64,
}

/// Chọn tối đa 3 cửa sổ highlight từ kết quả phân tích + phong bì âm lượng.
pub fn select_highlights(analysis: &LabAnalysis, audio: &[AudioEnergy]) -> HighlightSelection {
    let junk = junk_spans(analysis);
    let dialogue = dialogue_spans(analysis);
    let scenes = scenes_by_source(analysis);
    let empty: &[Span] = &[];
    let mut candidates: Vec<Candidate> = Vec::new();

    for (idx, source) in analysis.sources.iter().enumerate() {
        let duration = source.duration_sec;
        if !duration.is_finite() || duration < MIN_WINDOW_SEC {
            continue;
        }
        let len = (duration * SCAN_FRACTION / TOP_N as f64).clamp(MIN_WINDOW_SEC, MAX_WINDOW_SEC);
        let stride = (len * 0.5).max(1.0);
        let junk_ranges = junk.get(idx).map(Vec::as_slice).unwrap_or(empty);
        let scene_list = scenes.get(idx).map(Vec::as_slice).unwrap_or(&[]);
        let talk_spans = dialogue.get(idx).map(Vec::as_slice).unwrap_or(empty);

        let mut start = 0.0;
        while start + len <= duration + EPS {
            let end = start + len;
            if !junk_ranges.iter().any(|s| start < s.end - EPS && s.start < end - EPS) {
                let (cut_rate, talk, silence, cuts) =
                    metadata_stats(scene_list, talk_spans, start, end);
                let pre_score = (0.45 * cut_rate + 0.35 * talk + 0.20 * (1.0 - silence))
                    .clamp(0.0, 1.0);
                candidates.push(Candidate {
                    source_idx: idx,
                    start,
                    end,
                    cut_rate,
                    talk,
                    silence,
                    cuts,
                    pre_score,
                });
            }
            start += stride;
        }
    }

    candidates.sort_by(|a, b| b.pre_score.total_cmp(&a.pre_score));
    let total: f64 = analysis.sources.iter().map(|s| s.duration_sec.max(0.0)).sum();
    let budget = total * SCAN_FRACTION;
    let mut pool: Vec<HighlightWindow> = Vec::new();
    let mut scanned_secs = 0.0;

    for candidate in candidates {
        let len = candidate.end - candidate.start;
        if pool.len() >= TOP_N && scanned_secs + len > budget + EPS {
            break;
        }
        let track = audio.iter().find(|t| t.source_idx == candidate.source_idx);
        let (energy, peak) = audio_stats(track, candidate.start, candidate.end);
        let score = (0.45 * energy
            + 0.25 * candidate.cut_rate
            + 0.18 * candidate.talk
            + 0.12 * (1.0 - candidate.silence))
            .clamp(0.0, 1.0);
        let junk_count = junk.get(candidate.source_idx).map(Vec::len).unwrap_or(0);
        pool.push(HighlightWindow {
            clip: ClipWindow {
                source_idx: candidate.source_idx,
                start: candidate.start,
                end: candidate.end,
                score,
                cutscene_score: 0.0,
                dialogue_ratio: candidate.talk,
                cut_count: candidate.cuts,
                silence_ratio: candidate.silence,
                reasons: build_reasons(energy, candidate.cut_rate, candidate.talk, junk_count),
            },
            audio_energy: energy,
            audio_peak: peak,
            cut_rate: candidate.cut_rate,
        });
        scanned_secs += len;
    }

    pool.sort_by(|a, b| {
        b.clip.score.total_cmp(&a.clip.score)
            .then(a.clip.start.total_cmp(&b.clip.start))
    });
    let mut windows: Vec<HighlightWindow> = Vec::new();
    for candidate in pool {
        if windows.iter().any(|w| overlaps(&w.clip, &candidate.clip)) {
            continue;
        }
        windows.push(candidate);
        if windows.len() >= TOP_N {
            break;
        }
    }

    let mut notes: Vec<String> = Vec::new();
    if analysis.sources.is_empty() {
        notes.push("Chưa có video nguồn nào trong kết quả phân tích.".to_string());
    } else {
        if audio.is_empty() {
            notes.push("Không có phong bì âm lượng: điểm chỉ dựa trên cắt cảnh và thoại.".to_string());
        }
        if windows.len() < TOP_N {
            notes.push(format!(
                "Chỉ chọn được {}/{} cửa sổ highlight — nguồn quá ngắn hoặc quá nhiều đoạn rác.",
                windows.len(), TOP_N
            ));
        }
        if scanned_secs > total * SCAN_FRACTION + EPS {
            notes.push(format!(
                "Video ngắn: đã quét {scanned_secs:.0}s (>10% nguồn) để đủ {TOP_N} cửa sổ."
            ));
        }
    }

    HighlightSelection { windows, scanned_secs, notes }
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
    for list in &mut out { list.sort_by(|a, b| a.start.total_cmp(&b.start)); }
    out
}

fn dialogue_spans(analysis: &LabAnalysis) -> Vec<Vec<Span>> {
    let mut out: Vec<Vec<Span>> = vec![Vec::new(); analysis.sources.len()];
    for line in &analysis.transcript {
        if let Some(list) = out.get_mut(line.source_idx) {
            if line.end > line.start {
                list.push(Span { start: line.start, end: line.end });
            }
        }
    }
    for list in &mut out { list.sort_by(|a, b| a.start.total_cmp(&b.start)); }
    out
}

fn scenes_by_source(analysis: &LabAnalysis) -> Vec<Vec<&SceneSegment>> {
    let mut out: Vec<Vec<&SceneSegment>> = vec![Vec::new(); analysis.sources.len()];
    for scene in &analysis.scenes {
        if let Some(list) = out.get_mut(scene.source_idx) {
            list.push(scene);
        }
    }
    for list in &mut out { list.sort_by(|a, b| a.start.total_cmp(&b.start)); }
    out
}

/// (mật độ cắt, tỉ lệ thoại, tỉ lệ lặng, số cắt).
fn metadata_stats(
    scenes: &[&SceneSegment], talk_spans: &[Span], start: f64, end: f64,
) -> (f64, f64, f64, u32) {
    let len = (end - start).max(EPS);
    let first = scenes.partition_point(|s| s.end <= start);
    let mut silence = 0.0;
    let mut covered = 0.0;
    let mut cuts = 0u32;
    for scene in &scenes[first..] {
        if scene.start >= end - EPS {
            break;
        }
        let overlap = overlap_secs(scene.start, scene.end, start, end);
        if overlap > EPS {
            silence += scene.features.silence_cover * overlap;
            covered += overlap;
        }
        if scene.start > start + EPS && scene.start < end - EPS {
            cuts += 1;
        }
    }
    let cut_rate = (f64::from(cuts) / (len / 5.0).max(1.0)).min(1.0);
    let first_talk = talk_spans.partition_point(|s| s.end <= start);
    let talk_secs: f64 = talk_spans[first_talk..]
        .iter()
        .take_while(|s| s.start < end)
        .map(|s| overlap_secs(s.start, s.end, start, end))
        .sum();
    let talk = (talk_secs / len).clamp(0.0, 1.0);
    if covered <= EPS {
        return (cut_rate, talk, 0.0, cuts);
    }
    (cut_rate, talk, (silence / covered).clamp(0.0, 1.0), cuts)
}

fn overlap_secs(a_start: f64, a_end: f64, b_start: f64, b_end: f64) -> f64 {
    (a_end.min(b_end) - a_start.max(b_start)).max(0.0)
}

fn overlaps(a: &ClipWindow, b: &ClipWindow) -> bool {
    a.source_idx == b.source_idx && a.start < b.end - EPS && b.start < a.end - EPS
}

fn audio_stats(track: Option<&AudioEnergy>, start: f64, end: f64) -> (f64, f64) {
    let Some(track) = track else { return (0.0, 0.0) };
    if !track.step_sec.is_finite() || track.step_sec <= 0.0 || track.values.is_empty() {
        return (0.0, 0.0);
    }
    let first = ((start - track.start_sec) / track.step_sec).floor().max(0.0) as usize;
    let last = (((end - track.start_sec) / track.step_sec).ceil().max(0.0) as usize)
        .min(track.values.len());
    if first >= last {
        return (0.0, 0.0);
    }
    let slice = &track.values[first..last];
    let mean = slice.iter().sum::<f64>() / slice.len() as f64;
    let peak = slice.iter().copied().fold(0.0, f64::max);
    (mean.clamp(0.0, 1.0), peak.clamp(0.0, 1.0))
}

fn build_reasons(energy: f64, cut_rate: f64, talk: f64, junk_count: usize) -> Vec<String> {
    let mut reasons: Vec<String> = Vec::new();
    if energy >= 0.45 {
        reasons.push(format!("âm thanh dồn dập ({energy:.2})"));
    }
    if cut_rate >= 0.40 {
        reasons.push("cắt cảnh dày".to_string());
    }
    if talk >= 0.35 {
        reasons.push(format!("thoại dồn dập ({:.0}%)", talk * 100.0));
    }
    if reasons.is_empty() {
        reasons.push("chuyển động đều, ít đỉnh".to_string());
    }
    if junk_count > 0 {
        reasons.push(format!("đã né {junk_count} vùng rác"));
    }
    reasons
}

#[cfg(test)]
#[path = "highlight_tests.rs"]
mod highlight_tests;
