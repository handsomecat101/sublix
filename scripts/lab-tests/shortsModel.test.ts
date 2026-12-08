import test from "node:test";
import assert from "node:assert/strict";
import {
  buildShortsRequest,
  captionInputs,
  defaultOutputDir,
  defaultSelectedKeys,
  formatClock,
  makeOutputName,
  mockShortsWindows,
  parseClock,
  parseRange,
  selectShortsWindows,
  toShortsAnalysis,
  validateShortsSetup,
  type ShortsAnalysisInput,
  type ShortsSetup,
} from "../../src/lib/lab/shortsModel.ts";
import type { LabScene, LabTranscriptLine } from "../../src/lib/tauri.ts";

function analysis(duration = 600): ShortsAnalysisInput {
  const scenes: LabScene[] = [
    { sourceIdx: 0, start: 0, end: 150, score: 0.8, features: { letterboxCover: 0.2, letterboxStrength: 0.2, hardsubCover: 0, dialogueDensity: 0.5, silenceCover: 0.05 } },
    { sourceIdx: 0, start: 150, end: 300, score: 0.4, features: { letterboxCover: 0.1, letterboxStrength: 0.1, hardsubCover: 0, dialogueDensity: 0.2, silenceCover: 0.2 } },
    { sourceIdx: 0, start: 300, end: 450, score: 0.9, features: { letterboxCover: 0.3, letterboxStrength: 0.3, hardsubCover: 0, dialogueDensity: 0.6, silenceCover: 0.03 } },
    { sourceIdx: 0, start: 450, end: duration, score: 0.5, features: { letterboxCover: 0.1, letterboxStrength: 0.1, hardsubCover: 0, dialogueDensity: 0.3, silenceCover: 0.1 } },
  ];
  const transcript: LabTranscriptLine[] = [];
  for (let start = 0; start < duration - 10; start += 10) {
    transcript.push({ sourceIdx: 0, start, end: start + 8, text: `câu ${start}` });
  }
  return {
    sources: [{ id: "s1", name: "long.mp4", durationSec: duration, sizeMb: 1000, fps: 30, resolution: "1920x1080", hasSubtitles: false }],
    junk: [{ id: 1, type: "intro", sourceName: "long.mp4", timeRange: "00:00:00 - 00:00:10", reason: "intro", restored: false }],
    scenes,
    transcript,
  };
}

const setup: ShortsSetup = {
  sourcePath: "D:\\Game\\long.mp4",
  outputDir: "D:\\Out\\Shorts",
  profileSec: 30,
  canvasMode: "blur",
  captionPreset: "pop-amber",
  hookText: "  Bạn sẽ không tin nổi  ",
};

test("parseClock/parseRange đọc mốc thời gian", () => {
  assert.equal(parseClock("01:02:03.5"), 3723.5);
  assert.equal(parseClock("1:05"), 65);
  assert.equal(parseClock("12"), 12);
  assert.deepEqual(parseRange("00:00:10 - 00:00:20"), { start: 10, end: 20 });
  assert.equal(parseRange("00:00:20 - 00:00:10"), null);
});

test("formatClock và makeOutputName khớp backend", () => {
  assert.equal(formatClock(65), "1:05");
  assert.equal(formatClock(3725), "1:02:05");
  assert.equal(makeOutputName(0, 10, 40), "short_01_0010000-0040000.mp4");
  assert.equal(defaultOutputDir("C:\\Users\\TTC\\Downloads\\"), "C:\\Users\\TTC\\Downloads\\Shorts");
});

test("chọn 30 giây: 3–8 cửa sổ, không trùng, né rác", () => {
  const result = selectShortsWindows(analysis(), 30);
  assert.ok(result.windows.length >= 3 && result.windows.length <= 8);
  assert.ok(result.considered >= result.windows.length);
  for (const window of result.windows) {
    assert.equal(Math.round(window.end - window.start), 30);
    assert.ok(window.start >= 10 - 1e-6, "không chọn vào intro");
    assert.ok(window.reasons.length > 0);
    assert.ok(window.label.includes("–"));
  }
  for (let i = 0; i < result.windows.length; i += 1) {
    for (let j = i + 1; j < result.windows.length; j += 1) {
      const a = result.windows[i];
      const b = result.windows[j];
      assert.ok(a.end <= b.start + 1e-6 || b.end <= a.start + 1e-6, "clip bị trùng");
    }
  }
});

test("profile 60 và 90 giữ đúng độ dài", () => {
  for (const profile of [60, 90] as const) {
    const result = selectShortsWindows(analysis(600), profile);
    assert.ok(result.windows.length >= 3);
    for (const window of result.windows) assert.equal(Math.round(window.end - window.start), profile);
  }
});

test("chọn mặc định 3 clip và request đúng dữ liệu", () => {
  const input = analysis();
  const selection = selectShortsWindows(input, 30);
  const keys = defaultSelectedKeys(selection.windows);
  assert.equal(keys.length, 3);
  const selected = selection.windows.filter((window) => keys.includes(window.key));
  const request = buildShortsRequest(setup, input, selected);
  assert.equal(request.source, setup.sourcePath);
  assert.equal(request.outputDir, setup.outputDir);
  assert.equal(request.windows.length, 3);
  assert.equal(request.windows[0].reasons.length > 0, true);
  assert.deepEqual(request.canvas, { mode: "blur", focusX: 0.5, focusY: 0.5 });
  assert.equal(request.captionPreset, "pop-amber");
  assert.equal(request.hookText, "Bạn sẽ không tin nổi");
  assert.equal(request.showProgress, true);
  assert.equal(request.captions.length, input.transcript.length);
});

test("validateShortsSetup bắt lỗi thiếu nguồn/thư mục/số clip", () => {
  assert.equal(validateShortsSetup(setup, 1), null);
  assert.ok(validateShortsSetup({ ...setup, sourcePath: "" }, 1));
  assert.ok(validateShortsSetup({ ...setup, outputDir: "  " }, 1));
  assert.ok(validateShortsSetup(setup, 0));
  assert.ok(validateShortsSetup(setup, 9));
});

test("captionInputs bỏ câu rỗng/sai mốc", () => {
  const input = analysis(60);
  input.transcript.push({ sourceIdx: 0, start: 10, end: 10, text: "rỗng" });
  input.transcript.push({ sourceIdx: 0, start: 20, end: 25, text: "   " });
  const captions = captionInputs(input);
  assert.ok(captions.length > 0);
  assert.ok(captions.every((cue) => cue.end > cue.start && cue.text.trim().length > 0));
});

test("mockShortsWindows có 3 clip và không vượt profile", () => {
  const windows = mockShortsWindows(600, 60);
  assert.equal(windows.length, 3);
  for (const window of windows) assert.ok(window.end - window.start <= 60 + 1e-6);
});

test("toShortsAnalysis map junkSegments sang junk", () => {
  const input = toShortsAnalysis({
    sources: analysis().sources,
    junkSegments: analysis().junk,
    scenes: analysis().scenes,
    transcript: analysis().transcript,
  });
  assert.equal(input.junk.length, 1);
  assert.equal(input.junk[0].timeRange, "00:00:00 - 00:00:10");
});
