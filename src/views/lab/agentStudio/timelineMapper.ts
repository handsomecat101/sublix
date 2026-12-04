//! Pure mapper from AgentVideoProject into Sublix Studio's PersistedTab + OpenMontage bundle JSON.
//! Pure TypeScript module — zero React, DOM, or Tauri imports.

import type {
  PersistedSegment,
  PersistedSpeaker,
  PersistedTab,
} from "../../../lib/studio/sessionStore.ts";
import type { TimelineMarker } from "../../../lib/timeline/markers.ts";
import { resolveProjectAudioPlan } from "./audioStudioBridge.ts";
import { getPipelinePreset } from "./openMontagePresets.ts";
import { compileScenePrompt } from "./promptCompiler.ts";
import type { AgentVideoProject } from "./types.ts";

function roundTime(sec: number): number {
  return Math.round(sec * 100) / 100;
}

/**
 * Builds a slash-free virtual video filename for Sublix Studio tabs
 * so SettingsView path normalization and StudioTabsHost `titleFromPath` stay clean.
 */
export function makeStudioVirtualPath(project: AgentVideoProject): string {
  const safeId =
    project.id
      .trim()
      .replace(/[^a-zA-Z0-9_-]+/g, "-")
      .replace(/^-+|-+$/g, "") || "project";
  return `openmontage-${safeId}.mp4`;
}

/**
 * Maps an AgentVideoProject into a Sublix Studio `PersistedTab` with speakers,
 * sequential subtitle/dubbing segments, and scene start `TimelineMarker[]`.
 */
export function mapAgentProjectToPersistedTab(
  project: AgentVideoProject,
  tabId?: string,
): PersistedTab {
  const sortedScenes = [...project.scenes].sort((a, b) => a.index - b.index);
  const speakerCounts = new Map<string, number>();

  for (const scene of sortedScenes) {
    const spkId = scene.speakerId?.trim() || "narrator";
    speakerCounts.set(spkId, (speakerCounts.get(spkId) ?? 0) + 1);
  }

  const speakers: PersistedSpeaker[] = project.characters.map((char) => ({
    id: char.id,
    name: char.name,
    gender: char.voiceGender === "female" ? "female" : "male",
    color: char.color || "#38bdf8",
    voice: char.voiceId || "",
    count: speakerCounts.get(char.id) ?? 0,
  }));

  const audioPlan = resolveProjectAudioPlan(project);

  if (!speakers.some((s) => s.id === "narrator")) {
    speakers.push({
      id: "narrator",
      name: "Người Dẫn Chuyện",
      gender: audioPlan.narratorVoiceId.includes("ngoc_huyen") || audioPlan.narratorVoiceId.includes("HoaiMy")
        ? "female"
        : "male",
      color: "#e8a33d",
      voice: audioPlan.narratorVoiceId,
      count: speakerCounts.get("narrator") ?? 0,
    });
  }

  for (const [spkId, count] of speakerCounts.entries()) {
    if (!speakers.some((s) => s.id === spkId)) {
      speakers.push({
        id: spkId,
        name: spkId,
        gender: "male",
        color: "#a855f7",
        voice: "",
        count,
      });
    }
  }

  const speakerColorMap = new Map<string, string>();
  for (const spk of speakers) {
    speakerColorMap.set(spk.id, spk.color);
  }

  const segments: PersistedSegment[] = [];
  const markers: TimelineMarker[] = [];
  let cursor = 0;

  sortedScenes.forEach((scene, idx) => {
    const rawDur = Number.isFinite(scene.durationSec) && scene.durationSec > 0 ? scene.durationSec : 5;
    const start = roundTime(cursor);
    const end = roundTime(cursor + rawDur);
    cursor = end;

    const speakerId = scene.speakerId?.trim() || "narrator";
    const original = `[${scene.actTitle}] ${scene.title} — ${scene.visualAction}`;

    segments.push({
      id: idx + 1,
      start,
      end,
      speakerId,
      original,
      translated: scene.dialogue,
      hasAudio: false,
    });

    markers.push({
      id: `m${idx + 1}`,
      time: start,
      name: scene.title,
      color: speakerColorMap.get(speakerId) ?? "#38bdf8",
    });
  });

  const mediaDuration = roundTime(cursor);

  return {
    tabId: tabId ?? `agent_${project.id}`,
    filePath: makeStudioVirtualPath(project),
    fileName: `[AI Agent] ${project.title}`,
    mediaDuration,
    segments,
    speakers,
    markers,
    sttLang: "vi",
    targetLang: "vi",
    currentTime: 0,
    hadAudio: false,
  };
}

/**
 * Exports a complete OpenMontage JSON bundle containing pipeline metadata,
 * locks, compiled Dzine prompts per shot, assets, and mapped Sublix timeline tracks.
 */
export function exportOpenMontageProjectJson(project: AgentVideoProject): string {
  const preset = getPipelinePreset(project.pipelineId);
  const timeline = mapAgentProjectToPersistedTab(project);

  const shots = [...project.scenes]
    .sort((a, b) => a.index - b.index)
    .map((scene) => {
      const compiled = compileScenePrompt(project, scene);
      const selectedAsset = scene.selectedAssetId
        ? project.assets.find((a) => a.id === scene.selectedAssetId)
        : undefined;
      return {
        ...scene,
        compiledPrompt: compiled,
        selectedAsset: selectedAsset ?? null,
      };
    });

  const bundle = {
    schema: "sublix-openmontage-bundle/v1",
    exportedAt: new Date().toISOString(),
    project: {
      id: project.id,
      title: project.title,
      logline: project.logline,
      pipelineId: project.pipelineId,
      openMontageSkill: preset.openMontageSkill,
      targetDurationSec: project.targetDurationSec,
      currentStage: project.currentStage,
    },
    locks: {
      styleLock: project.styleLock,
      characters: project.characters,
      settings: project.settings,
    },
    audioPlan: resolveProjectAudioPlan(project),
    shots,
    assets: project.assets,
    timeline,
  };

  return JSON.stringify(bundle, null, 2);
}

export interface TimelineSceneReadiness {
  sceneId: string;
  index: number;
  title: string;
  durationSec: number;
  startSec: number;
  endSec: number;
  speakerName: string;
  speakerColor: string;
  hasAsset: boolean;
  thumbnailUrl?: string;
  hasLockedChar: boolean;
  hasSetting: boolean;
  approved: boolean;
  isReady: boolean;
  missingReasons: string[];
}

export interface TimelineReadinessSummary {
  totalScenes: number;
  totalDurationSec: number;
  withAssetCount: number;
  missingAssetCount: number;
  lockedChars: number;
  totalChars: number;
  lockedSettings: number;
  totalSettings: number;
  approvedCount: number;
  styleLocked: boolean;
  items: TimelineSceneReadiness[];
}

/**
 * Computes real-time scene slot coverage and missing asset/lock/approval items
 * for the persistent bottom LiveTimelineDock across all studio stages.
 */
export function computeTimelineReadiness(
  project: AgentVideoProject,
): TimelineReadinessSummary {
  let cursorSec = 0;

  const items: TimelineSceneReadiness[] = project.scenes.map((scene, idx) => {
    const dur = Math.max(1, scene.durationSec);
    const startSec = roundTime(cursorSec);
    const endSec = roundTime(cursorSec + dur);
    cursorSec = endSec;

    const speaker = project.characters.find((c) => c.id === scene.speakerId);
    const speakerName =
      speaker?.name ??
      (scene.speakerId === "narrator"
        ? "Người dẫn chuyện"
        : scene.speakerId || "Chưa gán");
    const speakerColor = speaker?.color ?? "#e8a33d";

    const matchedAsset =
      (scene.selectedAssetId
        ? project.assets.find((a) => a.id === scene.selectedAssetId)
        : undefined) ??
      project.assets.find(
        (a) => a.kind === "shot" && a.sceneId === scene.id && a.selected,
      );
    const hasAsset = Boolean(matchedAsset?.imageUrl);
    const thumbnailUrl = hasAsset ? matchedAsset?.imageUrl : undefined;

    const hasLockedChar = scene.characterIds.some(
      (cid) => project.characters.find((c) => c.id === cid)?.locked === true,
    );
    const hasSetting = Boolean(
      scene.settingId &&
        project.settings.some((s) => s.id === scene.settingId),
    );

    const missingReasons: string[] = [];
    if (!hasAsset) missingReasons.push("Thiếu ảnh");
    if (!hasSetting) missingReasons.push("Chưa gắn bối cảnh");
    if (scene.characterIds.length > 0 && !hasLockedChar) {
      missingReasons.push("Nhân vật chưa lock");
    }
    if (!scene.approved) missingReasons.push("Chưa duyệt");

    const isReady =
      hasAsset &&
      hasSetting &&
      scene.approved &&
      (scene.characterIds.length === 0 || hasLockedChar);

    return {
      sceneId: scene.id,
      index: scene.index > 0 ? scene.index : idx + 1,
      title: scene.title || `Cảnh ${idx + 1}`,
      durationSec: dur,
      startSec,
      endSec,
      speakerName,
      speakerColor,
      hasAsset,
      thumbnailUrl,
      hasLockedChar,
      hasSetting,
      approved: scene.approved,
      isReady,
      missingReasons,
    };
  });

  return {
    totalScenes: project.scenes.length,
    totalDurationSec: roundTime(cursorSec),
    withAssetCount: items.filter((item) => item.hasAsset).length,
    missingAssetCount: items.filter((item) => !item.hasAsset).length,
    lockedChars: project.characters.filter((c) => c.locked).length,
    totalChars: project.characters.length,
    lockedSettings: project.settings.filter((s) => s.locked).length,
    totalSettings: project.settings.length,
    approvedCount: items.filter((item) => item.approved).length,
    styleLocked: project.styleLock.locked,
    items,
  };
}
