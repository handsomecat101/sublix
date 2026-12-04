//! Browser + Tauri audio preview engine for Xưởng AI.
//! Connects to Sublix Studio TTS (`api.dubbingGetVoices`, `api.dubbingPreviewTts`) when
//! running inside Tauri and falls back cleanly to browser Web Speech + Web Audio ambient
//! synthesis / local audio files in web dev mode.

import { sublix, type VoicePreset } from "../../../lib/tauri";
import {
  STUDIO_FALLBACK_VOICES,
  getBgmPresetOption,
  type StudioVoiceOption,
} from "./audioStudioBridge";
import type { BgmPresetId } from "./types";

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function loadStudioVoices(): Promise<StudioVoiceOption[]> {
  if (!isTauriRuntime()) {
    return STUDIO_FALLBACK_VOICES;
  }
  try {
    const presets: VoicePreset[] = await sublix.dubbingGetVoices();
    if (!Array.isArray(presets) || presets.length === 0) {
      return STUDIO_FALLBACK_VOICES;
    }
    return presets.map((p) => ({
      id: p.id,
      name: p.name,
      gender: p.gender,
      lang: p.lang,
      description: p.description,
    }));
  } catch {
    return STUDIO_FALLBACK_VOICES;
  }
}

function formatTtsRate(rate: number): string {
  const pct = Math.round((rate - 1) * 100);
  return pct >= 0 ? `+${pct}%` : `${pct}%`;
}

export class NarrationPreviewController {
  private audioEl: HTMLAudioElement | null = null;

  stop(): void {
    if (this.audioEl) {
      try {
        this.audioEl.pause();
        this.audioEl.currentTime = 0;
      } catch {
        /* ignore */
      }
      this.audioEl = null;
    }
    if (typeof window !== "undefined" && "speechSynthesis" in window) {
      try {
        window.speechSynthesis.cancel();
      } catch {
        /* ignore */
      }
    }
  }

  async speakLine(params: {
    text: string;
    voiceId: string;
    rate?: number;
    volume?: number;
  }): Promise<"studio-tts" | "web-speech" | "unavailable"> {
    this.stop();
    const cleanText = params.text.trim();
    if (!cleanText) return "unavailable";

    const volume = Math.min(1, Math.max(0, params.volume ?? 0.95));
    const rate = Math.min(1.5, Math.max(0.7, params.rate ?? 1.0));

    if (isTauriRuntime()) {
      try {
        const dataUri = await sublix.dubbingPreviewTts(
          cleanText,
          params.voiceId,
          formatTtsRate(rate),
          "+0Hz",
        );
        if (dataUri) {
          const audio = new Audio(dataUri);
          audio.volume = volume;
          this.audioEl = audio;
          await audio.play();
          return "studio-tts";
        }
      } catch {
        /* fallback cleanly to Web Speech if TTS backend not initialized */
      }
    }

    if (typeof window !== "undefined" && "speechSynthesis" in window) {
      try {
        const utter = new SpeechSynthesisUtterance(cleanText);
        utter.lang = "vi-VN";
        utter.rate = rate;
        utter.volume = volume;
        const voices = window.speechSynthesis.getVoices();
        const viVoice = voices.find((v) =>
          v.lang.toLowerCase().startsWith("vi"),
        );
        if (viVoice) {
          utter.voice = viVoice;
        }
        window.speechSynthesis.speak(utter);
        return "web-speech";
      } catch {
        return "unavailable";
      }
    }

    return "unavailable";
  }
}

export class BgmPreviewController {
  private audioEl: HTMLAudioElement | null = null;
  private ctx: AudioContext | null = null;
  private masterGain: GainNode | null = null;
  private oscs: OscillatorNode[] = [];
  private currentKey = "";

  stop(): void {
    this.currentKey = "";
    if (this.audioEl) {
      try {
        this.audioEl.pause();
        this.audioEl.currentTime = 0;
      } catch {
        /* ignore */
      }
      this.audioEl = null;
    }
    for (const osc of this.oscs) {
      try {
        osc.stop();
        osc.disconnect();
      } catch {
        /* ignore */
      }
    }
    this.oscs = [];
    this.masterGain = null;
    if (this.ctx) {
      const target = this.ctx;
      this.ctx = null;
      void target.close().catch(() => {});
    }
  }

  start(params: {
    presetId: BgmPresetId;
    customUrl?: string;
    initialGain: number;
  }): void {
    const key = `${params.presetId}|${params.customUrl ?? ""}`;
    if (params.presetId === "none") {
      this.stop();
      return;
    }
    if (this.currentKey === key && (this.audioEl || this.ctx)) {
      this.setGain(params.initialGain);
      return;
    }

    this.stop();
    this.currentKey = key;
    const gainVal = Math.min(1, Math.max(0, params.initialGain));

    if (params.presetId === "custom-file" && params.customUrl) {
      try {
        const el = new Audio(params.customUrl);
        el.loop = true;
        el.volume = gainVal;
        this.audioEl = el;
        void el.play().catch(() => {});
        return;
      } catch {
        /* fallback cleanly */
      }
    }

    if (typeof window === "undefined") return;
    const AudioCtx =
      window.AudioContext ||
      (window as unknown as { webkitAudioContext?: typeof AudioContext })
        .webkitAudioContext;
    if (!AudioCtx) return;

    try {
      const ctx = new AudioCtx();
      const master = ctx.createGain();
      const filter = ctx.createBiquadFilter();
      filter.type = "lowpass";
      filter.frequency.value = 540;
      master.gain.value = gainVal * 0.22;

      filter.connect(master);
      master.connect(ctx.destination);

      const preset = getBgmPresetOption(params.presetId);
      const freqs = preset.chordHz.length > 0 ? preset.chordHz : [146.83, 220];
      const createdOscs: OscillatorNode[] = [];

      freqs.forEach((hz, idx) => {
        const osc = ctx.createOscillator();
        const subGain = ctx.createGain();
        osc.type = idx === 0 ? "triangle" : "sine";
        osc.frequency.value = hz;
        subGain.gain.value = idx === 0 ? 0.38 : 0.16;
        osc.connect(subGain);
        subGain.connect(filter);
        osc.start();
        createdOscs.push(osc);
      });

      this.ctx = ctx;
      this.masterGain = master;
      this.oscs = createdOscs;
    } catch {
      /* ignore Web Audio blocked without gesture */
    }
  }

  setGain(linearGain: number): void {
    const clamped = Math.min(1, Math.max(0, linearGain));
    if (this.audioEl) {
      this.audioEl.volume = clamped;
    }
    if (this.masterGain && this.ctx) {
      try {
        this.masterGain.gain.setTargetAtTime(
          clamped * 0.22,
          this.ctx.currentTime,
          0.08,
        );
      } catch {
        this.masterGain.gain.value = clamped * 0.22;
      }
    }
  }
}
