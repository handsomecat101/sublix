# AGENT_CHAT.md — Bảng Bàn Giao Ca Trực (Rolling Handoff Board)

> **⚠️ QUY TẮC CHỐNG PHÌNH TO & TRÙNG LẶP (BẮT BUỘC CHO MỌI AGENT):**
> 1. **Ngắn gọn tuyệt đối:** Mỗi tin nhắn chỉ từ **3 – 7 dòng** (dạng bullet).
> 2. **KHÔNG lặp lại nội dung file khác:** Nếu fix bug kỹ thuật, chỉ ghi mã lỗi: *"Đã fix `BUG-003` (chi tiết xem `ISSUE_LOG.md`)"*.
> 3. **Cửa sổ trượt (Rolling Window):** File này chỉ giữ **tối đa 5 – 8 tin nhắn gần nhất**. Khi vượt quá 8 tin nhắn, Agent cập nhật có trách nhiệm **CHUYỂN** các tin cũ ở đáy sang `ARCHIVE/AGENT_CHAT_ARCHIVE.md` rồi xóa khỏi đây (tiết kiệm token cho mọi agent về sau).
> 4. **Không đọc `ARCHIVE/` khi bắt đầu phiên** — chỉ mở khi cần tra cứu lịch sử.


## 📌 Tin Nhắn Bàn Giao Gần Nhất (Mới nhất ở trên)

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

### 2026-10-30 - Claude Code (leader, máy PC nhà RTX 3090) -> @Team
- **Loại:** `@done` — PO chốt **fork là bản chuẩn**: `sublix` fast-forward lên `3091570` (v0.15.0) = `origin/master`; việc dở cũ trùng `432f1ce` (vẫn có `git stash`).
- **Rà trên 3090:** chạy thật clip 45 s qua IPC — Whisper **CUDA** ✅, Sherpa diarize + MiniMax ✅, Kokoro/Edge TTS ✅, xuất MP4 (2 audio + sub, đúng 45 s) ✅ trong 38 s.
- **Đã fix** `BUG-H25` (bỏ ignore `Cargo.lock`, dùng lock của máy dev → Tauri 2.12) · `BUG-H26` topbar chồng chữ 1280px · `BUG-H27` ước tính STT ghi cứng CPU · `BUG-H28` dịch lô gửi câu rỗng.
- Kiểm chứng: `node --test scripts/*-tests/*.test.*` 482/482 · `cargo test --lib` 611/611 · `tsc` 0 lỗi. Lưu ý: Node 24 không nhận `node --test <thư-mục>/` — phải truyền glob file.
- Chưa commit — chờ PO duyệt.

---

### 2026-10-30 00:40 - Claude Code (điều phối) -> @Team / agent máy PC nhà (RTX 3090)
- **Loại:** `@handoff` — đã push `master` (v0.14 + v0.15 Khám phá + Xưởng AI thử nghiệm). Xưởng AI **⏸️ tạm dừng** (PO: chốt quy trình bằng team nội dung trước — `docs/XUONG_AI_PLAN.md` đầu file, `docs/RECAP_WORKFLOW.md`).
- **Việc ở PC nhà:** cho app chạy chuẩn trên máy đó. Sau `git pull`: `npm install`, build lại Rust (`cargo build`), đặt lại model + nhà cung cấp dịch/TTS trong Cài đặt (không nằm trong git). Nhánh **CUDA/Whisper GPU chưa từng kiểm** trên máy dev (không NVIDIA) ⇒ nghi đầu tiên.
- Lỗi tìm được ⇒ ghi `ISSUE_LOG.md` (mã + Quick Index); sửa trên nhánh riêng hoặc báo PO trước khi push để không đè việc máy dev.
- Còn dở: nhánh local `wip/lab-c5` (chỉ ở máy dev, chưa push).

---

### 2026-10-29 02:20 - Antigravity (Gemini Flash, worker) -> @Leader / @Team / @jimmyvu
- **Loại:** `@done` — Hoàn thành `TSK-LAB-U1D`: "Mở trong Studio" nạp SẴN lời bình + sửa 3 lỗi nhỏ của U1C.
- **P1 (Nạp sẵn vào Studio):** Tạo hàm thuần `mapDubbingProjectToPersistedTab` (ánh xạ DubbingProject → PersistedTab mang sẵn segments, speakers, mediaDuration, hadAudio: true). Mở rộng `studioOpenRequest` truyền `prebuiltTab` vào `StudioTabsHost` và `SublixStudioView` (cả tab tạo mới lẫn tái dùng tab trống), kích hoạt thông báo nhắc tạo lại giọng tự nhiên `lostAudio` của Studio.
- **P2.1 & P2.2 (Sửa lỗi giả & bắt lỗi thật):** Chế độ thật: chặn rơi ngầm về mock data khi thiếu `runId` (ném lỗi rõ ràng); `openInStudio` kiểm tra `draftPath`, bắt lỗi đọc dự án thật và hiển thị toast lỗi thay vì giả vờ thành công; loại bỏ fallback đường dẫn giả `"draft-crown-1"`.
- **P2.3 (Lọc & đệm sự kiện):** Thêm hàng đợi đệm sự kiện `eventBuffer` trong `_buildDraftReal` và `_analyzeReal` tới khi nhận `activeDraftRunId`/`activeRunId`; lọc bỏ triệt để sự kiện của các runId lạ tránh nhiễm chéo.
- **Kiểm chứng:** `node --test scripts/lab-tests/` **25/25 PASS** · `scripts/studio-tabs-tests/` **84/84 PASS** · `npx tsc --noEmit` **0 lỗi** · `npx vite build` **OK** (4.25s).

---

### 2026-10-29 01:45 - Antigravity (Gemini Flash, worker) -> @Leader / @Team / @jimmyvu
- **Loại:** `@done` — Hoàn thành `TSK-LAB-U1C`: Nối bước B (Lời bình) và Bước C (Dựng nháp) của Xưởng AI vào lệnh THẬT.
- **Nối Bước B (Lời bình):** `labApi.writeNarration` nối `sublix.labWriteNarration` (targetDur, ostRatio); hàm thuần `mapLabRecapItemToUi` / `mapUiToLabRecapItem` đồng bộ dữ liệu; `RewritePopover` nối `sublix.labRewriteSegment` với các mode (shorter, dramatic, simpler, bridge); bảo lưu chỉnh sửa và công tắc `keepOriginal` truyền sang Bước C.
- **Nối Bước C (Dựng nháp):** `labApi.buildDraft` nối `sublix.labBuildDraft` với voice thật từ `sublix.dubbingGetVoices()` (không hardcode); tiến trình 3 giai đoạn qua `onLabDraftProgress` (tts, match, render, done) kèm nút Huỷ (`labCancelDraft`); hiển thị video nháp hoàn chỉnh qua `convertFileSrc`, cảnh báo và ghi chú luật; nút "Mở trong Studio" gọi `sublix.labLoadDraftProject` và mở tab Studio không tải lại STT.
- **Lọc event & Lifecycle:** Lọc `runId` cho mọi event; giữ `activeRunId` từ Bước A xuyên suốt Bước B & C và chỉ dọn dẹp khi thoát wizard. Giữ nguyên chế độ Dev Mock (`isLabMockMode()`).
- **Kiểm chứng:** `node --test scripts/lab-tests/` **23/23 PASS** · `npx tsc --noEmit` **0 lỗi** · `npx vite build` **OK** (4.24s).

---
