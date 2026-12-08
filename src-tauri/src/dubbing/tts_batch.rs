//! TTS theo LÔ cho Studio (TSK-TTS-FAST phần A).
//!
//! Lệnh `dubbing_preview_tts_batch`: nhận danh sách câu `{text, voice}` và trả về
//! audio base64 cho TỪNG câu — nhưng gom theo ENGINE nên sidecar Python chỉ nạp
//! model ONNX 325 MB **một lần cho cả lô** (đường cũ: mỗi câu 1 tiến trình ⇒ ~14 s/câu).
//!
//! Quy tắc:
//! - Gom câu theo engine (Kokoro / VieNeu / ZeroTTS) → 1 lô / 1 tiến trình Python.
//! - Edge-TTS / cloud (`gcloud:` / `fptai:`) giữ nguyên đường **từng câu**.
//! - Câu lỗi KHÔNG làm hỏng cả lô: mỗi câu có `ok` + `error` riêng.
//! - Kết quả trả đúng thứ tự `items` gốc (mỗi câu mang `index`).
//!
//! Chia 3 module (mỗi module < 300 dòng theo quy ước SOUL.md):
//! - `tts_batch_plan.rs` — phần THUẦN (gom lô + ghép kết quả), test ở `tts_batch_tests.rs`.
//! - `tts_batch_run.rs`  — phần sidecar (chạy lô / chạy từng câu).
//! - `tts_batch.rs`      — file này: contract IPC + điều phối.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use tracing::info;

use super::tts_batch_plan::{
    engine_prefix, place_outcomes, plan_groups, BatchEngine, ItemOutcome,
};
use super::tts_batch_run::{batch_group, cancelled_items, synth_one};

// ===========================================================================
// Contract IPC
// ===========================================================================

/// Một câu cần đọc trong lô.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsBatchItem {
    pub text: String,
    pub voice: String,
}

/// Body của lệnh `dubbing_preview_tts_batch` (JSON: `{ "items": [...] }`).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsBatchRequest {
    pub items: Vec<TtsBatchItem>,
}

/// Kết quả của MỘT câu (luôn có `index` = vị trí trong `items` gốc).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsBatchItemResult {
    pub index: usize,
    pub ok: bool,
    /// Data URI base64 (giống `preview_single_line`): `data:audio/mp3;base64,…`.
    pub audio: Option<String>,
    /// Lỗi riêng của câu này (câu khác vẫn `ok=true`).
    pub error: Option<String>,
}

/// Response của lệnh: `results` đúng thứ tự `items` gốc.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsBatchResponse {
    pub results: Vec<TtsBatchItemResult>,
}

/// Engine thực tế dùng được (ZeroTTS thiếu model/deps ⇒ rơi về đường từng câu).
fn effective_engine(voice: &str) -> BatchEngine {
    match engine_prefix(voice) {
        BatchEngine::ZeroTts if !super::tts_zerotts::available() => BatchEngine::PerLine,
        other => other,
    }
}

/// Lệnh chính: tổng hợp cả lô giọng lồng tiếng.
pub fn synthesize_batch(request: TtsBatchRequest) -> Result<TtsBatchResponse> {
    let items = request.items;
    let total = items.len();
    if total == 0 {
        return Ok(TtsBatchResponse { results: Vec::new() });
    }

    // BUG-H29: cờ huỷ CŨ của job trước không được làm lô này chết ngay.
    super::clear_stale_cancel();

    // Chuẩn hóa voice TRƯỚC khi gom lô (`vietneu:*` chưa có model ⇒ Kokoro).
    let routed: Vec<TtsBatchItem> = items
        .iter()
        .map(|it| TtsBatchItem {
            text: it.text.clone(),
            voice: super::tts_vieneu::route_voice(&it.voice),
        })
        .collect();

    // Câu dịch lỗi ⇒ không đọc nhãn lỗi thành tiếng (giống `preview_single_line`).
    let engines: Vec<BatchEngine> = routed
        .iter()
        .map(|it| {
            if crate::translate::is_translate_error(&it.text) {
                BatchEngine::Skip
            } else {
                effective_engine(&it.voice)
            }
        })
        .collect();

    let groups = plan_groups(&engines);
    let temp_dir =
        std::env::temp_dir().join(format!("sublix_tts_batch_{}", super::gen_unique_id()));
    fs::create_dir_all(&temp_dir)
        .with_context(|| format!("Tạo thư mục tạm {}", temp_dir.display()))?;

    let mut entries: Vec<(usize, ItemOutcome)> = Vec::with_capacity(total);
    for group in &groups {
        if super::is_dubbing_cancelled() {
            entries.extend(cancelled_items(group));
            continue;
        }
        match group.engine {
            BatchEngine::PerLine => {
                for &i in &group.indices {
                    if super::is_dubbing_cancelled() {
                        entries.push((i, ItemOutcome::failed("Đã dừng theo yêu cầu của bạn.")));
                        continue;
                    }
                    entries.push((i, synth_one(&routed[i], &temp_dir, i)));
                }
            }
            _ => entries.extend(batch_group(group, &routed, &temp_dir)),
        }
    }
    // Câu bị `Skip` (dịch lỗi) — đánh dấu lỗi riêng.
    for (i, engine) in engines.iter().enumerate() {
        if *engine == BatchEngine::Skip {
            entries.push((
                i,
                ItemOutcome::failed("Câu này dịch lỗi nên không có bản dịch để đọc."),
            ));
        }
    }

    let _ = fs::remove_dir_all(&temp_dir);
    info!(
        "TTS batch xong: {}/{} câu OK ({} lô)",
        entries.iter().filter(|(_, o)| o.ok).count(),
        total,
        groups.len()
    );

    let outcomes = place_outcomes(total, &entries);
    Ok(TtsBatchResponse {
        results: outcomes
            .into_iter()
            .enumerate()
            .map(|(index, o)| TtsBatchItemResult {
                index,
                ok: o.ok,
                audio: o.audio,
                error: o.error,
            })
            .collect(),
    })
}
