//! OpenMontage pipeline presets, Dzine recommended models/presets, and Studio stages.
//! Pure TypeScript module — zero React, DOM, or Tauri imports.

import type {
  AspectRatioId,
  CameraMoveId,
  PipelinePresetId,
  StudioStageId,
  TransitionId,
} from "./types.ts";

export interface OpenMontagePipelinePreset {
  id: PipelinePresetId;
  icon: string;
  title: string;
  subtitle: string;
  openMontageSkill: string;
  defaultAspectRatio: AspectRatioId;
  defaultDzineModel: string;
  defaultCinemaPreset: string;
  defaultStyleName: string;
  defaultCameraStyle: string;
  recommendedShotDurationSec: number;
  skillTags: string[];
  stepsLabel: string;
}

export const OPEN_MONTAGE_PIPELINES: OpenMontagePipelinePreset[] = [
  {
    id: "cinematic-trailer",
    icon: "🎬",
    title: "Trailer & Phim Ngắn Điện Ảnh",
    subtitle:
      "Lấy cảm hứng từ Signal From Tomorrow — nhịp phim 3 hồi, ánh sáng điện ảnh tương phản cao, khóa nhân vật & bối cảnh xuyên suốt.",
    openMontageSkill: "openmontage/cinematic-short",
    defaultAspectRatio: "21:9",
    defaultDzineModel: "Seedream 5.0 Pro",
    defaultCinemaPreset: "cinematic-35mm",
    defaultStyleName: "Điện ảnh Sci-Fi Anamorphic 35mm",
    defaultCameraStyle: "Anamorphic 35mm lens, shallow depth of field, moody volumetric rim light, film grain",
    recommendedShotDurationSec: 6,
    skillTags: ["3-Act Arc", "Character Lock", "Anamorphic 21:9", "Storyboard Gate"],
    stepsLabel: "Ý tưởng → Lock Bible → Kịch bản 3 hồi → Prompt & Dzine → Storyboard → Timeline",
  },
  {
    id: "animated-short",
    icon: "✨",
    title: "Phim Ngắn Hoạt Hình / Anime",
    subtitle:
      "Lấy cảm hứng từ The Last Banana — tạo hình nhân vật giàu biểu cảm, màu sắc rực rỡ, giữ nhất quán trang phục & nét vẽ từng cảnh.",
    openMontageSkill: "openmontage/animated-story",
    defaultAspectRatio: "16:9",
    defaultDzineModel: "Nano Banana 2.1",
    defaultCinemaPreset: "anime-masterpiece",
    defaultStyleName: "Hoạt Hình Điện Ảnh Makoto Style",
    defaultCameraStyle: "Vibrant hand-painted anime film, expressive character acting, soft atmospheric bloom",
    recommendedShotDurationSec: 5,
    skillTags: ["Nhân vật Biểu cảm", "Palette Lock", "Anime Masterpiece", "Lồng tiếng Vai"],
    stepsLabel: "Câu chuyện → Khóa Tạo Hình → Phân cảnh Thoại → Dựng Khung → Chiếu Nháp → Timeline",
  },
  {
    id: "documentary-explainer",
    icon: "📜",
    title: "Phim Tài Liệu & Tri Thức Lịch Sử",
    subtitle:
      "Lấy cảm hứng từ How Salt Made History — dẫn chuyện thuyết minh cuốn hút, minh họa tư liệu chuẩn xác, chuyển cảnh mượt mà.",
    openMontageSkill: "openmontage/docu-explainer",
    defaultAspectRatio: "16:9",
    defaultDzineModel: "Ideogram 4.5",
    defaultCinemaPreset: "golden-hour",
    defaultStyleName: "Tư Liệu Lịch Sử Ánh Sáng Giờ Vàng",
    defaultCameraStyle: "Editorial documentary photography, warm golden-hour key light, crisp historical textures",
    recommendedShotDurationSec: 7,
    skillTags: ["Narrator Voice", "Tư liệu Chuẩn xác", "Typography/Bản đồ", "Timeline Markers"],
    stepsLabel: "Chủ đề → Hệ quy chiếu Thị giác → Dàn ý Bình luận → Minh họa → Duyệt Mạch → Timeline",
  },
  {
    id: "product-showcase",
    icon: "💎",
    title: "Quảng Cáo Sản Phẩm & Thương Hiệu",
    subtitle:
      "Lấy cảm hứng từ Products Come to Life — quay macro vật liệu cao cấp, ánh sáng studio 8K, nhấn mạnh tính năng sản phẩm.",
    openMontageSkill: "openmontage/commercial-spot",
    defaultAspectRatio: "16:9",
    defaultDzineModel: "FLUX.3",
    defaultCinemaPreset: "studio-8k",
    defaultStyleName: "Studio Thương Mại 8K Siêu Thực",
    defaultCameraStyle: "Commercial macro product photography, 3-point studio softbox lighting, specular highlights",
    recommendedShotDurationSec: 4,
    skillTags: ["Hero Product Lock", "Macro 8K", "Nhịp cắt nhanh", "CTA Chốt hạ"],
    stepsLabel: "Brief Sản phẩm → Khóa Hero & Studio → Kịch bản Hook-CTA → Render 8K → Duyệt → Timeline",
  },
  {
    id: "vertical-reel",
    icon: "📱",
    title: "Video Dọc Reels / TikTok / Shorts",
    subtitle:
      "Lấy cảm hứng từ Reimagine Your Universe — hook 3 giây đầu cực mạnh, khung hình 9:16 tối ưu di động, nhịp chuyển cảnh nhanh.",
    openMontageSkill: "openmontage/vertical-creator",
    defaultAspectRatio: "9:16",
    defaultDzineModel: "Wan 2.7 Image Pro",
    defaultCinemaPreset: "cyberpunk-neon",
    defaultStyleName: "Viral Neon Kinetic 9:16",
    defaultCameraStyle: "Dynamic vertical 9:16 framing, bold neon contrast, high-energy tracking camera",
    recommendedShotDurationSec: 4,
    skillTags: ["Hook 3s", "Khung Dọc 9:16", "Sub Nhảy chữ", "Nhịp TikTok"],
    stepsLabel: "Hook Viral → Khóa Vibe Dọc → Script Ngắn → Ảnh 9:16 → Xem Thử Dọc → Timeline",
  },
];

export const DZINE_RECOMMENDED_MODELS: Array<{
  id: string;
  label: string;
  bestFor: string;
  approxCredits: number;
}> = [
  {
    id: "Nano Banana 2.1",
    label: "Nano Banana 2.1",
    bestFor: "Đa dụng, nhanh, bám sát prompt & img2img",
    approxCredits: 12,
  },
  {
    id: "Nano Banana Pro",
    label: "Nano Banana Pro",
    bestFor: "Chi tiết cao, giữ nhất quán nhân vật phức tạp",
    approxCredits: 20,
  },
  {
    id: "FLUX.3",
    label: "FLUX.3",
    bestFor: "Siêu thực, macro sản phẩm & ánh sáng vật lý",
    approxCredits: 12,
  },
  {
    id: "Seedream 5.0 Pro",
    label: "Seedream 5.0 Pro",
    bestFor: "Phong cảnh điện ảnh siêu rộng 21:9 & 16:9",
    approxCredits: 14,
  },
  {
    id: "Wan 2.7 Image Pro",
    label: "Wan 2.7 Image Pro",
    bestFor: "Chân dung thời trang & khung dọc 9:16 độ nét 2K",
    approxCredits: 20,
  },
  {
    id: "Ideogram 4.5",
    label: "Ideogram 4.5",
    bestFor: "Poster, infographic, cảnh có chữ viết rõ nét",
    approxCredits: 10,
  },
  {
    id: "GPT Image 2.5 Flare",
    label: "GPT Image 2.5 Flare",
    bestFor: "Minh họa ý tưởng nhanh, tiết kiệm credit",
    approxCredits: 8,
  },
];

export const DZINE_CINEMA_PRESETS: Array<{ id: string; label: string }> = [
  { id: "cinematic-35mm", label: "Điện ảnh 35mm Anamorphic (cinematic-35mm)" },
  { id: "macro-closeup", label: "Cận cảnh Macro Siêu nét (macro-closeup)" },
  { id: "drone-aerial", label: "Flycam / Drone Trên cao (drone-aerial)" },
  { id: "portrait-85mm", label: "Chân dung 85mm f/1.4 (portrait-85mm)" },
  { id: "cyberpunk-neon", label: "Cyberpunk Đêm mưa Neon (cyberpunk-neon)" },
  { id: "golden-hour", label: "Nắng ấm Giờ vàng (golden-hour)" },
  { id: "studio-8k", label: "Studio Thương mại 8K (studio-8k)" },
  { id: "anime-masterpiece", label: "Anime Điện ảnh Lung linh (anime-masterpiece)" },
];

export const STAGE_DEFINITIONS: Array<{
  id: StudioStageId;
  stepNum: number;
  title: string;
  shortTitle: string;
  agentPersona: string;
  agentSummary: string;
}> = [
  {
    id: "brief",
    stepNum: 1,
    title: "Ý tưởng & Pipeline",
    shortTitle: "Ý tưởng",
    agentPersona: "Showrunner AI",
    agentSummary: "Định hình đề tài, thời lượng mục tiêu và chọn quy trình OpenMontage phù hợp.",
  },
  {
    id: "locks",
    stepNum: 2,
    title: "Khóa Nhân vật & Bối cảnh",
    shortTitle: "Lock Bible",
    agentPersona: "Production Designer AI",
    agentSummary: "Khóa tạo hình nhân vật, bối cảnh và phong cách camera để mọi cảnh không bị lệch nét.",
  },
  {
    id: "script",
    stepNum: 3,
    title: "Kịch bản & Trường đoạn",
    shortTitle: "Kịch bản",
    agentPersona: "Screenwriter AI",
    agentSummary: "Phân bổ lời thoại, hành động hình ảnh, góc máy và nhịp thời lượng từng cảnh.",
  },
  {
    id: "assets",
    stepNum: 4,
    title: "Prompt & Tạo ảnh Dzine",
    shortTitle: "Ảnh Dzine",
    agentPersona: "Cinematographer & Dzine Operator",
    agentSummary: "Biên dịch Prompt từ các Lock đã khóa và gửi hàng đợi tạo khung hình qua Dzine v2.0.",
  },
  {
    id: "storyboard",
    stepNum: 5,
    title: "Storyboard Gate & Chiếu nháp",
    shortTitle: "Storyboard",
    agentPersona: "Film Editor AI",
    agentSummary: "Xem nháp chuỗi khung hình kèm chuyển động Ken Burns & phụ đề trước khi chốt dựng.",
  },
  {
    id: "timeline",
    stepNum: 6,
    title: "Nhập Timeline Sublix",
    shortTitle: "Timeline",
    agentPersona: "Finishing Supervisor AI",
    agentSummary: "Xuất toàn bộ vai lồng tiếng, phân đoạn phụ đề và mốc cảnh thẳng vào Sublix Studio.",
  },
];

export const CAMERA_MOVE_LABELS: Record<CameraMoveId, string> = {
  static: "Máy tĩnh (Static)",
  "pan-left": "Lia trái (Pan Left)",
  "pan-right": "Lia phải (Pan Right)",
  "dolly-in": "Đẩy vào (Dolly In)",
  "dolly-out": "Lùi ra (Dolly Out)",
  aerial: "Toàn cảnh trên cao (Aerial)",
  tracking: "Theo chân nhân vật (Tracking)",
};

export const TRANSITION_LABELS: Record<TransitionId, string> = {
  cut: "Cắt thẳng (Cut)",
  dissolve: "Chồng mờ (Dissolve)",
  "fade-black": "Tối dần (Fade Black)",
};

export function getPipelinePreset(id: PipelinePresetId): OpenMontagePipelinePreset {
  return (
    OPEN_MONTAGE_PIPELINES.find((p) => p.id === id) ?? OPEN_MONTAGE_PIPELINES[0]
  );
}
