//! Persistence store & rich pre-seeded demo project for AI Agent Video Studio.
//! Pure TypeScript module — accepts optional StorageLike injection for unit tests.

import { compileScenePrompt } from "./promptCompiler.ts";
import type {
  AgentVideoProject,
  AssetTake,
  CharacterLock,
  SceneShot,
  SettingLock,
  StyleLock,
} from "./types.ts";

export const AGENT_PROJECTS_STORAGE_KEY = "sublix_ai_agent_projects_v1";

export interface StorageLike {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

function defaultStorage(): StorageLike | null {
  try {
    const g = globalThis as { localStorage?: StorageLike };
    return g.localStorage ?? null;
  } catch {
    return null;
  }
}

/**
 * Returns 1 rich pre-seeded demo project ("Tín Hiệu Từ Ngày Mai — Sci-Fi Short")
 * with 3 locked characters, 2 locked settings, 5 scenes, SVG storyboard takes,
 * and initial OpenMontage AI Co-work messages + proposals.
 */
export function createSeedDemoProjects(): AgentVideoProject[] {
  const createdAt = "2026-11-23T08:00:00.000Z";

  const styleLock: StyleLock = {
    styleName: "Điện ảnh Sci-Fi Anamorphic 35mm",
    cinemaPreset: "cinematic-35mm",
    dzineModel: "Seedream 5.0 Pro",
    aspectRatio: "21:9",
    resolution: "1K",
    cameraStyle:
      "Anamorphic 35mm lens, shallow depth of field, moody volumetric rim light, film grain",
    negativePrompt:
      "blurry, deformed hands, watermark, low resolution, extra limbs, inconsistent face, text artifacts",
    locked: true,
  };

  const characters: CharacterLock[] = [
    {
      id: "char_khoi",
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
      locked: true,
    },
    {
      id: "char_aria",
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
      locked: true,
    },
    {
      id: "narrator",
      name: "Người Dẫn Chuyện",
      role: "Giọng tường thuật Trailer",
      appearance: "Giọng trầm ấm giàu chiều sâu điện ảnh",
      outfit: "Không xuất hiện trực tiếp trên màn hình",
      visualDnaPrompt: "",
      voiceId: "vi-VN-NamMinhNeural",
      voiceGender: "male",
      color: "#f59e0b",
      locked: true,
    },
  ];

  const settings: SettingLock[] = [
    {
      id: "set_station",
      name: "Trạm Không Gian Cũ Kĩ",
      description:
        "Khoang quan trắc quỹ đạo xuống cấp với màn hình radar CRT lập lòe và bụi trôi trong không trọng lực",
      lighting: "Ánh sáng xanh lạnh từ bảng điều khiển đối lập tia nắng hổ phách lọt qua cửa kính",
      palette: "Xanh thép lạnh, vàng hổ phách, đen không gian",
      visualDnaPrompt:
        "Weathered orbital station control deck, glowing green-cyan CRT radar screens, floating micro-dust, warm amber sunlight slicing across dark metal",
      locked: true,
    },
    {
      id: "set_city2099",
      name: "Đô Thị Mưa Đêm 2099",
      description:
        "Siêu đô thị tầng cao chìm trong mưa đêm, biển hiệu neon mờ ảo và tia đèn pha rọi qua sương",
      lighting: "Sương mù dày phản chiếu ánh đèn neon tím-xanh và cam rực",
      palette: "Xanh ngọc tối, cam neon, than chì",
      visualDnaPrompt:
        "Monolithic futuristic metropolis in 2099 heavy rain at night, volumetric searchlights piercing mist, deep teal and neon amber reflections",
      locked: true,
    },
  ];

  const rawScenes: SceneShot[] = [
    {
      id: "scene_1",
      index: 1,
      actTitle: "Hồi 1: Tín Hiệu Lạ",
      title: "Khoảnh Khắc Trên Quỹ Đạo",
      durationSec: 6,
      speakerId: "narrator",
      dialogue:
        "Năm 2099, trạm quan trắc số 7 thu được một tần số không đến từ bất kỳ vệ tinh nào.",
      visualAction:
        "Slow aerial drift outside the weathered orbital station looking down at storm-wrapped Earth, amber sunrise rim light",
      cameraMove: "aerial",
      transition: "fade-black",
      characterIds: [],
      settingId: "set_station",
      approved: true,
    },
    {
      id: "scene_2",
      index: 2,
      actTitle: "Hồi 1: Khám Phá",
      title: "Minh Khôi Giải Mã Sóng Âm",
      durationSec: 7,
      speakerId: "char_khoi",
      dialogue:
        "Tín hiệu này được gửi từ chính tọa độ của chúng ta... nhưng mốc thời gian lại lệch trước hai mươi bốn giờ.",
      visualAction:
        "Close-up push-in on Minh Khoi leaning over flickering radar waveforms, sharp cyan reflections on his face",
      cameraMove: "dolly-in",
      transition: "cut",
      characterIds: ["char_khoi"],
      settingId: "set_station",
      approved: true,
    },
    {
      id: "scene_3",
      index: 3,
      actTitle: "Hồi 2: Cảnh Báo",
      title: "Lời Nhắc Của ARIA-9",
      durationSec: 6,
      speakerId: "char_aria",
      dialogue:
        "Khôi, nếu anh mở gói dữ liệu đó xuống mặt đất, hệ thống lưới điện đô thị sẽ tự kích hoạt giao thức khóa cứng.",
      visualAction:
        "Two-shot framing translucent ARIA-9 hologram hovering beside Minh Khoi, amber and cyan filaments casting soft glow",
      cameraMove: "pan-right",
      transition: "dissolve",
      characterIds: ["char_khoi", "char_aria"],
      settingId: "set_station",
      approved: true,
    },
    {
      id: "scene_4",
      index: 4,
      actTitle: "Hồi 3: Cao Trào",
      title: "Cơn Mưa Đêm Dưới Đô Thị 2099",
      durationSec: 8,
      speakerId: "char_khoi",
      dialogue:
        "Họ cần được biết trước khi cơn bão dữ liệu ập xuống. Tôi sẽ truyền thẳng tín hiệu về tháp trung tâm!",
      visualAction:
        "Sweeping tracking shot across rain-drenched 2099 skyscrapers as a luminous cyan transmission beam pierces the storm clouds",
      cameraMove: "tracking",
      transition: "cut",
      characterIds: ["char_khoi"],
      settingId: "set_city2099",
      approved: false,
    },
    {
      id: "scene_5",
      index: 5,
      actTitle: "Hồi 3: Kết Mở",
      title: "Tín Hiệu Từ Ngày Mai",
      durationSec: 6,
      speakerId: "narrator",
      dialogue:
        "Đôi khi, thông điệp cứu rỗi tương lai lại bắt đầu từ một quyết định táo bạo ở hiện tại.",
      visualAction:
        "Slow pull-back silhouette of Minh Khoi and ARIA-9 watching the city lights ignite one by one through the rain",
      cameraMove: "dolly-out",
      transition: "fade-black",
      characterIds: ["char_khoi", "char_aria"],
      settingId: "set_city2099",
      approved: false,
    },
  ];

  const baseProject: AgentVideoProject = {
    id: "demo-signal-from-tomorrow",
    title: "Tín Hiệu Từ Ngày Mai — Sci-Fi Short",
    logline:
      "Một kỹ sư trạm quỹ đạo bắt được tín hiệu cấp cứu gửi từ chính tương lai 24 giờ sau và phải chạy đua cứu thành phố 2099.",
    pipelineId: "cinematic-trailer",
    targetDurationSec: 33,
    currentStage: "storyboard",
    createdAt,
    updatedAt: createdAt,
    demoVideoUrl: "/agent-studio/demo-story-30s.mp4",
    demoVideoLabel:
      "4 cảnh Dzine Nano Banana 2.1 khóa tạo hình theo Minh Khôi + 1 cảnh hologram đồng bộ, dựng Ken Burns + phụ đề Việt + nhạc nền FFmpeg.",
    styleLock,
    characters,
    settings,
    scenes: rawScenes,
    assets: [],
    coworkLog: [],
  };

  const assets: AssetTake[] = [];

  const charImageMap: Record<string, string> = {
    char_khoi: "/agent-studio/char-minh-khoi.jpg",
    char_aria: "/agent-studio/char-aria9.jpg",
    narrator: "/agent-studio/char-narrator.jpg",
  };

  // Character reference cards
  const enrichedCharacters = characters.map((char) => {
    const imageUrl = charImageMap[char.id] || "/agent-studio/char-minh-khoi.jpg";
    assets.push({
      id: `seed_asset_${char.id}`,
      targetLockId: char.id,
      kind: "character",
      label: `NV · ${char.name}`,
      prompt: char.visualDnaPrompt || char.appearance,
      imageUrl,
      provider: "demo-storyboard",
      createdAt,
      selected: true,
    });
    return { ...char, referenceImageUrl: imageUrl };
  });

  const settingImageMap: Record<string, string> = {
    set_station: "/agent-studio/set-station.jpg",
    set_city2099: "/agent-studio/set-city-2099.jpg",
  };

  // Setting reference cards
  const enrichedSettings = settings.map((setting) => {
    const imageUrl = settingImageMap[setting.id] || "/agent-studio/set-station.jpg";
    assets.push({
      id: `seed_asset_${setting.id}`,
      targetLockId: setting.id,
      kind: "setting",
      label: `BC · ${setting.name}`,
      prompt: setting.visualDnaPrompt,
      imageUrl,
      provider: "demo-storyboard",
      createdAt,
      selected: true,
    });
    return { ...setting, referenceImageUrl: imageUrl };
  });

  const sceneImageMap: Record<string, string> = {
    scene_1: "/agent-studio/set-station.jpg",
    scene_2: "/agent-studio/scene-1-signal.jpg",
    scene_3: "/agent-studio/scene-2-hologram.jpg",
    scene_4: "/agent-studio/set-city-2099.jpg",
    scene_5: "/agent-studio/scene-3-reveal.jpg",
  };

  // Scene storyboard frames
  const enrichedScenes = rawScenes.map((scene) => {
    const compiled = compileScenePrompt(
      { ...baseProject, characters: enrichedCharacters, settings: enrichedSettings },
      scene,
    );
    const imageUrl = sceneImageMap[scene.id] || "/agent-studio/scene-1-signal.jpg";
    const assetId = `seed_asset_${scene.id}`;
    assets.push({
      id: assetId,
      sceneId: scene.id,
      kind: "shot",
      label: `Cảnh ${scene.index}: ${scene.title}`,
      prompt: compiled.finalPrompt,
      imageUrl,
      provider: "demo-storyboard",
      dzineModel: styleLock.dzineModel,
      createdAt,
      selected: true,
    });
    return { ...scene, selectedAssetId: assetId };
  });

  const signalProject: AgentVideoProject = {
    ...baseProject,
    characters: enrichedCharacters,
    settings: enrichedSettings,
    scenes: enrichedScenes,
    assets,
    coworkLog: [
      {
        id: "seed_msg_1",
        role: "agent",
        agentPersona: "Showrunner AI (OpenMontage)",
        stage: "locks",
        text: "Đã khởi tạo dự án mẫu **Tín Hiệu Từ Ngày Mai** theo quy trình *Signal From Tomorrow*: khóa 3 vai (Minh Khôi, ARIA-9, Người Dẫn Chuyện), 2 bối cảnh và Style Lock 21:9.",
        timestamp: createdAt,
        proposals: [
          {
            id: "seed_prop_1",
            title: "Duyệt toàn bộ Storyboard Gate",
            subtitle: "Xác nhận cả 5 cảnh để xuất thẳng sang Sublix Studio Timeline",
            actionType: "approve-storyboard",
          },
          {
            id: "seed_prop_2",
            title: "Thử đổi sang phong cách Anime 16:9",
            subtitle: "Xem trước cách Lock Bible tự biên dịch lại toàn bộ Prompt",
            actionType: "apply-style",
            payload: { instruction: "Đổi sang phong cách Anime 16:9" },
          },
        ],
      },
    ],
  };

  return [signalProject, createRuaVaThoDemoProject()];
}

export function createRuaVaThoDemoProject(): AgentVideoProject {
  const createdAt = "2026-11-23T09:45:00.000Z";
  const styleLock: StyleLock = {
    styleName: "Pixar 3D × Makoto Shinkai Anime",
    cinemaPreset: "anime-masterpiece",
    dzineModel: "Nano Banana 2.1",
    aspectRatio: "16:9",
    resolution: "1K",
    cameraStyle:
      "Pixar 3D animated film meets Makoto Shinkai anime cinematography, lush sunlight rays, expressive eyes, warm rim light",
    negativePrompt:
      "blurry, deformed anatomy, watermark, low resolution, extra limbs, text artifacts",
    locked: true,
  };

  const characters: CharacterLock[] = [
    {
      id: "char_rua_toby",
      name: "Rùa Toby",
      role: "Nhân vật chính · Kiên định",
      appearance:
        "Rùa con xanh ngọc đáng yêu mắt to lấp lánh, mai khắc biểu tượng mặt trời vàng",
      outfit: "Khăn quàng cổ đỏ rực và kính phi công hổ phách đeo trên trán",
      visualDnaPrompt:
        "Toby, adorable Pixar 3D meets Makoto Shinkai anime young green tortoise wearing bright red racing bandana around neck, amber aviator goggles on forehead, textured emerald shell with golden sun emblem",
      voiceId: "vi-VN-NamMinhNeural",
      voiceGender: "male",
      color: "#5ebd6b",
      referenceImageUrl: "/agent-studio/rua-va-tho/rt_char_rua.webp",
      locked: true,
    },
    {
      id: "char_tho_bolt",
      name: "Thỏ Tia Chớp",
      role: "Đối thủ tốc độ · Kiêu hãnh",
      appearance:
        "Thỏ lông trắng kem nhanh nhẹn, đôi tai dài biểu cảm, mắt xanh ngọc rực rỡ",
      outfit: "Áo ghi-lê đua màu xanh dương có tia sét vàng trước ngực",
      visualDnaPrompt:
        "Bolt, sleek charismatic Pixar 3D anime cream-white hare with long expressive ears, sporty royal-blue racing vest with yellow lightning emblem on chest, bright turquoise eyes",
      voiceId: "vi-VN-NamMinhNeural",
      voiceGender: "male",
      color: "#38bdf8",
      referenceImageUrl: "/agent-studio/rua-va-tho/rt_char_tho.webp",
      locked: true,
    },
    {
      id: "narrator",
      name: "Người Kể Chuyện",
      role: "Giọng kể Cổ Tích",
      appearance: "Giọng đọc truyền cảm, ấm áp kiểu phim hoạt hình",
      outfit: "Ngoài khung hình",
      visualDnaPrompt: "",
      voiceId: "vi-VN-HoaiMyNeural",
      voiceGender: "female",
      color: "#f59e0b",
      referenceImageUrl: "/agent-studio/rua-va-tho/rt_set_forest.webp",
      locked: true,
    },
  ];

  const settings: SettingLock[] = [
    {
      id: "set_rung_thong",
      name: "Rừng Thông Nắng Sớm",
      description:
        "Đường mòn uốn lượn qua đồi cỏ xanh mướt, cổng gỗ treo cờ caro và ruy-băng lễ hội",
      lighting: "Tia nắng sớm vàng óng xuyên tán thông kèm hạt phấn hoa bay lơ lửng",
      palette: "Xanh ngọc lục bảo, vàng nắng, đỏ lễ hội",
      visualDnaPrompt:
        "Breathtaking Pixar 3D meets Makoto Shinkai anime sunlit enchanted forest race trail winding through emerald hills, wooden checkered starting arch with colorful pennants, golden morning sunbeams",
      referenceImageUrl: "/agent-studio/rua-va-tho/rt_set_forest.webp",
      locked: true,
    },
  ];

  const rawScenes: SceneShot[] = [
    {
      id: "rt_scene_1",
      index: 1,
      actTitle: "Hồi 1: Thách Đấu",
      title: "Thỏ Tia Chớp Khoe Khoang Ở Vạch Xuất Phát",
      durationSec: 6,
      speakerId: "char_tho_bolt",
      dialogue: "Chạy thi ư? Chớp mắt một cái là tớ đã tới đích rồi!",
      visualAction:
        "Bolt the hare flexing confidently beneath the wooden checkered starting arch while forest squirrels cheer in morning sunbeams",
      cameraMove: "dolly-in",
      transition: "dissolve",
      characterIds: ["char_tho_bolt"],
      settingId: "set_rung_thong",
      approved: true,
    },
    {
      id: "rt_scene_2",
      index: 2,
      actTitle: "Hồi 1: Khởi Hành",
      title: "Bước Chân Kiên Định Của Rùa Toby",
      durationSec: 6,
      speakerId: "char_rua_toby",
      dialogue: "Chậm mà chắc — tớ sẽ không bỏ cuộc giữa đường đâu!",
      visualAction:
        "Adorable young tortoise Toby in red bandana and amber goggles stepping over the wooden START log with calm determination",
      cameraMove: "pan-right",
      transition: "dissolve",
      characterIds: ["char_rua_toby"],
      settingId: "set_rung_thong",
      approved: true,
    },
    {
      id: "rt_scene_3",
      index: 3,
      actTitle: "Hồi 2: Chủ Quan",
      title: "Giấc Ngủ Quên Dưới Tán Hoa",
      durationSec: 6,
      speakerId: "narrator",
      dialogue: "Chạy được nửa đường, Thỏ thấy bỏ xa quá liền nằm ngủ quên dưới gốc cây hoa nở.",
      visualAction:
        "Bolt fast asleep leaning peacefully against mossy roots beneath a giant blossoming tree with floating dandelion fluff",
      cameraMove: "dolly-out",
      transition: "dissolve",
      characterIds: ["char_tho_bolt"],
      settingId: "set_rung_thong",
      approved: true,
    },
    {
      id: "rt_scene_4",
      index: 4,
      actTitle: "Hồi 3: Bền Bỉ",
      title: "Toby Vượt Dốc Hoàng Hôn",
      durationSec: 6,
      speakerId: "narrator",
      dialogue: "Từng bước vững chãi qua nắng chiều rực rỡ, Toby âm thầm vượt qua bóng Thỏ.",
      visualAction:
        "Toby climbing steadily up the winding sunlit forest hill trail bathed in warm golden sunset rays",
      cameraMove: "pan-left",
      transition: "dissolve",
      characterIds: ["char_rua_toby"],
      settingId: "set_rung_thong",
      approved: true,
    },
    {
      id: "rt_scene_5",
      index: 5,
      actTitle: "Hồi 3: Chiến Thắng",
      title: "Về Đích Trong Ánh Đèn Lồng",
      durationSec: 6,
      speakerId: "char_rua_toby",
      dialogue: "Cả khu rừng reo hò khi Rùa Toby chạm dải ruy-băng chiến thắng!",
      visualAction:
        "Toby bursting joyfully across the red-and-white finish ribbon under glowing lanterns with cheering woodland animals and confetti petals",
      cameraMove: "dolly-in",
      transition: "fade-black",
      characterIds: ["char_rua_toby"],
      settingId: "set_rung_thong",
      approved: true,
    },
  ];

  const assets: AssetTake[] = [
    {
      id: "rt_asset_char_rua",
      targetLockId: "char_rua_toby",
      kind: "character",
      label: "NV · Rùa Toby",
      prompt: characters[0].visualDnaPrompt,
      imageUrl: "/agent-studio/rua-va-tho/rt_char_rua.webp",
      provider: "dzine-live",
      dzineModel: "Nano Banana 2.1",
      createdAt,
      selected: true,
    },
    {
      id: "rt_asset_char_tho",
      targetLockId: "char_tho_bolt",
      kind: "character",
      label: "NV · Thỏ Tia Chớp",
      prompt: characters[1].visualDnaPrompt,
      imageUrl: "/agent-studio/rua-va-tho/rt_char_tho.webp",
      provider: "dzine-live",
      dzineModel: "Nano Banana 2.1",
      createdAt,
      selected: true,
    },
    {
      id: "rt_asset_set_forest",
      targetLockId: "set_rung_thong",
      kind: "setting",
      label: "BC · Rừng Thông Nắng Sớm",
      prompt: settings[0].visualDnaPrompt,
      imageUrl: "/agent-studio/rua-va-tho/rt_set_forest.webp",
      provider: "dzine-live",
      dzineModel: "Nano Banana 2.1",
      createdAt,
      selected: true,
    },
  ];

  const enrichedScenes = rawScenes.map((sc, idx) => {
    const assetId = `rt_asset_shot_${idx + 1}`;
    const compiled = compileScenePrompt(
      {
        id: "demo-rua-va-tho-pixar",
        title: "Cuộc Đua Rùa và Thỏ — Pixar/Anime 3D",
        logline: "",
        pipelineId: "animated-short",
        targetDurationSec: 30,
        currentStage: "storyboard",
        createdAt,
        updatedAt: createdAt,
        styleLock,
        characters,
        settings,
        scenes: rawScenes,
        assets: [],
        coworkLog: [],
      },
      sc,
    );
    assets.push({
      id: assetId,
      sceneId: sc.id,
      kind: "shot",
      label: `Cảnh ${idx + 1}: ${sc.title}`,
      prompt: compiled.finalPrompt,
      imageUrl: `/agent-studio/rua-va-tho/rt_shot${idx + 1}.webp`,
      provider: "dzine-live",
      dzineModel: "Nano Banana 2.1",
      createdAt,
      selected: true,
    });
    return { ...sc, selectedAssetId: assetId };
  });

  return {
    id: "demo-rua-va-tho-pixar",
    title: "Cuộc Đua Rùa và Thỏ — Pixar/Anime 3D",
    logline:
      "Thỏ Tia Chớp kiêu ngạo ngủ quên giữa đường đua rừng thông nắng sớm, để Rùa Toby kiên định bứt phá chạm đích đầu tiên trong ánh đèn lồng lễ hội.",
    pipelineId: "animated-short",
    targetDurationSec: 30,
    currentStage: "storyboard",
    createdAt,
    updatedAt: createdAt,
    demoVideoUrl: "/agent-studio/rua-va-tho-30s.mp4",
    demoVideoLabel:
      "Dựng 100% từ ảnh Dzine Nano Banana 2.1 (anime-masterpiece) khóa tạo hình Rùa Toby & Thỏ Tia Chớp + Ken Burns + phụ đề Việt FFmpeg.",
    styleLock,
    characters,
    settings,
    scenes: enrichedScenes,
    assets,
    coworkLog: [
      {
        id: "rt_seed_msg_1",
        role: "agent",
        agentPersona: "Showrunner AI (Dzine × Pixar/Anime)",
        stage: "storyboard",
        text: "🐢🐇 Đã tạo trọn bộ dự án hoạt hình **Cuộc Đua Rùa và Thỏ (Pixar/Anime 3D)** bằng **Dzine Nano Banana 2.1**: khóa tạo hình Rùa Toby (khăn đỏ, kính phi công, mai mặt trời) & Thỏ Tia Chớp (áo xanh tia sét), 5 cảnh truyện đồng nhất và ghép video **30.0s** hoàn chỉnh!",
        timestamp: createdAt,
        proposals: [
          {
            id: "rt_prop_1",
            title: "Nhập ngay sang Sublix Timeline Studio",
            subtitle: "Đưa 3 vai lồng tiếng, 5 phụ đề và mốc cảnh vào Studio để đọc TTS Kokoro",
            actionType: "approve-storyboard",
          },
        ],
      },
    ],
  };
}

/**
 * Loads saved AI Agent Studio projects from storage, seeding with demo project if empty or missing.
 */
export function loadAgentProjects(storage?: StorageLike | null): AgentVideoProject[] {
  const store = storage === undefined ? defaultStorage() : storage;
  if (!store) return createSeedDemoProjects();

  try {
    const raw = store.getItem(AGENT_PROJECTS_STORAGE_KEY);
    if (!raw) return createSeedDemoProjects();
    const parsed = JSON.parse(raw) as unknown;
    if (!Array.isArray(parsed) || parsed.length === 0) {
      return createSeedDemoProjects();
    }

    const seeds = createSeedDemoProjects();
    const freshSeed = seeds[0];
    const ruaSeed = seeds[1];

    const upgraded = (parsed as AgentVideoProject[]).map((proj) => {
      if (proj.id !== freshSeed.id) return proj;
      const withVideo = proj.demoVideoUrl
        ? proj
        : {
            ...proj,
            demoVideoUrl: freshSeed.demoVideoUrl,
            demoVideoLabel: freshSeed.demoVideoLabel,
          };
      const hasLegacySvgOnly = withVideo.assets.some(
        (a) => a.id.startsWith("seed_asset_") && a.imageUrl.startsWith("data:image/svg+xml"),
      );
      if (!hasLegacySvgOnly) return withVideo;

      const seedAssetById = new Map(freshSeed.assets.map((a) => [a.id, a.imageUrl]));
      const seedCharById = new Map(freshSeed.characters.map((c) => [c.id, c.referenceImageUrl]));
      const seedSettingById = new Map(freshSeed.settings.map((s) => [s.id, s.referenceImageUrl]));

      return {
        ...withVideo,
        characters: withVideo.characters.map((c) => {
          const nextImg = seedCharById.get(c.id);
          return nextImg && (!c.referenceImageUrl || c.referenceImageUrl.startsWith("data:image/svg+xml"))
            ? { ...c, referenceImageUrl: nextImg }
            : c;
        }),
        settings: withVideo.settings.map((s) => {
          const nextImg = seedSettingById.get(s.id);
          return nextImg && (!s.referenceImageUrl || s.referenceImageUrl.startsWith("data:image/svg+xml"))
            ? { ...s, referenceImageUrl: nextImg }
            : s;
        }),
        assets: withVideo.assets.map((a) => {
          const nextImg = seedAssetById.get(a.id);
          return nextImg && a.imageUrl.startsWith("data:image/svg+xml")
            ? { ...a, imageUrl: nextImg }
            : a;
        }),
      };
    });

    if (ruaSeed && !upgraded.some((p) => p.id === ruaSeed.id)) {
      return [ruaSeed, ...upgraded];
    }
    return upgraded;
  } catch {
    return createSeedDemoProjects();
  }
}

/**
 * Persists AI Agent Studio projects safely (never throws on quota errors or missing storage).
 */
export function saveAgentProjects(
  projects: AgentVideoProject[],
  storage?: StorageLike | null,
): void {
  const store = storage === undefined ? defaultStorage() : storage;
  if (!store) return;
  try {
    store.setItem(AGENT_PROJECTS_STORAGE_KEY, JSON.stringify(projects));
  } catch {
    /* ignore storage quota / unavailable errors */
  }
}

/**
 * Inserts or updates a project by `id` (returns a new array without mutating input).
 */
export function upsertAgentProject(
  projects: AgentVideoProject[],
  project: AgentVideoProject,
): AgentVideoProject[] {
  const idx = projects.findIndex((p) => p.id === project.id);
  if (idx === -1) {
    return [project, ...projects];
  }
  return projects.map((p, i) => (i === idx ? project : p));
}

/**
 * Deletes a project by `id` (returns a new array without mutating input).
 */
export function deleteAgentProject(
  projects: AgentVideoProject[],
  projectId: string,
): AgentVideoProject[] {
  return projects.filter((p) => p.id !== projectId);
}
