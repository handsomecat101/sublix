//! TSK-TTS-FAST — test logic thuần của lô TTS (chia lô + ghép kết quả theo index).
//! Chạy: node --test scripts/tts-batch-tests/voiceBatch.test.ts

import test from "node:test";
import assert from "node:assert/strict";

import {
  chunkForBatch,
  mergeBatchResults,
  VOICE_BATCH_MAX,
  VOICE_BATCH_MIN,
  VOICE_BATCH_SIZE,
  type BatchItemResult,
} from "../../src/lib/studio/voiceBatch.ts";

const seq = (n: number): number[] => Array.from({ length: n }, (_, i) => i);

test("voiceBatch: kích thước lô nằm trong khoảng 20–30", () => {
  assert.ok(
    VOICE_BATCH_SIZE >= VOICE_BATCH_MIN && VOICE_BATCH_SIZE <= VOICE_BATCH_MAX,
    `VOICE_BATCH_SIZE=${VOICE_BATCH_SIZE} phải nằm trong [${VOICE_BATCH_MIN}, ${VOICE_BATCH_MAX}]`,
  );
});

test("voiceBatch: chia lô đúng số lô và phần dư", () => {
  // 25 câu → đúng 1 lô
  const one = chunkForBatch(seq(25), VOICE_BATCH_SIZE);
  assert.equal(one.length, 1);
  assert.equal(one[0].length, 25);

  // 26 câu → 2 lô: 25 + 1
  const two = chunkForBatch(seq(26), VOICE_BATCH_SIZE);
  assert.equal(two.length, 2);
  assert.equal(two[0].length, 25);
  assert.equal(two[1].length, 1);

  // 60 câu → 3 lô (25 + 25 + 10)
  const three = chunkForBatch(seq(60), VOICE_BATCH_SIZE);
  assert.equal(three.length, 3);
  assert.deepEqual(three.map((c) => c.length), [25, 25, 10]);
});

test("voiceBatch: lô rỗng khi không có câu nào", () => {
  assert.deepEqual(chunkForBatch([], VOICE_BATCH_SIZE), []);
  assert.deepEqual(chunkForBatch(seq(0), VOICE_BATCH_SIZE), []);
});

test("voiceBatch: giữ nguyên thứ tự phần tử khi chia lô", () => {
  const items = ["a", "b", "c", "d", "e"];
  const chunks = chunkForBatch(items, 2);
  assert.deepEqual(chunks, [["a", "b"], ["c", "d"], ["e"]]);
  // Gom lại = mảng gốc (không mất, không đảo)
  assert.deepEqual(chunks.flat(), items);
});

test("voiceBatch: size <= 0 thì ném lỗi (không chia vô hạn)", () => {
  assert.throws(() => chunkForBatch(seq(3), 0), RangeError);
  assert.throws(() => chunkForBatch(seq(3), -1), RangeError);
  assert.throws(() => chunkForBatch(seq(3), NaN), RangeError);
});

test("voiceBatch: ghép kết quả theo index kể cả khi results trả lộn xộn", () => {
  const total = 4;
  const results = [
    { index: 2, ok: true, audio: "data:audio/mp3;base64,CCC", error: null },
    { index: 0, ok: true, audio: "data:audio/mp3;base64,AAA", error: null },
    { index: 3, ok: true, audio: "data:audio/mp3;base64,DDD", error: null },
    { index: 1, ok: true, audio: "data:audio/mp3;base64,BBB", error: null },
  ];
  const merged = mergeBatchResults(results, total);
  assert.equal(merged.length, total);
  assert.deepEqual(
    merged.map((r) => r.audio),
    [
      "data:audio/mp3;base64,AAA",
      "data:audio/mp3;base64,BBB",
      "data:audio/mp3;base64,CCC",
      "data:audio/mp3;base64,DDD",
    ],
  );
  assert.ok(merged.every((r) => r.ok));
  assert.deepEqual(
    merged.map((r) => r.index),
    [0, 1, 2, 3],
  );
});

test("voiceBatch: câu lỗi (ok=false) không làm mất câu khác", () => {
  const results = [
    { index: 0, ok: true, audio: "data:audio/mp3;base64,AAA", error: null },
    { index: 1, ok: false, audio: null, error: "voice lỗi" },
    { index: 2, ok: true, audio: "data:audio/mp3;base64,CCC", error: null },
  ];
  const merged = mergeBatchResults(results, 3);
  assert.equal(merged.length, 3);
  assert.equal(merged[0].ok, true);
  assert.equal(merged[0].audio, "data:audio/mp3;base64,AAA");
  assert.equal(merged[1].ok, false);
  assert.equal(merged[1].audio, null);
  assert.equal(merged[1].error, "voice lỗi");
  assert.equal(merged[2].ok, true);
  assert.equal(merged[2].audio, "data:audio/mp3;base64,CCC");
});

test("voiceBatch: thiếu kết quả ⇒ coi như lỗi (giữ nguyên tiếng cũ)", () => {
  const merged = mergeBatchResults(
    [{ index: 1, ok: true, audio: "data:audio/mp3;base64,BBB", error: null }],
    3,
  );
  assert.equal(merged.length, 3);
  assert.equal(merged[0].ok, false);
  assert.equal(merged[0].audio, null);
  assert.ok(merged[0].error, "phải có error khi thiếu kết quả");
  assert.equal(merged[1].ok, true);
  assert.equal(merged[2].ok, false);
});

test("voiceBatch: index trùng ⇒ lấy lần xuất hiện đầu tiên", () => {
  const merged = mergeBatchResults(
    [
      { index: 0, ok: true, audio: "FIRST", error: null },
      { index: 0, ok: true, audio: "SECOND", error: null },
    ],
    1,
  );
  assert.equal(merged.length, 1);
  assert.equal(merged[0].audio, "FIRST");
});

test("voiceBatch: index ngoài phạm vi ⇒ bỏ qua", () => {
  const merged = mergeBatchResults(
    [
      { index: 0, ok: true, audio: "AAA", error: null },
      { index: 5, ok: true, audio: "OUT", error: null },
      { index: -1, ok: true, audio: "NEG", error: null },
    ],
    2,
  );
  assert.equal(merged.length, 2);
  assert.equal(merged[0].audio, "AAA");
  assert.equal(merged[1].ok, false);
  assert.equal(merged[1].audio, null);
});

test("voiceBatch: backend trả về rỗng ⇒ mọi câu đều lỗi, không crash", () => {
  const merged = mergeBatchResults([], 3);
  assert.equal(merged.length, 3);
  assert.ok(merged.every((r) => !r.ok && r.audio === null));
});

test("voiceBatch: mô phỏng vòng lồng tiếng — đếm ok / lỗi / bỏ qua", () => {
  // 1 lô 25 câu; backend lỗi ở câu 7 và 19.
  const items = seq(25);
  const batches = chunkForBatch(items, VOICE_BATCH_SIZE);
  assert.equal(batches.length, 1);

  const failed = new Set([7, 19]);
  const results: BatchItemResult[] = items.map((i) =>
    failed.has(i)
      ? { index: i, ok: false, audio: null, error: "lỗi mô phỏng" }
      : { index: i, ok: true, audio: `data:audio/mp3;base64,${i}`, error: null },
  );
  // Xáo trộn thứ tự trả về để chắc chắn ghép đúng theo index.
  const merged = mergeBatchResults([...results].reverse(), items.length);

  let okCount = 0;
  let failedCount = 0;
  for (const r of merged) {
    if (r.ok && r.audio) okCount++;
    else failedCount++;
  }
  assert.equal(okCount, 23);
  assert.equal(failedCount, 2);
  assert.equal(okCount + failedCount, items.length);
});
