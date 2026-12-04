//! Curated OpenMontage × HyperFrames Reel & Motion Graphic Template Library.
//! Pure TypeScript module — zero React, DOM, or Tauri imports.

import { DEFAULT_AUDIO_PLAN, getBgmPresetOption } from "./audioStudioBridge.ts";
import { getPipelinePreset } from "./openMontagePresets.ts";
import type {
  AgentVideoProject,
  AspectRatioId,
  BgmPresetId,
  CameraMoveId,
  PipelinePresetId,
  SceneShot,
  TransitionId,
} from "./types.ts";

export type ReelCategoryId =
  | "all"
  | "infographic"
  | "motion-graphic"
  | "viral-reel"
  | "knowledge"
  | "product"
  | "storytelling";

export type ReelMockupKind =
  | "infographic-bars"
  | "kinetic-type"
  | "split-vs"
  | "viral-hook"
  | "top-listicle"
  | "diagram-flow"
  | "docu-archive"
  | "podcast-wave"
  | "ui-spotlight"
  | "before-after"
  | "artwork";

export interface ReelTemplateBeat {
  actTitle: string;
  title: string;
  durationSec: number;
  dialogue: string;
  visualAction: string;
  cameraMove: CameraMoveId;
  transition: TransitionId;
}

export interface ReelLibraryTemplate {
  id: string;
  title: string;
  category: Exclude<ReelCategoryId, "all">;
  categoryLabel: string;
  aspectRatio: AspectRatioId;
  durationSec: number;
  pipelineId: PipelinePresetId;
  openMontageRef: string;
  dzineModel: string;
  cinemaPreset: string;
  styleName: string;
  cameraStyle: string;
  summary: string;
  highlights: string[];
  accentHex: string;
  mockupKind: ReelMockupKind;
  previewImageUrl?: string;
  defaultBgmPreset: BgmPresetId;
  defaultBgmVolume: number;
  defaultDucking: boolean;
  beats: ReelTemplateBeat[];
}

export const REEL_CATEGORY_TABS: Array<{ id: ReelCategoryId; label: string }> = [
  { id: "all", label: "📚 Tất cả mẫu (12)" },
  { id: "infographic", label: "📊 Infographic" },
  { id: "motion-graphic", label: "✨ Motion Graphic" },
  { id: "viral-reel", label: "🔥 Viral Reel" },
  { id: "knowledge", label: "🧠 Kiến thức & Tài liệu" },
  { id: "product", label: "💎 Sản phẩm & SaaS" },
  { id: "storytelling", label: "🎬 Kể chuyện & Anime" },
];

export const REEL_LIBRARY_TEMPLATES: ReelLibraryTemplate[] = [
  {
    id: "tpl-infographic-bars",
    title: "Infographic Số Liệu & Biểu Đồ Động",
    category: "infographic",
    categoryLabel: "Infographic",
    aspectRatio: "9:16",
    durationSec: 30,
    pipelineId: "vertical-reel",
    openMontageRef: "hyperframes/motion-graphics · Data Chart",
    dzineModel: "Ideogram 4.5",
    cinemaPreset: "studio-8k",
    styleName: "Dark Glass Infographic 3D & Biểu Đồ Neon",
    cameraStyle:
      "Clean vertical 9:16 editorial data visualization card, glowing amber and cyan telemetry bars, sharp readability",
    summary:
      "Trình bày 3–4 chỉ số tăng trưởng bằng thanh cột, phần trăm bật nảy và phụ đề giải thích nhanh gọn trong 30 giây.",
    highlights: ["Số nhảy Count-up", "Biểu đồ cột 3D", "Smart Ducking"],
    accentHex: "#e8a33d",
    mockupKind: "infographic-bars",
    defaultBgmPreset: "suspense-pulse",
    defaultBgmVolume: 0.4,
    defaultDucking: true,
    beats: [
      {
        actTitle: "Hook Số Liệu",
        title: "Con số gây bất ngờ (3s đầu)",
        durationSec: 5,
        dialogue: "82% người làm nội dung bỏ lỡ bước giữ chân này ngay ở 3 giây đầu tiên!",
        visualAction:
          "Vertical 9:16 bold kinetic number '82%' glowing amber in dark glass UI frame, clean typography chart background",
        cameraMove: "dolly-in",
        transition: "cut",
      },
      {
        actTitle: "Dữ liệu 1",
        title: "So sánh cột Tăng trưởng",
        durationSec: 8,
        dialogue: "Khi chuyển sang nhịp cắt 3–4 giây kèm chữ lớn giữa khung, tỷ lệ xem hết tăng gấp 2.4 lần.",
        visualAction:
          "3D isometric rising bar chart comparing 1x vs 2.4x retention on matte obsidian backdrop with crisp gold highlights",
        cameraMove: "pan-right",
        transition: "dissolve",
      },
      {
        actTitle: "Dữ liệu 2",
        title: "Phân tích yếu tố quyết định",
        durationSec: 9,
        dialogue: "Bí quyết nằm ở đồ họa tối giản: tối đa 6 chữ mỗi khung và âm thanh nền tự hạ khi lời bình vào.",
        visualAction:
          "Split infographic card with clean icon badges and audio waveform spectrum bar, amber and cyan accents",
        cameraMove: "static",
        transition: "dissolve",
      },
      {
        actTitle: "Chốt hạ",
        title: "Tổng kết & Kêu gọi lưu video",
        durationSec: 8,
        dialogue: "Lưu ngay công thức Infographic 30 giây này để áp dụng cho kênh của bạn hôm nay!",
        visualAction:
          "Summary checklist graphic card with glowing bookmark icon and clean vertical editorial margin",
        cameraMove: "dolly-out",
        transition: "fade-black",
      },
    ],
  },
  {
    id: "tpl-kinetic-typography",
    title: "Kinetic Typography — Chữ Nhảy Năng Lượng",
    category: "motion-graphic",
    categoryLabel: "Motion Graphic",
    aspectRatio: "9:16",
    durationSec: 20,
    pipelineId: "vertical-reel",
    openMontageRef: "hyperframes/kinetic-type · Text Beat",
    dzineModel: "Ideogram 4.5",
    cinemaPreset: "cyberpunk-neon",
    styleName: "Bold Kinetic Poster Typography 9:16",
    cameraStyle:
      "High contrast swiss poster aesthetic, huge bold geometric display typography, subtle texture grain",
    summary:
      "Chữ lớn bật từng nhịp theo beat trống hoặc lời đọc ngắn (kiểu Alex Hormozi / HyperFrames), cực hợp quote và tip 20s.",
    highlights: ["Nhịp cắt 4s/beat", "Chữ lớn nổi bật", "High Retention"],
    accentHex: "#38bdf8",
    mockupKind: "kinetic-type",
    defaultBgmPreset: "suspense-pulse",
    defaultBgmVolume: 0.55,
    defaultDucking: true,
    beats: [
      {
        actTitle: "Beat 1",
        title: "Câu hỏi đâm thẳng vấn đề",
        durationSec: 4,
        dialogue: "DỪNG LẠI nếu video của bạn hay bị lướt qua trong 2 giây!",
        visualAction:
          "Stark minimalist poster composition, bold crimson and cream geometric graphic motif in center",
        cameraMove: "dolly-in",
        transition: "cut",
      },
      {
        actTitle: "Beat 2",
        title: "Chìa khóa Nhịp điệu",
        durationSec: 5,
        dialogue: "Người xem không đọc câu dài — họ quét từng cụm 3 chữ có màu nhấn.",
        visualAction:
          "Dynamic diagonal abstract shapes in warm gold and slate blue, strong rhythm Swiss graphic design",
        cameraMove: "pan-left",
        transition: "cut",
      },
      {
        actTitle: "Beat 3",
        title: "Quy tắc Tương phản",
        durationSec: 6,
        dialogue: "Đổi cỡ chữ to gấp đôi ở từ khóa quan trọng nhất và giữ nền thật tối.",
        visualAction:
          "High contrast typographic stage with glowing spotlight cone over matte charcoal background",
        cameraMove: "tracking",
        transition: "cut",
      },
      {
        actTitle: "Beat 4",
        title: "CTA Nhanh",
        durationSec: 5,
        dialogue: "Thử ngay bộ Kinetic này trong Sublix Studio!",
        visualAction:
          "Minimalist geometric arrow emblem pointing upward with neon cyan outline",
        cameraMove: "dolly-out",
        transition: "fade-black",
      },
    ],
  },
  {
    id: "tpl-split-comparison",
    title: "So Sánh A vs B — Chia Đôi Màn Hình",
    category: "infographic",
    categoryLabel: "Infographic",
    aspectRatio: "9:16",
    durationSec: 30,
    pipelineId: "vertical-reel",
    openMontageRef: "openmontage/split-comparison",
    dzineModel: "FLUX.3",
    cinemaPreset: "studio-8k",
    styleName: "Dual Split VS Infographic 9:16",
    cameraStyle:
      "Balanced vertical split comparison aesthetic, warm orange vs cool cyan lighting division",
    summary:
      "Đối chiếu 2 phương pháp, sản phẩm hoặc thời kỳ ('Cách Cũ vs AI Mới') với đường chia VS trực diện hút mắt.",
    highlights: ["Chia đôi VS", "So 3 tiêu chí", "Dễ hiểu tức thì"],
    accentHex: "#f59e0b",
    mockupKind: "split-vs",
    defaultBgmPreset: "suspense-pulse",
    defaultBgmVolume: 0.45,
    defaultDucking: true,
    beats: [
      {
        actTitle: "Đặt kèo VS",
        title: "Giới thiệu 2 phe đối đầu",
        durationSec: 6,
        dialogue: "Dựng video thủ công 4 tiếng đồng hồ vs Quy trình AI Agent chỉ 10 phút — khác nhau ở đâu?",
        visualAction:
          "Split composition vertical 9:16: cluttered dim messy desk on top half vs sleek golden futuristic studio setup on bottom half",
        cameraMove: "static",
        transition: "cut",
      },
      {
        actTitle: "Tiêu chí 1",
        title: "Tốc độ lên kịch bản & tạo ảnh",
        durationSec: 8,
        dialogue: "Bên cũ tốn hàng giờ tìm stock rời rạc; bên mới khóa tạo hình nhân vật đồng nhất ngay từ bước 2.",
        visualAction:
          "Comparison schematic card highlighting speed gauge on dark metallic slate background",
        cameraMove: "pan-right",
        transition: "cut",
      },
      {
        actTitle: "Tiêu chí 2",
        title: "Âm thanh & Phụ đề tự động",
        durationSec: 8,
        dialogue: "Smart Ducking tự động hạ nhạc nền mỗi khi lời bình cất lên, không cần chỉnh tay từng đoạn.",
        visualAction:
          "Clean audio spectrum duel visual with golden soundwaves cleanly layered",
        cameraMove: "dolly-in",
        transition: "dissolve",
      },
      {
        actTitle: "Kết quả",
        title: "Chốt phe thắng thế",
        durationSec: 8,
        dialogue: "Bạn chọn cách làm việc nào? Bình luận bên dưới nhé!",
        visualAction:
          "Winner badge graphic floating over clean obsidian backdrop with warm rim lighting",
        cameraMove: "dolly-out",
        transition: "fade-black",
      },
    ],
  },
  {
    id: "tpl-viral-hook-3s",
    title: "Reel Viral Hook 3 Giây Cực Mạnh",
    category: "viral-reel",
    categoryLabel: "Viral Reel",
    aspectRatio: "9:16",
    durationSec: 30,
    pipelineId: "vertical-reel",
    openMontageRef: "openmontage/vertical-creator · Hook-Payoff",
    dzineModel: "Wan 2.7 Image Pro",
    cinemaPreset: "cyberpunk-neon",
    styleName: "High-Energy Viral Vertical Creator 9:16",
    cameraStyle:
      "Punchy vertical 9:16 creator framing, dramatic subject isolation, vibrant neon rim glow",
    summary:
      "Công thức vàng Reel ngắn: Hook phá vỡ sự chú ý → Nỗi đau thường gặp → Giải pháp bất ngờ → CTA giữ tương tác.",
    highlights: ["Hook 3s đầu", "Cảnh cắt nhanh", "Tăng chia sẻ"],
    accentHex: "#fb7185",
    mockupKind: "viral-hook",
    defaultBgmPreset: "suspense-pulse",
    defaultBgmVolume: 0.5,
    defaultDucking: true,
    beats: [
      {
        actTitle: "Hook 3s",
        title: "Câu mở phá vỡ thói quen lướt",
        durationSec: 4,
        dialogue: "Khoan đã! Đừng đăng thêm bất kỳ video nào trước khi kiểm tra 1 lỗi chết người này!",
        visualAction:
          "Dramatic close-up futuristic neon warning hologram floating in misty dark studio, vertical 9:16",
        cameraMove: "dolly-in",
        transition: "cut",
      },
      {
        actTitle: "Vấn đề",
        title: "Chạm đúng nỗi đau người xem",
        durationSec: 8,
        dialogue: "Nhiều bạn làm nội dung cực kỳ tâm huyết nhưng ảnh bị lệch mặt qua từng cảnh khiến người xem mất hứng.",
        visualAction:
          "Moody evening creator editing bay with multiple glowing screens, cool blue ambient shadow",
        cameraMove: "tracking",
        transition: "cut",
      },
      {
        actTitle: "Giải pháp",
        title: "Cú xoay chuyển (Payoff)",
        durationSec: 10,
        dialogue: "Chỉ cần khóa DNA nhân vật trước khi sinh từng cảnh trên Live Timeline, mạch truyện lập tức liền khối.",
        visualAction:
          "Bright warm amber transformation reveal inside clean minimalist creative workspace, cohesive hero lighting",
        cameraMove: "pan-right",
        transition: "dissolve",
      },
      {
        actTitle: "CTA",
        title: "Kêu gọi lưu & thử ngay",
        durationSec: 8,
        dialogue: "Thử áp dụng vào video kế tiếp và xem lượng giữ chân nhảy vọt nhé!",
        visualAction:
          "Clean celebratory vertical outro frame with warm golden rim light bokeh",
        cameraMove: "dolly-out",
        transition: "fade-black",
      },
    ],
  },
  {
    id: "tpl-top3-listicle",
    title: "Top 3 Listicle Đếm Ngược Cuốn Hút",
    category: "viral-reel",
    categoryLabel: "Viral Reel",
    aspectRatio: "9:16",
    durationSec: 35,
    pipelineId: "vertical-reel",
    openMontageRef: "openmontage/clip-factory · Listicle",
    dzineModel: "Wan 2.7 Image Pro",
    cinemaPreset: "cinematic-35mm",
    styleName: "Dynamic Countdown Listicle 9:16",
    cameraStyle:
      "Editorial vertical showcase, crisp focal depth, bold numeral chapter transitions",
    summary:
      "Dạng bảng xếp hạng 'Top 3 công cụ / mẹo / khoảnh khắc' đếm ngược #3 → #2 → #1 giữ người xem chờ đến mục số 1.",
    highlights: ["Đếm ngược #3→#1", "Dữ liệu súc tích", "Xem tới cuối"],
    accentHex: "#a78bfa",
    mockupKind: "top-listicle",
    defaultBgmPreset: "anime-adventure",
    defaultBgmVolume: 0.45,
    defaultDucking: true,
    beats: [
      {
        actTitle: "Mở bài",
        title: "Giới thiệu Top 3 đáng giá nhất",
        durationSec: 5,
        dialogue: "Top 3 thói quen giúp video ngắn tăng gấp ba tỷ lệ xem hết — số 1 ít ai để ý!",
        visualAction:
          "Dynamic vertical trophy pedestal bathed in purple and amber studio rim lights",
        cameraMove: "dolly-in",
        transition: "cut",
      },
      {
        actTitle: "Hạng #3",
        title: "Top 3 — Khung hình đồng nhất",
        durationSec: 9,
        dialogue: "Đứng thứ 3: Giữ tông màu và nhân vật thống nhất để mắt người xem không phải làm quen lại.",
        visualAction:
          "Crisp visual card #3 showing aligned cinematic frames in a neat grid",
        cameraMove: "pan-left",
        transition: "cut",
      },
      {
        actTitle: "Hạng #2",
        title: "Top 2 — Âm nhạc có Smart Ducking",
        durationSec: 10,
        dialogue: "Đứng thứ 2: Nhạc nền vừa đủ dẫn cảm xúc nhưng tự hạ khi lời bình nổi lên.",
        visualAction:
          "Minimalist studio microphone silhouette over smooth amber acoustic soundwave arcs",
        cameraMove: "pan-right",
        transition: "cut",
      },
      {
        actTitle: "Hạng #1",
        title: "Top 1 — Hook 3 giây chạm đúng tò mò",
        durationSec: 11,
        dialogue: "Và số 1 quan trọng nhất: Mở bằng câu hỏi trực diện giải quyết vấn đề ngay tức thì!",
        visualAction:
          "Radiant golden spotlight beam illuminating centerpiece trophy emblem, vertical 9:16 climax",
        cameraMove: "aerial",
        transition: "fade-black",
      },
    ],
  },
  {
    id: "tpl-animated-explainer",
    title: "Animated Explainer — Sơ Đồ Giải Thích",
    category: "knowledge",
    categoryLabel: "Kiến thức",
    aspectRatio: "16:9",
    durationSec: 45,
    pipelineId: "documentary-explainer",
    openMontageRef: "openmontage/animated-explainer",
    dzineModel: "Ideogram 4.5",
    cinemaPreset: "golden-hour",
    styleName: "Clean Vector & Isometric Explainer",
    cameraStyle:
      "Clean isometric editorial illustration, warm parchment charcoal dark theme, crystal-clear visual metaphor",
    summary:
      "Giải thích khái niệm phức tạp bằng sơ đồ từng bước (Input → Quy trình → Kết quả), rất hợp video giáo dục & YouTube.",
    highlights: ["Sơ đồ trực quan", "Giọng thuyết minh", "Tốc độ 1.0x rõ chữ"],
    accentHex: "#48d597",
    mockupKind: "diagram-flow",
    defaultBgmPreset: "warm-acoustic",
    defaultBgmVolume: 0.35,
    defaultDucking: true,
    beats: [
      {
        actTitle: "Đặt câu hỏi",
        title: "Vì sao hệ thống Agent làm nhanh hơn?",
        durationSec: 9,
        dialogue: "Thay vì làm từng việc rời rạc, quy trình Pipeline chia dự án thành các khâu nối tiếp tự động.",
        visualAction:
          "Clean dark-mode isometric architectural blueprint illustrating connected workflow nodes glowing softly in emerald and amber",
        cameraMove: "dolly-out",
        transition: "dissolve",
      },
      {
        actTitle: "Bước trung gian",
        title: "Nguyên tắc 1 — Khóa dữ liệu gốc",
        durationSec: 12,
        dialogue: "Đầu tiên là khóa DNA nhân vật, bối cảnh và bảng màu để mọi khung hình sau dùng chung một nguồn chuẩn.",
        visualAction:
          "Minimalist vector infographic cube locking core DNA icons together cleanly",
        cameraMove: "pan-right",
        transition: "dissolve",
      },
      {
        actTitle: "Ghép chuỗi",
        title: "Nguyên tắc 2 — Kiểm từng đoạn trên Timeline",
        durationSec: 12,
        dialogue: "Tiếp theo, kịch bản tự xếp ô lên Timeline để bạn nhìn thấy ngay cảnh nào đủ ảnh hay còn thiếu.",
        visualAction:
          "Isometric timeline track visual displaying organized blocks snapping into alignment",
        cameraMove: "tracking",
        transition: "dissolve",
      },
      {
        actTitle: "Tổng kết",
        title: "Xuất bản phẩm đồng bộ",
        durationSec: 12,
        dialogue: "Cuối cùng, lời bình, nhạc nền và phụ đề được gộp gọn thành một video hoàn chỉnh.",
        visualAction:
          "Clean polished wide reveal of complete multimedia package ready to publish",
        cameraMove: "static",
        transition: "fade-black",
      },
    ],
  },
  {
    id: "tpl-docu-history",
    title: "Mini Documentary Lịch Sử & Tư Liệu",
    category: "knowledge",
    categoryLabel: "Kiến thức",
    aspectRatio: "9:16",
    durationSec: 45,
    pipelineId: "documentary-explainer",
    openMontageRef: "openmontage/docu-explainer · Archive Reel",
    dzineModel: "Seedream 5.0 Pro",
    cinemaPreset: "golden-hour",
    styleName: "Cinematic Editorial Archive 9:16",
    cameraStyle:
      "35mm warm amber editorial archival illustration, atmospheric dust motes, museum-grade depth",
    summary:
      "Kể chuyện sự kiện lịch sử / bí ẩn khoa học theo khung dọc, dùng hiệu ứng Ken Burns + giọng nam trầm cuốn hút.",
    highlights: ["Giọng trầm tư liệu", "Ken Burns chậm", "Không khí điện ảnh"],
    accentHex: "#d97706",
    mockupKind: "docu-archive",
    defaultBgmPreset: "cinematic-ambient",
    defaultBgmVolume: 0.42,
    defaultDucking: true,
    beats: [
      {
        actTitle: "Bí ẩn mở đầu",
        title: "Bức ảnh tư liệu gây chấn động",
        durationSec: 10,
        dialogue: "Vào mùa đông năm 1969, một tín hiệu lạ kéo dài đúng 72 giây đã làm giới thiên văn sững sờ.",
        visualAction:
          "Vintage golden-hour radio observatory dish silhouette rising out of misty mountain valley, 35mm archival tone",
        cameraMove: "dolly-in",
        transition: "fade-black",
      },
      {
        actTitle: "Bối cảnh",
        title: "Hành trình giải mã dữ liệu",
        durationSec: 12,
        dialogue: "Không máy tính hiện đại, các kỹ sư phải đối chiếu từng cuộn băng từ dưới ánh đèn bàn mờ.",
        visualAction:
          "Warm dimly-lit mid-century archive desk with analog tape reels and handwritten star charts, chiaroscuro lighting",
        cameraMove: "pan-right",
        transition: "dissolve",
      },
      {
        actTitle: "Phát hiện",
        title: "Giả thuyết đến từ bên ngoài",
        durationSec: 13,
        dialogue: "Tần số 1420 MHz hoàn toàn im ắng trong tự nhiên — ngoại trừ khoảnh khắc ngắn ngủi đêm hôm đó.",
        visualAction:
          "Deep cosmos illustration bathed in ancient parchment sepia and luminous cyan nebula glow",
        cameraMove: "aerial",
        transition: "dissolve",
      },
      {
        actTitle: "Kết mở",
        title: "Câu hỏi còn bỏ ngỏ tới hôm nay",
        durationSec: 10,
        dialogue: "Hơn nửa thế kỷ trôi qua, câu trả lời vẫn nằm ngoài kia trong bầu trời đêm.",
        visualAction:
          "Serene starry night silhouette of twin radio dishes facing the Milky Way",
        cameraMove: "dolly-out",
        transition: "fade-black",
      },
    ],
  },
  {
    id: "tpl-podcast-wave",
    title: "Podcast Highlight — Sóng Âm & Caption",
    category: "knowledge",
    categoryLabel: "Kiến thức",
    aspectRatio: "9:16",
    durationSec: 30,
    pipelineId: "vertical-reel",
    openMontageRef: "openmontage/podcast-repurpose",
    dzineModel: "Nano Banana Pro",
    cinemaPreset: "golden-hour",
    styleName: "Warm Studio Podcast Micro & Waveform",
    cameraStyle:
      "Intimate warm studio microphone portrait lighting, soft bokeh, acoustic dark wood atmosphere",
    summary:
      "Biến đoạn chia sẻ đắt giá trong podcast/talkshow thành clip dọc có sóng âm thanh và câu quote điểm nhấn.",
    highlights: ["Trích đoạn đắt giá", "Sóng âm nhịp thở", "Dễ nghe khi bận"],
    accentHex: "#38bdf8",
    mockupKind: "podcast-wave",
    defaultBgmPreset: "warm-acoustic",
    defaultBgmVolume: 0.3,
    defaultDucking: true,
    beats: [
      {
        actTitle: "Quote mở",
        title: "Câu nói gây suy ngẫm nhất",
        durationSec: 8,
        dialogue: "Điều làm bạn khác biệt không phải làm nhiều việc hơn — mà là biết nói KHÔNG với thứ thừa thãi.",
        visualAction:
          "Close-up warm amber studio condenser microphone in cozy dark acoustic room with soft rim light",
        cameraMove: "dolly-in",
        transition: "dissolve",
      },
      {
        actTitle: "Diễn giải",
        title: "Câu chuyện thực tế ngắn",
        durationSec: 12,
        dialogue: "Khi cắt bỏ bớt 70% đầu việc không tạo ra giá trị, bạn mới đủ tỉnh táo để làm phần tinh hoa.",
        visualAction:
          "Atmospheric evening studio lounge conversation vibe with soft glowing coffee cup silhouette",
        cameraMove: "pan-left",
        transition: "dissolve",
      },
      {
        actTitle: "Đúc kết",
        title: "Lời nhắn cuối clip",
        durationSec: 10,
        dialogue: "Hôm nay bạn chọn buông bỏ việc gì để tập trung vào mục tiêu lớn nhất?",
        visualAction:
          "Minimalist golden light beam across dark wooden studio table",
        cameraMove: "static",
        transition: "fade-black",
      },
    ],
  },
  {
    id: "tpl-ui-spotlight",
    title: "Product Launch / SaaS UI Spotlight",
    category: "product",
    categoryLabel: "Sản phẩm",
    aspectRatio: "9:16",
    durationSec: 25,
    pipelineId: "product-showcase",
    openMontageRef: "openmontage/screen-demo · Launch Reel",
    dzineModel: "FLUX.3",
    cinemaPreset: "studio-8k",
    styleName: "Sleek SaaS Product Showcase 8K",
    cameraStyle:
      "Ultra-clean minimalist dark glass product photography, crisp softbox specular rims, futuristic SaaS energy",
    summary:
      "Giới thiệu tính năng phần mềm, ứng dụng AI hoặc sản phẩm công nghệ bằng nhịp zoom mượt vào 3 lợi ích cốt lõi.",
    highlights: ["Khung UI sắc nét", "3 lợi ích cốt lõi", "Chốt CTA mượt"],
    accentHex: "#f59e0b",
    mockupKind: "ui-spotlight",
    defaultBgmPreset: "suspense-pulse",
    defaultBgmVolume: 0.45,
    defaultDucking: true,
    beats: [
      {
        actTitle: "Hero Reveal",
        title: "Lộ diện giao diện sản phẩm mới",
        durationSec: 6,
        dialogue: "Làm quen với trợ lý dựng video AI chạy ngay trên máy — nhanh gấp 5 lần truyền thống.",
        visualAction:
          "Sleek floating translucent dark glass dashboard floating over brushed obsidian studio floor, warm gold edge glow",
        cameraMove: "dolly-in",
        transition: "cut",
      },
      {
        actTitle: "Tính năng 1",
        title: "Từ 1 câu prompt ra toàn bộ Timeline",
        durationSec: 7,
        dialogue: "Tự chia trường đoạn, khóa tạo hình và gợi ý ngay ô nào còn thiếu ảnh minh họa.",
        visualAction:
          "Macro 8K studio shot of glowing timeline modules snapping seamlessly into place",
        cameraMove: "pan-right",
        transition: "cut",
      },
      {
        actTitle: "Tính năng 2",
        title: "Tích hợp Lời bình & Smart Ducking",
        durationSec: 6,
        dialogue: "Giọng đọc Studio hòa quyện cùng nhạc nền tự động hạ âm lượng.",
        visualAction:
          "Studio precision metallic audio faders illuminated with amber LEDs in macro view",
        cameraMove: "tracking",
        transition: "dissolve",
      },
      {
        actTitle: "Call to Action",
        title: "Trải nghiệm miễn phí ngay",
        durationSec: 6,
        dialogue: "Bấm dùng thử ngay trong Sublix Studio hôm nay!",
        visualAction:
          "Clean illuminated minimal emblem centered on smooth dark gradient",
        cameraMove: "dolly-out",
        transition: "fade-black",
      },
    ],
  },
  {
    id: "tpl-before-after",
    title: "Before / After Biến Đổi Ấn Tượng",
    category: "product",
    categoryLabel: "Sản phẩm",
    aspectRatio: "9:16",
    durationSec: 20,
    pipelineId: "product-showcase",
    openMontageRef: "openmontage/commercial-spot · Makeover",
    dzineModel: "FLUX.3",
    cinemaPreset: "studio-8k",
    styleName: "Dramatic Transformation Reveal",
    cameraStyle:
      "Clean dramatic lighting shift from flat muted monochrome to luminous warm 8K studio brilliance",
    summary:
      "Thể hiện sự thay đổi rõ rệt Trước → Sau (sửa ảnh, nâng cấp phòng làm việc, dựng video thô → hoàn chỉnh).",
    highlights: ["Cú lột xác rõ rệt", "Ngắn gọn 20s", "Cực hợp bán hàng"],
    accentHex: "#34d399",
    mockupKind: "before-after",
    defaultBgmPreset: "anime-adventure",
    defaultBgmVolume: 0.5,
    defaultDucking: true,
    beats: [
      {
        actTitle: "BEFORE",
        title: "Trạng thái thô ban đầu",
        durationSec: 6,
        dialogue: "Đây là bản nháp ban đầu khi chưa có ánh sáng, lời bình hay nhịp cắt...",
        visualAction:
          "Muted cool flat grey unfinished studio workspace before lighting setup",
        cameraMove: "static",
        transition: "cut",
      },
      {
        actTitle: "Chuyển pha",
        title: "Cú quét lột xác",
        durationSec: 4,
        dialogue: "Và chỉ sau một bước tinh chỉnh AI...",
        visualAction:
          "Golden luminous light sweep cutting diagonally across frame bringing textures alive",
        cameraMove: "dolly-in",
        transition: "dissolve",
      },
      {
        actTitle: "AFTER",
        title: "Thành quả lung linh điện ảnh",
        durationSec: 10,
        dialogue: "Thành phẩm sắc nét, ánh sáng có chiều sâu và âm thanh tròn trịa chuẩn phát sóng!",
        visualAction:
          "Ultra-crisp 8K illuminated studio showcase glowing in emerald and amber elegance",
        cameraMove: "pan-right",
        transition: "fade-black",
      },
    ],
  },
  {
    id: "tpl-anime-vertical-story",
    title: "Phim Hoạt Hình Pixar / Anime Dọc",
    category: "storytelling",
    categoryLabel: "Kể chuyện",
    aspectRatio: "9:16",
    durationSec: 30,
    pipelineId: "animated-short",
    openMontageRef: "openmontage/animated-story · 9:16",
    dzineModel: "Nano Banana 2.1",
    cinemaPreset: "anime-masterpiece",
    styleName: "Pixar 3D × Makoto Shinkai Vertical 9:16",
    cameraStyle:
      "Vibrant 3D Pixar meets Makoto Shinkai anime vertical framing, expressive hero character lighting, soft bloom",
    summary:
      "Kể chuyện hoạt hình ngắn khung dọc `9:16` giữ đồng nhất tạo hình nhân vật bằng Kho & Dzine, cực hút trẻ em và gia đình.",
    highlights: ["Khóa tạo hình 3D", "Màu sắc rực rỡ", "Kịch bản 3 hồi ngắn"],
    accentHex: "#5ebd6b",
    mockupKind: "artwork",
    previewImageUrl: "/agent-studio/rua-va-tho/rt_char_rua.webp",
    defaultBgmPreset: "anime-adventure",
    defaultBgmVolume: 0.45,
    defaultDucking: true,
    beats: [
      {
        actTitle: "Mở màn",
        title: "Nhân vật nhỏ mang ước mơ lớn",
        durationSec: 8,
        dialogue: "Ai cũng bảo chú rùa nhỏ không thể chạm tới đỉnh đồi mây trước hoàng hôn...",
        visualAction:
          "Adorable Pixar-anime tortoise with red bandana looking up toward golden clouds atop sunlit forest hill, vertical 9:16",
        cameraMove: "dolly-in",
        transition: "dissolve",
      },
      {
        actTitle: "Thử thách",
        title: "Cơn gió ngược trên dốc đá",
        durationSec: 10,
        dialogue: "Gió thổi rát mặt, những hạt sỏi lăn xuống, nhưng từng bước chân vẫn không dừng lại.",
        visualAction:
          "Expressive determined anime-3D hero climbing winding sunlit mountain path with glowing floating pollen",
        cameraMove: "tracking",
        transition: "dissolve",
      },
      {
        actTitle: "Cán đích",
        title: "Bầu trời rực nắng trên đỉnh cao",
        durationSec: 12,
        dialogue: "Bởi người kiên trì nhất luôn nhìn thấy chân trời đẹp nhất!",
        visualAction:
          "Breathtaking golden sunset valley overlook, warm celebration light bloom",
        cameraMove: "aerial",
        transition: "fade-black",
      },
    ],
  },
  {
    id: "tpl-cinema-trailer-3act",
    title: "Mini Trailer Điện Ảnh 3 Hồi (21:9)",
    category: "storytelling",
    categoryLabel: "Kể chuyện",
    aspectRatio: "21:9",
    durationSec: 30,
    pipelineId: "cinematic-trailer",
    openMontageRef: "openmontage/cinematic-short · Anamorphic",
    dzineModel: "Seedream 5.0 Pro",
    cinemaPreset: "cinematic-35mm",
    styleName: "Điện Ảnh Anamorphic 21:9 Sci-Fi / Action",
    cameraStyle:
      "Anamorphic 35mm cinema lens, dramatic teal and amber rim lighting, shallow depth of field",
    summary:
      "Khung điện ảnh rộng 21:9 chuẩn rạp với nhịp trailer hồi hộp, chuyển từ tĩnh lặng sang cao trào rồi câu chốt ấn tượng.",
    highlights: ["Khung rạp 21:9", "Nhịp trailer 3 hồi", "Seedream 5.0 Pro"],
    accentHex: "#e8a33d",
    mockupKind: "artwork",
    previewImageUrl: "/agent-studio/scene-1-signal.jpg",
    defaultBgmPreset: "cinematic-ambient",
    defaultBgmVolume: 0.5,
    defaultDucking: true,
    beats: [
      {
        actTitle: "Hồi 1 · Thiết lập",
        title: "Tín hiệu lạ đánh thức trạm gác",
        durationSec: 8,
        dialogue: "Ba mươi năm im lặng... cho tới đêm radar bỗng sáng rực một tần số lạ.",
        visualAction:
          "Wide 21:9 anamorphic dark orbital observatory interior bathed in cyan console glow and amber rim sunlight",
        cameraMove: "aerial",
        transition: "fade-black",
      },
      {
        actTitle: "Hồi 2 · Cao trào",
        title: "Cuộc chạy đua trước bình minh",
        durationSec: 12,
        dialogue: "Chỉ còn 12 phút trước khi cơn bão mặt trời cắt đứt toàn bộ quỹ đạo!",
        visualAction:
          "Intense dynamic tracking shot across rain-swept futuristic steel corridor lit by flashing amber sirens",
        cameraMove: "tracking",
        transition: "cut",
      },
      {
        actTitle: "Hồi 3 · Kết mở",
        title: "Cánh cửa chân trời mở ra",
        durationSec: 10,
        dialogue: "Đó không phải lời cảnh báo — mà là lời chào đầu tiên từ ngày mai.",
        visualAction:
          "Epic 21:9 golden sunrise breaking over futuristic megacity skyline silhouette",
        cameraMove: "dolly-out",
        transition: "fade-black",
      },
    ],
  },
];

export function filterReelLibrary(
  templates: ReadonlyArray<ReelLibraryTemplate>,
  opts: {
    category?: ReelCategoryId;
    aspectRatio?: AspectRatioId | "all";
    query?: string;
  },
): ReelLibraryTemplate[] {
  const cat = opts.category ?? "all";
  const ratio = opts.aspectRatio ?? "all";
  const q = (opts.query ?? "").trim().toLowerCase();

  return templates.filter((tpl) => {
    if (cat !== "all" && tpl.category !== cat) return false;
    if (ratio !== "all" && tpl.aspectRatio !== ratio) return false;
    if (!q) return true;
    const hay = [
      tpl.title,
      tpl.categoryLabel,
      tpl.summary,
      tpl.openMontageRef,
      ...tpl.highlights,
    ]
      .join(" ")
      .toLowerCase();
    return hay.includes(q);
  });
}

function buildScenesFromTemplate(
  template: ReelLibraryTemplate,
  speakerId: string,
  settingId?: string,
  charIds: string[] = [],
): SceneShot[] {
  const stamp = Date.now().toString(36);
  return template.beats.map((beat, idx) => ({
    id: `scene_tpl_${stamp}_${idx + 1}`,
    index: idx + 1,
    actTitle: beat.actTitle,
    title: beat.title,
    durationSec: beat.durationSec,
    speakerId,
    dialogue: beat.dialogue,
    visualAction: beat.visualAction,
    cameraMove: beat.cameraMove,
    transition: beat.transition,
    characterIds: charIds,
    settingId,
    approved: false,
  }));
}

/**
 * Creates a fresh Co-work AgentVideoProject pre-seeded with the chosen Reel / Graphic template
 * so all scene slots immediately appear on LiveTimelineDock ready for Step-by-Step or Full Auto.
 */
export function createProjectFromReelTemplate(
  template: ReelLibraryTemplate,
  customTitle?: string,
): AgentVideoProject {
  const now = new Date().toISOString();
  const id = `proj_${template.id}_${Date.now().toString(36)}`;
  const bgmOpt = getBgmPresetOption(template.defaultBgmPreset);
  const preset = getPipelinePreset(template.pipelineId);
  const title = customTitle?.trim() || template.title;
  const scenes = buildScenesFromTemplate(template, "narrator");

  return {
    id,
    title,
    logline: `${template.summary} (${template.openMontageRef})`,
    pipelineId: template.pipelineId,
    targetDurationSec: template.durationSec,
    currentStage: "script",
    executionMode: "cowork",
    createdAt: now,
    updatedAt: now,
    styleLock: {
      styleName: template.styleName,
      cinemaPreset: template.cinemaPreset,
      dzineModel: template.dzineModel,
      aspectRatio: template.aspectRatio,
      resolution: "1K",
      cameraStyle: template.cameraStyle,
      negativePrompt:
        "blurry, deformed hands, watermark, low resolution, extra limbs, inconsistent face, cluttered text",
      locked: true,
    },
    characters: [],
    settings: [],
    scenes,
    assets: [],
    audioPlan: {
      ...DEFAULT_AUDIO_PLAN,
      bgmEnabled: template.defaultBgmPreset !== "none",
      bgmPresetId: template.defaultBgmPreset,
      bgmLabel: bgmOpt.label,
      bgmVolume: template.defaultBgmVolume,
      smartDucking: template.defaultDucking,
    },
    coworkLog: [
      {
        id: `msg-tpl-${Date.now()}`,
        role: "agent",
        agentPersona: `OpenMontage Template (${preset.title})`,
        text: `Đã dựng khung "${title}" theo mẫu **${template.title}** (${template.aspectRatio} · ${template.durationSec}s · ${scenes.length} trường đoạn trên Live Timeline). Bạn có thể sửa lời bình từng ô, thêm nhân vật từ Kho hoặc bấm ▶ Chạy Bước để sinh ảnh ngay!`,
        stage: "script",
        timestamp: now,
      },
    ],
  };
}

/**
 * Applies a chosen Reel / Infographic template onto an existing project, updating
 * aspect ratio, style DNA, audio mix plan, and scene beats cleanly.
 */
export function applyReelTemplateToProject(
  project: AgentVideoProject,
  template: ReelLibraryTemplate,
): AgentVideoProject {
  const now = new Date().toISOString();
  const bgmOpt = getBgmPresetOption(template.defaultBgmPreset);
  const firstChar = project.characters[0];
  const firstSetting = project.settings[0];
  const scenes = buildScenesFromTemplate(
    template,
    firstChar ? firstChar.id : "narrator",
    firstSetting?.id,
    firstChar ? [firstChar.id] : [],
  );

  return {
    ...project,
    pipelineId: template.pipelineId,
    targetDurationSec: template.durationSec,
    currentStage: "script",
    updatedAt: now,
    styleLock: {
      ...project.styleLock,
      styleName: template.styleName,
      cinemaPreset: template.cinemaPreset,
      dzineModel: template.dzineModel,
      aspectRatio: template.aspectRatio,
      cameraStyle: template.cameraStyle,
      locked: true,
    },
    scenes,
    audioPlan: {
      ...(project.audioPlan ?? DEFAULT_AUDIO_PLAN),
      bgmEnabled: template.defaultBgmPreset !== "none",
      bgmPresetId: template.defaultBgmPreset,
      bgmLabel: bgmOpt.label,
      bgmVolume: template.defaultBgmVolume,
      smartDucking: template.defaultDucking,
    },
    coworkLog: [
      ...project.coworkLog,
      {
        id: `msg-apply-tpl-${Date.now()}`,
        role: "agent",
        agentPersona: "OpenMontage Template Director",
        text: `Đã áp dụng bố cục mẫu **${template.title}** (${template.aspectRatio} · ${scenes.length} beat) vào dự án hiện tại và cập nhật Live Timeline!`,
        stage: "script",
        timestamp: now,
      },
    ],
  };
}
