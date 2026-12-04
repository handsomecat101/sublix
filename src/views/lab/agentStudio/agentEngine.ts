//! Deterministic AI Co-work Director engine for OpenMontage pipelines.
//! Pure TypeScript module — zero React, DOM, or Tauri imports.

import {
  DZINE_CINEMA_PRESETS,
  OPEN_MONTAGE_PIPELINES,
  STAGE_DEFINITIONS,
  getPipelinePreset,
} from "./openMontagePresets.ts";
import {
  compileScenePrompt,
  createDemoStoryboardSvgDataUrl,
} from "./promptCompiler.ts";
import type {
  AgentVideoProject,
  AspectRatioId,
  AssetTake,
  CameraMoveId,
  CharacterLock,
  CoworkMessage,
  CoworkProposal,
  PipelinePresetId,
  SceneShot,
  SettingLock,
  StageCheckpoint,
  StudioStageId,
  TransitionId,
  VaultItem,
} from "./types.ts";
import { vaultItemToCharacterLock, vaultItemToSettingLock } from "./vaultStore.ts";

let idCounter = 0;

function nextId(prefix: string): string {
  idCounter += 1;
  return `${prefix}_${Date.now().toString(36)}_${idCounter}`;
}

function nowIso(): string {
  return new Date().toISOString();
}

function normalizeText(text: string): string {
  return text.trim().toLowerCase();
}

function makeMessage(
  role: "agent" | "user",
  stage: StudioStageId,
  text: string,
  agentPersona?: string,
  proposals?: CoworkProposal[],
): CoworkMessage {
  return {
    id: nextId("msg"),
    role,
    ...(agentPersona ? { agentPersona } : {}),
    text,
    stage,
    ...(proposals && proposals.length > 0 ? { proposals } : {}),
    timestamp: nowIso(),
  };
}

/**
 * Generates 3 tailored Vietnamese creative concepts based on topic & pipeline preset.
 */
export function generateConceptProposals(
  topic: string,
  pipelineId: PipelinePresetId,
): Array<{
  id: string;
  title: string;
  logline: string;
  visualHook: string;
  tone: string;
}> {
  const cleanTopic = topic.trim() || "Hành trình vượt giới hạn giữa người và AI";
  const preset = getPipelinePreset(pipelineId);

  switch (pipelineId) {
    case "animated-short":
      return [
        {
          id: "concept-ani-1",
          title: `${cleanTopic} — Giọt Nắng Cuối`,
          logline: `Một nhân vật nhỏ bé mang theo kỷ vật phát sáng băng qua khu rừng cơ khí để giữ lời hứa xoay quanh ${cleanTopic}.`,
          visualHook: "Mở màn bằng cú đẩy máy vào chiếc lồng đèn giấy bay lơ lửng giữa cơn mưa sao băng màu hổ phách.",
          tone: "Ấm áp, giàu cảm xúc, hoạt hình Ghibli/Shinkai",
        },
        {
          id: "concept-ani-2",
          title: `${cleanTopic} — Bản Giao Hưởng Giấy`,
          logline: `Khi mọi âm thanh biến mất, hai người bạn đồng hành dùng sắc màu và chuyển động để kể lại câu chuyện về ${cleanTopic}.`,
          visualHook: "Khung hình 2D chuyển dần sang chiều sâu 3D khi trang sách phác thảo bật mở.",
          tone: "Mộng mơ, tươi sáng, nhịp dựng mềm mại",
        },
        {
          id: "concept-ani-3",
          title: `${cleanTopic} — Tín Hiệu Trong Mây`,
          logline: `Trên hòn đảo bay tách biệt, một thợ máy trẻ giải mã thông điệp bí ẩn gắn liền với ${cleanTopic}.`,
          visualHook: "Góc flycam lướt qua biển mây vàng rực, hé lộ con tàu gió đang khởi động.",
          tone: "Phiêu lưu, truyền cảm hứng, rực rỡ",
        },
      ];

    case "documentary-explainer":
      return [
        {
          id: "concept-doc-1",
          title: `Giải mã ${cleanTopic}: Bước Ngoặt Lịch Sử`,
          logline: `Bóc tách nguyên nhân ít ai biết đứng sau ${cleanTopic} và cách một chi tiết nhỏ đã thay đổi toàn bộ cục diện.`,
          visualHook: "Bản đồ cổ 3D bừng sáng theo dòng thời gian, chuyển mượt sang hiện vật cận cảnh macro.",
          tone: "Uy tín, sắc sảo, giàu chiều sâu tư liệu",
        },
        {
          id: "concept-doc-2",
          title: `${cleanTopic} Dưới Góc Nhìn Khoa Học`,
          logline: `Theo chân những người trực tiếp kiến tạo để hiểu cơ chế vận hành cốt lõi của ${cleanTopic}.`,
          visualHook: "Ánh sáng giờ vàng chiếu xiên phòng thí nghiệm cổ điển, đối chiếu dữ liệu trực quan.",
          tone: "Mạch lạc, trực quan, dẫn dắt tò mò",
        },
        {
          id: "concept-doc-3",
          title: `Câu Chuyện Chưa Kể Về ${cleanTopic}`,
          logline: `Ba lát cắt nhân chứng nối liền quá khứ và hiện tại, trả lời câu hỏi lớn nhất về ${cleanTopic}.`,
          visualHook: "Khung hình đối xứng chia đôi quá khứ đen trắng và hiện tại rực rỡ.",
          tone: "Nhân văn, chậm rãi, đọng lại suy ngẫm",
        },
      ];

    case "product-showcase":
      return [
        {
          id: "concept-prod-1",
          title: `${cleanTopic} — Tinh Hoa Từng Đường Nét`,
          logline: `Tôn vinh chất liệu, độ hoàn thiện và khoảnh khắc trải nghiệm bùng nổ khi chạm vào ${cleanTopic}.`,
          visualHook: "Macro giọt ánh sáng lướt dọc bề mặt kim loại phay xước trong studio 8K.",
          tone: "Sang trọng, tối giản, chuẩn thương mại cao cấp",
        },
        {
          id: "concept-prod-2",
          title: `Một Ngày Nâng Tầm Cùng ${cleanTopic}`,
          logline: `Từ buổi sáng bận rộn đến buổi tối thư thái, ${cleanTopic} giải quyết trọn vẹn điểm nghẽn thường nhật.`,
          visualHook: "Match-cut liên hoàn theo chuyển động tay người dùng ở tốc độ cao.",
          tone: "Năng động, gần gũi, chuyển đổi CTA rõ ràng",
        },
        {
          id: "concept-prod-3",
          title: `${cleanTopic} — Công Nghệ Phía Sau Sự Đơn Giản`,
          logline: `Bóc tách từng lớp cấu tạo của ${cleanTopic} trước khi ghép lại hoàn chỉnh trong 3 giây chốt hạ.`,
          visualHook: "Cú xoay 360 độ bùng nổ linh kiện giữa không gian đen tuyền ánh rim cyan.",
          tone: "Hiện đại, công nghệ cao, thuyết phục",
        },
      ];

    case "vertical-reel":
      return [
        {
          id: "concept-reel-1",
          title: `3 Giây Hiểu Ngay: ${cleanTopic}`,
          logline: `Hook nghịch lý ngay khung hình đầu tiên, dẫn người xem qua 3 sự thật gây bất ngờ về ${cleanTopic}.`,
          visualHook: "Chuyển động tracking cận mặt kết hợp ánh đèn neon tím-xanh bùng nổ trong 1.5s đầu.",
          tone: "Nhanh, trực diện, giữ chân người xem Shorts/Reels",
        },
        {
          id: "concept-reel-2",
          title: `Nếu ${cleanTopic} Xảy Ra Trong 24 Giờ Tới?`,
          logline: `Kịch bản giả định POV khiến khán giả lập tức tự hỏi mình sẽ phản ứng thế nào trước ${cleanTopic}.`,
          visualHook: "Đồng hồ đếm ngược neon lơ lửng giữa phố đêm 9:16.",
          tone: "Kịch tính, nhịp cắt 3–4 giây/cảnh, viral",
        },
        {
          id: "concept-reel-3",
          title: `Bí Mật Đằng Sau ${cleanTopic}`,
          logline: `Một câu chuyện mini có cú twist ở giây thứ 25 khiến người xem muốn xem lại từ đầu.`,
          visualHook: "Zoom-in liên tiếp qua các lớp cửa kính phản chiếu ánh sáng đô thị.",
          tone: "Cuốn hút, thông minh, phù hợp TikTok",
        },
      ];

    case "cinematic-trailer":
    default:
      return [
        {
          id: "concept-cine-1",
          title: `${cleanTopic} — Tín Hiệu Vượt Thời Gian`,
          logline: `Khi một tín hiệu lạ liên quan tới ${cleanTopic} xuất hiện, nhân vật chính buộc phải lựa chọn giữa an toàn và sự thật.`,
          visualHook: `Khung hình ${preset.defaultAspectRatio} anamorphic mở đầu bằng bóng dáng đơn độc trước màn hình radar lập lòe.`,
          tone: "Điện ảnh Sci-Fi, căng thẳng, ánh sáng tương phản mạnh",
        },
        {
          id: "concept-cine-2",
          title: `${cleanTopic} — Ký Ức Chưa Từng Tồn Tại`,
          logline: `Một cuộc điều tra tưởng chừng bình thường về ${cleanTopic} bất ngờ lật mở ký ức bị xóa sạch của chính người kể chuyện.`,
          visualHook: "Mưa đêm phản chiếu ánh đèn hổ phách trên mặt đường ướt, lia máy chậm qua từng manh mối.",
          tone: "Neo-noir, bí ẩn, âm hưởng điện ảnh 35mm",
        },
        {
          id: "concept-cine-3",
          title: `${cleanTopic} — Đường Chân Trời Mới`,
          logline: `Trước ngưỡng cửa biến đổi không thể đảo ngược xoay quanh ${cleanTopic}, hai thế lực đối lập cùng chạy đua với thời gian.`,
          visualHook: "Cú flycam bay xuyên qua màn sương vào lõi năng lượng rực sáng ở hồi kết.",
          tone: "Hùng tráng, cao trào 3 hồi, giàu chất trailer",
        },
      ];
  }
}

function buildBibleBlueprint(
  project: AgentVideoProject,
): {
  characters: CharacterLock[];
  settings: SettingLock[];
} {
  const topicHint = project.title.trim() || project.logline.trim() || "câu chuyện trung tâm";

  switch (project.pipelineId) {
    case "animated-short":
      return {
        characters: [
          {
            id: "char_lead",
            name: "An Nhiên",
            role: "Nhân vật chính · Nhà thám hiểm trẻ",
            appearance: "Cô gái trẻ Á Đông 19 tuổi, đôi mắt to biểu cảm, mái tóc bob nâu hạt dẻ buộc nửa",
            outfit: "Áo khoác phi công màu vàng nghệ, khăn quàng đỏ thẫm, đeo túi da nhỏ",
            visualDnaPrompt:
              "An Nhien, 19yo East Asian girl with warm expressive eyes, chestnut bob hair, mustard aviator jacket, crimson scarf, satchel bag",
            voiceId: "vi-VN-HoaiMyNeural",
            voiceGender: "female",
            color: "#f59e0b",
            locked: true,
          },
          {
            id: "char_companion",
            name: "Lumo",
            role: "Bạn đồng hành · Đèn lồng cơ khí",
            appearance: "Robot bay mini hình cầu bằng đồng thau cổ, mắt LED xanh ngọc biết biểu cảm",
            outfit: "Vỏ đồng chạm khắc hoa văn mây, cánh quạt nhỏ phát sáng dịu",
            visualDnaPrompt:
              "Lumo, tiny floating vintage brass spherical companion robot with glowing cyan expressive eyes and delicate winglet",
            voiceId: "vi-VN-NamMinhNeural",
            voiceGender: "male",
            color: "#38bdf8",
            locked: true,
          },
          {
            id: "narrator",
            name: "Người Dẫn Chuyện",
            role: "Giọng kể hồi ức",
            appearance: "Giọng kể vô hình dẫn dắt nhịp cảm xúc câu chuyện",
            outfit: "Không xuất hiện trực tiếp trên khung hình",
            visualDnaPrompt: "",
            voiceId: "vi-VN-HoaiMyNeural",
            voiceGender: "female",
            color: "#a855f7",
            locked: true,
          },
        ],
        settings: [
          {
            id: "set_primary",
            name: "Thị Trấn Mây Chiều",
            description: `Những mái nhà gỗ nối nhau bằng cầu treo trên vách đá cao, gắn với ${topicHint}`,
            lighting: "Nắng chiều vàng mật ong xuyên qua tầng mây mỏng",
            palette: "Vàng hổ phách, xanh ngọc lam, nâu gỗ ấm",
            visualDnaPrompt:
              "Floating cliffside wooden town connected by suspension bridges above warm sunlit clouds, golden sunset rays, amber and teal palette",
            locked: true,
          },
          {
            id: "set_climax",
            name: "Tháp Đồng Hồ Gió",
            description: "Tháp cổ bằng đá và đồng thau với bánh răng khổng lồ xoay giữa bầu trời sao",
            lighting: "Ánh trăng bạc hòa cùng luồng sáng xanh ngọc từ lõi tháp",
            palette: "Xanh đêm sâu, bạc, điểm nhấn vàng đồng",
            visualDnaPrompt:
              "Ancient stone and brass wind clocktower with giant turning gears under starry twilight sky, silver moonlight and cyan core glow",
            locked: true,
          },
        ],
      };

    case "documentary-explainer":
      return {
        characters: [
          {
            id: "narrator",
            name: "Người Dẫn Chuyện",
            role: "Host & Bình luận viên chính",
            appearance: "Giọng dẫn truyền cảm, điềm tĩnh, phân tích mạch lạc",
            outfit: "Phong thái chuyên gia phim tài liệu",
            visualDnaPrompt: "",
            voiceId: "vi-VN-NamMinhNeural",
            voiceGender: "male",
            color: "#38bdf8",
            locked: true,
          },
          {
            id: "char_scholar",
            name: "TS. Hoàng Bách",
            role: "Nhà nghiên cứu & Sử gia",
            appearance: "Người đàn ông trung niên đeo kính gọng tròn thanh mảnh, ánh mắt tập trung",
            outfit: "Áo vest vải tweed nâu xám, sơ mi cổ đứng tối giản",
            visualDnaPrompt:
              "Dr. Hoang Bach, thoughtful middle-aged Asian historian with thin round glasses, tweed blazer over minimalist shirt, warm rim light",
            voiceId: "vi-VN-NamMinhNeural",
            voiceGender: "male",
            color: "#f59e0b",
            locked: true,
          },
        ],
        settings: [
          {
            id: "set_primary",
            name: "Phòng Lưu Trữ Tư Liệu",
            description: `Thư viện bản đồ cổ, bàn kính soi tư liệu và ánh sáng hắt từ cửa sổ cao về ${topicHint}`,
            lighting: "Ánh nắng giờ vàng xuyên bụi nhẹ qua cửa sổ vòm",
            palette: "Nâu gụ, vàng đồng cổ điển, xanh slate",
            visualDnaPrompt:
              "Grand historical archive room with illuminated antique maps, glass display tables, tall arched windows, golden-hour dust motes",
            locked: true,
          },
          {
            id: "set_climax",
            name: "Không Gian Mô Hình 3D",
            description: "Sa bàn thực tế tăng cường hiển thị dòng thời gian và tuyến kết nối toàn cầu",
            lighting: "Tương phản cao giữa nền tối sâu và đường nét ánh sáng vàng-cyan",
            palette: "Than chì, vàng kim, xanh cyan",
            visualDnaPrompt:
              "Dark museum projection hall featuring glowing holographic timeline map and luminous golden connection arcs",
            locked: true,
          },
        ],
      };

    case "product-showcase":
      return {
        characters: [
          {
            id: "narrator",
            name: "Giọng Thương Hiệu",
            role: "Voiceover Quảng cáo Cao cấp",
            appearance: "Âm sắc ấm, rõ nét, nhấn nhá từng điểm chạm sản phẩm",
            outfit: "Giọng đọc TVC thương mại",
            visualDnaPrompt: "",
            voiceId: "vi-VN-HoaiMyNeural",
            voiceGender: "female",
            color: "#38bdf8",
            locked: true,
          },
          {
            id: "char_creator",
            name: "Nhà Sáng Tạo",
            role: "Người mẫu trải nghiệm sản phẩm",
            appearance: "Bàn tay và góc nghiêng tinh tế của nhà thiết kế trẻ hiện đại",
            outfit: "Áo len cổ lọ đen tối giản, đồng hồ mặt nhám",
            visualDnaPrompt:
              "Minimalist modern designer silhouette in sleek black turtleneck interacting gracefully with hero product, crisp studio lighting",
            voiceId: "vi-VN-NamMinhNeural",
            voiceGender: "male",
            color: "#a855f7",
            locked: true,
          },
        ],
        settings: [
          {
            id: "set_primary",
            name: "Bệ Đá Obsidian Studio",
            description: `Bệ đá bazan đen mờ với sương nhẹ và tia sáng 3 điểm tôn vinh ${topicHint}`,
            lighting: "Studio 3-point softbox với viền sáng sắc cạnh",
            palette: "Đen obsidian, bạc titan, vàng champagne",
            visualDnaPrompt:
              "Matte black obsidian pedestal in luxury 8K commercial photo studio, subtle mist, crisp specular rim lighting",
            locked: true,
          },
          {
            id: "set_climax",
            name: "Không Gian Kiến Trúc Tối Giản",
            description: "Phòng trưng bày bê tông nghệ thuật với nắng sớm hắt hình học",
            lighting: "Nắng tự nhiên sạch, bóng đổ sắc nét hiện đại",
            palette: "Xám bê tông, trắng ngà, ánh kim",
            visualDnaPrompt:
              "Minimalist architectural concrete gallery bathed in clean morning geometric sunlight, high-end lifestyle showcase",
            locked: true,
          },
        ],
      };

    case "vertical-reel":
      return {
        characters: [
          {
            id: "char_host",
            name: "Kai Neon",
            role: "Creator dẫn dắt POV",
            appearance: "Chàng trai trẻ phong cách streetwear tương lai, tóc vuốt gọn, đeo tai nghe kính trong",
            outfit: "Áo khoác techwear đen viền phản quang cyan",
            visualDnaPrompt:
              "Kai, stylish young techwear creator in black reflective jacket with subtle cyan LED trim, confident expressive pose",
            voiceId: "vi-VN-NamMinhNeural",
            voiceGender: "male",
            color: "#38bdf8",
            locked: true,
          },
          {
            id: "narrator",
            name: "AI Hook Voice",
            role: "Voiceover tốc độ cao",
            appearance: "Giọng đọc dứt khoát, giữ nhịp chuyển cảnh nhanh",
            outfit: "Không xuất hiện trực tiếp",
            visualDnaPrompt: "",
            voiceId: "vi-VN-HoaiMyNeural",
            voiceGender: "female",
            color: "#f43f5e",
            locked: true,
          },
        ],
        settings: [
          {
            id: "set_primary",
            name: "Đại Lộ Neon Đêm Mưa",
            description: `Con phố dọc đậm chất tương lai phản chiếu biển hiệu neon xoay quanh ${topicHint}`,
            lighting: "Đèn neon tím-xanh tương phản cao trên nền nhựa đường ướt",
            palette: "Xanh cyan, tím magenta, đen sâu",
            visualDnaPrompt:
              "Vertical rain-slicked cyberpunk avenue at night with vibrant cyan and magenta neon reflections, cinematic bokeh",
            locked: true,
          },
          {
            id: "set_climax",
            name: "Phòng Điều Khiển Hologram",
            description: "Không gian nổi lơ lửng đầy màn hình dữ liệu phát sáng quanh nhân vật",
            lighting: "Ánh sáng xanh điện từ các bảng điều khiển 3D",
            palette: "Xanh điện, cam hổ phách, than chì",
            visualDnaPrompt:
              "Futuristic floating hologram control room surrounding center frame, electric blue and amber UI glow",
            locked: true,
          },
        ],
      };

    case "cinematic-trailer":
    default:
      return {
        characters: [
          {
            id: "char_lead",
            name: "Minh Khôi",
            role: "Kỹ sư Tín hiệu · Nhân vật chính",
            appearance: "Người đàn ông 32 tuổi vẻ mặt điềm tĩnh, ánh mắt cương nghị, vết sẹo mảnh gần thái dương",
            outfit: "Áo khoác phi hành gia cũ màu xám than có phù hiệu vai đã sờn",
            visualDnaPrompt:
              "Minh Khoi, 32yo resolute Asian signal engineer, short dark hair, subtle scar near temple, weathered charcoal flight jacket with worn shoulder patch",
            voiceId: "vi-VN-NamMinhNeural",
            voiceGender: "male",
            color: "#38bdf8",
            locked: true,
          },
          {
            id: "char_ai",
            name: "ARIA-9",
            role: "Thực thể AI Toàn ảnh",
            appearance: "Hình ảnh toàn ảnh bán trong suốt mang nét mặt nữ thanh thoát, đường mạch ánh sáng hổ phách",
            outfit: "Áo choàng ánh sáng dệt từ hạt dữ liệu lam-vàng",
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
            role: "Voiceover Điện ảnh",
            appearance: "Giọng trầm sâu lắng mở và khép trailer",
            outfit: "Giọng tường thuật ngoài hình",
            visualDnaPrompt: "",
            voiceId: "vi-VN-NamMinhNeural",
            voiceGender: "male",
            color: "#f59e0b",
            locked: true,
          },
        ],
        settings: [
          {
            id: "set_primary",
            name: "Trạm Quan Trắc Quỹ Đạo",
            description: `Khoang điều khiển cũ kĩ đầy màn hình CRT và cửa sổ nhìn xuống tầng mây xoay quanh ${topicHint}`,
            lighting: "Ánh sáng xanh lạnh từ radar đối lập tia nắng hổ phách lọt qua cửa kính",
            palette: "Xanh thép lạnh, hổ phách, đen vũ trụ",
            visualDnaPrompt:
              "Weathered orbital signal station interior with glowing radar screens, floating dust, cold cyan console light and amber rim light through viewport",
            locked: true,
          },
          {
            id: "set_climax",
            name: "Đô Thị Mưa Đêm 2099",
            description: "Thành phố tầng cao chìm trong mưa bụi và ánh đèn chiếu dọc khổng lồ",
            lighting: "Sương mù dày, tia đèn pha quét ngang màn mưa",
            palette: "Xanh ngọc tối, cam neon, xám tro",
            visualDnaPrompt:
              "Monolithic vertical metropolis in 2099 heavy rain at night, volumetric searchlights piercing mist, deep teal and neon amber contrast",
            locked: true,
          },
        ],
      };
  }
}

/**
 * Builds 2-3 cohesive locked Characters, 2 locked Settings, updates StyleLock
 * from the active pipeline preset, and appends a Production Designer summary message.
 */
export function autoGenerateProjectBible(
  project: AgentVideoProject,
): AgentVideoProject {
  const preset = getPipelinePreset(project.pipelineId);
  const blueprint = buildBibleBlueprint(project);

  const nextStyleLock = {
    ...project.styleLock,
    styleName: preset.defaultStyleName,
    cinemaPreset: preset.defaultCinemaPreset,
    dzineModel: preset.defaultDzineModel,
    aspectRatio: preset.defaultAspectRatio,
    cameraStyle: preset.defaultCameraStyle,
    negativePrompt:
      project.styleLock.negativePrompt.trim() ||
      "blurry, deformed hands, watermark, low resolution, extra limbs, inconsistent face, text artifacts",
    locked: true,
  };

  const summary = `Đã khóa Project Lock Bible theo pipeline **${preset.title}**: ${blueprint.characters.length} nhân vật (${blueprint.characters.map((c) => c.name).join(", ")}), ${blueprint.settings.length} bối cảnh (${blueprint.settings.map((s) => s.name).join(", ")}) và Style Lock **${nextStyleLock.styleName}** (${nextStyleLock.aspectRatio}).`;

  const msg = makeMessage(
    "agent",
    "locks",
    summary,
    "Production Designer AI",
    [
      {
        id: nextId("prop"),
        title: "Viết kịch bản & phân cảnh ngay",
        subtitle: "Chuyển sang Bước 3 và tự động dựng 5–6 trường đoạn bám sát các Lock",
        actionType: "generate-script",
      },
      {
        id: nextId("prop"),
        title: "Tạo ảnh preview cho Lock Bible",
        subtitle: "Sinh khung hình mẫu kiểm tra tạo hình nhân vật & bối cảnh",
        actionType: "generate-demo-frames",
      },
    ],
  );

  return {
    ...project,
    styleLock: nextStyleLock,
    characters: blueprint.characters,
    settings: blueprint.settings,
    updatedAt: nowIso(),
    coworkLog: [...project.coworkLog, msg],
  };
}

function distributeDurations(totalSec: number, count: number): number[] {
  const safeTotal = Math.max(count * 3, Math.round(totalSec));
  const base = Math.floor(safeTotal / count);
  let remainder = safeTotal - base * count;
  const out: number[] = [];
  for (let i = 0; i < count; i++) {
    const extra = remainder > 0 ? 1 : 0;
    if (remainder > 0) remainder -= 1;
    out.push(base + extra);
  }
  return out;
}

/**
 * Generates 5–6 structured scenes with cumulative pacing near `targetDurationSec`,
 * referencing existing characterIds & settingIds.
 */
export function autoGenerateScriptAndScenes(
  project: AgentVideoProject,
): AgentVideoProject {
  const chars = project.characters;
  const settings = project.settings;
  const visualChars = chars.filter((c) => c.id !== "narrator" && c.visualDnaPrompt.trim().length > 0);
  const leadChar = visualChars[0] ?? chars[0];
  const secondChar = visualChars[1] ?? leadChar;
  const narratorChar = chars.find((c) => c.id === "narrator") ?? chars[0];

  const primarySettingId = settings[0]?.id;
  const climaxSettingId = settings[1]?.id ?? primarySettingId;

  const speakerA = leadChar?.id ?? "narrator";
  const speakerB = secondChar?.id ?? speakerA;
  const speakerNarrator = narratorChar?.id ?? "narrator";

  const subject = project.title.trim() || "Tín Hiệu Mới";
  const hook = project.logline.trim() || `Hành trình khám phá bí ẩn phía sau ${subject}`;

  const rawTemplates: Array<{
    actTitle: string;
    title: string;
    speakerId: string;
    dialogue: string;
    visualAction: string;
    cameraMove: CameraMoveId;
    transition: TransitionId;
    characterIds: string[];
    settingId?: string;
  }> = [
    {
      actTitle: "Hồi 1: Mở Màn",
      title: "Tín Hiệu Đầu Tiên",
      speakerId: speakerNarrator,
      dialogue: `${hook}. Mọi thứ bắt đầu từ một khoảnh khắc tưởng chừng tĩnh lặng.`,
      visualAction: `Wide establishing shot introducing ${settings[0]?.name ?? "the world"} with atmospheric haze and dramatic rim light`,
      cameraMove: "aerial",
      transition: "fade-black",
      characterIds: leadChar && leadChar.id !== "narrator" ? [leadChar.id] : [],
      settingId: primarySettingId,
    },
    {
      actTitle: "Hồi 1: Thiết Lập",
      title: "Nhân Vật Xuất Hiện",
      speakerId: speakerA,
      dialogue: "Tần số này không phải ngẫu nhiên. Nó đang lặp lại chính xác từng nhịp một.",
      visualAction: `${leadChar?.name ?? "The protagonist"} leans forward examining glowing telemetry, intense determination in eyes`,
      cameraMove: "dolly-in",
      transition: "cut",
      characterIds: leadChar && leadChar.id !== "narrator" ? [leadChar.id] : [],
      settingId: primarySettingId,
    },
    {
      actTitle: "Hồi 2: Bước Ngoặt",
      title: "Cuộc Đối Thoại Bất Ngờ",
      speakerId: speakerB,
      dialogue: "Nếu tiếp tục mở khóa dữ liệu này, chúng ta sẽ không thể quay lại trạng thái cũ.",
      visualAction: `Two-shot tension between ${leadChar?.name ?? "protagonist"} and ${secondChar?.name ?? "companion"}, shifting holographic light across faces`,
      cameraMove: "pan-right",
      transition: "dissolve",
      characterIds: Array.from(
        new Set(
          [leadChar?.id, secondChar?.id].filter(
            (id): id is string => Boolean(id && id !== "narrator"),
          ),
        ),
      ),
      settingId: primarySettingId,
    },
    {
      actTitle: "Hồi 2: Dấn Bước",
      title: "Vượt Qua Ranh Giới",
      speakerId: speakerA,
      dialogue: "Không còn đường lùi nữa. Đã đến lúc đối mặt với sự thật ngoài kia.",
      visualAction: `Dynamic tracking shot as ${leadChar?.name ?? "protagonist"} steps into ${settings[1]?.name ?? "the new zone"}, wind and light swirling`,
      cameraMove: "tracking",
      transition: "cut",
      characterIds: leadChar && leadChar.id !== "narrator" ? [leadChar.id] : [],
      settingId: climaxSettingId,
    },
    {
      actTitle: "Hồi 3: Cao Trào",
      title: "Khoảnh Khắc Bùng Nổ",
      speakerId: speakerB,
      dialogue: "Nhìn kìa — toàn bộ hệ thống đang đồng bộ theo nhịp đập của ${subject}!",
      visualAction: `Dramatic climax wide-angle shot with surging energy beam illuminating ${settings[1]?.name ?? "the skyline"}, high contrast`,
      cameraMove: "dolly-out",
      transition: "dissolve",
      characterIds: Array.from(
        new Set(
          [leadChar?.id, secondChar?.id].filter(
            (id): id is string => Boolean(id && id !== "narrator"),
          ),
        ),
      ),
      settingId: climaxSettingId,
    },
    {
      actTitle: "Hồi 4: Kết Mở",
      title: "Dư Âm Chân Trời",
      speakerId: speakerNarrator,
      dialogue: "Và câu trả lời cuối cùng không nằm ở quá khứ, mà ở bước đi tiếp theo của chúng ta.",
      visualAction: `Calm poetic closing frame pulling back into horizon glow, title card breathing room`,
      cameraMove: "static",
      transition: "fade-black",
      characterIds: leadChar && leadChar.id !== "narrator" ? [leadChar.id] : [],
      settingId: climaxSettingId,
    },
  ];

  // Replace template interpolation artifact cleanly
  const normalizedTemplates = rawTemplates.map((tpl) => ({
    ...tpl,
    dialogue: tpl.dialogue.replace("${subject}", subject),
  }));

  const count = project.targetDurationSec <= 35 ? 5 : 6;
  const chosen = normalizedTemplates.slice(0, count);
  const durations = distributeDurations(project.targetDurationSec || 60, chosen.length);

  const scenes: SceneShot[] = chosen.map((tpl, i) => ({
    id: `scene_${i + 1}`,
    index: i + 1,
    actTitle: tpl.actTitle,
    title: tpl.title,
    durationSec: durations[i],
    speakerId: tpl.speakerId,
    dialogue: tpl.dialogue,
    visualAction: tpl.visualAction,
    cameraMove: tpl.cameraMove,
    transition: tpl.transition,
    characterIds: tpl.characterIds,
    ...(tpl.settingId ? { settingId: tpl.settingId } : {}),
    approved: false,
  }));

  const totalDur = scenes.reduce((acc, s) => acc + s.durationSec, 0);
  const msg = makeMessage(
    "agent",
    "script",
    `Đã dựng **${scenes.length} trường đoạn** theo cấu trúc OpenMontage (tổng thời lượng **${totalDur}s** / mục tiêu ${project.targetDurationSec}s), gắn đầy đủ Lock nhân vật & bối cảnh.`,
    "Screenwriter AI",
    [
      {
        id: nextId("prop"),
        title: "Tạo Storyboard Demo cho cả 6 cảnh",
        subtitle: "Sinh ngay khung hình minh họa không tốn credit để duyệt nhịp phim",
        actionType: "generate-demo-frames",
      },
    ],
  );

  return {
    ...project,
    scenes,
    updatedAt: nowIso(),
    coworkLog: [...project.coworkLog, msg],
  };
}

/**
 * Generates high-contrast SVG storyboard AssetTakes for characters, settings,
 * and scenes missing a selected asset. Preserves existing selected assets.
 */
export function autoGenerateDemoStoryboardAssets(
  project: AgentVideoProject,
): AgentVideoProject {
  const createdAt = nowIso();
  const nextAssets: AssetTake[] = [...project.assets];
  const ratio = project.styleLock.aspectRatio || "16:9";

  // 1. Character reference previews
  const nextCharacters = project.characters.map((char) => {
    const existingCharAsset = nextAssets.find(
      (a) => a.kind === "character" && a.targetLockId === char.id && a.selected,
    );
    if (existingCharAsset || char.id === "narrator") {
      return char;
    }
    const prompt = char.visualDnaPrompt || `${char.name}, ${char.appearance}, ${char.outfit}`;
    const imageUrl = createDemoStoryboardSvgDataUrl({
      title: char.name,
      subtitle: char.role,
      actLabel: "CHARACTER LOCK",
      accentHex: char.color || "#38bdf8",
      ratio: "1:1",
      badges: [char.locked ? "🔒 Đã khóa" : "Nhân vật", char.voiceGender === "female" ? "Giọng Nữ" : "Giọng Nam"],
    });
    const take: AssetTake = {
      id: nextId("asset_char"),
      targetLockId: char.id,
      kind: "character",
      label: `NV · ${char.name}`,
      prompt,
      imageUrl,
      provider: "demo-storyboard",
      createdAt,
      selected: true,
    };
    nextAssets.push(take);
    return char.referenceImageUrl ? char : { ...char, referenceImageUrl: imageUrl };
  });

  // 2. Setting reference previews
  const nextSettings = project.settings.map((setting, idx) => {
    const existingSettingAsset = nextAssets.find(
      (a) => a.kind === "setting" && a.targetLockId === setting.id && a.selected,
    );
    if (existingSettingAsset) {
      return setting;
    }
    const prompt = setting.visualDnaPrompt || `${setting.name}, ${setting.description}`;
    const accent = idx % 2 === 0 ? "#f59e0b" : "#a855f7";
    const imageUrl = createDemoStoryboardSvgDataUrl({
      title: setting.name,
      subtitle: setting.lighting || setting.description,
      actLabel: "SETTING LOCK",
      accentHex: accent,
      ratio,
      badges: [setting.locked ? "🔒 Đã khóa" : "Bối cảnh", setting.palette || ratio],
    });
    const take: AssetTake = {
      id: nextId("asset_set"),
      targetLockId: setting.id,
      kind: "setting",
      label: `BC · ${setting.name}`,
      prompt,
      imageUrl,
      provider: "demo-storyboard",
      createdAt,
      selected: true,
    };
    nextAssets.push(take);
    return setting.referenceImageUrl ? setting : { ...setting, referenceImageUrl: imageUrl };
  });

  // 3. Scene shot previews
  const nextScenes = project.scenes.map((scene) => {
    const hasSelected =
      scene.selectedAssetId &&
      nextAssets.some((a) => a.id === scene.selectedAssetId);
    if (hasSelected) return scene;

    const compiled = compileScenePrompt(
      { ...project, characters: nextCharacters, settings: nextSettings },
      scene,
    );
    const primaryChar = nextCharacters.find((c) => c.id === scene.speakerId) ?? nextCharacters[0];
    const accent = primaryChar?.color || "#38bdf8";
    const badges = compiled.appliedLocks.map((b) => `🔒 ${b.label}`);
    if (badges.length === 0) badges.push(compiled.aspectRatio);

    const imageUrl = createDemoStoryboardSvgDataUrl({
      title: scene.title,
      subtitle: scene.dialogue || scene.visualAction,
      actLabel: scene.actTitle,
      accentHex: accent,
      ratio: compiled.aspectRatio,
      badges,
      cameraMove: scene.cameraMove,
      sceneIndex: scene.index,
    });

    const take: AssetTake = {
      id: nextId("asset_shot"),
      sceneId: scene.id,
      kind: "shot",
      label: `Cảnh ${scene.index}: ${scene.title}`,
      prompt: compiled.finalPrompt,
      imageUrl,
      provider: "demo-storyboard",
      dzineModel: compiled.modelName,
      createdAt,
      selected: true,
    };
    nextAssets.push(take);

    return {
      ...scene,
      selectedAssetId: take.id,
    };
  });

  const addedCount = nextAssets.length - project.assets.length;
  const msg = makeMessage(
    "agent",
    "assets",
    addedCount > 0
      ? `Đã tạo **${addedCount} khung hình Storyboard Demo** (0 credit) gắn đúng tỷ lệ ${ratio} và các huy hiệu Lock. Bạn có thể thay từng cảnh bằng ảnh **Dzine Live** bất cứ lúc nào.`
      : "Tất cả nhân vật, bối cảnh và trường đoạn đã có khung hình được chọn sẵn.",
    "Cinematographer AI",
    [
      {
        id: nextId("prop"),
        title: "Duyệt toàn bộ Storyboard",
        subtitle: "Chấp thuận tất cả các cảnh để chuẩn bị đưa sang Sublix Timeline",
        actionType: "approve-storyboard",
      },
    ],
  );

  return {
    ...project,
    characters: nextCharacters,
    settings: nextSettings,
    scenes: nextScenes,
    assets: nextAssets,
    updatedAt: createdAt,
    coworkLog: [...project.coworkLog, msg],
  };
}

/**
 * Creates a clean empty AgentVideoProject configured from the chosen pipeline preset.
 */
export function createEmptyProject(opts: {
  id: string;
  title: string;
  logline?: string;
  pipelineId?: PipelinePresetId;
  targetDurationSec?: number;
}): AgentVideoProject {
  const pipelineId: PipelinePresetId = opts.pipelineId ?? "cinematic-trailer";
  const preset = getPipelinePreset(pipelineId);
  const createdAt = nowIso();

  return {
    id: opts.id,
    title: opts.title.trim() || "Dự Án Phim AI Mới",
    logline: opts.logline?.trim() || "",
    pipelineId,
    targetDurationSec: opts.targetDurationSec ?? 60,
    currentStage: "brief",
    createdAt,
    updatedAt: createdAt,
    styleLock: {
      styleName: preset.defaultStyleName,
      cinemaPreset: preset.defaultCinemaPreset,
      dzineModel: preset.defaultDzineModel,
      aspectRatio: preset.defaultAspectRatio,
      resolution: "1K",
      cameraStyle: preset.defaultCameraStyle,
      negativePrompt:
        "blurry, deformed hands, watermark, low resolution, extra limbs, inconsistent face, text artifacts",
      locked: true,
    },
    characters: [],
    settings: [],
    scenes: [],
    assets: [],
    coworkLog: [
      makeMessage(
        "agent",
        "brief",
        `Chào bạn! Tôi là **Showrunner AI (${preset.openMontageSkill})**. Hãy nhập chủ đề hoặc bấm để tôi thiết kế Lock Bible & Kịch bản nháp ngay.`,
        "Showrunner AI",
        [
          {
            id: nextId("prop"),
            title: "Tự thiết kế Lock Bible",
            subtitle: "Khởi tạo nhân vật, bối cảnh và phong cách đồng nhất",
            actionType: "generate-bible",
          },
          {
            id: nextId("prop"),
            title: "Dựng kịch bản tự động",
            subtitle: "Sinh 5–6 trường đoạn đúng nhịp thời lượng mục tiêu",
            actionType: "generate-script",
          },
        ],
      ),
    ],
  };
}

function detectAspectRatio(text: string): AspectRatioId | null {
  if (text.includes("9:16") || text.includes("dọc") || text.includes("tiktok") || text.includes("shorts") || text.includes("reel")) {
    return "9:16";
  }
  if (text.includes("21:9") || text.includes("siêu rộng") || text.includes("ultrawide")) {
    return "21:9";
  }
  if (text.includes("1:1") || text.includes("vuông")) {
    return "1:1";
  }
  if (text.includes("16:9") || text.includes("ngang") || text.includes("widescreen")) {
    return "16:9";
  }
  return null;
}

function detectStylePatch(
  text: string,
): { styleName: string; cinemaPreset: string; cameraStyle: string; dzineModel?: string } | null {
  if (text.includes("anime") || text.includes("hoạt hình") || text.includes("shinkai")) {
    return {
      styleName: "Anime Điện Ảnh Makoto Shinkai",
      cinemaPreset: "anime-masterpiece",
      cameraStyle: "Vibrant anime film cinematography, luminous skies, soft atmospheric bloom",
      dzineModel: "Nano Banana 2.1",
    };
  }
  if (text.includes("cyberpunk") || text.includes("neon")) {
    return {
      styleName: "Cyberpunk Neon Đêm Mưa",
      cinemaPreset: "cyberpunk-neon",
      cameraStyle: "Neon violet and cyan reflections on wet asphalt, anamorphic lens flare",
      dzineModel: "Wan 2.7 Image Pro",
    };
  }
  if (text.includes("35mm") || text.includes("điện ảnh") || text.includes("cinema")) {
    return {
      styleName: "Điện ảnh 35mm Anamorphic",
      cinemaPreset: "cinematic-35mm",
      cameraStyle: "Anamorphic 35mm film grain, shallow depth of field, dramatic rim light",
    };
  }
  if (text.includes("giờ vàng") || text.includes("golden")) {
    return {
      styleName: "Ánh Sáng Giờ Vàng Cổ Điển",
      cinemaPreset: "golden-hour",
      cameraStyle: "Warm golden-hour volumetric sunbeams, natural organic film tones",
    };
  }
  if (text.includes("studio") || text.includes("8k")) {
    return {
      styleName: "Studio Thương Mại 8K",
      cinemaPreset: "studio-8k",
      cameraStyle: "Crisp 3-point commercial studio lighting, ultra-sharp surface textures",
      dzineModel: "FLUX.3",
    };
  }
  if (text.includes("macro")) {
    return {
      styleName: "Cận Cảnh Macro Điện Ảnh",
      cinemaPreset: "macro-closeup",
      cameraStyle: "Extreme macro lens, shallow creamy bokeh, micro detail",
    };
  }
  if (text.includes("drone") || text.includes("flycam")) {
    return {
      styleName: "Flycam Toàn Cảnh Trên Cao",
      cinemaPreset: "drone-aerial",
      cameraStyle: "Sweeping aerial drone cinematography, vast atmospheric scale",
    };
  }
  return null;
}

/**
 * Appends a new scene locked to an explicit CharacterLock and/or SettingLock
 * (used by Vault "Tạo cảnh mới với mục này" and `@mention` cowork commands).
 */
export function appendSceneWithReference(
  project: AgentVideoProject,
  opts: {
    character?: CharacterLock;
    setting?: SettingLock;
    note?: string;
  },
): AgentVideoProject {
  const ts = nowIso();
  const nextChars = [...project.characters];
  const nextSettings = [...project.settings];

  let targetChar = opts.character;
  if (targetChar && !nextChars.some((c) => c.id === targetChar!.id)) {
    const byName = nextChars.find(
      (c) => c.name.trim().toLowerCase() === targetChar!.name.trim().toLowerCase(),
    );
    if (byName) {
      targetChar = byName;
    } else {
      nextChars.push({ ...targetChar, locked: true });
    }
  }

  let targetSetting = opts.setting;
  if (targetSetting && !nextSettings.some((s) => s.id === targetSetting!.id)) {
    const byName = nextSettings.find(
      (s) => s.name.trim().toLowerCase() === targetSetting!.name.trim().toLowerCase(),
    );
    if (byName) {
      targetSetting = byName;
    } else {
      nextSettings.push({ ...targetSetting, locked: true });
    }
  }

  const effectiveSetting = targetSetting ?? nextSettings[0];
  const nextIdx = project.scenes.length + 1;
  const charName = targetChar?.name;
  const setName = effectiveSetting?.name;

  const sceneTitle = charName && setName
    ? `${charName} tại ${setName}`
    : charName
    ? `Trường đoạn cùng ${charName}`
    : setName
    ? `Bối cảnh ${setName}`
    : `Trường đoạn mới #${nextIdx}`;

  const cleanNote = opts.note?.trim();
  const dialogue = cleanNote
    ? cleanNote
    : charName
    ? `${charName}: "Chúng ta đã khóa được manh mối quan trọng ngay tại đây."`
    : `Khung hình mở rộng dẫn dắt nhịp chuyển tiếp tại ${setName || "bối cảnh mới"}.`;

  const visualAction = [
    charName ? `Cinematic focus on ${charName}` : "Atmospheric establishing composition",
    setName ? `inside ${setName}` : "",
    cleanNote ? `depicting: ${cleanNote}` : "dramatic depth of field and consistent rim light",
  ]
    .filter(Boolean)
    .join(", ");

  const newSceneId = nextId("scene_ref");
  const draftScene: SceneShot = {
    id: newSceneId,
    index: nextIdx,
    actTitle: "Hồi mở rộng · Cộng tác AI",
    title: sceneTitle,
    durationSec: 6,
    speakerId: targetChar?.id ?? "narrator",
    dialogue,
    visualAction,
    cameraMove: targetChar ? "dolly-in" : "aerial",
    transition: "dissolve",
    characterIds: targetChar && targetChar.id !== "narrator" ? [targetChar.id] : [],
    ...(effectiveSetting ? { settingId: effectiveSetting.id } : {}),
    approved: false,
  };

  const compiled = compileScenePrompt(
    { ...project, characters: nextChars, settings: nextSettings },
    draftScene,
  );
  const refImg =
    targetSetting?.referenceImageUrl ||
    targetChar?.referenceImageUrl ||
    effectiveSetting?.referenceImageUrl ||
    "/agent-studio/scene-1-signal.jpg";

  const assetId = nextId("asset_ref");
  const newAsset: AssetTake = {
    id: assetId,
    sceneId: newSceneId,
    kind: "shot",
    label: `Cảnh ${nextIdx}: ${sceneTitle}`,
    prompt: compiled.finalPrompt,
    imageUrl: refImg,
    provider: "demo-storyboard",
    dzineModel: project.styleLock.dzineModel,
    createdAt: ts,
    selected: true,
  };

  const msg = makeMessage(
    "agent",
    project.currentStage,
    `🎬 Đã tạo trường đoạn **#${nextIdx}: ${sceneTitle}** gắn sẵn Lock (${[
      charName ? `👤 ${charName}` : "",
      setName ? `🌆 ${setName}` : "",
    ]
      .filter(Boolean)
      .join(" · ") || "Phong cách dự án"}) và ảnh xem trước!`,
    "Screenwriter AI",
  );

  return {
    ...project,
    characters: nextChars,
    settings: nextSettings,
    scenes: [...project.scenes, { ...draftScene, selectedAssetId: assetId }],
    assets: [newAsset, ...project.assets],
    targetDurationSec: project.targetDurationSec + draftScene.durationSec,
    updatedAt: ts,
    coworkLog: [...project.coworkLog, msg],
  };
}

/**
 * Interprets natural Vietnamese co-work instructions (including `@Name` references from Project/Vault)
 * and returns an updated immutable project + the agent's CoworkMessage reply.
 */
export function applyCoworkInstruction(
  project: AgentVideoProject,
  instruction: string,
  vaultItems: VaultItem[] = [],
): { project: AgentVideoProject; reply: CoworkMessage } {
  const trimmed = instruction.trim();
  const userMsg = makeMessage("user", project.currentStage, trimmed || "(Yêu cầu trống)");
  const withUser: AgentVideoProject = {
    ...project,
    coworkLog: [...project.coworkLog, userMsg],
  };
  const q = normalizeText(trimmed);

  // 0. Check `@Mention` or explicit reference to Character/Setting in Project or Vault
  if (trimmed.includes("@")) {
    const matchedChar = withUser.characters.find((c) =>
      q.includes(`@${c.name.toLowerCase()}`),
    );
    const matchedSetting = withUser.settings.find((s) =>
      q.includes(`@${s.name.toLowerCase()}`),
    );
    const matchedVaultCharItem = !matchedChar
      ? vaultItems.find(
          (v) => v.kind === "character" && q.includes(`@${v.name.toLowerCase()}`),
        )
      : undefined;
    const matchedVaultSettingItem = !matchedSetting
      ? vaultItems.find(
          (v) => v.kind === "setting" && q.includes(`@${v.name.toLowerCase()}`),
        )
      : undefined;

    const resolvedChar =
      matchedChar ??
      (matchedVaultCharItem ? vaultItemToCharacterLock(matchedVaultCharItem) : undefined);
    const resolvedSetting =
      matchedSetting ??
      (matchedVaultSettingItem ? vaultItemToSettingLock(matchedVaultSettingItem) : undefined);

    if (resolvedChar || resolvedSetting) {
      const cleanedNote = trimmed.replace(/@[^\s,.;:!?]+(?:\s+[^\s,.;:!?]+)?/g, "").trim();
      const updated = appendSceneWithReference(withUser, {
        character: resolvedChar,
        setting: resolvedSetting,
        note: cleanedNote.length > 8 ? trimmed : undefined,
      });
      const reply = updated.coworkLog[updated.coworkLog.length - 1];
      return { project: updated, reply };
    }
  }

  // 1. Lock all characters, settings & style
  if (
    q.includes("khóa toàn bộ") ||
    q.includes("khoá toàn bộ") ||
    q.includes("lock all") ||
    (q.includes("khóa") && q.includes("nhân vật") && q.includes("bối cảnh"))
  ) {
    const updated: AgentVideoProject = {
      ...withUser,
      styleLock: { ...withUser.styleLock, locked: true },
      characters: withUser.characters.map((c) => ({ ...c, locked: true })),
      settings: withUser.settings.map((s) => ({ ...s, locked: true })),
      updatedAt: nowIso(),
    };
    const reply = makeMessage(
      "agent",
      updated.currentStage,
      `Đã khóa toàn bộ **${updated.characters.length} nhân vật**, **${updated.settings.length} bối cảnh** và **Style Lock**. Mọi câu lệnh Dzine từ giờ sẽ tự động giữ đồng nhất tạo hình.`,
      "Production Designer AI",
    );
    return {
      project: { ...updated, coworkLog: [...updated.coworkLog, reply] },
      reply,
    };
  }

  // 2. Generate Demo Storyboard frames
  if (
    q.includes("storyboard") ||
    q.includes("preview") ||
    q.includes("khung hình") ||
    q.includes("demo")
  ) {
    const base =
      withUser.scenes.length === 0
        ? autoGenerateScriptAndScenes(
            withUser.characters.length === 0 ? autoGenerateProjectBible(withUser) : withUser,
          )
        : withUser;
    const generated = autoGenerateDemoStoryboardAssets(base);
    const reply = generated.coworkLog[generated.coworkLog.length - 1];
    return { project: generated, reply };
  }

  // 3. Generate Bible
  if (
    q.includes("bible") ||
    q.includes("thiết kế nhân vật") ||
    q.includes("tạo nhân vật") ||
    q.includes("tạo bối cảnh")
  ) {
    const generated = autoGenerateProjectBible(withUser);
    const reply = generated.coworkLog[generated.coworkLog.length - 1];
    return { project: generated, reply };
  }

  // 4. Generate Script & Scenes
  if (
    q.includes("viết kịch bản") ||
    q.includes("tạo kịch bản") ||
    q.includes("phân cảnh") ||
    q.includes("script")
  ) {
    const withBible =
      withUser.characters.length === 0 || withUser.settings.length === 0
        ? autoGenerateProjectBible(withUser)
        : withUser;
    const generated = autoGenerateScriptAndScenes(withBible);
    const reply = generated.coworkLog[generated.coworkLog.length - 1];
    return { project: generated, reply };
  }

  // 5. Add 1 climax / extra scene
  if (q.includes("thêm") && (q.includes("cảnh") || q.includes("cao trào") || q.includes("shot"))) {
    const nextIdx = withUser.scenes.length + 1;
    const lead = withUser.characters.find((c) => c.id !== "narrator") ?? withUser.characters[0];
    const lastSetting = withUser.settings[withUser.settings.length - 1]?.id;
    const newScene: SceneShot = {
      id: `scene_${nextId("add")}`,
      index: nextIdx,
      actTitle: "Hồi 3: Cao Trào Mở Rộng",
      title: q.includes("cao trào") ? "Bước Ngoặt Cao Trào" : `Trường Đoạn Bổ Sung #${nextIdx}`,
      durationSec: 6,
      speakerId: lead?.id ?? "narrator",
      dialogue: "Khoảnh khắc này sẽ định đoạt tất cả — không được phép sai lầm!",
      visualAction: `High-stakes dramatic climax shot focusing on ${lead?.name ?? "lead character"}, intense rim lighting and volumetric particles`,
      cameraMove: "dolly-in",
      transition: "cut",
      characterIds: lead && lead.id !== "narrator" ? [lead.id] : [],
      ...(lastSetting ? { settingId: lastSetting } : {}),
      approved: false,
    };
    const reply = makeMessage(
      "agent",
      withUser.currentStage,
      `Đã thêm **${newScene.title}** (+${newScene.durationSec}s) vào cuối kịch bản và gắn sẵn Lock nhân vật/bối cảnh.`,
      "Screenwriter AI",
      [
        {
          id: nextId("prop"),
          title: "Tạo ảnh Preview cho cảnh mới",
          subtitle: "Bổ sung khung hình Storyboard cho trường đoạn vừa thêm",
          actionType: "generate-demo-frames",
        },
      ],
    );
    return {
      project: {
        ...withUser,
        scenes: [...withUser.scenes, newScene],
        targetDurationSec: withUser.targetDurationSec + newScene.durationSec,
        updatedAt: nowIso(),
        coworkLog: [...withUser.coworkLog, reply],
      },
      reply,
    };
  }

  // 6. Shorten scenes
  if (q.includes("rút ngắn") || q.includes("ngắn hơn") || q.includes("cô đọng") || q.includes("gọn")) {
    const shortenedScenes = withUser.scenes.map((scene) => ({
      ...scene,
      durationSec: Math.max(3, Math.round(scene.durationSec * 0.75)),
    }));
    const newTotal = shortenedScenes.reduce((sum, s) => sum + s.durationSec, 0);
    const reply = makeMessage(
      "agent",
      withUser.currentStage,
      `Đã cô đọng nhịp dựng của ${shortenedScenes.length} cảnh (tổng thời lượng mới: **${newTotal}s**, tối thiểu 3s/cảnh).`,
      "Film Editor AI",
    );
    return {
      project: {
        ...withUser,
        scenes: shortenedScenes,
        targetDurationSec: newTotal > 0 ? newTotal : withUser.targetDurationSec,
        updatedAt: nowIso(),
        coworkLog: [...withUser.coworkLog, reply],
      },
      reply,
    };
  }

  // 7. Approve all storyboard scenes
  if (q.includes("duyệt tất cả") || q.includes("approve all") || q.includes("chốt storyboard")) {
    const approvedScenes = withUser.scenes.map((s) => ({ ...s, approved: true }));
    const reply = makeMessage(
      "agent",
      "storyboard",
      `Đã duyệt toàn bộ **${approvedScenes.length} cảnh** trên Storyboard Gate. Dự án sẵn sàng nhập vào **Sublix Timeline**!`,
      "Film Editor AI",
    );
    return {
      project: {
        ...withUser,
        scenes: approvedScenes,
        updatedAt: nowIso(),
        coworkLog: [...withUser.coworkLog, reply],
      },
      reply,
    };
  }

  // 8. Style / Aspect Ratio / Pipeline switch
  const ratio = detectAspectRatio(q);
  const stylePatch = detectStylePatch(q);
  const matchedPipeline = OPEN_MONTAGE_PIPELINES.find(
    (p) => q.includes(p.id) || (p.id === "vertical-reel" && (q.includes("tiktok") || q.includes("reels") || q.includes("shorts"))),
  );

  if (ratio || stylePatch || matchedPipeline) {
    const nextPipelineId = matchedPipeline?.id ?? withUser.pipelineId;
    const nextStyle = {
      ...withUser.styleLock,
      ...(stylePatch
        ? {
            styleName: stylePatch.styleName,
            cinemaPreset: stylePatch.cinemaPreset,
            cameraStyle: stylePatch.cameraStyle,
            ...(stylePatch.dzineModel ? { dzineModel: stylePatch.dzineModel } : {}),
          }
        : {}),
      ...(ratio ? { aspectRatio: ratio } : {}),
      locked: true,
    };

    const changes: string[] = [];
    if (stylePatch) changes.push(`Phong cách: **${stylePatch.styleName}** (${stylePatch.cinemaPreset})`);
    if (ratio) changes.push(`Khung hình: **${ratio}**`);
    if (matchedPipeline) changes.push(`Pipeline: **${matchedPipeline.title}**`);

    const reply = makeMessage(
      "agent",
      withUser.currentStage,
      `Đã cập nhật và khóa Style mới (${changes.join(" · ")}). Các Prompt biên dịch cho Dzine sẽ tự động áp dụng ngay!`,
      "Production Designer AI",
      [
        {
          id: nextId("prop"),
          title: "Cập nhật Storyboard Demo theo Style mới",
          subtitle: "Áp dụng khung hình và phong cách mới lên Preview",
          actionType: "generate-demo-frames",
        },
      ],
    );

    return {
      project: {
        ...withUser,
        pipelineId: nextPipelineId,
        styleLock: nextStyle,
        updatedAt: nowIso(),
        coworkLog: [...withUser.coworkLog, reply],
      },
      reply,
    };
  }

  // 9. Stage-aware helpful suggestion fallback
  const stageHints: Record<StudioStageId, { text: string; proposals: CoworkProposal[] }> = {
    brief: {
      text: "Ở bước **Ý tưởng & Pipeline**, bạn có thể chọn phong cách hoặc bấm nút bên dưới để tôi dựng trọn bộ Lock Bible + Kịch bản.",
      proposals: [
        {
          id: nextId("prop"),
          title: "Tự thiết kế Lock Bible",
          subtitle: "Khởi tạo nhân vật, bối cảnh và Style Lock",
          actionType: "generate-bible",
        },
        {
          id: nextId("prop"),
          title: "Dựng kịch bản & phân cảnh",
          subtitle: "Sinh 5–6 trường đoạn bám sát thời lượng mục tiêu",
          actionType: "generate-script",
        },
      ],
    },
    locks: {
      text: `Hiện có ${withUser.characters.length} nhân vật và ${withUser.settings.length} bối cảnh. Bạn có thể yêu cầu *"Đổi sang phong cách Anime 16:9"* hoặc bấm tạo kịch bản bên dưới.`,
      proposals: [
        {
          id: nextId("prop"),
          title: "Viết kịch bản từ các Lock hiện tại",
          subtitle: "Phân cảnh và gán nhân vật tự động",
          actionType: "generate-script",
        },
      ],
    },
    script: {
      text: `Kịch bản đang có ${withUser.scenes.length} cảnh. Bạn có thể bảo tôi *"Thêm 1 cảnh cao trào"*, *"Rút ngắn thời lượng"*, hoặc sinh Storyboard xem nháp.`,
      proposals: [
        {
          id: nextId("prop"),
          title: "Tạo Storyboard Demo (0 credit)",
          subtitle: "Dựng khung hình minh họa cho mọi cảnh",
          actionType: "generate-demo-frames",
        },
      ],
    },
    assets: {
      text: `Bạn đang dùng model **${withUser.styleLock.dzineModel}** (${withUser.styleLock.aspectRatio}). Mẹo: luôn kiểm tra preset (${DZINE_CINEMA_PRESETS[0]?.id}...) và thử Dry-Run trước khi render thật.`,
      proposals: [
        {
          id: nextId("prop"),
          title: "Tạo Preview cho cảnh còn thiếu",
          subtitle: "Lấp đầy các trường đoạn chưa có ảnh chọn",
          actionType: "generate-demo-frames",
        },
      ],
    },
    storyboard: {
      text: "Tại **Storyboard Gate**, hãy xem trình chiếu nháp kèm phụ đề và bấm duyệt tất cả cảnh trước khi xuất sang Sublix Timeline.",
      proposals: [
        {
          id: nextId("prop"),
          title: "Duyệt tất cả cảnh",
          subtitle: "Xác nhận sẵn sàng đưa sang Timeline Studio",
          actionType: "approve-storyboard",
        },
      ],
    },
    timeline: {
      text: "Dự án đã sẵn sàng ánh xạ sang **Sublix Studio Timeline** với đầy đủ track nhân vật, lời thoại và TimelineMarker.",
      proposals: [],
    },
  };

  const hint = stageHints[withUser.currentStage];
  const reply = makeMessage(
    "agent",
    withUser.currentStage,
    hint.text,
    "OpenMontage Co-work Director",
    hint.proposals,
  );

  return {
    project: {
      ...withUser,
      updatedAt: nowIso(),
      coworkLog: [...withUser.coworkLog, reply],
    },
    reply,
  };
}

/**
 * Executes exactly ONE studio stage in Co-work mode, updating project artifacts
 * (and live timeline readiness) and pausing at an awaiting_approval checkpoint
 * so the user can review, redo, or give feedback before advancing.
 */
export function runSingleCoworkStep(
  project: AgentVideoProject,
  stage: StudioStageId,
  feedback?: string,
): AgentVideoProject {
  const cleanFeedback = (feedback ?? "").trim();
  const stageDef = STAGE_DEFINITIONS.find((s) => s.id === stage);
  const stepNum = stageDef?.stepNum ?? 1;
  const persona = stageDef?.agentPersona ?? "OpenMontage Co-work Director";

  let working: AgentVideoProject = {
    ...project,
    currentStage: stage,
    executionMode: "cowork",
  };

  if (cleanFeedback) {
    working = {
      ...working,
      coworkLog: [
        ...working.coworkLog,
        makeMessage("user", stage, `[Góp ý Bước ${stepNum}] ${cleanFeedback}`),
      ],
    };
  }

  let summary = "";
  let question = "";

  switch (stage) {
    case "brief": {
      const updatedLogline = cleanFeedback
        ? `${working.logline.trim()}${working.logline.trim() ? " · " : ""}Định hướng: ${cleanFeedback}`
        : working.logline.trim() ||
          "Câu chuyện điện ảnh ngắn với nhân vật & bối cảnh đồng nhất qua OpenMontage.";
      working = {
        ...working,
        logline: updatedLogline,
        styleLock: {
          ...working.styleLock,
          locked: true,
        },
      };
      summary = `Đã chốt Ý tưởng & Format "${working.title}" (${working.targetDurationSec}s, ${working.styleLock.aspectRatio}).`;
      question =
        "Ý tưởng, thể loại và thời lượng mục tiêu đã ổn chưa? Duyệt để sang Bước 2 (Khóa Nhân vật & Bối cảnh) hay muốn chỉnh thêm?";
      break;
    }

    case "locks": {
      if (cleanFeedback) {
        working = {
          ...working,
          styleLock: {
            ...working.styleLock,
            styleName: working.styleLock.styleName
              ? `${working.styleLock.styleName} · ${cleanFeedback}`
              : cleanFeedback,
          },
        };
      }
      working = autoGenerateProjectBible(working);
      if (cleanFeedback) {
        working = {
          ...working,
          characters: working.characters.map((ch) => ({
            ...ch,
            visualDnaPrompt: ch.visualDnaPrompt.includes(cleanFeedback)
              ? ch.visualDnaPrompt
              : `${ch.visualDnaPrompt}, ${cleanFeedback}`,
          })),
        };
      }
      summary = `Đã tạo & khóa ${working.characters.length} nhân vật (${working.characters.map((c) => c.name).join(", ")}) + ${working.settings.length} bối cảnh.`;
      question =
        "Tạo hình Nhân vật, Bối cảnh & Style Lock đã đúng ý chưa? Duyệt để sang Bước 3 (Viết kịch bản & dựng ô Timeline) hay sửa thêm?";
      break;
    }

    case "script": {
      if (working.characters.length === 0 || working.settings.length === 0) {
        working = autoGenerateProjectBible(working);
      }
      working = autoGenerateScriptAndScenes(working);
      if (cleanFeedback && working.scenes.length > 0) {
        working = {
          ...working,
          scenes: working.scenes.map((sc, idx) =>
            idx === 0
              ? { ...sc, visualAction: `${sc.visualAction} (${cleanFeedback})` }
              : sc,
          ),
        };
      }
      const totalSec = working.scenes.reduce(
        (acc, s) => acc + Math.max(1, s.durationSec),
        0,
      );
      const missingImgs = working.scenes.filter((s) => !s.selectedAssetId).length;
      summary = `Đã chia ${working.scenes.length} trường đoạn (tổng ${totalSec}s) lên Timeline Trực Tiếp — hiện có ${missingImgs} ô đang chờ ảnh minh họa.`;
      question =
        "Số lượng trường đoạn, nhịp thời lượng trên Timeline và lời thoại đã ổn chưa? Duyệt để sang Bước 4 (Tạo ảnh lấp đầy Timeline)?";
      break;
    }

    case "assets": {
      if (working.characters.length === 0 || working.settings.length === 0) {
        working = autoGenerateProjectBible(working);
      }
      if (working.scenes.length === 0) {
        working = autoGenerateScriptAndScenes(working);
      }
      working = autoGenerateDemoStoryboardAssets(working);
      const filledCount = working.scenes.filter((s) => Boolean(s.selectedAssetId)).length;
      summary = `Đã tạo & gắn ảnh vào ${filledCount}/${working.scenes.length} ô trên Live Timeline${cleanFeedback ? ` (áp dụng góp ý: "${cleanFeedback}")` : ""}.`;
      question =
        "Ảnh xem trước các trường đoạn trên Timeline đã khớp nhân vật & bối cảnh chưa? Duyệt để sang Bước 5 (Xem Storyboard động)?";
      break;
    }

    case "storyboard": {
      if (working.characters.length === 0 || working.settings.length === 0) {
        working = autoGenerateProjectBible(working);
      }
      if (working.scenes.length === 0) {
        working = autoGenerateScriptAndScenes(working);
      }
      if (working.scenes.some((s) => !s.selectedAssetId)) {
        working = autoGenerateDemoStoryboardAssets(working);
      }
      summary = `Storyboard động (${working.scenes.length} cảnh) đã sẵn sàng phát thử với hiệu ứng chuyển động & phụ đề${cleanFeedback ? ` (${cleanFeedback})` : ""}.`;
      question =
        "Bạn xem mạch phim ở Storyboard Gate đã mượt chưa? Duyệt để hoàn tất & chuyển sang Bước 6 (Timeline Studio)?";
      break;
    }

    case "timeline": {
      const approvedCount = working.scenes.filter((s) => s.approved).length;
      summary = `Gói Timeline Studio đã sẵn sàng (${working.scenes.length} đoạn, ${approvedCount}/${working.scenes.length} đoạn đã duyệt).`;
      question =
        "Bạn có thể bấm 🚀 Đẩy sang Studio hoặc tiếp tục bổ sung cảnh mới trên Timeline Trực Tiếp.";
      break;
    }
  }

  const checkpoint: StageCheckpoint = {
    stage,
    status: "awaiting_approval",
    summary,
    question,
    updatedAt: nowIso(),
    userFeedback: cleanFeedback || undefined,
  };

  const checkpointMsg = makeMessage(
    "agent",
    stage,
    `⏸ [Checkpoint Bước ${stepNum} · ${stageDef?.title ?? stage}]\n${summary}\n\n❓ ${question}`,
    persona,
  );

  return {
    ...working,
    currentStage: stage,
    executionMode: "cowork",
    checkpoint,
    updatedAt: nowIso(),
    coworkLog: [...working.coworkLog, checkpointMsg],
  };
}

/**
 * Approves the active stage checkpoint in Co-work mode, locks/approves
 * stage deliverables, and advances to the next stage without overwriting
 * existing scene/asset work.
 */
export function approveCurrentCheckpoint(
  project: AgentVideoProject,
): AgentVideoProject {
  const activeStage = project.checkpoint?.stage ?? project.currentStage;
  const stageIdx = STAGE_DEFINITIONS.findIndex((s) => s.id === activeStage);
  const currentDef = stageIdx >= 0 ? STAGE_DEFINITIONS[stageIdx] : STAGE_DEFINITIONS[0];
  const nextDef =
    stageIdx >= 0 && stageIdx + 1 < STAGE_DEFINITIONS.length
      ? STAGE_DEFINITIONS[stageIdx + 1]
      : undefined;
  const nextStage: StudioStageId = nextDef ? nextDef.id : activeStage;

  let next = { ...project };

  if (activeStage === "locks") {
    next = {
      ...next,
      styleLock: { ...next.styleLock, locked: true },
      characters: next.characters.map((c) => ({ ...c, locked: true })),
      settings: next.settings.map((s) => ({ ...s, locked: true })),
    };
  } else if (activeStage === "storyboard" || activeStage === "timeline") {
    next = {
      ...next,
      scenes: next.scenes.map((sc) => ({ ...sc, approved: true })),
    };
  }

  const checkpoint: StageCheckpoint = {
    stage: activeStage,
    status: "approved",
    summary:
      project.checkpoint?.summary ??
      `Đã duyệt Bước ${currentDef.stepNum} (${currentDef.title}).`,
    question: nextDef
      ? `Đã mở Bước ${nextDef.stepNum} (${nextDef.title}). Nhấn "▶ Chạy Bước ${nextDef.stepNum}" để AI làm tiếp phần này.`
      : "Tất cả 6 bước đã được duyệt. Bạn có thể bấm 🚀 Đẩy sang Studio bất cứ lúc nào.",
    updatedAt: nowIso(),
    userFeedback: project.checkpoint?.userFeedback,
  };

  const agentMsg = makeMessage(
    "agent",
    nextStage,
    nextDef
      ? `✅ Đã duyệt Bước ${currentDef.stepNum} (${currentDef.title}) → Sẵn sàng ở Bước ${nextDef.stepNum}: ${nextDef.title}.`
      : `✅ Đã duyệt hoàn tất toàn bộ dự án!`,
    "OpenMontage Co-work Director",
  );

  return {
    ...next,
    currentStage: nextStage,
    executionMode: "cowork",
    checkpoint,
    updatedAt: nowIso(),
    coworkLog: [...next.coworkLog, agentMsg],
  };
}
