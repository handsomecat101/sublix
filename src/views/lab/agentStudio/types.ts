//! Core domain types for Sublix's AI-Agent-First Video Production Studio.
//! Pure TypeScript module — zero React, DOM, or Tauri imports.
//! Compatible with Node v24 native type-stripping (no enum/namespace/decorators).

export type PipelinePresetId =
  | "cinematic-trailer"
  | "animated-short"
  | "documentary-explainer"
  | "product-showcase"
  | "vertical-reel";

export type StudioStageId =
  | "brief"
  | "locks"
  | "script"
  | "assets"
  | "storyboard"
  | "timeline";

export type CameraMoveId =
  | "static"
  | "pan-left"
  | "pan-right"
  | "dolly-in"
  | "dolly-out"
  | "aerial"
  | "tracking";

export type TransitionId = "cut" | "dissolve" | "fade-black";

export type AspectRatioId = "16:9" | "9:16" | "21:9" | "1:1";

export interface CharacterLock {
  id: string;
  name: string;
  role: string;
  appearance: string;
  outfit: string;
  visualDnaPrompt: string;
  voiceId: string;
  voiceGender: "male" | "female";
  color: string;
  referenceImageUrl?: string;
  referenceLocalPath?: string;
  locked: boolean;
}

export interface SettingLock {
  id: string;
  name: string;
  description: string;
  lighting: string;
  palette: string;
  visualDnaPrompt: string;
  referenceImageUrl?: string;
  referenceLocalPath?: string;
  locked: boolean;
}

export interface StyleLock {
  styleName: string;
  cinemaPreset: string;
  dzineModel: string;
  aspectRatio: AspectRatioId;
  resolution: "1K" | "2K";
  cameraStyle: string;
  negativePrompt: string;
  locked: boolean;
}

export interface AssetTake {
  id: string;
  sceneId?: string;
  targetLockId?: string;
  kind: "character" | "setting" | "shot";
  label: string;
  prompt: string;
  imageUrl: string;
  localPath?: string;
  provider: "dzine-live" | "dzine-dryrun" | "demo-storyboard" | "local-upload";
  dzineJobId?: string;
  dzineModel?: string;
  creditsUsed?: number;
  createdAt: string;
  selected: boolean;
}

export interface SceneShot {
  id: string;
  index: number;
  actTitle: string;
  title: string;
  durationSec: number;
  speakerId: string;
  dialogue: string;
  visualAction: string;
  cameraMove: CameraMoveId;
  transition: TransitionId;
  characterIds: string[];
  settingId?: string;
  customPromptOverride?: string;
  approved: boolean;
  selectedAssetId?: string;
}

export interface CoworkProposal {
  id: string;
  title: string;
  subtitle: string;
  actionType:
    | "apply-concept"
    | "generate-bible"
    | "generate-script"
    | "compile-prompts"
    | "generate-demo-frames"
    | "approve-storyboard"
    | "apply-style";
  payload?: Record<string, string>;
}

export interface CoworkMessage {
  id: string;
  role: "agent" | "user";
  agentPersona?: string;
  text: string;
  stage: StudioStageId;
  proposals?: CoworkProposal[];
  timestamp: string;
}

export type ExecutionMode = "cowork" | "full-auto";

export type BgmPresetId =
  | "none"
  | "cinematic-ambient"
  | "anime-adventure"
  | "suspense-pulse"
  | "warm-acoustic"
  | "custom-file";

export interface AudioPlan {
  narrationEnabled: boolean;
  narratorVoiceId: string;
  speechRate: number;
  narrationVolume: number;
  bgmEnabled: boolean;
  bgmPresetId: BgmPresetId;
  bgmLabel: string;
  bgmCustomUrl?: string;
  bgmVolume: number;
  smartDucking: boolean;
  duckLevel: number;
}

export interface StageCheckpoint {
  stage: StudioStageId;
  status: "idle" | "awaiting_approval" | "approved";
  summary: string;
  question: string;
  updatedAt: string;
  userFeedback?: string;
}

export interface AgentVideoProject {
  id: string;
  title: string;
  logline: string;
  pipelineId: PipelinePresetId;
  targetDurationSec: number;
  currentStage: StudioStageId;
  executionMode?: ExecutionMode;
  checkpoint?: StageCheckpoint;
  createdAt: string;
  updatedAt: string;
  demoVideoUrl?: string;
  demoVideoLabel?: string;
  styleLock: StyleLock;
  characters: CharacterLock[];
  settings: SettingLock[];
  scenes: SceneShot[];
  assets: AssetTake[];
  coworkLog: CoworkMessage[];
  hiddenChatTagIds?: string[];
  audioPlan?: AudioPlan;
}

export type VaultItemKind = "character" | "setting" | "style";

export type StudioViewMode = "workspace" | "vault" | "gallery";

export interface VaultItem {
  id: string;
  kind: VaultItemKind;
  name: string;
  subtitle: string;
  tags: string[];
  imageUrl: string;
  localPath?: string;
  promptDna: string;
  createdAt: string;
  updatedAt: string;
  characterData?: Omit<CharacterLock, "id" | "locked">;
  settingData?: Omit<SettingLock, "id" | "locked">;
  styleData?: Omit<StyleLock, "locked">;
}

export interface TrashedVaultItem {
  item: VaultItem;
  deletedAt: string;
}
