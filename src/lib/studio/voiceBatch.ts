//! Logic thuần cho lô TTS của Studio (TSK-TTS-FAST) — test được bằng `node --test`.
//!
//! Vì sao cần: gọi TTS **1 câu = 1 lệnh IPC** ⇒ mỗi câu mở tiến trình Python và
//! nạp lại model ONNX (~325 MB) ⇒ ~14 s/câu (323 câu ≈ 75 phút). Gộp **20–30 câu
//! = 1 lệnh IPC** ⇒ backend chỉ nạp model 1 lần cho cả lô.
//!
//! Module này KHÔNG import React / Tauri — chỉ thuần logic để test.

/** Số câu tối đa trong 1 lô TTS (20–30 theo đặc tả TSK-TTS-FAST). */
export const VOICE_BATCH_MAX = 30;

/** Số câu tối đa trong 1 lô TTS (20–30 theo đặc tả TSK-TTS-FAST). */
export const VOICE_BATCH_MIN = 20;

/** Kích thước lô TTS dùng mặc định trong Studio. */
export const VOICE_BATCH_SIZE = 25;

/** 1 kết quả TTS trả về từ backend (`dubbing_preview_tts_batch`). */
export interface BatchItemResult {
  /** Vị trí của câu trong mảng `items` **đã gửi** (0-based). */
  index: number;
  /** Câu có tạo được tiếng không. */
  ok: boolean;
  /** data URI base64 (`data:audio/mp3;base64,…`) hoặc `null` nếu lỗi. */
  audio: string | null;
  /** Mô tả lỗi (null nếu không lỗi). */
  error: string | null;
}

/**
 * Chia mảng thành các lô, mỗi lô tối đa `size` phần tử.
 * - Giữ nguyên thứ tự phần tử.
 * - Mảng rỗng ⇒ trả về mảng rỗng (không lô nào).
 * - Lô cuối có thể ngắn hơn `size` (phần dư).
 */
export function chunkForBatch<T>(items: T[], size: number): T[][] {
  if (!Number.isFinite(size) || size < 1) {
    throw new RangeError(`chunkForBatch: size phải >= 1, nhận ${size}`);
  }
  const step = Math.floor(size);
  const out: T[][] = [];
  for (let i = 0; i < items.length; i += step) {
    out.push(items.slice(i, i + step));
  }
  return out;
}

/**
 * Ghép kết quả trả về theo `index` (KHÔNG tin thứ tự mảng trả về).
 *
 * - Trả về mảy có **đúng `total` phần tử**, theo thứ tự index 0..total-1.
 * - Câu không có trong `results` ⇒ coi như lỗi (`ok=false`, `audio=null`).
 * - `index` trùng nhau ⇒ lấy lần xuất hiện **đầu tiên**.
 * - `index` ngoài phạm vi `[0, total)` ⇒ bỏ qua.
 */
export function mergeBatchResults(
  results: Array<{ index: number; ok: boolean; audio: string | null; error: string | null }>,
  total: number,
): BatchItemResult[] {
  const byIndex = new Map<number, BatchItemResult>();
  for (const r of results ?? []) {
    if (!r || typeof r.index !== "number") continue;
    if (r.index < 0 || r.index >= total) continue;
    if (byIndex.has(r.index)) continue;
    byIndex.set(r.index, {
      index: r.index,
      ok: !!r.ok,
      audio: r.audio ?? null,
      error: r.error ?? null,
    });
  }
  const out: BatchItemResult[] = [];
  for (let i = 0; i < total; i++) {
    out.push(
      byIndex.get(i) ?? {
        index: i,
        ok: false,
        audio: null,
        error: "Thiếu kết quả TTS từ backend",
      },
    );
  }
  return out;
}
