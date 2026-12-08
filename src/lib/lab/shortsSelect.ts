//! TSK-SHORTS-07 — chọn cửa sổ clip cho UI "Video ngắn".
//!
//! Bản TypeScript của `src-tauri/src/shorts/select.rs`, thêm `profileSec`
//! (30/60/90) để người dùng chọn độ dài mỗi clip. Hàm thuần, không React/I/O.

import type {
  LabJunkSegment,
  LabScene,
  LabSource,
  LabTranscriptLine,
  ShortsClipWindow,
} from "../tauri";

export type ShortsProfileSec = 30 | 60 | 90;
export const SHORTS_PROFILE_OPTIONS: readonly ShortsProfileSec[] = [30, 60, 90];
export const SHORTS_MIN_WINDOWS = 3;
export const SHORTS_MAX_WINDOWS = 8;
export const SHORTS_MIN_WINDOW_SEC = 15;
const EPS = 1e-6;

export interface ShortsAnalysisInput {
  sources: LabSource[];
  junk: LabJunkSegment[];
  scenes: LabScene[];
  transcript: LabTranscriptLine[];
}

export interface ShortsSuggestion extends ShortsClipWindow {
  key: string;
  label: string;
}

export interface ShortsSelection {
  windows: ShortsSuggestion[];
  considered: number;
  notes: string[];
}

interface Span {
  start: number;
  end: number;
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

/** Parse `HH:MM:SS` / `MM:SS` / `SS` (chấp nhận dấu phẩy thập phân). */
export function parseClock(text: string): number | null {
  const cleaned = text.replace(/[^\d:.,]/g, "").replace(/,/g, ".");
  if (!cleaned) return null;
  const parts = cleaned.split(":").reverse();
  const seconds = Number(parts[0] ?? "");
  if (!Number.isFinite(seconds)) return null;
  const minutes = Number(parts[1] ?? 0);
  const hours = Number(parts[2] ?? 0);
  if (!Number.isFinite(minutes) || !Number.isFinite(hours)) return null;
  return hours * 3600 + minutes * 60 + seconds;
}

/** Parse khoảng `a - b` (cho phép gạch dài/ngắn). */
export function parseRange(text: string): Span | null {
  const parts = text.replace(/[–—]/g, "-").split("-");
  if (parts.length < 2) return null;
  const start = parseClock(parts[0]);
  const end = parseClock(parts[1]);
  if (start === null || end === null || end <= start) return null;
  return { start, end };
}

/** Định dạng giây thành `M:SS` hoặc `H:MM:SS`. */
export function formatClock(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) return "0:00";
  const total = Math.round(seconds);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  return h > 0
    ? `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`
    : `${m}:${String(s).padStart(2, "0")}`;
}

export function suggestionKey(window: ShortsClipWindow): string {
  return `${window.sourceIdx}:${window.start.toFixed(2)}:${window.end.toFixed(2)}`;
}

export function formatWindow(window: ShortsClipWindow): string {
  return `${formatClock(window.start)} – ${formatClock(window.end)}`;
}

function junkSpans(analysis: ShortsAnalysisInput): Span[][] {
  const out: Span[][] = analysis.sources.map(() => []);
  for (const junk of analysis.junk ?? []) {
    const index = analysis.sources.findIndex((source) => source.name === junk.sourceName);
    const range = parseRange(junk.timeRange);
    if (index >= 0 && range) out[index].push(range);
  }
  for (const list of out) list.sort((a, b) => a.start - b.start);
  return out;
}

function dialogueSpans(analysis: ShortsAnalysisInput): Span[][] {
  const out: Span[][] = analysis.sources.map(() => []);
  for (const line of analysis.transcript ?? []) {
    const list = out[line.sourceIdx];
    if (list && Number.isFinite(line.start) && Number.isFinite(line.end) && line.end > line.start) {
      list.push({ start: line.start, end: line.end });
    }
  }
  for (const list of out) list.sort((a, b) => a.start - b.start);
  return out;
}

function scenesBySource(analysis: ShortsAnalysisInput): LabScene[][] {
  const out: LabScene[][] = analysis.sources.map(() => []);
  for (const scene of analysis.scenes ?? []) {
    const list = out[scene.sourceIdx];
    if (list) list.push(scene);
  }
  for (const list of out) list.sort((a, b) => a.start - b.start);
  return out;
}

function subtractJunk(start: number, end: number, junk: Span[]): Span[] {
  const parts: Span[] = [];
  let cursor = start;
  for (const span of junk) {
    if (span.end <= cursor) continue;
    if (span.start >= end) break;
    if (span.start > cursor) parts.push({ start: cursor, end: Math.min(span.start, end) });
    cursor = Math.max(cursor, span.end);
    if (cursor >= end) break;
  }
  if (cursor < end) parts.push({ start: cursor, end });
  return parts.filter((part) => part.end - part.start > 0.01);
}

function overlapSecs(aStart: number, aEnd: number, bStart: number, bEnd: number): number {
  return Math.max(0, Math.min(aEnd, bEnd) - Math.max(aStart, bStart));
}

function coverage(spans: Span[], start: number, end: number): number {
  let total = 0;
  for (const span of spans) {
    if (span.end <= start) continue;
    if (span.start >= end) break;
    total += overlapSecs(span.start, span.end, start, end);
  }
  return total;
}

function sceneStats(scenes: LabScene[], start: number, end: number): {
  cutscene: number;
  cuts: number;
  silence: number;
} {
  if (end - start <= EPS || scenes.length === 0) return { cutscene: 0, cuts: 0, silence: 0 };
  let score = 0;
  let silence = 0;
  let covered = 0;
  let cuts = 0;
  for (const scene of scenes) {
    if (scene.end <= start) continue;
    if (scene.start >= end - EPS) break;
    const overlap = overlapSecs(scene.start, scene.end, start, end);
    if (overlap > EPS) {
      score += scene.score * overlap;
      silence += (scene.features?.silenceCover ?? 0) * overlap;
      covered += overlap;
    }
    if (scene.start > start + EPS && scene.start < end - EPS) cuts += 1;
  }
  if (covered <= EPS) return { cutscene: 0, cuts, silence: 0 };
  return {
    cutscene: clamp(score / covered, 0, 1),
    cuts,
    silence: clamp(silence / covered, 0, 1),
  };
}

function buildReasons(cutscene: number, talk: number, cuts: number, silence: number, junk: number): string[] {
  let main: string;
  if (cutscene >= 0.5) main = `cutscene mạnh (${cutscene.toFixed(2)})`;
  else if (talk >= 0.3) main = `thoại dày (${Math.round(talk * 100)}%)`;
  else if (cuts >= 2) main = `${cuts} nhịp cắt cảnh`;
  else if (silence <= 0.15) main = "ít khoảng lặng";
  else main = "cảnh liền mạch, tín hiệu yếu";
  return junk > 0 ? [main, `đã né ${junk} vùng rác`] : [main];
}

/** Chọn 3–8 cửa sổ dài `profileSec` giây từ kết quả phân tích. */
export function selectShortsWindows(
  analysis: ShortsAnalysisInput | null | undefined,
  profileSec: ShortsProfileSec = 60,
): ShortsSelection {
  const sources = analysis?.sources ?? [];
  if (!analysis || sources.length === 0) {
    return { windows: [], considered: 0, notes: ["Chưa có video nguồn nào trong kết quả phân tích."] };
  }
  const junk = junkSpans(analysis);
  const dialogue = dialogueSpans(analysis);
  const scenes = scenesBySource(analysis);
  const target = clamp(profileSec, SHORTS_MIN_WINDOW_SEC, 180);
  const candidates: ShortsSuggestion[] = [];
  let shortSource = 0;

  for (let index = 0; index < sources.length; index += 1) {
    const duration = sources[index]?.durationSec ?? 0;
    if (!Number.isFinite(duration) || duration < SHORTS_MIN_WINDOW_SEC) continue;
    if (duration < target) shortSource += 1;
    const junkRanges = junk[index] ?? [];
    const sceneList = scenes[index] ?? [];
    const talkSpans = dialogue[index] ?? [];
    const junkCount = junkRanges.length;

    for (const part of subtractJunk(0, duration, junkRanges)) {
      const partLen = part.end - part.start;
      if (partLen + EPS < SHORTS_MIN_WINDOW_SEC) continue;
      const len = Math.min(target, partLen);
      if (len + EPS < SHORTS_MIN_WINDOW_SEC) continue;
      const step = Math.max(len * 0.5, 3);
      for (let start = part.start; start + len <= part.end + EPS; start += step) {
        const end = start + len;
        const stats = sceneStats(sceneList, start, end);
        const talk = clamp(coverage(talkSpans, start, end) / len, 0, 1);
        const cutRatio = Math.min(1, stats.cuts / Math.max(len * 0.2, 1));
        const score = clamp(
          0.4 * stats.cutscene + 0.35 * talk + 0.15 * cutRatio + 0.1 * (1 - stats.silence),
          0,
          1,
        );
        const base: ShortsClipWindow = {
          sourceIdx: index,
          start,
          end,
          score,
          cutsceneScore: stats.cutscene,
          dialogueRatio: talk,
          cutCount: stats.cuts,
          silenceRatio: stats.silence,
          reasons: buildReasons(stats.cutscene, talk, stats.cuts, stats.silence, junkCount),
        };
        candidates.push({ ...base, key: suggestionKey(base), label: formatWindow(base) });
      }
    }
  }

  candidates.sort((a, b) => b.score - a.score || a.start - b.start || a.sourceIdx - b.sourceIdx);
  const chosen: ShortsSuggestion[] = [];
  for (const candidate of candidates) {
    if (chosen.some((item) => item.sourceIdx === candidate.sourceIdx
      && item.start < candidate.end - EPS && candidate.start < item.end - EPS)) continue;
    chosen.push(candidate);
    if (chosen.length >= SHORTS_MAX_WINDOWS) break;
  }

  const notes: string[] = [];
  if (candidates.length === 0) notes.push("Không có đoạn sạch nào đủ dài sau khi trừ vùng rác.");
  else if (chosen.length < SHORTS_MIN_WINDOWS) notes.push(`Chỉ chọn được ${chosen.length}/${SHORTS_MIN_WINDOWS} clip — nguồn ngắn hoặc nhiều đoạn rác.`);
  if (shortSource > 0) notes.push("Nguồn ngắn hơn profile: clip sẽ ngắn hơn số giây đã chọn.");
  if ((analysis.scenes ?? []).length === 0) notes.push("Chưa phân cảnh: dùng toàn bộ video làm vùng ứng viên.");
  if ((analysis.transcript ?? []).length === 0) notes.push("Chưa có thoại: clip sẽ không có phụ đề.");
  return { windows: chosen, considered: candidates.length, notes };
}

/** Chọn sẵn 3 clip đầu (điểm cao nhất) để người dùng bỏ tick nếu muốn. */
export function defaultSelectedKeys(windows: ShortsSuggestion[], max = 3): string[] {
  return windows.slice(0, Math.max(0, Math.min(max, SHORTS_MAX_WINDOWS))).map((window) => window.key);
}

/** Cửa sổ mẫu cho chế độ demo (không có LabAnalysis thật). */
export function mockShortsWindows(durationSec: number, profileSec: ShortsProfileSec): ShortsSuggestion[] {
  const duration = Math.max(SHORTS_MIN_WINDOW_SEC, Number.isFinite(durationSec) ? durationSec : 600);
  const len = Math.min(profileSec, Math.max(SHORTS_MIN_WINDOW_SEC, duration / 3));
  return [0.08, 0.4, 0.7].map((ratio, index) => {
    const start = Math.max(0, Math.min(duration - len, duration * ratio));
    const base: ShortsClipWindow = {
      sourceIdx: 0,
      start,
      end: start + len,
      score: 0.72 - index * 0.03,
      cutsceneScore: 0.55,
      dialogueRatio: 0.42,
      cutCount: 4,
      silenceRatio: 0.08,
      reasons: ["clip mẫu cho chế độ demo", "dùng để kiểm giao diện"],
    };
    return { ...base, key: suggestionKey(base), label: formatWindow(base) };
  });
}
