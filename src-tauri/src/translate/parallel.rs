//! Dịch lô **chạy SONG SONG có giới hạn** (TSK-TTS-FAST — phần C).
//!
//! Vì sao: bước tạo phụ đề bị "ỳ ạch" chủ yếu vì **dịch MiniMax (mạng)** —
//! 323 câu / chunk 15 ⇒ 22 lượt gọi API **tuần tự**, mỗi lượt cộng dồn latency.
//! Chạy ≤4 chunk song song ⇒ tổng thời gian gần bằng `ceil(22/4)` lượt thay vì 22 lượt.
//!
//! Ràng buộc (xem `translate/mod.rs::translate_batch_with_config`):
//! - Tối đa `crate::translate::TRANSLATE_PARALLEL_CHUNKS` luồng đồng thời.
//! - **KHÔNG** thêm dependency: dùng `std::thread::scope` + hàng đợi index bằng `AtomicUsize`.
//! - Kết quả ghép lại theo **đúng thứ tự câu gốc** (chunk hoàn thành lộn xộn vẫn đúng chỗ).
//! - Cờ huỷ giữ nguyên semantics "trả partial" của bản tuần tự.
//!
//! Module này **không gọi mạng** ⇒ test được hoàn toàn thuần (`parallel_tests.rs`).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Kết quả dịch của MỘT chunk.
///
/// `source_len` = số câu gốc của chunk; dùng để phát hiện chunk bị **thiếu**
/// (huỷ giữa chừng / provider trả thiếu) ⇒ khi đó phải CẮT chuỗi kết quả tại đó
/// để chỉ số kết quả vẫn khớp chỉ số câu gốc (caller map `results[i]` ⇄ `items[i]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkOutcome {
    /// Bản dịch của chunk, theo thứ tự câu gốc trong chunk.
    pub translated: Vec<String>,
    /// Số câu gốc của chunk (tiền tố của chunk đã dịch được vẫn khớp thứ tự).
    pub source_len: usize,
}

/// Chia `total` câu thành các chunk, mỗi chunk tối đa `chunk_size` câu.
///
/// Trả về các cặp `(start, end)` (end **exclusive**), theo thứ tự tăng dần.
/// `chunk_size == 0` ⇒ không chia (trả về rỗng) thay vì panic.
pub fn chunk_bounds(total: usize, chunk_size: usize) -> Vec<(usize, usize)> {
    if chunk_size == 0 || total == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start = 0usize;
    while start < total {
        let end = start.saturating_add(chunk_size).min(total);
        out.push((start, end));
        start = end;
    }
    out
}

/// Chạy `count` tác vụ **song song** với tối đa `max_parallel` luồng đồng thời.
///
/// - `should_stop()` được kiểm tra **trước khi** lấy tác vụ kế tiếp ⇒ khi trả `true`
///   (cờ huỷ) các tác vụ còn lại KHÔNG chạy ⇒ slot của chúng là `None`.
/// - `worker(index)` chạy trên luồng worker (có thể song song với nhau).
/// - Kết quả trả về theo **đúng thứ tự index** (không phụ thuộc thứ tự hoàn thành).
/// - Slot `None` = tác vụ đó không chạy (do huỷ).
///
/// Không chặn vô hạn, không deadlock: mỗi worker tự lấy index từ một bộ đếm nguyên tử;
/// `worker` là closure đồng bộ nên không thể treo vòng lặp.
pub fn map_bounded<S, F, R>(
    count: usize,
    max_parallel: usize,
    should_stop: S,
    worker: F,
) -> Vec<Option<R>>
where
    S: Fn() -> bool + Sync,
    F: Fn(usize) -> R + Sync,
    R: Send,
{
    if count == 0 {
        return Vec::new();
    }
    let workers = max_parallel.max(1).min(count);

    let slots: Mutex<Vec<Option<R>>> = Mutex::new((0..count).map(|_| None).collect());
    let next = AtomicUsize::new(0);

    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                if should_stop() {
                    break;
                }
                let idx = next.fetch_add(1, Ordering::SeqCst);
                if idx >= count {
                    break;
                }
                let value = worker(idx);
                // Mutex chỉ giữ trong thời gian rất ngắn (ghi 1 slot) — không giữ khi
                // gọi API ⇒ không chặn các worker khác.
                let mut guard = slots.lock().unwrap_or_else(|e| e.into_inner());
                guard[idx] = Some(value);
            });
        }
    });

    slots
        .into_inner()
        .unwrap_or_else(|e| e.into_inner())
}

/// Ghép kết quả các chunk theo **đúng thứ tự câu gốc**.
///
/// Quy tắc (giữ nguyên semantics "partial" của bản tuần tự):
/// - Chunk `None` (bị huỷ, không chạy) ⇒ **DỪNG** tại đó, trả về phần đã có.
/// - Chunk dịch được ít hơn số câu gốc ⇒ ghép phần đã có (vẫn đúng thứ tự vì
///   provider trả kết quả theo thứ tự câu gốc) rồi **DỪNG** — để chỉ số kết quả
///   không lệch so với chỉ số câu gốc.
pub fn assemble_ordered(outcomes: &[Option<ChunkOutcome>]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for slot in outcomes {
        let Some(outcome) = slot else {
            // Chunk bị huỷ ⇒ dừng (partial).
            break;
        };
        let take = outcome.translated.len().min(outcome.source_len);
        out.extend(outcome.translated[..take].iter().cloned());
        if outcome.translated.len() != outcome.source_len {
            // Chunk thiếu ⇒ dừng để giữ alignment chỉ số.
            break;
        }
    }
    out
}
