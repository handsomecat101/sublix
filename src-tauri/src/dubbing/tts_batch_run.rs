//! Chạy lô TTS cho Studio (TSK-TTS-FAST phần A) — phần sidecar.
//!
//! - `synth_one`: 1 câu theo đường cũ (Edge-TTS / cloud / fallback từng câu).
//! - `batch_group`: 1 lô theo engine (Kokoro / VieNeu / ZeroTTS) → 1 tiến trình Python.
//!
//! Xem `tts_batch.rs` (contract IPC + điều phối) và `tts_batch_plan.rs` (phần thuần).

use anyhow::{Context, Result};
use base64::Engine;
use std::fs;
use std::path::{Path, PathBuf};
use tracing::warn;

use super::tts_batch::{TtsBatchItem};
use super::tts_batch_plan::{BatchEngine, GroupPlan, ItemOutcome};
use super::{tts_common, tts_vieneu, tts_zerotts};

/// Đọc file audio → data URI base64 (giữ đúng format của `preview_single_line`:
/// `data:audio/mp3;base64,…` — frontend không phải đổi).
pub fn read_data_uri(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("Đọc audio {}", path.display()))?;
    if bytes.is_empty() {
        anyhow::bail!("File audio rỗng: {}", path.display());
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Ok(format!("data:audio/mp3;base64,{}", b64))
}

/// Tổng hợp 1 câu theo đường cũ (Edge-TTS / cloud / fallback) → kết quả 1 câu.
pub fn synth_one(item: &TtsBatchItem, temp_dir: &Path, index: usize) -> ItemOutcome {
    let ext = super::voice_file_ext(&item.voice);
    let out = temp_dir.join(format!("line_{}.{}", index, ext));
    match super::synthesize_speech(&item.text, &item.voice, "+0%", "+0Hz", &out) {
        Ok(()) => match read_data_uri(&out) {
            Ok(audio) => ItemOutcome { ok: true, audio: Some(audio), error: None },
            Err(e) => ItemOutcome::failed(format!("{e:#}")),
        },
        Err(e) => ItemOutcome::failed(format!("{e:#}")),
    }
}

/// Lô bị huỷ ⇒ mọi câu của lô đánh dấu lỗi "đã dừng".
pub fn cancelled_items(group: &GroupPlan) -> Vec<(usize, ItemOutcome)> {
    group
        .indices
        .iter()
        .map(|&i| (i, ItemOutcome::failed("Đã dừng theo yêu cầu của bạn.")))
        .collect()
}

/// Lô hỏng hoàn toàn ⇒ đọc từng câu (đường cũ) để không mất câu nào.
pub fn fallback_per_line(
    group: &GroupPlan,
    routed: &[TtsBatchItem],
    temp_dir: &Path,
) -> Vec<(usize, ItemOutcome)> {
    let mut out = Vec::with_capacity(group.indices.len());
    for &i in &group.indices {
        if super::is_dubbing_cancelled() {
            out.push((i, ItemOutcome::failed("Đã dừng theo yêu cầu của bạn.")));
            continue;
        }
        out.push((i, synth_one(&routed[i], temp_dir, i)));
    }
    out
}

/// Chạy 1 lô theo engine (Kokoro / VieNeu / ZeroTTS) → kết quả từng câu của lô đó.
///
/// Lô hỏng hoàn toàn (không nạp được model / không chạy được Python) ⇒ tự rơi về
/// đường từng câu để câu nào được câu nấy, không mất cả lô.
pub fn batch_group(
    group: &GroupPlan,
    routed: &[TtsBatchItem],
    temp_dir: &Path,
) -> Vec<(usize, ItemOutcome)> {
    let mut items: Vec<(String, String, PathBuf)> = Vec::new();
    for &i in &group.indices {
        let it = &routed[i];
        let ext = super::voice_file_ext(&it.voice);
        items.push((
            it.text.clone(),
            it.voice.clone(),
            temp_dir.join(format!("line_{}.{}", i, ext)),
        ));
    }

    let raw: Vec<(bool, Option<String>)> = match group.engine {
        BatchEngine::Kokoro => match super::synthesize_kokoro_batch(&items) {
            Ok(rs) => rs
                .into_iter()
                .map(|r: super::KokoroBatchItemResult| (r.ok, r.error))
                .collect(),
            Err(e) => {
                // Đã bị huỷ ⇒ sidecar bị kill ⇒ KHÔNG rơi về đường từng câu (sẽ chạy
                // tiếp dù người dùng đã bấm Dừng).
                if super::is_dubbing_cancelled() {
                    return cancelled_items(group);
                }
                warn!(
                    "TTS batch Kokoro thất bại ({} câu) — rơi về tổng hợp từng câu: {e:#}",
                    group.indices.len()
                );
                return fallback_per_line(group, routed, temp_dir);
            }
        },
        BatchEngine::VieNeu => match tts_vieneu::synthesize_batch(&items) {
            Ok(rs) => rs
                .into_iter()
                .map(|r: tts_common::BatchResult| (r.ok, r.error))
                .collect(),
            Err(e) => {
                if super::is_dubbing_cancelled() {
                    return cancelled_items(group);
                }
                warn!(
                    "TTS batch VieNeu thất bại ({} câu) — rơi về tổng hợp từng câu: {e:#}",
                    group.indices.len()
                );
                return fallback_per_line(group, routed, temp_dir);
            }
        },
        BatchEngine::ZeroTts => match tts_zerotts::synthesize_batch(&items) {
            Ok(rs) => rs
                .into_iter()
                .map(|r: tts_common::BatchResult| (r.ok, r.error))
                .collect(),
            Err(e) => {
                if super::is_dubbing_cancelled() {
                    return cancelled_items(group);
                }
                warn!(
                    "TTS batch ZeroTTS thất bại ({} câu) — rơi về tổng hợp từng câu: {e:#}",
                    group.indices.len()
                );
                return fallback_per_line(group, routed, temp_dir);
            }
        },
        BatchEngine::PerLine | BatchEngine::Skip => Vec::new(),
    };

    let mut out = Vec::with_capacity(group.indices.len());
    for (k, &i) in group.indices.iter().enumerate() {
        let (ok, err) = raw.get(k).cloned().unwrap_or((
            false,
            Some("Sidecar không trả kết quả cho câu này.".to_string()),
        ));
        let outcome = if ok {
            match read_data_uri(&items[k].2) {
                Ok(audio) => ItemOutcome { ok: true, audio: Some(audio), error: None },
                Err(e) => ItemOutcome::failed(format!("{e:#}")),
            }
        } else {
            ItemOutcome::failed(err.unwrap_or_else(|| "TTS thất bại.".to_string()))
        };
        out.push((i, outcome));
    }
    out
}
