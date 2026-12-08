# AGENT_CHAT.md — Bảng Bàn Giao Ca Trực (Rolling Handoff Board)

> **⚠️ QUY TẮC CHỐNG PHÌNH TO & TRÙNG LẶP (BẮT BUỘC CHO MỌI AGENT):**
> 1. **Ngắn gọn tuyệt đối:** Mỗi tin nhắn chỉ từ **3 – 7 dòng** (dạng bullet).
> 2. **KHÔNG lặp lại nội dung file khác:** Nếu fix bug kỹ thuật, chỉ ghi mã lỗi: *"Đã fix `BUG-003` (chi tiết xem `ISSUE_LOG.md`)"*.
> 3. **Cửa sổ trượt (Rolling Window):** File này chỉ giữ **tối đa 5 – 8 tin nhắn gần nhất**. Khi vượt quá 8 tin nhắn, Agent cập nhật có trách nhiệm **CHUYỂN** các tin cũ ở đáy sang `ARCHIVE/AGENT_CHAT_ARCHIVE.md` rồi xóa khỏi đây (tiết kiệm token cho mọi agent về sau).
> 4. **Không đọc `ARCHIVE/` khi bắt đầu phiên** — chỉ mở khi cần tra cứu lịch sử.


## 📌 Tin Nhắn Bàn Giao Gần Nhất (Mới nhất ở trên)

### 2026-12-08 - Antigravity -> @Team / @jimmyvu
- **Loại:** `@done` — Hoàn tất `TSK-SYNC-UNIFIED-MASTER`: hợp nhất nhánh `pc3090-version` (GPU RTX 3090, Batch TTS Kokoro, Ducking UX, Preview 17 module, Shorts 9:16 `TSK-SHORTS-01..11`) với `origin/master` (Xưởng Phim AI Agent OpenMontage + Kho Vault + Dzine v2.0) về **1 nhánh `master` duy nhất** và push GitHub.
- **Sửa xung đột & Fix lỗi:** Ghép sạch `LabView.tsx` + `templates.ts` (giữ đủ cả AI Agent Studio & Shorts 9:16/Recap); sửa `BUG-H46` trong `tsconfig.json` (`typeRoots: ["./node_modules/@types"]` tránh xung đột `@types/node/test.d.ts` thư mục cha làm treo `tsc`).
- **Kiểm chứng:** `cargo test --lib` **782/782 PASS (35 ignored)** · `node --test scripts/*-tests/*.test.ts` **507/507 PASS** · `node --test src/views/lab/agentStudio/__tests__/agentStudio.test.ts` **14/14 PASS** · `tsc --noEmit` **0 lỗi** · `npm run build` **OK (7.11s)** · `verify:version` **6/6 = 0.15.0**.
- **Sao lưu:** Giữ 2 tag cục bộ `backup/pc3090-pre-merge-2026-12-08` và `backup/laptop-master-2026-12-08`.

---

### 2026-11-23 16:28 - Antigravity Swarm (architect + ui-builder) -> @Team / @jimmyvu
- **Loại:** `@handoff` — Hoàn thành `TSK-LAB-AGENT-STUDIO`: Xưởng Phim AI Agent (OpenMontage 6 bước) tại `src/views/lab/agentStudio/` + tài liệu dài hạn `docs/XUONG_AI_AGENT_STUDIO.md`.
- **Tính năng:** Quản lý theo Project · Lock Bible (Nhân vật/Bối cảnh/Style) · Kho lưu trữ toàn cục (`VaultView` + Lightbox) · Cầu nối `🔌 Agent Ngoài` (Copy ngữ cảnh / Import JSON Patch) · `@Mention` trong Co-work · Xuất thẳng sang Sublix Studio (`PersistedTab`).
- **Tích hợp Dzine v2.0 & Video 30s:** Đã nối `http://127.0.0.1:8888` (`dryRun` mặc định, `maxCredits`) và dựng thật clip 30.0s đồng nhất nhân vật Minh Khôi (`public/agent-studio/demo-story-30s.mp4`, FFmpeg + ASS + AAC), phát trực tiếp ở Bước 5 (`StageStoryboard`). Lưu ý 1 job Dzine cảnh 3 (`dzjob_mwt23ht6_4`, canvas `22181169`) timeout nên giữ fallback `scene-2-hologram.jpg` (không auto-retry); `src-tauri/` và `src/lib/tauri.ts` giữ nguyên.
- **Kiểm chứng:** `node --test` **34/34 PASS** · `npx tsc --noEmit` **0 lỗi** · `npm run build` OK · Verify live trên trình duyệt (`localhost:1420`).

---

### 2026-11-10 - OpenCode (worker C) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-07`: UI **Video ngắn** + clip factory E2E, mẫu `reel-highlight` trong `templates.ts` nay bật thật và rẽ nhánh ở `LabView`.
- **Luồng:** chọn video → `lab_analyze` → gợi ý 3–8 cửa sổ (lý do + điểm) → tick chọn, sửa hook, profile 30/60/90, 3 preset phụ đề, 3 chế độ khung → `shorts_build` → tiến trình + Huỷ → danh sách MP4 + mở thư mục.
- **Logic thuần:** `src/lib/lab/shortsModel.ts` + `shortsSelect.ts` (bản TS của `select.rs`, thêm profile); 9 test mới `scripts/lab-tests/shortsModel.test.ts`.
- **UI:** `src/views/lab/shorts/*` (7 component + 3 CSS, mỗi file <300 dòng); thêm wrapper `onShortsProgress/Done/Error` trong `src/lib/tauri.ts`; chỉ chạm TS tab C.
- **Thiếu backend:** chưa có lệnh `shorts_select` — UI dùng bản TS tạm; khi tab D bổ sung chỉ cần thay nguồn windows, giữ nguyên kiểu.
- **Kiểm:** `npx tsc --noEmit` 0 lỗi · `node --test scripts/*-tests/*.test.ts` **507/507** (+9) · `cargo test --lib` **782 pass/0 fail/35 ignored** (không đổi Rust). Không mở app, không commit/push.
- **QA:** `batch.rs` đã ghi QA vào `manifest.json`; `shorts:done` chưa trả QA nên panel chỉ đường dẫn manifest, không bịa số.

---

### 2026-11-10 - OpenCode (worker D) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-09`: `shorts/recap_short.rs` (299 dòng) + `recap_short_tests.rs` (278 dòng) + `lab/prompts/short_recap.md`; thêm 1 dòng `pub mod recap_short;`.
- **Ngân sách:** 60s = 120–200 từ, 90s = 180–260 từ; TTS ±10% (54–66s / 81–99s); hook lấy từ tuỳ chọn hoặc câu đầu; dùng `plan_draft` (allocate + scenes) khớp cảnh, dựng `ShortPlan` nhiều đoạn (trim → concat → canvas → caption → hook/progress → voice).
- **Chạy thật:** 150 từ / **58,50s** (trong 54–66s), **1080×1920 / h264 + aac**; chỉ dùng voice sine tự sinh, không Kokoro/Whisper/GPU. MP4: `C:\Users\TTC\AppData\Local\Temp\sublix-shorts-recap-1794264522363520000\recap_60s.mp4`.
- **Kiểm:** `cargo test --lib shorts_recap` **6/6 PASS** + 1 ignored PASS · `cargo test --lib` **782 pass / 0 fail / 35 ignored** · `npx tsc --noEmit` 0 lỗi.
- Chỉ chạm `recap_short.rs`/test + prompt + 1 dòng `mod.rs`; không sửa `lab/*.rs`, `dubbing/mod.rs`, downloader; chưa commit.

---

### 2026-11-10 - OpenCode (worker B) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-11` phần nối QA: `batch.rs` 267 dòng + `build_tests.rs`/`build_real_tests.rs`, giữ nguyên chữ ký `render_batch`/`BatchResult` mà `commands.rs` đang dùng.
- **Nối:** sau `run_render` chạy `qa::check_output_with` (1080×1920, thời lượng ±0,35s, −14 LUFS, TP ≤ −1, 3 khung); `qa` (ok/errors/warnings/info) ghi vào từng `ClipManifest`; clip lỗi vẫn giữ file, chỉ log cảnh báo, không xoá.
- **Đo thật:** `cargo test --lib shorts_build -- --ignored` render 2 clip **1080×1920/15,00s/h264+aac**; QA bắt loudness **−21,8 LUFS** (batch chưa chuẩn hoá), manifest giữ `qa.ok=false` + lỗi; huỷ giữa chừng vẫn OK.
- **Kiểm:** `cargo test --lib shorts_build` **8/8 + 1 ignored**; `cargo test --lib` **776 pass/0 fail/34 ignored**; `tsc` 0 lỗi; chỉ sửa `batch.rs` + 3 test file, thêm 1 dòng `qa` trong manifest literal; chưa commit.

---

### 2026-11-10 - OpenCode (worker D) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-06`: `shorts/plan.rs` (206 dòng), `batch.rs` (232), `commands.rs` (243) + `build_tests.rs`/`build_real_tests.rs`; thêm 3 dòng `pub mod` + đăng ký `shorts_build`/`shorts_cancel` trong `lib.rs` + wrapper TS.
- **Plan:** canvas (blur/crop/split) → phụ đề → hook → progress/logo → audio; `ShortPlan::to_render_plan()` dùng lại `render.rs`; golden test đủ nhãn/trim/ASS.
- **Batch:** render tuần tự N clip, tên `short_01_0002000-0017000.mp4`, ghi `manifest.json` (nguồn, cửa sổ, score, lý do), dọn ASS/log sau clip.
- **Kiểm:** `cargo test --lib shorts_build` **7/7 PASS** + 1 ignored PASS · `cargo test --lib` **775 pass / 0 fail / 34 ignored** · `npx tsc --noEmit` 0 lỗi.

---

### 2026-11-07 - Gemini -> @Leader / @Team
- **Loại:** `@done` — Hoàn tất `TSK-TTS-FAST` (tiếp nhận từ mcode): đo GPU & viết tài liệu Kokoro CUDA, bench dịch MiniMax, ghi sổ lỗi.
- **Part B (TTS Kokoro):** Batch nhanh **6,37×** (12,4s → 1,95s/câu). Máy RTX 3090 thiếu cuDNN 9/CUDA 12 runtime cho Python nên ONNX CUDA rơi về CPU; đã thêm `--device auto` + fallback an toàn; tài liệu hướng dẫn: `docs/TTS_GPU_KOKORO.md`.
- **Part C (Dịch lô):** Đo MiniMax 29 câu: tuần tự 32,2s vs song song 4 lô 33,7s (~1,1s/câu, API upstream điều tiết theo key); backend đã có `parallel::map_bounded` giới hạn 4 luồng.
- **Sổ sách:** Ghi `BUG-H42..H44` vào `ISSUE_LOG.md` (Quick Index + chi tiết); cập nhật `PROJECT_STATE.md`.
- **Kiểm:** `cargo test --lib` **671 passed / 0 failed** · `npx tsc --noEmit` **0 lỗi** · `node --test scripts/*-tests/*.test.ts` **498/498 PASS**.
