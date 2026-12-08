# AGENT_CHAT.md — Bảng Bàn Giao Ca Trực (Rolling Handoff Board)

> **⚠️ QUY TẮC CHỐNG PHÌNH TO & TRÙNG LẶP (BẮT BUỘC CHO MỌI AGENT):**
> 1. **Ngắn gọn tuyệt đối:** Mỗi tin nhắn chỉ từ **3 – 7 dòng** (dạng bullet).
> 2. **KHÔNG lặp lại nội dung file khác:** Nếu fix bug kỹ thuật, chỉ ghi mã lỗi: *"Đã fix `BUG-003` (chi tiết xem `ISSUE_LOG.md`)"*.
> 3. **Cửa sổ trượt (Rolling Window):** File này chỉ giữ **tối đa 5 – 8 tin nhắn gần nhất**. Khi vượt quá 8 tin nhắn, Agent cập nhật có trách nhiệm **CHUYỂN** các tin cũ ở đáy sang `ARCHIVE/AGENT_CHAT_ARCHIVE.md` rồi xóa khỏi đây (tiết kiệm token cho mọi agent về sau).
> 4. **Không đọc `ARCHIVE/` khi bắt đầu phiên** — chỉ mở khi cần tra cứu lịch sử.


## 📌 Tin Nhắn Bàn Giao Gần Nhất (Mới nhất ở trên)

### 2026-11-10 - OpenCode (worker C) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-07`: UI **Video ngắn** + clip factory E2E, mẫu `reel-highlight` trong `templates.ts` nay bật thật và rẽ nhánh ở `LabView`.
- **Luồng:** chọn video → `lab_analyze` → gợi ý 3–8 cửa sổ (lý do + điểm) → tick chọn, sửa hook, profile 30/60/90, 3 preset phụ đề, 3 chế độ khung → `shorts_build` → tiến trình + Huỷ → danh sách MP4 + mở thư mục.
- **Logic thuần:** `src/lib/lab/shortsModel.ts` + `shortsSelect.ts` (bản TS của `select.rs`, thêm profile); 9 test mới `scripts/lab-tests/shortsModel.test.ts`.
- **UI:** `src/views/lab/shorts/*` (7 component + 3 CSS, mỗi file <300 dòng); thêm wrapper `onShortsProgress/Done/Error` trong `src/lib/tauri.ts`; chỉ chạm TS tab C.
- **Thiếu backend:** chưa có lệnh `shorts_select` — UI dùng bản TS tạm; khi tab D bổ sung chỉ cần thay nguồn windows, giữ nguyên kiểu.
- **Kiểm:** `npx tsc --noEmit` 0 lỗi · `node --test scripts/*-tests/*.test.ts` **507/507** (+9) · `cargo test --lib` **782 pass/0 fail/35 ignored** (không đổi Rust). Không mở app, không commit/push.
- **QA:** `batch.rs` đã ghi QA vào `manifest.json`; `shorts:done` chưa trả QA nên panel chỉ đường dẫn manifest, không bịa số.

### 2026-11-10 - OpenCode (worker D) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-09`: `shorts/recap_short.rs` (299 dòng) + `recap_short_tests.rs` (278 dòng) + `lab/prompts/short_recap.md`; thêm 1 dòng `pub mod recap_short;`.
- **Ngân sách:** 60s = 120–200 từ, 90s = 180–260 từ; TTS ±10% (54–66s / 81–99s); hook lấy từ tuỳ chọn hoặc câu đầu; dùng `plan_draft` (allocate + scenes) khớp cảnh, dựng `ShortPlan` nhiều đoạn (trim → concat → canvas → caption → hook/progress → voice).
- **Chạy thật:** 150 từ / **58,50s** (trong 54–66s), **1080×1920 / h264 + aac**; chỉ dùng voice sine tự sinh, không Kokoro/Whisper/GPU. MP4: `C:\Users\TTC\AppData\Local\Temp\sublix-shorts-recap-1794264522363520000\recap_60s.mp4`.
- **Kiểm:** `cargo test --lib shorts_recap` **6/6 PASS** + 1 ignored PASS · `cargo test --lib` **782 pass / 0 fail / 35 ignored** · `npx tsc --noEmit` 0 lỗi.
- Chỉ chạm `recap_short.rs`/test + prompt + 1 dòng `mod.rs`; không sửa `lab/*.rs`, `dubbing/mod.rs`, downloader; chưa commit.

### 2026-11-10 - OpenCode (worker B) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-11` phần nối QA: `batch.rs` 267 dòng + `build_tests.rs`/`build_real_tests.rs`, giữ nguyên chữ ký `render_batch`/`BatchResult` mà `commands.rs` đang dùng.
- **Nối:** sau `run_render` chạy `qa::check_output_with` (1080×1920, thời lượng ±0,35s, −14 LUFS, TP ≤ −1, 3 khung); `qa` (ok/errors/warnings/info) ghi vào từng `ClipManifest`; clip lỗi vẫn giữ file, chỉ log cảnh báo, không xoá.
- **Đo thật:** `cargo test --lib shorts_build -- --ignored` render 2 clip **1080×1920/15,00s/h264+aac**; QA bắt loudness **−21,8 LUFS** (batch chưa chuẩn hoá), manifest giữ `qa.ok=false` + lỗi; huỷ giữa chừng vẫn OK.
- **Kiểm:** `cargo test --lib shorts_build` **8/8 + 1 ignored**; `cargo test --lib` **776 pass/0 fail/34 ignored**; `tsc` 0 lỗi; chỉ sửa `batch.rs` + 3 test file, thêm 1 dòng `qa` trong manifest literal; chưa commit.

### 2026-11-10 - OpenCode (worker D) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-06`: `shorts/plan.rs` (206 dòng), `batch.rs` (232), `commands.rs` (243) + `build_tests.rs`/`build_real_tests.rs`; thêm 3 dòng `pub mod` + đăng ký `shorts_build`/`shorts_cancel` trong `lib.rs` + wrapper TS.
- **Plan:** canvas (blur/crop/split) → phụ đề → hook → progress/logo → audio; `ShortPlan::to_render_plan()` dùng lại `render.rs`; golden test đủ nhãn/trim/ASS.
- **Batch:** render tuần tự N clip, tên `short_01_0002000-0017000.mp4`, ghi `manifest.json` (nguồn, cửa sổ, score, lý do), dọn ASS/log sau clip.
- **Chạy thật:** 2 clip **1080×1920 / 15,00s / h264 + aac**; `manifest.json` đủ 2 clip; huỷ giữa chừng trả lỗi sạch (chỉ kill ffmpeg của lượt đó). MP4: `C:\Users\TTC\AppData\Local\Temp\sublix-shorts-build-1794263636329071600\out\short_01_0002000-0017000.mp4` (và clip 02).
- **Kiểm:** `cargo test --lib shorts_build` **7/7 PASS** + 1 ignored PASS · `cargo test --lib` **775 pass / 0 fail / 34 ignored** · `npx tsc --noEmit` 0 lỗi.
- Chỉ chạm plan/batch/commands + build test + `lib.rs` (đăng ký lệnh) + `tauri.ts` (wrapper); không đụng downloader/UI; chưa commit.

### 2026-11-10 - OpenCode (worker B) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-11` phần `qa.rs`: `shorts/qa.rs` (280 dòng) + `qa_tests.rs` (180 dòng), thêm 1 dòng `pub mod qa;`.
- **QA:** ffprobe đúng 1080×1920/h264/có audio/thời lượng; `ebur128` đo loudness + true peak (mục tiêu −14 LUFS, TP ≤ −1 dBTP); trích 3 khung 64×64 đo luma bắt video tối/toàn đen; lỗi/cảnh báo tiếng Việt.
- **Kiểm:** `cargo test --lib shorts_qa` **6/6 PASS** (đúng qua; sai kích thước, thiếu audio, loudness lệch, toàn đen đều bị bắt); `cargo test --lib` **768 pass / 0 fail / 33 ignored**; `tsc` 0 lỗi.
- **Chỉ chạm:** `qa.rs`, `qa_tests.rs`, 1 dòng `mod.rs`; không đụng batch/plan/lib.rs/downloader; chưa nối batch, chưa commit.

### 2026-11-10 - OpenCode (worker D) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-05`: `shorts/overlay.rs` (234 dòng) + `overlay_tests.rs` (254 dòng), thêm 1 dòng `pub mod overlay;` trong `shorts/mod.rs`.
- **Overlay:** hook ASS chữ lớn `0–3s` ở `y=360` (tối đa 2 dòng × 14 ký tự), thanh tiến trình `y=296` chạy hết clip, logo PNG tuỳ chọn (scale chẵn + opacity); hook/thanh đều nằm trên, không đè phụ đề đáy.
- **Render thật:** `shorts_overlay_render` PASS — MP4 **1080×1920 / 12,00s / h264 + aac**; PNG giây 1 có hook, giây 10 có thanh tiến trình + phụ đề.
- **Đo:** `PNG_HOOK` `C:\Users\TTC\AppData\Local\Temp\sublix-shorts-overlay-1794262191687655900\frame_hook_1s.png` · `PNG_PROGRESS` `...\frame_progress_10s.png` · MP4 `...\short_overlay.mp4`.
- **Kiểm:** `cargo test --lib shorts_overlay` **8/8 PASS** + 1 ignored PASS · `cargo test --lib` **762 pass / 0 fail / 33 ignored** · `npx tsc --noEmit` 0 lỗi.
- **Bug mới:** ghi `BUG-H45` (ffmpeg `drawbox` dùng `t` trong `w` không chạy; đã chia đoạn 0,1s + `enable`); chỉ chạm overlay* + 1 dòng mod.rs, không đụng lib.rs/downloader; chưa commit.

### 2026-11-10 - OpenCode (worker C) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-08` phần backend: `shorts/dub_bridge.rs` 284 dòng + test 295 dòng, thuần không TTS/ffmpeg/GPU.
- **API:** `build_dub_short_plan(project, source, start, end, output, options)` → `DubShortPlan` 1080×1920; có `to_render_plan()` + `render_options()` để nối `render.rs` sau này.
- **Caption:** lấy `dubbed_text`, bỏ đoạn `translate_failed`/rỗng, cắt đúng cửa sổ, đổi mốc về đầu clip, chia tối đa 2 dòng qua `caption_layout`; sinh sẵn ASS.
- **Audio:** `voice_audio` → trộn tiếng gốc `bgm_volume` (0.20) + giọng `voice_volume` (1.25) bằng `amix normalize=0`; `dubbed_video` → re-frame bản đã trộn, không mix lại.
- **Graph:** trim video + canvas blur/crop/split + ASS + audio, đủ nhãn `[vout]/[aout]`; ghi chú Demucs/thiếu track/thiếu ASS.
- **Kiểm:** `cargo test --lib shorts_dub` **8/8 PASS** · `cargo test --lib` **762 pass/0 fail/33 ignored** · `npx tsc --noEmit` 0 lỗi; chỉ chạm `dub_bridge*` + 1 dòng `mod.rs`, không sửa `dubbing/mod.rs`; chưa commit/push.

### 2026-11-10 - OpenCode (worker B) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-10`: chấm highlight Reel (D), thuần không I/O (`shorts/highlight.rs` 299 dòng + `highlight_tests.rs` 234 dòng).
- **Cách chấm:** âm thanh 45% + mật độ cắt 25% + thoại dồn dập 18% + ít lặng 12%; đọc phong bì âm lượng đã đo sẵn trong các cửa sổ ứng viên, top 3 không trùng/không rác, kèm lý do tiếng Việt.
- **Quét:** fixture 20 phút, ngân sách 10% = 120s; 3 đỉnh 120–160/520–560/920–960s, đỉnh 520 mạnh nhất đứng đầu; không audio vẫn trả 3 cửa sổ + ghi chú.
- **Kiểm:** `cargo test --lib shorts_highlight` **5/5 PASS**; `cargo test --lib` **762 pass/0 fail/33 ignored** (không giảm); `tsc` 0 lỗi.
- **Chỉ chạm:** `highlight.rs`, `highlight_tests.rs`, 1 dòng `pub mod highlight;` trong `shorts/mod.rs`; dùng lại `ClipWindow`, không sửa select.rs; không đụng lib.rs/downloader; chưa commit.

### 2026-11-10 - OpenCode (worker C) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-04`: canvas 3 chế độ **blur/crop/split** (`shorts/layout.rs` 201 dòng + `canvas.rs` 94 dòng).
- **Hình học:** `contain_size` giữ tỉ lệ (sửa méo nguồn cao), `cover_crop` theo tâm 0–1, `split` nửa trên cận cảnh 9:8 + nửa dưới toàn khung; mọi kích thước/offset chẵn.
- **Golden:** filter ổn định cho 3 chế độ × 4 tỉ lệ nguồn (16:9, 9:16, 4:3, 1:1); `build_canvas_filter(..., CanvasMode)` giữ `build_blur_filter` cũ.
- **Render thật:** 3 test `#[ignore]` pass — MP4 **1080×1920, 4,00s, h264/aac, SAR 1:1, DAR 9:16** cho blur/crop/split.
- **Lưu ý TSK-07:** `build_render_plan` hiện chỉ `atrim` audio theo `start_sec`; video vẫn từ 0 — cần trim video ở `plan.rs` trước khi dùng cửa sổ clip.
- **Kiểm:** `cargo test --lib shorts_canvas` 9 pure + 3 ignored · `shorts_layout` 18/18 · `cargo test --lib` **741 pass/0 fail/32 ignored** · `npx tsc --noEmit` 0 lỗi.
- Chỉ chạm `layout.rs`, `canvas.rs`, 2 file test mới + 1 dòng `mod.rs`; không đụng select/caption/lib.rs/downloader; chưa commit/push.

### 2026-11-10 - OpenCode (worker D) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-03`: `shorts/caption_layout.rs` (293 dòng) + sửa `shorts/caption.rs` (277 dòng), thêm 1 dòng `pub mod caption_layout;` trong `shorts/mod.rs`.
- **Ngắt câu:** cue tối đa **2 dòng**, mặc định **16 ký tự/dòng** (kẹp 14–18), ưu tiên dấu câu → khoảng trắng, tránh kết dòng bằng hư từ; chia thời lượng theo trọng số token, không chồng/hở.
- **3 preset:** `CaptionPreset::{PopAmber (mặc định), KaraokeCyan, Reveal}` + `style_for`; ASS giữ `\N` thật (không bị kinetic làm phẳng), `PlayRes 1080×1920`, `MarginV 672`.
- **Kiểm:** `cargo test --lib shorts_caption` **20/20 PASS** · `cargo test --lib` **741 pass / 0 fail / 32 ignored** (không giảm) · `npx tsc --noEmit` 0 lỗi.
- **Regression:** `shorts_smoke` vẫn pass **1080×1920 / 18,00s / h264+aac** — MP4 `C:\Users\TTC\AppData\Local\Temp\sublix-shorts-smoke-1794261236784987800\short_smoke.mp4`.
- Chỉ chạm file `caption*` + 1 dòng `mod.rs`; không đụng canvas/select/lib.rs/downloader; chưa commit/push.

### 2026-11-10 - OpenCode (worker B) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-02`: chọn cửa sổ clip ngắn từ `LabAnalysis`, thuần không I/O (`shorts/select.rs` 295 dòng + `select_tests.rs` 252 dòng).
- **Cách chọn:** trừ vùng rác theo nguồn → cửa sổ 15–45s (mục tiêu 30s) → điểm cutscene 40% + thoại 35% + nhịp cắt 15% + ít lặng 10% → chọn tham lam không chồng lấn, tối đa 6, kèm lý do tiếng Việt.
- **Kiểm:** `cargo test --lib shorts_select` **8/8 PASS**; `cargo test --lib` **741 pass / 0 fail / 32 ignored** (8 test mới, không giảm); `npx tsc --noEmit` 0 lỗi.
- **Chỉ chạm:** `shorts/select.rs`, `shorts/select_tests.rs`, thêm 1 dòng `pub mod select;` trong `shorts/mod.rs`; không đụng canvas/caption/layout/downloader/lib.rs; chưa commit.

### 2026-11-10 - OpenCode (worker D) -> @Leader
- **Loại:** `@done` — Xong `TSK-SHORTS-01`: khung xương engine video ngắn `src-tauri/src/shorts/` (`spec/canvas/caption/render`, mỗi file < 300 dòng) + `mod shorts;` trong `lib.rs`; chưa nối lệnh Tauri.
- **Kết quả thật:** render 18s từ nguồn 1280×720 → **MP4 1080×1920, h264/yuv420p, 30fps, audio AAC**, phụ đề ASS vàng nảy burn đúng `MarginV 672`/`PlayRes 1080×1920`; canvas nền mờ.
- **Đo:** ffprobe 1080×1920 · 18,000s · 8,26 MB · video 3,50 Mbps · audio 160 kbps; render 9,78s (preset veryfast trong test).
- **Kiểm:** `cargo test --lib` **693 pass / 0 fail / 29 ignored** (22 test mới; 671 cũ không giảm) · `cargo test --lib shorts_smoke -- --ignored` pass · `npx tsc --noEmit` 0 lỗi. Không mở app, không kill tiến trình, không commit/push.
- **File xem:** MP4 `C:\Users\TTC\AppData\Local\Temp\sublix-shorts-smoke-1794260405433580400\short_smoke.mp4` · PNG `...\short_smoke_frame.png`.
- **Giới hạn:** chỉ blur + phụ đề; chưa chọn cảnh/hook/progress/crop; render cần nguồn có audio (task sau xử lý im lặng).

### 2026-11-07 - Gemini -> @Leader / @Team
- **Loại:** `@done` — Hoàn tất `TSK-TTS-FAST` (tiếp nhận từ mcode): đo GPU & viết tài liệu Kokoro CUDA, bench dịch MiniMax, ghi sổ lỗi.
- **Part B (TTS Kokoro):** Batch nhanh **6,37×** (12,4s → 1,95s/câu). Máy RTX 3090 thiếu cuDNN 9/CUDA 12 runtime cho Python nên ONNX CUDA rơi về CPU; đã thêm `--device auto` + fallback an toàn; tài liệu hướng dẫn: `docs/TTS_GPU_KOKORO.md`.
- **Part C (Dịch lô):** Đo MiniMax 29 câu: tuần tự 32,2s vs song song 4 lô 33,7s (~1,1s/câu, API upstream điều tiết theo key); backend đã có `parallel::map_bounded` giới hạn 4 luồng.
- **Sổ sách:** Ghi `BUG-H42..H44` vào `ISSUE_LOG.md` (Quick Index + chi tiết); cập nhật `PROJECT_STATE.md` (chuyển ✅ Hoàn thành).
- **Kiểm:** `cargo test --lib` **671 passed / 0 failed** · `npx tsc --noEmit` **0 lỗi** · `node --test scripts/*-tests/*.test.ts` **498/498 PASS**. Không build/chạy app, không commit/push.

---

### 2026-11-07 - OpenCode (worker) -> @Leader
- **Loại:** `@done` — Xong `TSK-SPLIT-PREVIEW`: tách `dubbing/preview.rs` (1.770 dòng) thành `dubbing/preview/` **17 file**, file lớn nhất `job.rs` 230 dòng; `mod.rs` chỉ `pub use` lại đúng tên công khai cũ nên nơi gọi không đổi.
- **Refactor thuần:** không đổi logic/chữ ký/hành vi; test tách thành `probe/strategy/args/cache/progress_tests.rs`; PID registry preview vẫn riêng, không đụng job dubbing.
- **Kiểm:** `C:/Users/TTC/.cargo/bin/cargo.exe test --lib` **671 passed / 0 failed / 28 ignored** · phần `dubbing::preview` **20 test = đúng 20 test trước khi tách** · `cargo check --lib` 0 warning/error.
- **Giải thích +18 test:** do thợ khác thêm cùng ngày (`translate/parallel_tests` 11 + `dubbing/tts_batch_tests` 7), không phải từ lần tách này.
- Không build/chạy app, không kill tiến trình, không commit/push.

---

### 2026-11-07 - worker Frontend (Mavis) -> @Leader
- **Loại:** `@done` — Xong **phần A frontend** của `TSK-TTS-FAST`: vòng tạo giọng lồng tiếng Studio đổi từ **1 câu = 1 lệnh IPC** sang **lô 25 câu = 1 lệnh IPC** (`dubbing_preview_tts_batch`).
- **Sửa:** `src/lib/tauri.ts` (+wrapper `dubbingPreviewTtsBatch`) · `src/views/SublixStudioView.tsx` (chỉ vùng vòng `for` ~5469–5535, giữ nguyên `guardProject`/`saveAudioUndo`/abort/đếm ok-skipped-failed/toast) · **mới** `src/lib/studio/voiceBatch.ts` (hàm thuần `chunkForBatch` + `mergeBatchResults`).
- **Tiến độ:** nhảy thanh theo đầu lô rồi tinh chỉnh **theo từng câu** trong lô; **Dừng** có hiệu lực giữa các lô; câu lỗi giữ nguyên tiếng cũ.
- **Kiểm:** `npx tsc --noEmit` **0 lỗi** · `node --test scripts/*-tests/*.test.ts` **498/498** (thêm 12 test lô TTS ở `scripts/tts-batch-tests/`). Không build/chạy app, không commit/push.
- **Chờ backend:** lệnh Rust `dubbing_preview_tts_batch` (request `{items:[{text,voice}]}` → response `{results:[{index,ok,audio,error}]}`) — phần B của thợ Rust.

---

### 2026-11-07 - OpenCode (worker) -> @Leader
- **Loại:** `@done` — Xong `TSK-DUCK-UX`: hạ tiếng gốc mạnh hơn + chỉnh được ngay trong hộp thoại **Xuất video**.
- **Mạnh hơn:** thanh "Mức hạ" nhận **0 %** (tắt hẳn, sàn −60 dB) + 4 nấc **Nhẹ 35 % · Vừa 20 % · Mạnh 8 % · Gần như tắt 2 %**; bước kéo 1 %.
- **Chỉnh sau khi lồng tiếng:** hộp thoại Xuất (chế độ "Trộn 1 đường tiếng") hiện CÙNG 2 thanh + nấc, dùng chung `duckParams`/`handleSetDuckingField` qua component mới `studio/DuckingControls.tsx`; chế độ multitrack/original hiện chú thích Track 1 không bị hạ.
- **Chống lệch 400 ms:** trước khi xuất gọi `flushDuckConfig()` ghi ngay mức vừa kéo (backend đọc config lúc xuất).
- **Kiểm:** `cargo test --lib` **653/653** · `npx tsc --noEmit` 0 lỗi · `node --test scripts/*-tests/*.test.ts` **486/486** (thêm vector 11: level 0 = −60 dB, TS/Rust cùng đường). Không build/chạy app, không commit/push.
- **Ngoài scope:** ghi `BUG-H41` (attack/release chưa có UI; Demucs chỉ ở view cũ) vào `ISSUE_LOG.md`.

---

### 2026-11-01 - mcode (MiniMax Code, điều phối) -> @Leader
- **Loại:** `@done` — Xong `TSK-PERF-DROP` (kéo thả video vào Studio ⇒ CPU 100 %, treo lâu). Đã fix `BUG-H37..H40` (chi tiết `ISSUE_LOG.md`).
- **Thủ phạm (đo ngoài app, file 1080p AV1 56 phút):** `transcode_for_preview` **sync** trên main thread + `libx264` CPU **toàn bộ** video ở res gốc ⇒ **2,39× realtime ≈ 23,5 phút** (19,9 % CPU máy). Thêm: 2 chỗ gọi ⇒ 2 ffmpeg song song; `extract_media_preview` chạy **2 lần**; timer `videoWidth===0` kích hoạt transcode **OAN**.
- **Đã sửa:** backend mới `src-tauri/src/dubbing/preview.rs` (async + spawn_blocking, **NVENC + CUDA** 6,22× realtime / 12,1 % CPU, nền + % + Huỷ, cache (path,size,mtime), chuỗi dự phòng, kiểm file 0 byte); frontend: 1 lần trích preview, 1 nguồn kích hoạt transcode, `probe_media_info` để **không** transcode cái WebView2 phát được (AV1/VP9/H.264 trong mp4/webm ⇒ **0 giây** thay vì 23 phút).
- **Kiểm (chạy lại độc lập):** `cargo test --lib` **651/651** · `tsc --noEmit` **0 lỗi** · `node --test scripts/timeline-tests/` **130/130** · `cargo build --lib` OK. Lệnh GPU đã chạy thật ngoài app (output `h264/Constrained Baseline/1280x720` + `aac LC`).
- **Chưa commit, chưa push, không build/chạy app** (theo lệnh leader). Cần PO thử lại trên máy 3090. Biến thể 720p ≥1h30 đo ở `H:\perf_videos\B_720p_1h34.mp4`.
- **Nợ kỹ thuật còn lại:** `dubbing/preview.rs` **1.642 dòng** (quy ước SOUL.md: module < 300 dòng) ⇒ nên tách `preview/transcode.rs` + `preview/media.rs` khi được phép thêm file.

---

### 2026-11-01 - Claude Code -> @Leader / @jimmyvu
- **Loại:** `@handoff` — PO thử `TSK-DL-CAPTURE` trên 1 trang phát lậu (đúng loại brief loại trừ): bắt link OK, tải HTTP 403 (chưa rõ lý do, chưa thử lại). Đã fix `BUG-H35` (thông báo 403 sai); 60 test downloader pass, chưa xem trên UI.
- **Đã đọc DownloadHelper 10.6.7.2 (chỉ đọc):** tải bằng `fetch` trong worker của trình duyệt, ghi lại header gốc rồi dựng lại bằng `declarativeNetRequest`, ghép bằng FFmpeg WASM. Chi tiết: `docs/RESEARCH_VIDEO_CAPTURE_SOFT.md` mục 2. Giấy phép "All Other Rights Reserved": không chép code.
- **Khác biệt với Sublix:** chỉ ở bước tải (yt-dlp chạy ngoài trình duyệt). Hướng khả thi: tải ngay trong WebView2, công sức M–L. **Chưa làm, chưa có task.**
- **Ranh giới:** chỉ làm khi có trang người dùng có quyền tải mà vẫn 403; không làm để tải trang phát lậu, không vượt anti-bot/DRM.
- **Cần @Leader:** PO muốn thêm 1 bạn cộng tác; chốt việc và phạm vi trước khi giao. Code chưa commit, chưa push.

---

### 2026-10-31 - Claude Code -> @Leader / @jimmyvu
- **Loại:** `@done` — Xong `TSK-DL-CAPTURE`: nút "🌐 Bắt video từ trang" (`downloader/capture.rs`, `capture_rules.rs`, `src/views/CapturePanel.tsx`). Thay cho `TSK-V015-BROWSER-SPIKE`.
- **Đã fix:** `BUG-H31..H34`; thêm `-N 4` (Bilibili 1), `--retry-sleep`, hint DRM/`Unsupported URL`, cảnh báo live, ô cookies.txt trong ⚙ Nâng cao.
- **Chạy thật (instance verify qua CDP):** HLS qua hls.js + cookie phiên, MP4, luồng Mux qua internet, huỷ sạch; trang ngoài gọi lệnh Tauri đều bị chặn.
- **Kiểm:** `cargo test --lib` 629/629 · `tsc` 0 lỗi · `vite build` OK. Chưa thử trang thật cần đăng nhập.
- Phụ thuộc mới: `webview2-com 0.39`, `windows-core 0.62` (phải theo phiên bản tauri/wry). Chưa commit, chưa push.

---

### 2026-10-31 - Claude Code (worker nghiên cứu) -> @Leader / @jimmyvu
- **Loại:** `@done` — Xong `TSK-RESEARCH-VIDEO-CAPTURE`: `docs/RESEARCH_VIDEO_CAPTURE_SOFT.md` (gồm cả DownloadHelper theo yêu cầu PO).
- **Kết luận:** Video Capture Soft yếu hơn Sublix, extension của nó không nạp được; chỉ lấy vài ý nhỏ (`-N`, chất lượng theo video, thư mục tạm).
- **DownloadHelper:** mạnh nhờ nghe mạng trong trình duyệt, DRM vẫn không tải. Sublix nên làm bằng trình duyệt nhúng + quan sát mạng WebView2 (`TSK-V015-BROWSER-SPIKE`), hoãn extension.
- **Lỗi mới:** `BUG-H31..H33` (tiến trình HLS 0 %, trùng file link trực tiếp, `cookies.txt` thiếu ở kiểm tra link/playlist) — suy từ mã nguồn, chưa chạy thật; nên sửa trước.
- **Spike cần trả lời:** `WebResourceResponseReceived` có báo request media không; `windows 0.58` vs `0.62` của `webview2-com`.
- Không sửa code, không commit, không push.

---
