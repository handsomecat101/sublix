//! TSK-SHORTS-07 — logic thuần cho UI "Video ngắn" (không React, không I/O).
//!
//! Chọn cửa sổ nằm ở `shortsSelect.ts` (bản TS của `shorts/select.rs`).
//! File này giữ tuỳ chọn UI, kiểm đầu vào, dựng request `shorts_build` và
//! nhãn tiếng Việt.

import type {
  LabAnalysis,
  LabJunkSegment,
  LabScene,
  LabSource,
  LabTranscriptLine,
  ShortsBuildRequest,
  ShortsCaptionInput,
} from "../tauri";
import {
  SHORTS_MAX_WINDOWS,
  type ShortsAnalysisInput,
  type ShortsProfileSec,
  type ShortsSuggestion,
} from "./shortsSelect.ts";

export type ShortsCanvasMode = "blur" | "crop" | "split";
export type ShortsCaptionPresetId = "pop-amber" | "karaoke-cyan" | "reveal";

export {
  SHORTS_MAX_WINDOWS,
  SHORTS_MIN_WINDOWS,
  SHORTS_MIN_WINDOW_SEC,
  SHORTS_PROFILE_OPTIONS,
  defaultSelectedKeys,
  formatClock,
  formatWindow,
  mockShortsWindows,
  parseClock,
  parseRange,
  selectShortsWindows,
  suggestionKey,
} from "./shortsSelect.ts";
export type {
  ShortsAnalysisInput,
  ShortsProfileSec,
  ShortsSelection,
  ShortsSuggestion,
} from "./shortsSelect.ts";

export const SHORTS_CAPTION_OPTIONS: readonly { id: ShortsCaptionPresetId; label: string }[] = [
  { id: "pop-amber", label: "Vàng nảy" },
  { id: "karaoke-cyan", label: "Karaoke xanh" },
  { id: "reveal", label: "Hiện dần" },
];
export const SHORTS_CANVAS_OPTIONS: readonly { id: ShortsCanvasMode; label: string; hint: string }[] = [
  { id: "blur", label: "Nền mờ", hint: "Giữ trọn khung, nền phóng to làm mờ" },
  { id: "crop", label: "Cắt giữa", hint: "Phóng to phủ kín, cắt theo tâm" },
  { id: "split", label: "Chia đôi", hint: "Nửa trên cận cảnh, nửa dưới toàn khung" },
];

export interface ShortsSetup {
  sourcePath: string;
  outputDir: string;
  profileSec: ShortsProfileSec;
  canvasMode: ShortsCanvasMode;
  captionPreset: ShortsCaptionPresetId;
  hookText: string;
}

/** Nội dung caption gửi backend: giữ mốc tuyệt đối, backend cắt theo cửa sổ. */
export function captionInputs(analysis: ShortsAnalysisInput | null | undefined): ShortsCaptionInput[] {
  return (analysis?.transcript ?? [])
    .filter((line) => Number.isFinite(line.start) && Number.isFinite(line.end)
      && line.end > line.start && line.text.trim().length > 0)
    .map((line) => ({ start: line.start, end: line.end, text: line.text.trim() }));
}

/** Tạo request `shorts_build` từ lựa chọn UI. */
export function buildShortsRequest(
  setup: ShortsSetup,
  analysis: ShortsAnalysisInput | null | undefined,
  selected: ShortsSuggestion[],
): ShortsBuildRequest {
  return {
    source: setup.sourcePath,
    outputDir: setup.outputDir,
    windows: selected.slice(0, SHORTS_MAX_WINDOWS).map((window) => ({
      sourceIdx: window.sourceIdx,
      start: window.start,
      end: window.end,
      score: window.score,
      cutsceneScore: window.cutsceneScore,
      dialogueRatio: window.dialogueRatio,
      cutCount: window.cutCount,
      silenceRatio: window.silenceRatio,
      reasons: [...window.reasons],
    })),
    canvas: { mode: setup.canvasMode, focusX: 0.5, focusY: 0.5 },
    captions: captionInputs(analysis),
    captionPreset: setup.captionPreset,
    hookText: setup.hookText.trim(),
    showProgress: true,
    renderPreset: "medium",
  };
}

/** Trả lỗi tiếng Việt hoặc null nếu hợp lệ. */
export function validateShortsSetup(setup: ShortsSetup, selectedCount: number): string | null {
  if (!setup.sourcePath.trim()) return "Chọn một video dài trước khi phân tích.";
  if (!setup.outputDir.trim()) return "Chọn thư mục đầu ra cho clip.";
  if (!([30, 60, 90] as const).includes(setup.profileSec)) return "Profile phải là 30, 60 hoặc 90 giây.";
  if (!SHORTS_CANVAS_OPTIONS.some((item) => item.id === setup.canvasMode)) return "Chế độ khung không hợp lệ.";
  if (!SHORTS_CAPTION_OPTIONS.some((item) => item.id === setup.captionPreset)) return "Kiểu phụ đề không hợp lệ.";
  if (selectedCount < 1) return "Chọn ít nhất 1 clip để dựng.";
  if (selectedCount > SHORTS_MAX_WINDOWS) return `Chọn tối đa ${SHORTS_MAX_WINDOWS} clip mỗi lượt.`;
  return null;
}

/** Tên file khớp `batch::make_output_name` của Rust. */
export function makeOutputName(index: number, start: number, end: number): string {
  const ms = (value: number) => String(Math.round(Math.max(0, value) * 1000)).padStart(7, "0");
  return `short_${String(index + 1).padStart(2, "0")}_${ms(start)}-${ms(end)}.mp4`;
}

export function defaultOutputDir(downloadsDir: string): string {
  return `${downloadsDir.replace(/[\\/]+$/, "")}\\Shorts`;
}

export function fileBaseName(path: string): string {
  const name = path.split(/[\\/]/).filter(Boolean).pop() ?? "video";
  return name.replace(/\.[^.]+$/, "");
}

/** Nhãn tiếng Việt cho stage backend `shorts:progress`. */
export function shortsStageLabel(stage: string): string {
  switch (stage) {
    case "prepare": return "Chuẩn bị clip";
    case "render": return "Đang render";
    case "qa": return "Đang kiểm QA";
    case "done": return "Hoàn tất";
    default: return "Đang xử lý";
  }
}

/** Gộp kết quả `labApi.analyze` (UI) về kiểu thuần của model. */
export function toShortsAnalysis(result: {
  sources?: LabSource[];
  junkSegments?: LabJunkSegment[];
  scenes?: LabScene[];
  transcript?: LabTranscriptLine[];
}): ShortsAnalysisInput {
  return {
    sources: result.sources ?? [],
    junk: result.junkSegments ?? [],
    scenes: result.scenes ?? [],
    transcript: result.transcript ?? [],
  };
}

// Alias để nơi khác dùng kiểu `LabAnalysis` vẫn import được từ model này.
export type ShortsLabAnalysis = Pick<LabAnalysis, "sources" | "junk" | "scenes" | "transcript">;
