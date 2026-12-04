//! Persistent Global Vault ("Kho Nhân Vật, Bối Cảnh & Phong Cách") for AI Agent Video Studio.
//! Pure TypeScript module — zero React, DOM, or Tauri imports.

import type { StorageLike } from "./projectStore.ts";
import type {
  CharacterLock,
  SettingLock,
  TrashedVaultItem,
  VaultItem,
  VaultItemKind,
} from "./types.ts";

export const VAULT_STORAGE_KEY = "sublix_ai_agent_vault_v1";
export const VAULT_TRASH_STORAGE_KEY = "sublix_ai_agent_vault_trash_v1";

function defaultStorage(): StorageLike | null {
  try {
    const g = globalThis as { localStorage?: StorageLike };
    return g.localStorage ?? null;
  } catch {
    return null;
  }
}

function nowIso(): string {
  return new Date().toISOString();
}

/**
 * Seeds the Global Vault with rich visual items backed by real artwork in `/agent-studio/`.
 */
export function createSeedVaultItems(): VaultItem[] {
  const ts = "2026-11-23T08:00:00.000Z";
  return [
    {
      id: "vault_char_khoi",
      kind: "character",
      name: "Minh Khôi",
      subtitle: "Kỹ sư Trạm Quỹ Đạo · Nhân vật chính",
      tags: ["sci-fi", "nam-chinh", "ky-su", "trailer"],
      imageUrl: "/agent-studio/char-minh-khoi.jpg",
      promptDna:
        "Minh Khoi, 32yo resolute Vietnamese signal engineer, short dark hair, subtle scar near temple, weathered charcoal flight jacket with worn orange shoulder patch",
      createdAt: ts,
      updatedAt: ts,
      characterData: {
        name: "Minh Khôi",
        role: "Kỹ sư Trạm Quỹ Đạo · Nhân vật chính",
        appearance:
          "Nam kỹ sư 32 tuổi, ánh mắt điềm tĩnh cương nghị, tóc đen cắt gọn, vết sẹo mảnh bên thái dương",
        outfit: "Áo khoác phi hành gia cũ màu xám than có phù hiệu vai sờn màu cam",
        visualDnaPrompt:
          "Minh Khoi, 32yo resolute Vietnamese signal engineer, short dark hair, subtle scar near temple, weathered charcoal flight jacket with worn orange shoulder patch",
        voiceId: "vi-VN-NamMinhNeural",
        voiceGender: "male",
        color: "#38bdf8",
        referenceImageUrl: "/agent-studio/char-minh-khoi.jpg",
      },
    },
    {
      id: "vault_char_aria",
      kind: "character",
      name: "ARIA-9",
      subtitle: "Trí tuệ Nhân tạo Toàn ảnh · Hologram",
      tags: ["sci-fi", "ai", "hologram", "nu"],
      imageUrl: "/agent-studio/char-aria9.jpg",
      promptDna:
        "ARIA-9, translucent holographic female AI projection formed by fine cyan and amber light filaments, serene futuristic expression",
      createdAt: ts,
      updatedAt: ts,
      characterData: {
        name: "ARIA-9",
        role: "Trí tuệ Nhân tạo Toàn ảnh",
        appearance:
          "Hình chiếu hologram nữ bán trong suốt, gương mặt thanh thoát, đường mạch ánh sáng hổ phách-cyan",
        outfit: "Áo choàng ánh sáng dệt từ các dải dữ liệu lam-vàng lơ lửng",
        visualDnaPrompt:
          "ARIA-9, translucent holographic female AI projection formed by fine cyan and amber light filaments, serene futuristic expression",
        voiceId: "vi-VN-HoaiMyNeural",
        voiceGender: "female",
        color: "#a855f7",
        referenceImageUrl: "/agent-studio/char-aria9.jpg",
      },
    },
    {
      id: "vault_char_narrator",
      kind: "character",
      name: "Người Dẫn Chuyện Đài Lưu Trữ",
      subtitle: "Chronicler / Host Tài liệu & Sci-Fi",
      tags: ["narrator", "tai-lieu", "host", "nam"],
      imageUrl: "/agent-studio/char-narrator.jpg",
      promptDna:
        "Seasoned sci-fi chronicler in dark brass-clasped robes inside a warm amber-lit orbital archive room, chiaroscuro lighting",
      createdAt: ts,
      updatedAt: ts,
      characterData: {
        name: "Người Dẫn Chuyện",
        role: "Giọng tường thuật Trailer & Tư liệu",
        appearance: "Giọng trầm ấm giàu chiều sâu điện ảnh, phong thái người lưu giữ lịch sử",
        outfit: "Áo choàng tối màu cài khuy đồng cổ điển trong phòng lưu trữ",
        visualDnaPrompt:
          "Seasoned sci-fi chronicler in dark brass-clasped robes inside a warm amber-lit orbital archive room",
        voiceId: "vi-VN-NamMinhNeural",
        voiceGender: "male",
        color: "#f59e0b",
        referenceImageUrl: "/agent-studio/char-narrator.jpg",
      },
    },
    {
      id: "vault_set_station",
      kind: "setting",
      name: "Trạm Không Gian Cũ Kĩ",
      subtitle: "Khoang quan trắc quỹ đạo · Ánh nắng hổ phách",
      tags: ["sci-fi", "vu-tru", "tram-khong-gian"],
      imageUrl: "/agent-studio/set-station.jpg",
      promptDna:
        "Weathered orbital station control deck, glowing green-cyan CRT radar screens, floating micro-dust, warm amber sunlight slicing across dark metal",
      createdAt: ts,
      updatedAt: ts,
      settingData: {
        name: "Trạm Không Gian Cũ Kĩ",
        description:
          "Khoang quan trắc quỹ đạo xuống cấp với màn hình radar CRT lập lòe và bụi trôi trong không trọng lực",
        lighting: "Ánh sáng xanh lạnh từ bảng điều khiển đối lập tia nắng hổ phách lọt qua cửa kính",
        palette: "Xanh thép lạnh, vàng hổ phách, đen không gian",
        visualDnaPrompt:
          "Weathered orbital station control deck, glowing green-cyan CRT radar screens, floating micro-dust, warm amber sunlight slicing across dark metal",
        referenceImageUrl: "/agent-studio/set-station.jpg",
      },
    },
    {
      id: "vault_set_city2099",
      kind: "setting",
      name: "Đô Thị Mưa Đêm 2099",
      subtitle: "Siêu đô thị tầng cao · Neon Cyberpunk",
      tags: ["cyberpunk", "do-thi", "mua-dem", "2099"],
      imageUrl: "/agent-studio/set-city-2099.jpg",
      promptDna:
        "Monolithic futuristic metropolis in 2099 heavy rain at night, volumetric searchlights piercing mist, deep teal and neon amber reflections",
      createdAt: ts,
      updatedAt: ts,
      settingData: {
        name: "Đô Thị Mưa Đêm 2099",
        description:
          "Siêu đô thị tầng cao chìm trong mưa đêm, biển hiệu neon mờ ảo và tia đèn pha rọi qua sương",
        lighting: "Sương mù dày phản chiếu ánh đèn neon tím-xanh và cam rực",
        palette: "Xanh ngọc tối, cam neon, than chì",
        visualDnaPrompt:
          "Monolithic futuristic metropolis in 2099 heavy rain at night, volumetric searchlights piercing mist, deep teal and neon amber reflections",
        referenceImageUrl: "/agent-studio/set-city-2099.jpg",
      },
    },
    {
      id: "vault_style_anamorphic",
      kind: "style",
      name: "Điện ảnh 35mm Sci-Fi Anamorphic",
      subtitle: "Seedream 5.0 Pro · 21:9 · Rim Light Hổ Phách",
      tags: ["style", "35mm", "anamorphic", "21:9"],
      imageUrl: "/agent-studio/scene-1-signal.jpg",
      promptDna:
        "Anamorphic 35mm lens, shallow depth of field, moody volumetric amber rim light, film grain",
      createdAt: ts,
      updatedAt: ts,
      styleData: {
        styleName: "Điện ảnh Sci-Fi Anamorphic 35mm",
        cinemaPreset: "cinematic-35mm",
        dzineModel: "Seedream 5.0 Pro",
        aspectRatio: "21:9",
        resolution: "1K",
        cameraStyle:
          "Anamorphic 35mm lens, shallow depth of field, moody volumetric rim light, film grain",
        negativePrompt:
          "blurry, deformed hands, watermark, low resolution, extra limbs, inconsistent face, text artifacts",
      },
    },
    {
      id: "vault_style_sunrise",
      kind: "style",
      name: "Bình Minh Vũ Trụ & Lens Flare",
      subtitle: "FLUX.3 · 16:9 · Tương phản Cam Vàng / Cyan",
      tags: ["style", "16:9", "lens-flare", "climax"],
      imageUrl: "/agent-studio/scene-3-reveal.jpg",
      promptDna:
        "Epic 35mm anamorphic golden sunrise breaking over storm clouds, high contrast amber and cyan illumination",
      createdAt: ts,
      updatedAt: ts,
      styleData: {
        styleName: "Bình Minh Điện Ảnh Tương Phản Vàng-Cyan",
        cinemaPreset: "golden-hour",
        dzineModel: "FLUX.3",
        aspectRatio: "16:9",
        resolution: "1K",
        cameraStyle:
          "Epic 35mm anamorphic golden sunrise breaking over storm clouds, high contrast amber and cyan illumination",
        negativePrompt:
          "blurry, deformed hands, watermark, low resolution, extra limbs, text artifacts",
      },
    },
    {
      id: "vault_char_rua_toby",
      kind: "character",
      name: "Rùa Toby (Pixar/Anime)",
      subtitle: "Rùa con kiên định · Khăn đỏ & kính phi công",
      tags: ["pixar", "anime", "rua-va-tho", "nhan-vat"],
      imageUrl: "/agent-studio/rua-va-tho/rt_char_rua.webp",
      promptDna:
        "Toby, adorable Pixar 3D meets Makoto Shinkai anime young green tortoise wearing bright red racing bandana around neck, amber aviator goggles on forehead, textured emerald shell with golden sun emblem",
      createdAt: ts,
      updatedAt: ts,
      characterData: {
        name: "Rùa Toby",
        role: "Nhân vật chính · Kiên trì vượt khó",
        appearance:
          "Rùa con đáng yêu mắt to lấp lánh, mai xanh ngọc khắc biểu tượng mặt trời vàng",
        outfit: "Khăn quàng cổ màu đỏ rực và kính phi công màu hổ phách trên trán",
        visualDnaPrompt:
          "Toby, adorable Pixar 3D meets Makoto Shinkai anime young green tortoise wearing bright red racing bandana around neck, amber aviator goggles on forehead, textured emerald shell with golden sun emblem",
        voiceId: "vi-VN-NamMinhNeural",
        voiceGender: "male",
        color: "#5ebd6b",
        referenceImageUrl: "/agent-studio/rua-va-tho/rt_char_rua.webp",
      },
    },
    {
      id: "vault_char_tho_bolt",
      kind: "character",
      name: "Thỏ Tia Chớp (Pixar/Anime)",
      subtitle: "Thỏ trắng kiêu hãnh · Áo ghi-lê tia sét",
      tags: ["pixar", "anime", "rua-va-tho", "nhan-vat"],
      imageUrl: "/agent-studio/rua-va-tho/rt_char_tho.webp",
      promptDna:
        "Bolt, sleek charismatic Pixar 3D anime cream-white hare with long expressive ears, royal-blue racing vest with yellow lightning emblem on chest, bright turquoise eyes",
      createdAt: ts,
      updatedAt: ts,
      characterData: {
        name: "Thỏ Tia Chớp",
        role: "Đối thủ tốc độ · Chủ quan",
        appearance: "Thỏ lông trắng kem nhanh nhẹn, đôi tai dài biểu cảm, mắt xanh ngọc",
        outfit: "Áo ghi-lê đua màu xanh dương có tia sét vàng trước ngực",
        visualDnaPrompt:
          "Bolt, sleek charismatic Pixar 3D anime cream-white hare with long expressive ears, royal-blue racing vest with yellow lightning emblem on chest, bright turquoise eyes",
        voiceId: "vi-VN-NamMinhNeural",
        voiceGender: "male",
        color: "#38bdf8",
        referenceImageUrl: "/agent-studio/rua-va-tho/rt_char_tho.webp",
      },
    },
    {
      id: "vault_set_rung_thong",
      kind: "setting",
      name: "Rừng Thông Nắng Sớm (Pixar/Anime)",
      subtitle: "Đường đua cổ tích · Cổng gỗ cờ caro",
      tags: ["pixar", "anime", "rua-va-tho", "boi-canh"],
      imageUrl: "/agent-studio/rua-va-tho/rt_set_forest.webp",
      promptDna:
        "Breathtaking Pixar 3D meets Makoto Shinkai anime sunlit enchanted forest race trail winding through emerald hills, wooden checkered starting arch with colorful pennants, golden morning sunbeams",
      createdAt: ts,
      updatedAt: ts,
      settingData: {
        name: "Rừng Thông Nắng Sớm",
        description:
          "Đường mòn uốn lượn qua đồi cỏ xanh mướt, cổng xuất phát bằng gỗ treo cờ đuôi nheo rực rỡ",
        lighting: "Tia nắng sớm vàng óng xuyên tán thông kèm hạt phấn hoa lấp lánh",
        palette: "Xanh ngọc lục bảo, vàng nắng, đỏ cờ lễ hội",
        visualDnaPrompt:
          "Breathtaking Pixar 3D meets Makoto Shinkai anime sunlit enchanted forest race trail winding through emerald hills, wooden checkered starting arch with colorful pennants, golden morning sunbeams",
        referenceImageUrl: "/agent-studio/rua-va-tho/rt_set_forest.webp",
      },
    },
  ];
}

export function loadVaultItems(storage?: StorageLike | null): VaultItem[] {
  const store = storage === undefined ? defaultStorage() : storage;
  if (!store) return createSeedVaultItems();

  try {
    const raw = store.getItem(VAULT_STORAGE_KEY);
    if (!raw) return createSeedVaultItems();
    const parsed = JSON.parse(raw) as unknown;
    if (!Array.isArray(parsed) || parsed.length === 0) {
      return createSeedVaultItems();
    }
    const list = parsed as VaultItem[];
    const seeds = createSeedVaultItems();
    const existingIds = new Set(list.map((x) => x.id));
    const newAnimeSeeds = seeds.filter(
      (s) => s.id.startsWith("vault_char_rua_") || s.id.startsWith("vault_char_tho_") || s.id.startsWith("vault_set_rung_"),
    );
    const toAppend = newAnimeSeeds.filter((s) => !existingIds.has(s.id));
    return toAppend.length > 0 ? [...toAppend, ...list] : list;
  } catch {
    return createSeedVaultItems();
  }
}

export function saveVaultItems(
  items: VaultItem[],
  storage?: StorageLike | null,
): void {
  const store = storage === undefined ? defaultStorage() : storage;
  if (!store) return;
  try {
    store.setItem(VAULT_STORAGE_KEY, JSON.stringify(items));
  } catch {
    /* ignore storage quota / unavailable errors */
  }
}

export function upsertVaultItem(items: VaultItem[], item: VaultItem): VaultItem[] {
  const idx = items.findIndex((x) => x.id === item.id);
  if (idx === -1) return [item, ...items];
  return items.map((x, i) => (i === idx ? item : x));
}

export function deleteVaultItem(items: VaultItem[], itemId: string): VaultItem[] {
  return items.filter((x) => x.id !== itemId);
}

export function loadVaultTrash(storage?: StorageLike | null): TrashedVaultItem[] {
  const store = storage === undefined ? defaultStorage() : storage;
  if (!store) return [];
  try {
    const raw = store.getItem(VAULT_TRASH_STORAGE_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw) as unknown;
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (entry): entry is TrashedVaultItem =>
        Boolean(
          entry &&
            typeof entry === "object" &&
            typeof (entry as TrashedVaultItem).deletedAt === "string" &&
            (entry as TrashedVaultItem).item &&
            typeof (entry as TrashedVaultItem).item.id === "string",
        ),
    );
  } catch {
    return [];
  }
}

export function saveVaultTrash(
  trash: TrashedVaultItem[],
  storage?: StorageLike | null,
): void {
  const store = storage === undefined ? defaultStorage() : storage;
  if (!store) return;
  try {
    store.setItem(VAULT_TRASH_STORAGE_KEY, JSON.stringify(trash));
  } catch {
    /* ignore storage quota / unavailable errors */
  }
}

export function softDeleteVaultItem(
  vault: VaultItem[],
  trash: TrashedVaultItem[],
  itemId: string,
): { vault: VaultItem[]; trash: TrashedVaultItem[]; removed?: VaultItem } {
  const target = vault.find((x) => x.id === itemId);
  if (!target) return { vault, trash };
  const nextVault = vault.filter((x) => x.id !== itemId);
  const nextTrash: TrashedVaultItem[] = [
    { item: target, deletedAt: nowIso() },
    ...trash.filter((t) => t.item.id !== itemId),
  ];
  return { vault: nextVault, trash: nextTrash, removed: target };
}

export function restoreVaultItem(
  vault: VaultItem[],
  trash: TrashedVaultItem[],
  itemId: string,
): { vault: VaultItem[]; trash: TrashedVaultItem[]; restored?: VaultItem } {
  const entry = trash.find((t) => t.item.id === itemId);
  if (!entry) return { vault, trash };
  const nextTrash = trash.filter((t) => t.item.id !== itemId);
  const restored = { ...entry.item, updatedAt: nowIso() };
  const nextVault = upsertVaultItem(vault, restored);
  return { vault: nextVault, trash: nextTrash, restored };
}

export function restoreAllVaultTrash(
  vault: VaultItem[],
  trash: TrashedVaultItem[],
): { vault: VaultItem[]; trash: TrashedVaultItem[]; restoredCount: number } {
  if (trash.length === 0) return { vault, trash, restoredCount: 0 };
  let nextVault = [...vault];
  for (let i = trash.length - 1; i >= 0; i -= 1) {
    nextVault = upsertVaultItem(nextVault, {
      ...trash[i].item,
      updatedAt: nowIso(),
    });
  }
  return { vault: nextVault, trash: [], restoredCount: trash.length };
}

export function permanentlyDeleteVaultTrashItem(
  trash: TrashedVaultItem[],
  itemId: string,
): TrashedVaultItem[] {
  return trash.filter((t) => t.item.id !== itemId);
}

export function filterVaultItems(
  items: VaultItem[],
  opts: { kind?: VaultItemKind | "all"; query?: string; tag?: string },
): VaultItem[] {
  const kind = opts.kind ?? "all";
  const q = (opts.query ?? "").trim().toLowerCase();
  const tag = (opts.tag ?? "").trim().toLowerCase();

  return items.filter((item) => {
    if (kind !== "all" && item.kind !== kind) return false;
    if (tag && !item.tags.some((t) => t.toLowerCase() === tag)) return false;
    if (!q) return true;
    const hay = [
      item.name,
      item.subtitle,
      item.promptDna,
      ...item.tags,
    ]
      .join(" ")
      .toLowerCase();
    return hay.includes(q);
  });
}

export function characterLockToVaultItem(
  char: CharacterLock,
  tags: string[] = [],
): VaultItem {
  const ts = nowIso();
  const { id: _ignoredId, locked: _ignoredLocked, ...rest } = char;
  return {
    id: `vault_char_${char.id}_${Date.now().toString(36)}`,
    kind: "character",
    name: char.name || "Nhân vật mới",
    subtitle: char.role || char.appearance || "Nhân vật từ Lock Bible",
    tags: Array.from(new Set(["nhan-vat", ...tags].filter(Boolean))),
    imageUrl: char.referenceImageUrl || "/agent-studio/char-minh-khoi.jpg",
    ...(char.referenceLocalPath ? { localPath: char.referenceLocalPath } : {}),
    promptDna:
      char.visualDnaPrompt.trim() ||
      `${char.name}, ${char.appearance}, ${char.outfit}`,
    createdAt: ts,
    updatedAt: ts,
    characterData: rest,
  };
}

export function settingLockToVaultItem(
  setting: SettingLock,
  tags: string[] = [],
): VaultItem {
  const ts = nowIso();
  const { id: _ignoredId, locked: _ignoredLocked, ...rest } = setting;
  return {
    id: `vault_set_${setting.id}_${Date.now().toString(36)}`,
    kind: "setting",
    name: setting.name || "Bối cảnh mới",
    subtitle: setting.lighting || setting.description || "Bối cảnh từ Lock Bible",
    tags: Array.from(new Set(["boi-canh", ...tags].filter(Boolean))),
    imageUrl: setting.referenceImageUrl || "/agent-studio/set-station.jpg",
    ...(setting.referenceLocalPath ? { localPath: setting.referenceLocalPath } : {}),
    promptDna:
      setting.visualDnaPrompt.trim() ||
      `${setting.name}, ${setting.description}, ${setting.lighting}`,
    createdAt: ts,
    updatedAt: ts,
    settingData: rest,
  };
}

export function vaultItemToCharacterLock(
  item: VaultItem,
  newId?: string,
): CharacterLock {
  const base = item.characterData;
  return {
    id: newId || `char_${Date.now().toString(36)}`,
    name: base?.name || item.name,
    role: base?.role || item.subtitle || "Nhân vật từ Kho",
    appearance: base?.appearance || item.subtitle,
    outfit: base?.outfit || "Trang phục đồng nhất theo DNA",
    visualDnaPrompt: base?.visualDnaPrompt || item.promptDna,
    voiceId: base?.voiceId || "vi-VN-NamMinhNeural",
    voiceGender: base?.voiceGender || "male",
    color: base?.color || "#38bdf8",
    referenceImageUrl: base?.referenceImageUrl || item.imageUrl,
    ...(base?.referenceLocalPath || item.localPath
      ? { referenceLocalPath: base?.referenceLocalPath || item.localPath }
      : {}),
    locked: true,
  };
}

export function vaultItemToSettingLock(
  item: VaultItem,
  newId?: string,
): SettingLock {
  const base = item.settingData;
  return {
    id: newId || `set_${Date.now().toString(36)}`,
    name: base?.name || item.name,
    description: base?.description || item.subtitle || "Bối cảnh từ Kho",
    lighting: base?.lighting || "Ánh sáng điện ảnh tương phản",
    palette: base?.palette || "Tông màu điện ảnh nhất quán",
    visualDnaPrompt: base?.visualDnaPrompt || item.promptDna,
    referenceImageUrl: base?.referenceImageUrl || item.imageUrl,
    ...(base?.referenceLocalPath || item.localPath
      ? { referenceLocalPath: base?.referenceLocalPath || item.localPath }
      : {}),
    locked: true,
  };
}
