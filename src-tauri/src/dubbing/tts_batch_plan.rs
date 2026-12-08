//! Phần THUẦN của TTS theo lô (TSK-TTS-FAST phần A) — KHÔNG sidecar, KHÔNG ổ đĩa.
//!
//! Tách riêng để test được hoàn toàn (không chạy model, không spawn Python):
//! - `plan_groups`: gom câu theo engine (mỗi engine 1 lô ⇒ nạp model 1 lần).
//! - `place_outcomes`: ghép kết quả về đúng thứ tự `items` gốc.
//!
//! Xem `tts_batch.rs` (phần sidecar) và `tts_batch_tests.rs` (test).

/// Engine xử lý 1 câu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchEngine {
    /// Kokoro ONNX — chạy được theo lô (nạp model 1 lần).
    Kokoro,
    /// VieNeu TTS v3 — chạy được theo lô.
    VieNeu,
    /// ZeroTTS — chạy được theo lô (cần model + deps).
    ZeroTts,
    /// Edge-TTS / cloud — giữ nguyên đường từng câu.
    PerLine,
    /// Câu không đọc được (nhãn lỗi dịch) — bỏ qua, không vào lô nào.
    Skip,
}

/// Engine theo TIỀN TỐ voice (thuần — không đụng ổ đĩa).
pub fn engine_prefix(voice: &str) -> BatchEngine {
    let v = voice.trim();
    if v.starts_with(super::KOKORO_VOICE_PREFIX) {
        BatchEngine::Kokoro
    } else if v.starts_with(super::VIETNEU_VOICE_PREFIX) {
        BatchEngine::VieNeu
    } else if v.starts_with(super::tts_zerotts::VOICE_PREFIX) {
        BatchEngine::ZeroTts
    } else {
        BatchEngine::PerLine
    }
}

/// Một lô: các câu cùng engine, theo đúng thứ tự `items` gốc.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupPlan {
    pub engine: BatchEngine,
    /// Vị trí (0-based) của các câu trong `items` gốc.
    pub indices: Vec<usize>,
}

/// Gom câu theo engine: mỗi engine 1 lô, `Skip` không vào lô nào.
/// `engines[i]` là engine của câu thứ `i` → `indices` giữ đúng thứ tự gốc.
pub fn plan_groups(engines: &[BatchEngine]) -> Vec<GroupPlan> {
    let mut groups: Vec<GroupPlan> = Vec::new();
    for (idx, engine) in engines.iter().enumerate() {
        if *engine == BatchEngine::Skip {
            continue;
        }
        match groups.iter_mut().find(|g| g.engine == *engine) {
            Some(g) => g.indices.push(idx),
            None => groups.push(GroupPlan { engine: *engine, indices: vec![idx] }),
        }
    }
    groups
}

/// Kết quả thô của 1 câu (chưa gắn `index`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemOutcome {
    pub ok: bool,
    pub audio: Option<String>,
    pub error: Option<String>,
}

impl ItemOutcome {
    /// Câu hỏng (lỗi riêng của câu này — câu khác vẫn OK).
    pub fn failed(msg: impl Into<String>) -> Self {
        Self { ok: false, audio: None, error: Some(msg.into()) }
    }
}

/// Ghép kết quả về ĐÚNG thứ tự `items` gốc.
///
/// `entries` là cặp `(index gốc, kết quả)` — thứ tự trong `entries` KHÔNG quan trọng
/// (kết quả lô về muộn hay ngược thứ tự vẫn ra đúng thứ tự gốc). Câu thiếu kết quả
/// ⇒ `ok=false` + `error` giải thích.
pub fn place_outcomes(total: usize, entries: &[(usize, ItemOutcome)]) -> Vec<ItemOutcome> {
    let mut out: Vec<ItemOutcome> = (0..total)
        .map(|_| ItemOutcome::failed("Không có kết quả cho câu này."))
        .collect();
    for (index, outcome) in entries {
        if *index < total {
            out[*index] = outcome.clone();
        }
    }
    out
}

#[cfg(test)]
#[path = "tts_batch_tests.rs"]
mod tests;
