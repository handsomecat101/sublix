//! Pure Audio Mix & Sublix Studio Smart Ducking planner for Xưởng AI.
//! Zero React, DOM, or Tauri imports — testable directly under Node `--test`.

import {
  DEFAULT_DUCKING,
  buildDuckingEnvelope,
  gainAt,
  type Breakpoint,
} from "../../../lib/audio/duckingEnvelope.ts";
import type {
  AgentVideoProject,
  AudioPlan,
  BgmPresetId,
  PipelinePresetId,
} from "./types.ts";

export interface BgmPresetOption {
  id: BgmPresetId;
  label: string;
  mood: string;
  baseFreqHz: number;
  chordHz: number[];
}

export interface StudioVoiceOption {
  id: string;
  name: string;
  gender: "male" | "female";
  lang: string;
  description: string;
}

export const BGM_PRESET_CATALOG: BgmPresetOption[] = [
  {
    id: "none",
    label: "Không nhạc nền",
    mood: "Chỉ giữ lời bình & thoại nhân vật",
    baseFreqHz: 0,
    chordHz: [],
  },
  {
    id: "cinematic-ambient",
    label: "Điện ảnh Sci-Fi / Atmospheric",
    mood: "Hợp âm nền sâu lắng, rộng không gian (D minor pad)",
    baseFreqHz: 146.83,
    chordHz: [146.83, 220.0, 293.66, 349.23],
  },
  {
    id: "anime-adventure",
    label: "Phiêu lưu Anime / Pixar Ấm áp",
    mood: "Nhịp điệu tươi sáng giàu cảm xúc (G major 9)",
    baseFreqHz: 196.0,
    chordHz: [196.0, 246.94, 293.66, 369.99],
  },
  {
    id: "suspense-pulse",
    label: "Kịch tính / Cao trào Rượt đuổi",
    mood: "Nền căng thẳng có nhịp đập bass nhẹ",
    baseFreqHz: 110.0,
    chordHz: [110.0, 164.81, 233.08, 261.63],
  },
  {
    id: "warm-acoustic",
    label: "Kể chuyện Đời thường / Êm dịu",
    mood: "Âm sắc mộc nhẹ nhàng không át giọng đọc",
    baseFreqHz: 174.61,
    chordHz: [174.61, 220.0, 261.63, 329.63],
  },
  {
    id: "custom-file",
    label: "File nhạc riêng từ máy",
    mood: "Dùng file MP3/WAV/OGG bạn tự chọn",
    baseFreqHz: 146.83,
    chordHz: [146.83, 220.0],
  },
];

export const STUDIO_FALLBACK_VOICES: StudioVoiceOption[] = [
  {
    id: "kokoro:tuan_ngoc",
    name: "Tuấn Ngọc · Nam trầm (Kokoro Studio)",
    gender: "male",
    lang: "vi",
    description: "Giọng đọc kể chuyện & trailer điện ảnh",
  },
  {
    id: "vieneu:ngoc_huyen",
    name: "Ngọc Huyền · Nữ truyền cảm (VieNeu Studio)",
    gender: "female",
    lang: "vi",
    description: "Giọng đọc anime, vlog & review mượt mà",
  },
  {
    id: "vi-VN-NamMinhNeural",
    name: "Nam Minh · Nam chuẩn (Neural)",
    gender: "male",
    lang: "vi",
    description: "Rõ chữ, tốc độ ổn định cho phim tài liệu",
  },
  {
    id: "vi-VN-HoaiMyNeural",
    name: "Hoài My · Nữ ấm (Neural)",
    gender: "female",
    lang: "vi",
    description: "Giọng kể chuyện tự nhiên, nhẹ nhàng",
  },
];

export const DEFAULT_AUDIO_PLAN: AudioPlan = {
  narrationEnabled: true,
  narratorVoiceId: STUDIO_FALLBACK_VOICES[0].id,
  speechRate: 1.0,
  narrationVolume: 0.95,
  bgmEnabled: true,
  bgmPresetId: "cinematic-ambient",
  bgmLabel: BGM_PRESET_CATALOG[1].label,
  bgmVolume: 0.45,
  smartDucking: true,
  duckLevel: DEFAULT_DUCKING.duckLevel,
};

function defaultPresetForPipeline(pipelineId: PipelinePresetId): BgmPresetId {
  switch (pipelineId) {
    case "animated-short":
      return "anime-adventure";
    case "documentary-explainer":
      return "warm-acoustic";
    case "product-showcase":
    case "vertical-reel":
      return "suspense-pulse";
    case "cinematic-trailer":
    default:
      return "cinematic-ambient";
  }
}

export function getBgmPresetOption(id: BgmPresetId): BgmPresetOption {
  return BGM_PRESET_CATALOG.find((p) => p.id === id) ?? BGM_PRESET_CATALOG[1];
}

export function resolveProjectAudioPlan(project: AgentVideoProject): AudioPlan {
  const saved = project.audioPlan;
  if (saved) {
    const presetOpt = getBgmPresetOption(saved.bgmPresetId);
    return {
      ...DEFAULT_AUDIO_PLAN,
      ...saved,
      bgmLabel: saved.bgmLabel?.trim() || presetOpt.label,
      speechRate: Math.min(1.5, Math.max(0.7, saved.speechRate || 1.0)),
      narrationVolume: Math.min(1, Math.max(0, saved.narrationVolume ?? 0.95)),
      bgmVolume: Math.min(1, Math.max(0, saved.bgmVolume ?? 0.45)),
      duckLevel: Math.min(1, Math.max(0.05, saved.duckLevel ?? DEFAULT_DUCKING.duckLevel)),
    };
  }

  const presetId = defaultPresetForPipeline(project.pipelineId);
  const presetOpt = getBgmPresetOption(presetId);
  return {
    ...DEFAULT_AUDIO_PLAN,
    bgmPresetId: presetId,
    bgmLabel: presetOpt.label,
  };
}

export interface ProjectVoiceSpan {
  sceneId: string;
  sceneIndex: number;
  title: string;
  speakerId: string;
  speakerColor: string;
  startSec: number;
  endSec: number;
  voiceStartSec: number;
  voiceEndSec: number;
  hasDialogue: boolean;
}

export interface ProjectAudioMix {
  plan: AudioPlan;
  totalDurationSec: number;
  voiceSpans: ProjectVoiceSpan[];
  voiceLineCount: number;
  duckingBreakpoints: Breakpoint[];
  bgmGainAt: (tSec: number) => number;
}

function roundTime(sec: number): number {
  return Math.round(sec * 100) / 100;
}

/**
 * Computes timeline voice spans and Sublix Studio's exact Smart Ducking
 * breakpoint envelope for background music across all project scenes.
 */
export function computeProjectAudioMix(project: AgentVideoProject): ProjectAudioMix {
  const plan = resolveProjectAudioPlan(project);
  const sorted = [...project.scenes].sort((a, b) => a.index - b.index);
  const voiceSpans: ProjectVoiceSpan[] = [];
  const activeVoiceIntervals: Array<[number, number]> = [];

  let cursor = 0;
  sorted.forEach((sc, idx) => {
    const dur = Math.max(1, Number.isFinite(sc.durationSec) ? sc.durationSec : 5);
    const startSec = roundTime(cursor);
    const endSec = roundTime(cursor + dur);
    cursor = endSec;

    const char = project.characters.find((c) => c.id === sc.speakerId);
    const speakerColor = char?.color || "#e8a33d";
    const hasDialogue = Boolean(sc.dialogue && sc.dialogue.trim().length > 0);

    // Slight breathing room so consecutive voice clips visualize cleanly & trigger natural ducking ramps
    const padIn = dur >= 3 ? 0.35 : 0.15;
    const padOut = dur >= 3 ? 0.45 : 0.15;
    const voiceStartSec = roundTime(startSec + padIn);
    const voiceEndSec = roundTime(Math.max(voiceStartSec + 0.5, endSec - padOut));

    if (plan.narrationEnabled && hasDialogue) {
      activeVoiceIntervals.push([voiceStartSec, voiceEndSec]);
    }

    voiceSpans.push({
      sceneId: sc.id,
      sceneIndex: sc.index > 0 ? sc.index : idx + 1,
      title: sc.title || `Cảnh ${idx + 1}`,
      speakerId: sc.speakerId || "narrator",
      speakerColor,
      startSec,
      endSec,
      voiceStartSec,
      voiceEndSec,
      hasDialogue,
    });
  });

  const totalDurationSec = roundTime(cursor);
  const effectiveBgmOn = plan.bgmEnabled && plan.bgmPresetId !== "none";
  const duckingBreakpoints: Breakpoint[] =
    effectiveBgmOn && plan.smartDucking && totalDurationSec > 0
      ? buildDuckingEnvelope(activeVoiceIntervals, totalDurationSec, {
          ...DEFAULT_DUCKING,
          duckLevel: plan.duckLevel,
        })
      : [{ t: 0, gain: 1 }];

  const bgmGainAt = (tSec: number): number => {
    if (!effectiveBgmOn) return 0;
    const base = plan.bgmVolume;
    const env = plan.smartDucking ? gainAt(duckingBreakpoints, tSec) : 1;
    return Math.round(base * env * 1000) / 1000;
  };

  return {
    plan,
    totalDurationSec,
    voiceSpans,
    voiceLineCount: voiceSpans.filter((v) => v.hasDialogue).length,
    duckingBreakpoints,
    bgmGainAt,
  };
}

/**
 * Generates an SVG polyline points attribute (`x1,y1 x2,y2 ...`) representing the
 * linear Smart Ducking gain envelope over [0, totalDurationSec].
 */
export function buildDuckingSvgPath(
  breakpoints: ReadonlyArray<Breakpoint>,
  totalDurationSec: number,
  width = 300,
  height = 24,
): string {
  const dur = Math.max(1, totalDurationSec);
  const padY = 3;
  const usableH = Math.max(4, height - padY * 2);
  const toPoint = (t: number, gain: number): string => {
    const x = Math.min(width, Math.max(0, (t / dur) * width));
    const y = padY + (1 - Math.min(1, Math.max(0, gain))) * usableH;
    return `${x.toFixed(1)},${y.toFixed(1)}`;
  };

  if (breakpoints.length === 0) {
    return `${toPoint(0, 1)} ${toPoint(dur, 1)}`;
  }

  const pts = breakpoints.map((bp) => toPoint(bp.t, bp.gain));
  const last = breakpoints[breakpoints.length - 1];
  if (last.t < dur) {
    pts.push(toPoint(dur, last.gain));
  }
  return pts.join(" ");
}
