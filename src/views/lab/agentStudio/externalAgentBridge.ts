//! Bridge for collaborating with External AI Agents (Antigravity, Claude Code, Cursor, OpenMontage CLI).
//! Pure TypeScript module — zero React, DOM, or Tauri imports.

import { getPipelinePreset } from "./openMontagePresets.ts";
import { compileScenePrompt } from "./promptCompiler.ts";
import type {
  AgentVideoProject,
  AssetTake,
  CameraMoveId,
  CharacterLock,
  SceneShot,
  SettingLock,
  StyleLock,
  TransitionId,
  VaultItem,
} from "./types.ts";

export interface ExternalAgentPatch {
  updateTitle?: string;
  updateLogline?: string;
  updateStyleLock?: Partial<StyleLock>;
  addCharacters?: Array<Partial<CharacterLock>>;
  addSettings?: Array<Partial<SettingLock>>;
  addScenes?: Array<Partial<SceneShot>>;
  addVaultItems?: Array<Partial<VaultItem>>;
}

function nowIso(): string {
  return new Date().toISOString();
}

function makeUniqueId(prefix: string, idx: number): string {
  return `${prefix}_ext_${Date.now().toString(36)}_${idx}`;
}

/**
 * Generates a ready-to-paste Markdown + JSON context brief for external AI Agents
 * (Antigravity, Claude Code, Cursor, OpenMontage) so they can collaborate directly
 * with the current project's Lock Bible, Vault, and Scenes.
 */
export function buildExternalAgentHandoffPrompt(
  project: AgentVideoProject,
  vault: VaultItem[],
  userGoal?: string,
): string {
  const preset = getPipelinePreset(project.pipelineId);
  const goalLine =
    userGoal?.trim() ||
    "Đề xuất thêm 2–3 trường đoạn cao trào hoặc nhân vật/bối cảnh mới bám sát Lock Bible hiện có, trả về đúng JSON Patch bên dưới để tôi nhập thẳng vào Sublix.";

  const lockedCharsSummary = project.characters.map((c) => ({
    id: c.id,
    name: c.name,
    role: c.role,
    locked: c.locked,
    voiceGender: c.voiceGender,
    visualDnaPrompt: c.visualDnaPrompt,
    referenceImageUrl: c.referenceImageUrl ?? null,
  }));

  const lockedSettingsSummary = project.settings.map((s) => ({
    id: s.id,
    name: s.name,
    lighting: s.lighting,
    palette: s.palette,
    locked: s.locked,
    visualDnaPrompt: s.visualDnaPrompt,
    referenceImageUrl: s.referenceImageUrl ?? null,
  }));

  const scenesSummary = project.scenes.map((sc) => ({
    index: sc.index,
    actTitle: sc.actTitle,
    title: sc.title,
    durationSec: sc.durationSec,
    speakerId: sc.speakerId,
    dialogue: sc.dialogue,
    visualAction: sc.visualAction,
    cameraMove: sc.cameraMove,
    characterIds: sc.characterIds,
    settingId: sc.settingId ?? null,
  }));

  const vaultSummary = vault.slice(0, 12).map((v) => ({
    id: v.id,
    kind: v.kind,
    name: v.name,
    subtitle: v.subtitle,
    tags: v.tags,
    promptDna: v.promptDna,
  }));

  return [
    `# Sublix × OpenMontage — Ngữ cảnh Cộng tác Agent Ngoài`,
    ``,
    `## Mục tiêu bạn cần hỗ trợ`,
    `${goalLine}`,
    ``,
    `## Thông tin Dự án hiện tại`,
    `- **Tên dự án**: ${project.title}`,
    `- **Logline**: ${project.logline || "(Chưa có)"}`,
    `- **Pipeline**: ${preset.title} (\`${preset.openMontageSkill}\`)`,
    `- **Style Lock**: ${project.styleLock.styleName} · Model \`${project.styleLock.dzineModel}\` · Tỷ lệ \`${project.styleLock.aspectRatio}\` · Preset \`${project.styleLock.cinemaPreset}\``,
    ``,
    `## Lock Bible (Nhân vật & Bối cảnh đã khóa)`,
    `\`\`\`json`,
    JSON.stringify(
      {
        characters: lockedCharsSummary,
        settings: lockedSettingsSummary,
        scenes: scenesSummary,
        vaultItemsAvailable: vaultSummary,
      },
      null,
      2,
    ),
    `\`\`\``,
    ``,
    `## Định dạng JSON trả về để nhập thẳng vào Sublix (CHỈ trả về 1 khối \`\`\`json\`\`\`)`,
    `\`\`\`json`,
    JSON.stringify(
      {
        addCharacters: [
          {
            name: "Tên nhân vật mới",
            role: "Vai trò",
            appearance: "Mô tả ngoại hình tiếng Việt",
            outfit: "Trang phục đặc trưng",
            visualDnaPrompt: "English consistent visual DNA prompt",
            voiceGender: "female",
            locked: true,
          },
        ],
        addSettings: [
          {
            name: "Tên bối cảnh mới",
            description: "Mô tả không gian",
            lighting: "Ánh sáng chủ đạo",
            palette: "Bảng màu",
            visualDnaPrompt: "English consistent setting DNA prompt",
            locked: true,
          },
        ],
        addScenes: [
          {
            actTitle: "Hồi mới: Cao trào",
            title: "Tiêu đề trường đoạn",
            durationSec: 6,
            speakerId: project.characters[0]?.id ?? "narrator",
            dialogue: "Lời thoại tiếng Việt cho phụ đề & lồng tiếng",
            visualAction: "Detailed English visual action for Dzine frame generation",
            cameraMove: "dolly-in",
            transition: "cut",
            characterIds: project.characters[0] ? [project.characters[0].id] : [],
            settingId: project.settings[0]?.id,
          },
        ],
      },
      null,
      2,
    ),
    `\`\`\``,
  ].join("\n");
}

function extractJsonText(rawText: string): string {
  const trimmed = rawText.trim();
  const fenceMatch = /```(?:json)?\s*([\s\S]*?)```/i.exec(trimmed);
  if (fenceMatch?.[1]) {
    return fenceMatch[1].trim();
  }
  const firstBrace = trimmed.indexOf("{");
  const lastBrace = trimmed.lastIndexOf("}");
  if (firstBrace !== -1 && lastBrace > firstBrace) {
    return trimmed.slice(firstBrace, lastBrace + 1);
  }
  return trimmed;
}

function isObjectRecord(val: unknown): val is Record<string, unknown> {
  return typeof val === "object" && val !== null && !Array.isArray(val);
}

/**
 * Parses raw text (raw JSON or markdown with ```json``` code block) returned by an external agent.
 */
export function parseExternalAgentPayload(
  rawText: string,
): { ok: true; patch: ExternalAgentPatch; summary: string } | { ok: false; error: string } {
  if (!rawText.trim()) {
    return { ok: false, error: "Chưa có nội dung JSON để phân tích." };
  }

  const candidate = extractJsonText(rawText);
  let parsed: unknown;
  try {
    parsed = JSON.parse(candidate);
  } catch (err) {
    return {
      ok: false,
      error: `JSON không hợp lệ: ${err instanceof Error ? err.message : String(err)}`,
    };
  }

  if (!isObjectRecord(parsed)) {
    return { ok: false, error: "Payload phải là một JSON Object." };
  }

  const patch: ExternalAgentPatch = {};
  if (typeof parsed.updateTitle === "string" && parsed.updateTitle.trim()) {
    patch.updateTitle = parsed.updateTitle.trim();
  }
  if (typeof parsed.updateLogline === "string" && parsed.updateLogline.trim()) {
    patch.updateLogline = parsed.updateLogline.trim();
  }
  if (isObjectRecord(parsed.updateStyleLock)) {
    patch.updateStyleLock = parsed.updateStyleLock as Partial<StyleLock>;
  }
  if (Array.isArray(parsed.addCharacters)) {
    patch.addCharacters = parsed.addCharacters.filter(isObjectRecord) as Array<Partial<CharacterLock>>;
  }
  if (Array.isArray(parsed.addSettings)) {
    patch.addSettings = parsed.addSettings.filter(isObjectRecord) as Array<Partial<SettingLock>>;
  }
  if (Array.isArray(parsed.addScenes)) {
    patch.addScenes = parsed.addScenes.filter(isObjectRecord) as Array<Partial<SceneShot>>;
  } else if (Array.isArray(parsed.scenes)) {
    patch.addScenes = parsed.scenes.filter(isObjectRecord) as Array<Partial<SceneShot>>;
  }
  if (Array.isArray(parsed.addVaultItems)) {
    patch.addVaultItems = parsed.addVaultItems.filter(isObjectRecord) as Array<Partial<VaultItem>>;
  }

  const parts: string[] = [];
  if (patch.addCharacters?.length) parts.push(`+${patch.addCharacters.length} nhân vật`);
  if (patch.addSettings?.length) parts.push(`+${patch.addSettings.length} bối cảnh`);
  if (patch.addScenes?.length) parts.push(`+${patch.addScenes.length} trường đoạn`);
  if (patch.addVaultItems?.length) parts.push(`+${patch.addVaultItems.length} mục Kho`);
  if (patch.updateTitle || patch.updateLogline || patch.updateStyleLock) {
    parts.push("cập nhật thông tin/Style");
  }

  if (parts.length === 0) {
    return {
      ok: false,
      error: "Không tìm thấy trường hợp lệ (addCharacters, addSettings, addScenes, addVaultItems, updateStyleLock).",
    };
  }

  return {
    ok: true,
    patch,
    summary: `Sẵn sàng áp dụng: ${parts.join(", ")}`,
  };
}

const VALID_MOVES = new Set<CameraMoveId>([
  "static",
  "pan-left",
  "pan-right",
  "dolly-in",
  "dolly-out",
  "aerial",
  "tracking",
]);

const VALID_TRANSITIONS = new Set<TransitionId>(["cut", "dissolve", "fade-black"]);

/**
 * Applies a parsed ExternalAgentPatch to both the active AgentVideoProject and Global Vault.
 */
export function applyExternalAgentPatch(
  project: AgentVideoProject,
  vault: VaultItem[],
  patch: ExternalAgentPatch,
): {
  project: AgentVideoProject;
  vault: VaultItem[];
  addedCounts: { characters: number; settings: number; scenes: number; vaultItems: number };
} {
  const ts = nowIso();
  const nextChars: CharacterLock[] = [...project.characters];
  const nextSettings: SettingLock[] = [...project.settings];
  const nextScenes: SceneShot[] = [...project.scenes];
  const nextAssets: AssetTake[] = [...project.assets];
  const nextVault: VaultItem[] = [...vault];

  const addedCharCount = patch.addCharacters?.length ?? 0;
  for (let i = 0; i < addedCharCount; i++) {
    const raw = patch.addCharacters![i];
    const id = typeof raw.id === "string" && raw.id.trim() ? raw.id.trim() : makeUniqueId("char", i + 1);
    const gender = raw.voiceGender === "female" ? "female" : "male";
    const imageUrl =
      typeof raw.referenceImageUrl === "string" && raw.referenceImageUrl.trim()
        ? raw.referenceImageUrl.trim()
        : gender === "female"
        ? "/agent-studio/char-aria9.jpg"
        : "/agent-studio/char-minh-khoi.jpg";
    const created: CharacterLock = {
      id,
      name: (typeof raw.name === "string" && raw.name.trim()) || `Nhân vật mới ${i + 1}`,
      role: (typeof raw.role === "string" && raw.role.trim()) || "Nhân vật bổ sung",
      appearance: (typeof raw.appearance === "string" && raw.appearance.trim()) || "Chân dung điện ảnh sắc nét",
      outfit: (typeof raw.outfit === "string" && raw.outfit.trim()) || "Trang phục đồng bộ phong cách dự án",
      visualDnaPrompt:
        (typeof raw.visualDnaPrompt === "string" && raw.visualDnaPrompt.trim()) ||
        `${raw.name || "Character"}, detailed cinematic character design`,
      voiceId:
        (typeof raw.voiceId === "string" && raw.voiceId.trim()) ||
        (gender === "female" ? "vi-VN-HoaiMyNeural" : "vi-VN-NamMinhNeural"),
      voiceGender: gender,
      color: (typeof raw.color === "string" && raw.color.trim()) || "#38bdf8",
      referenceImageUrl: imageUrl,
      locked: raw.locked !== false,
    };
    nextChars.push(created);
  }

  const addedSettingCount = patch.addSettings?.length ?? 0;
  for (let i = 0; i < addedSettingCount; i++) {
    const raw = patch.addSettings![i];
    const id = typeof raw.id === "string" && raw.id.trim() ? raw.id.trim() : makeUniqueId("set", i + 1);
    const imageUrl =
      typeof raw.referenceImageUrl === "string" && raw.referenceImageUrl.trim()
        ? raw.referenceImageUrl.trim()
        : i % 2 === 0
        ? "/agent-studio/set-station.jpg"
        : "/agent-studio/set-city-2099.jpg";
    const created: SettingLock = {
      id,
      name: (typeof raw.name === "string" && raw.name.trim()) || `Bối cảnh mới ${i + 1}`,
      description: (typeof raw.description === "string" && raw.description.trim()) || "Không gian kiến trúc có chiều sâu",
      lighting: (typeof raw.lighting === "string" && raw.lighting.trim()) || "Ánh sáng điện ảnh tương phản",
      palette: (typeof raw.palette === "string" && raw.palette.trim()) || "Vàng hổ phách & xanh cyan",
      visualDnaPrompt:
        (typeof raw.visualDnaPrompt === "string" && raw.visualDnaPrompt.trim()) ||
        `${raw.name || "Setting"}, atmospheric cinematic environment`,
      referenceImageUrl: imageUrl,
      locked: raw.locked !== false,
    };
    nextSettings.push(created);
  }

  const nextStyleLock: StyleLock = patch.updateStyleLock
    ? { ...project.styleLock, ...patch.updateStyleLock }
    : project.styleLock;

  const addedSceneCount = patch.addScenes?.length ?? 0;
  const fallbackImgs = [
    "/agent-studio/scene-1-signal.jpg",
    "/agent-studio/scene-2-hologram.jpg",
    "/agent-studio/scene-3-reveal.jpg",
  ];

  for (let i = 0; i < addedSceneCount; i++) {
    const raw = patch.addScenes![i];
    const sceneIdx = nextScenes.length + 1;
    const id = typeof raw.id === "string" && raw.id.trim() ? raw.id.trim() : makeUniqueId("scene", i + 1);
    const camMove: CameraMoveId =
      typeof raw.cameraMove === "string" && VALID_MOVES.has(raw.cameraMove as CameraMoveId)
        ? (raw.cameraMove as CameraMoveId)
        : "dolly-in";
    const trans: TransitionId =
      typeof raw.transition === "string" && VALID_TRANSITIONS.has(raw.transition as TransitionId)
        ? (raw.transition as TransitionId)
        : "dissolve";
    const settingId =
      typeof raw.settingId === "string" && nextSettings.some((s) => s.id === raw.settingId)
        ? raw.settingId
        : nextSettings[0]?.id;

    const charIds = Array.isArray(raw.characterIds)
      ? raw.characterIds.filter((cid): cid is string => typeof cid === "string")
      : nextChars[0] && nextChars[0].id !== "narrator"
      ? [nextChars[0].id]
      : [];

    const draftScene: SceneShot = {
      id,
      index: sceneIdx,
      actTitle: (typeof raw.actTitle === "string" && raw.actTitle.trim()) || "Hồi bổ sung · Agent Ngoài",
      title: (typeof raw.title === "string" && raw.title.trim()) || `Trường đoạn mới #${sceneIdx}`,
      durationSec:
        typeof raw.durationSec === "number" && Number.isFinite(raw.durationSec) && raw.durationSec > 0
          ? Math.round(raw.durationSec)
          : 6,
      speakerId: (typeof raw.speakerId === "string" && raw.speakerId.trim()) || charIds[0] || "narrator",
      dialogue: (typeof raw.dialogue === "string" && raw.dialogue.trim()) || "Lời thoại mới từ AI Agent ngoài.",
      visualAction:
        (typeof raw.visualAction === "string" && raw.visualAction.trim()) ||
        "Cinematic medium shot preserving locked character & setting continuity",
      cameraMove: camMove,
      transition: trans,
      characterIds: charIds,
      ...(settingId ? { settingId } : {}),
      approved: false,
    };

    const compiled = compileScenePrompt(
      { ...project, styleLock: nextStyleLock, characters: nextChars, settings: nextSettings },
      draftScene,
    );
    const matchedSetting = nextSettings.find((s) => s.id === settingId);
    const assetImg = matchedSetting?.referenceImageUrl || fallbackImgs[i % fallbackImgs.length];
    const assetId = makeUniqueId("asset_scene", i + 1);
    nextAssets.unshift({
      id: assetId,
      sceneId: draftScene.id,
      kind: "shot",
      label: `Cảnh ${sceneIdx}: ${draftScene.title}`,
      prompt: compiled.finalPrompt,
      imageUrl: assetImg,
      provider: "demo-storyboard",
      dzineModel: nextStyleLock.dzineModel,
      createdAt: ts,
      selected: true,
    });
    nextScenes.push({ ...draftScene, selectedAssetId: assetId });
  }

  const addedVaultCount = patch.addVaultItems?.length ?? 0;
  for (let i = 0; i < addedVaultCount; i++) {
    const raw = patch.addVaultItems![i];
    const kind =
      raw.kind === "setting" || raw.kind === "style" ? raw.kind : "character";
    const defaultImg =
      kind === "setting"
        ? "/agent-studio/set-city-2099.jpg"
        : kind === "style"
        ? "/agent-studio/scene-3-reveal.jpg"
        : "/agent-studio/char-minh-khoi.jpg";
    nextVault.unshift({
      id: typeof raw.id === "string" && raw.id.trim() ? raw.id.trim() : makeUniqueId("vault", i + 1),
      kind,
      name: (typeof raw.name === "string" && raw.name.trim()) || `Mục Kho Mới ${i + 1}`,
      subtitle: (typeof raw.subtitle === "string" && raw.subtitle.trim()) || "Nhập từ AI Agent ngoài",
      tags: Array.isArray(raw.tags)
        ? raw.tags.filter((t): t is string => typeof t === "string")
        : ["agent-ngoai"],
      imageUrl:
        typeof raw.imageUrl === "string" && raw.imageUrl.trim()
          ? raw.imageUrl.trim()
          : defaultImg,
      promptDna:
        (typeof raw.promptDna === "string" && raw.promptDna.trim()) ||
        `${raw.name || "Asset"}, consistent visual DNA`,
      createdAt: ts,
      updatedAt: ts,
    });
  }

  const updatedDuration = nextScenes.reduce((acc, s) => acc + Math.max(1, s.durationSec), 0);
  const summaryParts: string[] = [];
  if (addedCharCount) summaryParts.push(`+${addedCharCount} nhân vật`);
  if (addedSettingCount) summaryParts.push(`+${addedSettingCount} bối cảnh`);
  if (addedSceneCount) summaryParts.push(`+${addedSceneCount} trường đoạn`);
  if (addedVaultCount) summaryParts.push(`+${addedVaultCount} mục Kho`);

  const updatedProject: AgentVideoProject = {
    ...project,
    title: patch.updateTitle ?? project.title,
    logline: patch.updateLogline ?? project.logline,
    styleLock: nextStyleLock,
    characters: nextChars,
    settings: nextSettings,
    scenes: nextScenes,
    assets: nextAssets,
    targetDurationSec: updatedDuration > 0 ? updatedDuration : project.targetDurationSec,
    updatedAt: ts,
    coworkLog: [
      ...project.coworkLog,
      {
        id: makeUniqueId("msg", 99),
        role: "agent",
        agentPersona: "External Agent Bridge",
        stage: project.currentStage,
        text: `🔌 Đã nhập bản cập nhật từ AI Agent ngoài (${summaryParts.join(" · ") || "cập nhật cấu hình"}).`,
        timestamp: ts,
      },
    ],
  };

  return {
    project: updatedProject,
    vault: nextVault,
    addedCounts: {
      characters: addedCharCount,
      settings: addedSettingCount,
      scenes: addedSceneCount,
      vaultItems: addedVaultCount,
    },
  };
}
