//! Deterministic prompt compiler & high-contrast SVG storyboard frame generator.
//! Pure TypeScript module — zero React, DOM, or Tauri imports.

import type {
  AgentVideoProject,
  AspectRatioId,
  CameraMoveId,
  CharacterLock,
  SceneShot,
  SettingLock,
} from "./types.ts";

export interface AppliedLockBadge {
  kind: "character" | "setting" | "style";
  id: string;
  label: string;
}

export interface CompiledPromptResult {
  finalPrompt: string;
  negativePrompt: string;
  appliedLocks: AppliedLockBadge[];
  primaryReferencePath?: string;
  modelName: string;
  cinemaPreset: string;
  aspectRatio: AspectRatioId;
}

const CAMERA_PROMPT_CUES: Record<CameraMoveId, string> = {
  static: "locked-off composed tripod shot",
  "pan-left": "wide cinematic horizontal composition panning left",
  "pan-right": "wide cinematic horizontal composition panning right",
  "dolly-in": "intimate push-in framing drawing focus to subject",
  "dolly-out": "expansive pull-back establishing framing",
  aerial: "sweeping high-altitude aerial bird's-eye view",
  tracking: "dynamic tracking medium shot in motion",
};

function cleanJoin(parts: Array<string | undefined | null>, sep = ", "): string {
  return parts
    .map((p) => (p ?? "").trim())
    .filter((p) => p.length > 0)
    .join(sep);
}

/**
 * Compiles a deterministic Dzine-ready prompt from StyleLock, tagged CharacterLocks,
 * tagged SettingLock, and SceneShot visual action + camera move.
 */
export function compileScenePrompt(
  project: AgentVideoProject,
  scene: SceneShot,
): CompiledPromptResult {
  const appliedLocks: AppliedLockBadge[] = [];
  const { styleLock } = project;

  if (styleLock.locked) {
    appliedLocks.push({
      kind: "style",
      id: "style-lock",
      label: styleLock.styleName || styleLock.cinemaPreset,
    });
  }

  let primaryReferencePath: string | undefined;
  const charSegments: string[] = [];

  for (const charId of scene.characterIds) {
    const char = project.characters.find((c) => c.id === charId);
    if (!char) continue;

    if (char.locked) {
      appliedLocks.push({
        kind: "character",
        id: char.id,
        label: char.name,
      });
      const dna =
        char.visualDnaPrompt.trim() ||
        cleanJoin([char.name, char.appearance, char.outfit]);
      if (dna) charSegments.push(dna);
      if (!primaryReferencePath && char.referenceLocalPath?.trim()) {
        primaryReferencePath = char.referenceLocalPath.trim();
      }
    } else {
      const fallback = cleanJoin([char.name, char.appearance]);
      if (fallback) charSegments.push(fallback);
    }
  }

  let settingSegment = "";
  if (scene.settingId) {
    const setting = project.settings.find((s) => s.id === scene.settingId);
    if (setting) {
      if (setting.locked) {
        appliedLocks.push({
          kind: "setting",
          id: setting.id,
          label: setting.name,
        });
        settingSegment =
          setting.visualDnaPrompt.trim() ||
          cleanJoin([
            setting.name,
            setting.description,
            setting.lighting,
            setting.palette,
          ]);
        if (!primaryReferencePath && setting.referenceLocalPath?.trim()) {
          primaryReferencePath = setting.referenceLocalPath.trim();
        }
      } else {
        settingSegment = cleanJoin([setting.name, setting.description]);
      }
    }
  }

  const override = scene.customPromptOverride?.trim();
  let finalPrompt: string;

  if (override) {
    finalPrompt = override;
  } else {
    const styleSegment = cleanJoin([
      styleLock.styleName,
      styleLock.cameraStyle,
      styleLock.cinemaPreset ? `preset: ${styleLock.cinemaPreset}` : "",
    ]);
    const actionSegment = cleanJoin([
      scene.visualAction,
      CAMERA_PROMPT_CUES[scene.cameraMove],
    ]);

    finalPrompt = cleanJoin(
      [styleSegment, ...charSegments, settingSegment, actionSegment],
      ". ",
    );
  }

  return {
    finalPrompt,
    negativePrompt: styleLock.negativePrompt.trim(),
    appliedLocks,
    ...(primaryReferencePath ? { primaryReferencePath } : {}),
    modelName: styleLock.dzineModel || "Nano Banana 2.1",
    cinemaPreset: styleLock.cinemaPreset || "cinematic-35mm",
    aspectRatio: styleLock.aspectRatio || "16:9",
  };
}

/**
 * Compiles a standalone character portrait/sheet prompt combining CharacterLock DNA + StyleLock.
 */
export function compileCharacterPrompt(
  project: AgentVideoProject,
  char: CharacterLock,
): string {
  const dna =
    char.visualDnaPrompt.trim() ||
    cleanJoin([char.name, char.role, char.appearance, char.outfit]);
  return cleanJoin(
    [
      "Character concept turnaround portrait, clear facial features, studio reference sheet",
      dna,
      project.styleLock.styleName,
      project.styleLock.cameraStyle,
    ],
    ". ",
  );
}

/**
 * Compiles a standalone setting establishing-shot prompt combining SettingLock DNA + StyleLock.
 */
export function compileSettingPrompt(
  project: AgentVideoProject,
  setting: SettingLock,
): string {
  const dna =
    setting.visualDnaPrompt.trim() ||
    cleanJoin([
      setting.name,
      setting.description,
      setting.lighting,
      setting.palette,
    ]);
  return cleanJoin(
    [
      "Wide architectural environment establishing shot, no text overlay",
      dna,
      project.styleLock.styleName,
      project.styleLock.cameraStyle,
    ],
    ". ",
  );
}

function escapeXml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

function truncateText(text: string, maxLen: number): string {
  const clean = text.trim().replace(/\s+/g, " ");
  if (clean.length <= maxLen) return clean;
  return `${clean.slice(0, Math.max(0, maxLen - 1)).trimEnd()}…`;
}

function dimensionsForRatio(ratio: AspectRatioId): { width: number; height: number } {
  switch (ratio) {
    case "9:16":
      return { width: 360, height: 640 };
    case "21:9":
      return { width: 756, height: 324 };
    case "1:1":
      return { width: 480, height: 480 };
    case "16:9":
    default:
      return { width: 640, height: 360 };
  }
}

function sanitizeHex(hex: string): string {
  return /^#[0-9a-fA-F]{3,8}$/.test(hex.trim()) ? hex.trim() : "#38bdf8";
}

/**
 * Generates a high-contrast cinematic storyboard SVG data URI (`data:image/svg+xml;utf8,...`).
 */
export function createDemoStoryboardSvgDataUrl(opts: {
  title: string;
  subtitle: string;
  actLabel?: string;
  accentHex: string;
  ratio: AspectRatioId;
  badges: string[];
  cameraMove?: string;
  sceneIndex?: number;
}): string {
  const { width, height } = dimensionsForRatio(opts.ratio);
  const accent = sanitizeHex(opts.accentHex);
  const safeTitle = escapeXml(truncateText(opts.title || "Khung hình Storyboard", 44));
  const safeSub = escapeXml(truncateText(opts.subtitle || "", 82));
  const safeAct = escapeXml(truncateText(opts.actLabel || "STORYBOARD", 26));
  const safeCam = opts.cameraMove ? escapeXml(truncateText(opts.cameraMove, 26)) : "";
  const shotBadge =
    opts.sceneIndex !== undefined ? `SHOT ${String(opts.sceneIndex).padStart(2, "0")}` : "LOCK REF";

  const cx = Math.round(width * 0.5);
  const cy = Math.round(height * 0.45);
  const thirdX1 = Math.round(width / 3);
  const thirdX2 = Math.round((width * 2) / 3);
  const thirdY1 = Math.round(height / 3);
  const thirdY2 = Math.round((height * 2) / 3);

  const visibleBadges = opts.badges.slice(0, 4).map((b) => truncateText(b, 18));
  let badgeX = 24;
  const badgeY = height - 34;
  const badgeNodes = visibleBadges
    .map((label) => {
      const w = Math.min(148, Math.max(58, label.length * 7.2 + 22));
      const x = badgeX;
      badgeX += w + 8;
      if (x + w > width - 20) return "";
      return `<g><rect x="${x}" y="${badgeY}" width="${w}" height="20" rx="5" fill="#0f172a" fill-opacity="0.86" stroke="${accent}" stroke-opacity="0.55" stroke-width="1"/><text x="${x + 9}" y="${badgeY + 13.5}" fill="#e2e8f0" font-family="Inter,Segoe UI,sans-serif" font-size="10.5" font-weight="600">${escapeXml(label)}</text></g>`;
    })
    .join("");

  const camChipWidth = safeCam ? Math.min(185, safeCam.length * 6.5 + 24) : 0;
  const camChip = safeCam
    ? `<g><rect x="${width - camChipWidth - 20}" y="18" width="${camChipWidth}" height="22" rx="6" fill="#0b1220" fill-opacity="0.88" stroke="#94a3b8" stroke-opacity="0.4"/><text x="${width - camChipWidth - 10}" y="33" fill="#cbd5e1" font-family="Inter,Segoe UI,sans-serif" font-size="10.5" font-weight="600">🎥 ${safeCam}</text></g>`
    : "";

  const svg = [
    `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}">`,
    `<defs>`,
    `<linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#070b14"/><stop offset="55%" stop-color="#11192c"/><stop offset="100%" stop-color="#090d18"/></linearGradient>`,
    `<radialGradient id="glow" cx="50%" cy="42%" r="55%"><stop offset="0%" stop-color="${accent}" stop-opacity="0.34"/><stop offset="65%" stop-color="${accent}" stop-opacity="0.08"/><stop offset="100%" stop-color="${accent}" stop-opacity="0"/></radialGradient>`,
    `<linearGradient id="scrim" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#05080f" stop-opacity="0.15"/><stop offset="60%" stop-color="#05080f" stop-opacity="0.35"/><stop offset="100%" stop-color="#05080f" stop-opacity="0.92"/></linearGradient>`,
    `</defs>`,
    `<rect width="${width}" height="${height}" fill="url(#bg)"/>`,
    `<rect width="${width}" height="${height}" fill="url(#glow)"/>`,
    // Rule-of-thirds cinema reticle lines
    `<g stroke="#94a3b8" stroke-opacity="0.12" stroke-width="1" stroke-dasharray="4 4">`,
    `<line x1="${thirdX1}" y1="0" x2="${thirdX1}" y2="${height}"/>`,
    `<line x1="${thirdX2}" y1="0" x2="${thirdX2}" y2="${height}"/>`,
    `<line x1="0" y1="${thirdY1}" x2="${width}" y2="${thirdY1}"/>`,
    `<line x1="0" y1="${thirdY2}" x2="${width}" y2="${thirdY2}"/>`,
    `</g>`,
    // Stylized focal silhouette / horizon emblem
    `<circle cx="${cx}" cy="${cy - 8}" r="54" fill="none" stroke="${accent}" stroke-opacity="0.32" stroke-width="1.5"/>`,
    `<circle cx="${cx}" cy="${cy - 8}" r="36" fill="${accent}" fill-opacity="0.12" stroke="${accent}" stroke-opacity="0.55" stroke-width="1.2"/>`,
    `<path d="M ${cx - 120} ${cy + 46} Q ${cx - 40} ${cy - 4} ${cx} ${cy + 14} T ${cx + 120} ${cy + 40} L ${cx + 120} ${cy + 78} L ${cx - 120} ${cy + 78} Z" fill="#0f172a" fill-opacity="0.72" stroke="${accent}" stroke-opacity="0.28" stroke-width="1"/>`,
    `<circle cx="${cx}" cy="${cy - 18}" r="12" fill="${accent}" fill-opacity="0.85"/>`,
    `<path d="M ${cx - 22} ${cy + 18} C ${cx - 18} ${cy - 2}, ${cx + 18} ${cy - 2}, ${cx + 22} ${cy + 18} Z" fill="${accent}" fill-opacity="0.65"/>`,
    // Viewfinder corner brackets
    `<g stroke="${accent}" stroke-opacity="0.65" stroke-width="2" fill="none">`,
    `<path d="M 16 32 L 16 14 L 34 14"/>`,
    `<path d="M ${width - 34} 14 L ${width - 16} 14 L ${width - 16} 32"/>`,
    `<path d="M 16 ${height - 32} L 16 ${height - 14} L 34 ${height - 14}"/>`,
    `<path d="M ${width - 34} ${height - 14} L ${width - 16} ${height - 14} L ${width - 16} ${height - 32}"/>`,
    `</g>`,
    `<rect width="${width}" height="${height}" fill="url(#scrim)"/>`,
    // Top act & shot badge
    `<rect x="22" y="18" width="${Math.min(250, safeAct.length * 7 + 88)}" height="22" rx="6" fill="${accent}" fill-opacity="0.18" stroke="${accent}" stroke-opacity="0.65" stroke-width="1"/>`,
    `<text x="32" y="33" fill="#f8fafc" font-family="Inter,Segoe UI,sans-serif" font-size="10.5" font-weight="700" letter-spacing="0.6">${escapeXml(shotBadge)} · ${safeAct}</text>`,
    camChip,
    // Title & subtitle
    `<text x="24" y="${height - 70}" fill="#f8fafc" font-family="Inter,Segoe UI,sans-serif" font-size="18" font-weight="700">${safeTitle}</text>`,
    `<text x="24" y="${height - 49}" fill="#cbd5e1" font-family="Inter,Segoe UI,sans-serif" font-size="12">${safeSub}</text>`,
    badgeNodes,
    `</svg>`,
  ].join("");

  return `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
}
