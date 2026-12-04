# XUONG_AI_AGENT_STUDIO.md — Kiến trúc & Quy trình Vận hành Xưởng Phim AI Agent (OpenMontage × Dzine × Sublix)

> **Tài liệu ghi chú kỹ thuật dài hạn cho Team Sublix**  
> Cập nhật: `2026-11-23` · Chủ sở hữu thiết kế: **PO Anh Tuấn (`jimmyvu`)** · Triển khai: **Antigravity Swarm (`architect`, `ui-builder`)**

---

## 1. Mục tiêu & Tư duy thiết kế (AI-Agent-First)

Trước phiên bản này, Sublix tập trung vào **hậu kỳ cho video đã có sẵn** (Live Overlay, Studio lồng tiếng đa vai, Xưởng AI recap/reel từ video nguồn).  
**Xưởng Phim AI Agent (OpenMontage)** mở rộng Sublix theo hướng **AI-Agent-First Studio**: người dùng chỉ đóng vai **Đạo diễn cộng tác (Co-work Director)** — đưa ý tưởng, chọn phương án, duyệt chốt — còn các AI Agent đảm nhận:

1. **Chia theo từng Project độc lập**: mỗi project giữ trọn bộ ý tưởng, pipeline, khóa tạo hình, kịch bản, thư viện ảnh và lịch sử cộng tác.
2. **Khóa nhất quán (Project Lock Bible)**: khóa **Nhân vật** (ngoại hình, trang phục, Visual DNA, màu/giọng lồng tiếng, ảnh tham chiếu), **Bối cảnh** (ánh sáng, bảng màu, kiến trúc, ảnh tham chiếu) và **Phong cách/Camera** (model Dzine, cinema preset, tỷ lệ khung hình, negative prompt) để không bị lệch mặt/lệch bối cảnh giữa các trường đoạn.
3. **Biên dịch Prompt & Gọi Dzine tự động**: ghép tự động `[Style Lock] + [DNA Nhân vật đã khóa] + [DNA Bối cảnh đã khóa] + [Hành động & góc máy từng cảnh]`, truyền ảnh tham chiếu (`referenceImage` / `inputImage`) sang dịch vụ **Dzine Automation v2.0** (`http://127.0.0.1:8888`).
4. **Kho lưu trữ toàn cục (Global Vault)**: lưu trữ nhân vật, bối cảnh và phong cách dùng chung giữa nhiều dự án, hỗ trợ tìm kiếm, lọc tag, phóng to Lightbox, copy DNA và sinh cảnh mới 1-click.
5. **Cộng tác Agent trong app & Agent ngoài**: hỗ trợ chat `@NhânVật` / `@BốiCảnh` trong app và cầu nối Copy/Import JSON Patch cho các agent ngoài (`Antigravity`, `Claude Code`, `Cursor`, `OpenMontage CLI`).
6. **Nhập thẳng vào Sublix Studio Timeline**: ánh xạ 1-click sang `PersistedTab` (`Speakers` + `Segments` + `TimelineMarker`) để dùng tiếp pipeline TTS, phụ đề v0.14 và xuất video FFmpeg của Sublix.

---

## 2. Sơ đồ mã nguồn (`src/views/lab/agentStudio/` & `public/agent-studio/`)

| Thành phần | Vai trò chính | Ghi chú kỹ thuật |
| :--- | :--- | :--- |
| `src/views/lab/agentStudio/types.ts` | Định nghĩa toàn bộ domain types | `AgentVideoProject`, `CharacterLock`, `SettingLock`, `StyleLock`, `SceneShot`, `AssetTake`, `VaultItem` |
| `src/views/lab/agentStudio/openMontagePresets.ts` | 5 Pipeline lấy cảm hứng từ OpenMontage + Dzine models/presets | `cinematic-trailer`, `animated-short`, `documentary-explainer`, `product-showcase`, `vertical-reel` |
| `src/views/lab/agentStudio/promptCompiler.ts` | Biên dịch prompt từ Lock Bible + SVG preview fallback | Tôn trọng `customPromptOverride`, chọn `primaryReferencePath` theo thứ tự ưu tiên Lock |
| `src/views/lab/agentStudio/agentEngine.ts` | Logic AI Co-work Director thuần TS | `generateConceptProposals`, `autoGenerateProjectBible`, `autoGenerateScriptAndScenes`, `appendSceneWithReference`, `applyCoworkInstruction` (`@Mention`) |
| `src/views/lab/agentStudio/dzineClient.ts` | Client HTTP gọi `http://127.0.0.1:8888` | Timeout ngắn kiểm tra offline, `dryRun` mặc định an toàn, bắt buộc `maxCredits`, không auto-retry job lỗi/timeout |
| `src/views/lab/agentStudio/projectStore.ts` | Lưu/tải nhiều project (`sublix_ai_agent_projects_v1`) | Kèm dự án mẫu *"Tín Hiệu Từ Ngày Mai"* và cơ chế tự nâng cấp ảnh SVG cũ sang `.jpg` |
| `src/views/lab/agentStudio/vaultStore.ts` | Kho nhân vật/bối cảnh/phong cách (`sublix_ai_agent_vault_v1`) | Seed mặc định 7 mục `.jpg`, lọc theo loại/tag/từ khóa, chuyển đổi 2 chiều `Lock <-> VaultItem` |
| `src/views/lab/agentStudio/externalAgentBridge.ts` | Cầu nối cộng tác với Agent ngoài | `buildExternalAgentHandoffPrompt`, `parseExternalAgentPayload` (bóc ```` ```json ````), `applyExternalAgentPatch` |
| `src/views/lab/agentStudio/timelineMapper.ts` | Ánh xạ sang `PersistedTab` của Sublix Studio + export JSON | `makeStudioVirtualPath`, `mapAgentProjectToPersistedTab`, `exportOpenMontageProjectJson` |
| `src/views/lab/agentStudio/AgentStudioView.tsx` | Shell 3 cột + điều phối state Project / Vault / Lightbox | Chuyển qua lại giữa **Quy trình 6 bước** và **Kho (`VaultView`)**, mở `ExternalAgentModal` |
| `src/views/lab/agentStudio/CoworkAgentPanel.tsx` | Thanh cộng tác AI Director bên phải | Chip `@NhânVật`/`@BốiCảnh`, Auto-Flow, đề xuất bấm chọn, chat tiếng Việt |
| `src/views/lab/agentStudio/StageBrief.tsx` | Bước 1: Đề bài, thời lượng & 5 Pipeline OpenMontage | Hiển thị thumbnail pipeline + 3 hướng kịch bản do Agent đề xuất |
| `src/views/lab/agentStudio/StageLocks.tsx` | Bước 2: Project Lock Bible (Nhân vật / Bối cảnh / Style) | Hỗ trợ `Dry-Run` / `Dzine Live`, phóng to Lightbox, `Lưu vào Kho` / `Lấy từ Kho` |
| `src/views/lab/agentStudio/StageScript.tsx` | Bước 3: Kịch bản & Trường đoạn | Có ảnh thumbnail từng cảnh + avatar nhân vật/bối cảnh gắn khóa |
| `src/views/lab/agentStudio/StageAssets.tsx` | Bước 4: Prompt Studio & Thư viện Asset Dzine v2.0 | Hàng đợi batch không chặn, lọc asset theo loại, chọn take chính |
| `src/views/lab/agentStudio/StageStoryboard.tsx` | Bước 5: Storyboard Gate, Player Ken Burns & Video mẫu 30s | Trình chiếu nháp theo `cameraMove` + phụ đề live + video demo MP4 đã dựng thật |
| `src/views/lab/agentStudio/StageTimelineExport.tsx` | Bước 6: Kiểm tra & Nhập thẳng vào Studio Timeline | Preview 3 track (Giọng vai / Thoại / `TimelineMarker`) + nút đẩy sang `SublixStudioView` |
| `src/views/lab/agentStudio/VaultView.tsx` | Giao diện Kho lưu trữ & tái sử dụng tạo hình | Lightbox, tạo cảnh mới 1-click, xuất/nhập JSON |
| `src/views/lab/agentStudio/ExternalAgentModal.tsx` | Modal trao đổi 2 chiều với Agent ngoài | Tab Copy ngữ cảnh + Tab Dán/Preview JSON Patch |
| `src/views/lab/LabView.tsx` & `templates.ts` | Nối vào tab **Xưởng AI** trên `MasterTopbar` | Thanh chuyển chế độ: mặc định mở **Xưởng Phim AI Agent**, giữ nguyên **Mẫu Dựng Có Sẵn (Recap/Reel)** |
| `public/agent-studio/*` | Tài nguyên ảnh điện ảnh & video demo 30s | 8 ảnh `.jpg` sắc nét + `story30/` (5 ảnh tạo bởi Dzine) + `demo-story-30s.mp4` |

> **Ràng buộc an toàn:** Toàn bộ phần Xưởng Phim AI Agent nằm gọn trong `src/views/lab/agentStudio/`, `src/views/lab/LabView.tsx`, `src/views/lab/templates.ts` và `public/agent-studio/`. **Không** đụng tới `src-tauri/` hay `src/lib/tauri.ts`.

---

## 3. Quy trình vận hành Dzine Automation v2.0 & Khóa nhân vật

1. **Khởi động dịch vụ Dzine (`C:\AI Project\Dzine Automation`):**
   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass -File "C:\AI Project\Dzine Automation\.agents\skills\dzine-studio\scripts\ensure-dzine-service.ps1"
   ```
   *(Lưu ý khi chạy từ shell của AI Agent: tiến trình con `Start-Process` có thể bị đóng khi command kết thúc nếu không giữ daemon cho `node server.js`; nên khởi động `node server.js` ở tiến trình nền lâu dài trước rồi mới gọi `ensure-dzine-service.ps1` để nối Chrome `profiles/dzine-main`.)*
2. **Quy tắc an toàn credit trong app:**
   - Mọi nút tạo ảnh trong `StageLocks` và `StageAssets` mặc định đặt `dryRun: true` (`Dry-Run — Thử nghiệm miễn phí`).
   - Người dùng chủ động chuyển sang `Dzine Live` và đặt trần `maxCredits` trước khi bấm tạo thật.
   - `dzineClient.ts` kiểm tra `login.state === "logged_in"` hoặc `login.loggedIn === true`, gọi `POST /api/dzine/jobs` (HTTP 202), poll `GET /api/dzine/jobs/{id}`, **không** tự động retry nếu job `failed` hoặc `timeout`.
3. **Cách giữ đồng nhất nhân vật khi dựng nhiều cảnh:**
   - Truyền ảnh chân dung chuẩn của nhân vật (vd: `C:\AI Project\Sublix\public\agent-studio\char-minh-khoi.jpg`) vào đồng thời `referenceImage` và `inputImage` cùng mô tả DNA ngoại hình cố định (tuổi, khuôn mặt, kiểu tóc, trang phục, phù hiệu) và cùng `preset` (vd: `cinematic-35mm`).

---

## 4. Quy trình cộng tác với Agent Ngoài (`🔌 Agent Ngoài`)

Khi muốn nhờ Agent bên ngoài (**Antigravity, Claude Code, Cursor, OpenMontage CLI**) viết sâu kịch bản, mở rộng nhân vật hoặc gợi ý thêm trường đoạn:
1. Mở **`🔌 Agent Ngoài`** → Tab 1: nhập mục tiêu → bấm **`📋 Copy toàn bộ ngữ cảnh`** (đã đóng gói sẵn Lock Bible, danh sách cảnh, Kho Vault hiện có và JSON Schema chuẩn).
2. Dán ngữ cảnh cho Agent ngoài làm việc.
3. Copy phản hồi của Agent ngoài (kể cả bọc trong khối ```` ```json ... ``` ````) dán vào Tab 2 → kiểm tra badge xem trước (`+X nhân vật, +Y bối cảnh, +Z trường đoạn`) → bấm **`✨ Áp dụng vào Dự án & Kho`**.

---

## 5. Lệnh kiểm chứng tiêu chuẩn (sau mọi chỉnh sửa)

```powershell
# 1. Unit tests thuần TS (Node v24 native type-stripping)
node --test src/views/lab/agentStudio/__tests__/agentStudio.test.ts scripts/lab-tests/labModel.test.ts

# 2. Strict TypeScript & Vite production build
npx tsc --noEmit
npm run build
```

*Chú ý tương thích Node v24:* các file thuần logic trong `agentStudio/` (`types.ts`, `openMontagePresets.ts`, `promptCompiler.ts`, `agentEngine.ts`, `dzineClient.ts`, `projectStore.ts`, `vaultStore.ts`, `externalAgentBridge.ts`, `timelineMapper.ts`) phải dùng đuôi import `.ts` và **không** dùng `enum`, `namespace`, parameter properties hay decorator.

---

## 6. Lộ trình phát triển tiếp theo (Next Steps)

1. **Nối LLM thật vào `agentEngine.ts` (Tùy chọn theo Cài đặt Sublix):** Cho phép người dùng bật chế độ AI viết kịch bản/tư vấn trực tiếp bằng `MiniMax-M3` hoặc `Ollama` (qua Tauri command khi chạy app desktop) thay cho bộ khung tất định hiện tại, vẫn giữ fallback tức thì khi offline.
2. **Tạo giọng đọc Kokoro TTS & Render MP4 trực tiếp từ Storyboard Gate:** Tận dụng pipeline Kokoro + FFmpeg sẵn có trong Rust backend (`src-tauri/`) để bấm 1 nút là lồng tiếng các vai và ghép thành MP4 nháp ngay trong app.
3. **Đồng bộ Kho Vault ra đĩa (`%APPDATA%/com.sublix.desktop/vault/`):** Hiện Kho đang lưu ở `localStorage`; khi nối lưu file local qua Tauri sẽ chứa được ảnh gốc độ phân giải cao và chia sẻ trực tiếp cho OpenMontage CLI đọc từ ổ cứng.
4. **Hỗ trợ Dzine Video (`POST /api/dzine/video/jobs`):** Biến các khung hình ảnh đã duyệt ở Bước 5 thành video chuyển động thật (`Dzine Video V2` / `Seedance` / `MiniMax`) trước khi đẩy vào Studio Timeline.
