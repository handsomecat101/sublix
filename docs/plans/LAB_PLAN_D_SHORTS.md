# TSK-LAB-PLAN-D — Video ngắn (YouTube Shorts / Facebook Reels) Sublix làm được ngay

> **Người làm:** worker D · **Ngày:** 2026-11-10 · **Nhánh:** `pc3090-version`
> **Phạm vi:** chỉ tài liệu. Không sửa code, không build/chạy app, không commit/push, không sửa `PROJECT_STATE.md` / `AGENT_CHAT.md`.
> **Đọc kèm:** `LAB_PLAN_A_OPENMONTAGE.md` (cổng duyệt, checkpoint), `LAB_PLAN_B_AUDIT.md` (nợ kỹ thuật), `LAB_PLAN_C_UX_STATE.md` (pipeline & trạng thái), `docs/LAB_RENDER_ENGINES.md`, `docs/RECAP_WORKFLOW.md`, `docs/RECAP_TOOLS_DEEPDIVE.md`, `docs/GAME_RECAP_RESEARCH.md`.
> **Ký hiệu:** `[nguồn]` = trang chính thức đã đọc ngày 10/11/2026 · `[ước tính]` = suy luận, phải đo lại · `[cần kiểm]` = chưa có nguồn chính thức, ghi rõ chỗ kiểm.

---

## 0. Tóm tắt cho PO (8 dòng)

1. Đề xuất 7 loại video ngắn; **làm trước 3 loại: A (cắt clip + phụ đề nhảy), B (lồng tiếng/dịch clip ngắn), C (recap 60–90 giây)**. G (trích quote podcast) có thể ra ngay sau A như một preset.
2. Chuẩn đầu ra chung: **1080×1920 (9:16), 30 fps, H.264 High, AAC-LC 48 kHz**, mặc định **60 giây**, cho chọn 30/60/90, trần Shorts **180 giây**.
3. Vùng an toàn dùng chung (thận trọng): **chừa trên 288 px, dưới 672 px, trái 65 px, phải 192 px** — chữ/phụ đề nằm trong hộp 823×960. Đây là số từ mẫu quảng cáo, **phải chụp màn hình app thật để chốt** `[cần kiểm]`.
4. Chuẩn âm lượng đề xuất: **−14 LUFS, true peak −1 dBTP**, nhạc nền thấp hơn giọng 8–12 dB `[ước tính]`.
5. Không cần GPU NVIDIA: engine mới chỉ dùng ffmpeg CPU (`libx264`), không thêm phụ thuộc CUDA. STT/TTS dùng đường CPU sẵn có; render 60 giây ước tính 1–3 phút `[ước tính]`.
6. Dựng **một engine chung** (`src-tauri/src/shorts/`) rồi cắm 3 mẫu; tái dùng tối đa phân tích, ASS nhảy chữ, ducking, TTS, xuất Studio.
7. Lộ trình **12 việc**; việc 01 chỉ 1–1,5 thợ-ngày đã cho ra **một video dọc thật** có phụ đề. Đường găng 2 thợ khoảng 9–11 ngày.
8. Rủi ro lớn nhất không phải kỹ thuật mà là **bản quyền nguồn** và **chọn cảnh nhạt**; mọi mẫu đều có cổng người duyệt trước khi render.

---

## 1. Thông số đầu ra cho Shorts và Reels

### 1.1. Bảng profile

| Thông số | YouTube Shorts | Facebook Reels | Sublix chốt (MVP) | Nguồn / trạng thái |
|---|---|---|---|---|
| Tỷ lệ | Vuông hoặc dọc; Shorts hiển thị dọc | Nhận mọi hướng; khuyến nghị dọc 9:16 | **9:16** | Shorts: trang Upload Shorts `[nguồn]`; Reels: Meta for Creators `[nguồn]` |
| Khung hình | Tối đa 1080p khi upload Shorts | Khuyến nghị 1080×1920 | **1080×1920** | Shorts `[nguồn]`; Reels 1080×1920 `[cần kiểm]` trên trang Reels organic |
| Thời lượng | Tối đa **3 phút** | Tối thiểu **3 giây**, **không giới hạn tối đa** | Mặc định **60s**; chọn 30/60/90; trần 180s | Shorts `[nguồn]`; Reels `[nguồn]` |
| Codec video | H.264 High, progressive, 4:2:0, 2 B-frame, GOP nửa frame rate | MP4; thông số chi tiết không công bố | **H.264 High, yuv420p**, GOP = fps/2 (15 ở 30 fps) | YouTube encoding `[nguồn]` |
| Bitrate | 1080p SDR: **8 Mbps** (24–30 fps), **12 Mbps** (48–60 fps) | Không công bố | **CRF 19**, maxrate **12 Mbps**, bufsize 24 Mbps | YouTube `[nguồn]`; CRF là lựa chọn của Sublix `[ước tính]` |
| Frame rate | Giữ fps gốc; nhận 24–60 | Giữ fps gốc | **30 fps** mặc định; option giữ 60 cho gameplay | YouTube `[nguồn]` |
| Audio | AAC-LC (hoặc Opus/Eclipsa), 48 kHz, stereo; khuyến nghị 384 kbps | Không công bố | **AAC-LC 48 kHz stereo 256 kbps** | YouTube `[nguồn]`; 256k là lựa chọn của Sublix `[ước tính]` |
| Màu | SDR BT.709, 4:2:0, limited range | SDR | BT.709, 4:2:0, limited | YouTube `[nguồn]` |
| Container | MP4, moov atom ở đầu (fast start) | MP4 | **MP4 + faststart** | YouTube `[nguồn]` |
| Âm lượng | Không công bố mức chuẩn hoá | Không công bố | **−14 LUFS, TP −1 dBTP, LRA ≤ 9 LU** | Chuẩn ngành `[ước tính]`; phải đo bằng `ebur128` và upload thử `[cần kiểm]` |

**Ghi chú thời lượng:** đừng dùng con số 90 giây cũ cho Reels — Meta hiện công bố Reels không có giới hạn tối đa `[nguồn]`. Với Shorts, video dài hơn 3 phút vẫn upload được nhưng **không vào feed Shorts** `[nguồn]`. Vì vậy 180 giây là trần kỹ thuật, còn 60 giây là mặc định sản phẩm vì nhịp giữ chân tốt hơn `[ước tính]`.

**Ghi chú bitrate:** 8/12 Mbps là khuyến nghị upload của YouTube, không phải mức tối thiểu. Xuất CRF 19 rồi chặn maxrate 12 Mbps thường cho file 60 giây khoảng 35–90 MB `[ước tính]`; nếu quá lớn, nâng CRF lên 21 thay vì hạ xuống 720p.

### 1.2. Vùng an toàn của chữ/phụ đề

UI của Shorts/Reels phủ lên video: thanh tiêu đề/kênh ở đáy, cụm nút tương tác bên phải, thanh tiến trình ở đáy. Nền tảng **không công bố vùng an toàn cho video thường**, chỉ có mẫu cho quảng cáo. Vì vậy lấy mẫu quảng cáo làm biên thận trọng:

| Vùng | Shorts (px trên 1080×1920) | Reels (px) | Dùng chung (giao) |
|---|---:|---:|---:|
| Chừa mép trên | 288 (15%) | 269 (14%) | **288** |
| Chừa mép dưới | 672 (35%) | 672 (35%) | **672** |
| Chừa mép trái | 48 (4,4%) | 65 (6%) | **65** |
| Chừa mép phải | 192 (17,8%) | 65 (6%) | **192** |
| Hộp an toàn | 840×960 tại (48, 288) | 950×979 tại (65, 269) | **823×960 tại (65, 288)** |

- **Phụ đề:** đặt trong hộp an toàn, đáy khối chữ không vượt **y = 1248**; `MarginV` của ASS = **672 px** (tính từ đáy 1920). Lề trái 72 px, lề phải 192 px.
- **Hook/tiêu đề 3 giây:** đặt trong dải **y = 328–520**, không đè mặt người nói; tối đa 2 dòng.
- **Thanh tiến trình riêng (nếu bật):** đặt ở **y = 296–304**, rộng 816 px (x = 72 → 888), ngay dưới mép an toàn trên; không đặt ở đáy vì đã có UI nền tảng và vùng cấm.
- **Vùng chết:** góc phải dưới (nút like/comment/share) khoảng **x > 888, y > 1200**; đáy **y > 1248**; đỉnh **y < 288**.
- **Trạng thái số:** các số trên lấy từ mẫu quảng cáo dọc của Google/Meta (nguồn thứ cấp); **chưa đối chiếu UI organic trên app hiện tại** `[cần kiểm]`. Cách kiểm: chụp màn hình iPhone + Android ở cả YouTube và Facebook, đo pixel vùng bị che, rồi chốt lại trong `shorts/spec.rs`. Không hardcode vào nhiều file.

### 1.3. Âm lượng và chất lượng âm thanh

| Thành phần | Mức đề xuất | Ghi chú |
|---|---|---|
| Giọng đọc | −16 đến −14 LUFS | Giọng phải rõ hơn nhạc nền 8–12 dB |
| Nhạc nền | −24 đến −20 LUFS khi có giọng | Ducking khi giọng xuất hiện; có thể tắt hẳn |
| Tổng | −14 LUFS integrated, TP −1 dBTP | Đo bằng `ebur128`; nền tảng có thể chuẩn hoá lại `[cần kiểm]` |
| Kênh | Stereo 48 kHz | Mono được nhưng stereo an toàn hơn cho nhạc |
| Giới hạn | Không clip; limiter nhẹ | true peak ≤ −1 dBTP |

Không dùng `loudnorm` một lượt cho bản final nếu cần chính xác; một lượt đủ cho bản nháp, hai lượt cho bản đăng `[ước tính]`. Đây là chuẩn ngành, **không phải công bố của YouTube/Meta** `[cần kiểm]`.

---

## 2. Bảy loại video ngắn Sublix làm được

### 2.1. A — Cắt clip ngắn từ video dài + phụ đề chữ to nhảy theo lời

| Mục | Nội dung |
|---|---|
| **Ví dụ thực tế** | Cắt 3 đoạn đắt nhất từ podcast/talkshow 2 giờ, thêm phụ đề vàng nhảy, đăng Shorts/Reels; clip streamer, clip vlog du lịch, clip dạy học. |
| **Đầu vào** | 1 video dài 5–180 phút (MP4/MKV), có thể kèm SRT hoặc dự án Studio đã nhận dạng; người dùng chọn 1–6 clip. |
| **Đầu ra** | 1–6 clip **15–45 giây**, 1080×1920, phụ đề burned, hook 3 giây, thanh tiến trình, có thể có nhạc nền; kèm manifest JSON. |
| **Các bước** | 1) Phân tích video (thoại, cảnh, rác). 2) Chấm cửa sổ ứng viên. 3) Người chọn 1–6 cửa sổ. 4) Chia phụ đề 2 dòng. 5) Dựng canvas dọc + burn ASS. 6) QA và xuất. |
| **Sublix ĐÃ có** | `lab_analyze` (STT/OCR/cảnh/rác/tóm tắt) trong `src-tauri/src/lab/analyze.rs` + `commands.rs`; `lab/probe.rs` (scdet, cropdetect, silencedetect); `lab/cutscene.rs`; `lab/junk_filter.rs`; `subtitles/ass_writer.rs` + `kinetic_timing.rs` (3 mẫu nhảy chữ); `dubbing/subtitle_burn.rs` + `burn_ass.rs` (burn libass, `fontsdir`); kiểu chạy ffmpeg + huỷ trong `lab/draft_build.rs`; cache trong `lab/cache.rs`. |
| **Sublix CÒN thiếu** | Chấm "khoảnh khắc đắt" (mật độ thoại, mật độ cắt cảnh, khoảng lặng, từ khoá); chọn cửa sổ không trùng; canvas dọc; chia dòng phụ đề theo khung 1080×1920; hook 3 giây; render nhiều clip + QA. |
| **Ước tính** | MVP **2–3 thợ-ngày**; đủ tốt (chọn cảnh thông minh, 3 kiểu canvas) **5–6 thợ-ngày** `[ước tính]`. |
| **Cổng duyệt** | Bắt buộc: xem 3–8 cửa sổ ứng viên, chọn clip, sửa hook/phụ đề, xem trước 1 clip trước khi xuất hàng loạt. |
| **Rủi ro** | **Bản quyền nguồn** (video người khác, nhạc trong video, Content ID/Rights Manager); cắt giữa câu; phụ đề lệch nhịp; chọn phải đoạn nhạt; chính sách "reused content" của nền tảng. |

### 2.2. B — Lồng tiếng/dịch Việt lại clip ngắn có sẵn

| Mục | Nội dung |
|---|---|
| **Ví dụ thực tế** | Dịch/lồng tiếng clip TikTok/YouTube nước ngoài sang tiếng Việt, giữ 10–20% tiếng gốc, phụ đề Việt; clip phỏng vấn, clip khoa học, clip hài. |
| **Đầu vào** | 1 clip ≤ 3 phút (hoặc video dài), SRT tuỳ chọn; chọn giọng, tốc độ, tỷ lệ giữ tiếng gốc. |
| **Đầu ra** | 1080×1920, giọng Việt, tiếng gốc hạ nhỏ hoặc thay thế, phụ đề Việt (có thể song ngữ), file SRT đi kèm. |
| **Các bước** | 1) STT. 2) Dịch + thuật ngữ. 3) Gán người nói. 4) TTS. 5) Co giãn thời gian (`atempo`). 6) Trộn/ducking. 7) Canvas dọc + burn phụ đề. 8) QA. |
| **Sublix ĐÃ có** | Toàn bộ chuỗi lồng tiếng trong `dubbing/mod.rs` qua lệnh `dubbing_analyze`, `dubbing_preview_tts`, `dubbing_export`, `dubbing_cancel`: TTS, `atempo` co giãn, ducking, burn ASS, chế độ âm thanh mixed/multitrack/original, softsub; `translate/*` (glossary, contextual, pronoun); `file_sub.rs` (dịch SRT hàng loạt); `dubbing/speaker_assign.rs`; `dubbing/ducking.rs` + `ducking_export.rs`; TTS Kokoro/VieNeu/ZeroTTS/Edge trong `dubbing/tts_*`. |
| **Sublix CÒN thiếu** | Xuất dọc 9:16 (hiện giữ nguyên khung nguồn); màn "clip ngắn" riêng; chuẩn âm lượng; phụ đề dọc 2 dòng; duyệt nhanh bản dịch/giọng cho clip ngắn. |
| **Ước tính** | MVP **2–3 thợ-ngày** nếu re-frame bản đã xuất; **5–7 thợ-ngày** nếu tích hợp dọc thẳng vào đồ thị xuất `[ước tính]`. |
| **Cổng duyệt** | Bắt buộc: duyệt bản dịch + nghe thử 2–3 câu; kiểm tên riêng/đại từ/xưng hô; xem trước toàn clip. |
| **Rủi ro** | **Bản quyền cao**: dịch/lồng tiếng toàn bộ clip là tác phẩm phái sinh; nên dùng đoạn ngắn có bình luận/chuyển hoá, ghi nguồn, kiểm giấy phép; dịch sai nghĩa; giọng không khớp nhân vật; chính sách reused content. |

### 2.3. C — Recap phim/truyện/game 60–90 giây

| Mục | Nội dung |
|---|---|
| **Ví dụ thực tế** | Recap 90 giây một tập phim, một nhánh truyện game, một chương tiểu thuyết; mở bằng twist, 6–8 nhịp, giọng đọc + cảnh gốc. |
| **Đầu vào** | Video 10–180 phút hoặc nhiều file; văn bản/wiki tuỳ chọn; chọn 60 hoặc 90 giây. |
| **Đầu ra** | 1080×1920, 60–90 giây, giọng đọc + cảnh gốc chọn lọc, hook, phụ đề; có thể mở trong Studio để sửa. |
| **Các bước** | 1) Phân tích chương/cảnh. 2) LLM viết 6–10 nhịp theo ngân sách giây. 3) Người duyệt lời. 4) TTS đo thật. 5) Khớp cảnh. 6) Render dọc + hook. 7) QA. |
| **Sublix ĐÃ có** | `lab_analyze`; `lab_write_narration` + `NarrationOptions.target_duration_sec` trong `lab/narration.rs`; prompt `lab/prompts/recap_narration.md`; luật dựng `lab/recap_script.rs`; `lab/allocate.rs`; `lab/draft_tts.rs`; `lab/draft_render.rs`; `lab/to_studio.rs`; màn duyệt lời bình hiện có. |
| **Sublix CÒN thiếu** | Prompt riêng cho bản 60–90 giây (hook, 6–10 nhịp, không kể dàn trải); ép ngân sách từ; canvas dọc; hook; chọn cảnh cho 60–90 giây thay vì 5–20 phút. |
| **Ước tính** | MVP **3–4 thợ-ngày**; đủ tốt **6 thợ-ngày** `[ước tính]`. |
| **Cổng duyệt** | Bắt buộc: duyệt 6–10 nhịp + lời bình (cổng hiện có); đánh dấu spoiler; xem trước. |
| **Rủi ro** | LLM bịa tình tiết; spoil; **bản quyền phim/game**; phân tích video dài tốn thời gian trên CPU AMD; giọng đọc đều, thiếu cảm xúc. |

### 2.4. D — Reel highlight pha hành động

| Mục | Nội dung |
|---|---|
| **Ví dụ thực tế** | 30 giây pha đánh boss/clutch trong game; pha bùng nổ trong stream; pha cứu thua trong thể thao. |
| **Đầu vào** | Gameplay/stream 1–4 giờ, có thể kèm transcript; chọn 3–6 clip. |
| **Đầu ra** | 3–6 clip 15–45 giây, 1080×1920, có thể có phụ đề, giữ tiếng gốc. |
| **Các bước** | 1) Phân tích cảnh/im lặng. 2) Chấm highlight (âm thanh, mật độ cắt, thoại). 3) Người chọn. 4) Canvas dọc. 5) Render + QA. |
| **Sublix ĐÃ có** | `lab/probe.rs` (cắt cảnh, im lặng); `lab/cutscene.rs` (điểm cutscene); `lab/transcript.rs`; `lab/junk_filter.rs`; `subtitles/*`; ffmpeg runner. |
| **Sublix CÒN thiếu** | Chấm highlight theo năng lượng âm thanh/mật độ hành động; nhận diện kill/chiến thắng (chưa có); bám mặt người nói (chưa có); canvas dọc; batch. |
| **Ước tính** | MVP **3–4 thợ-ngày**; đủ tốt **6–7 thợ-ngày** `[ước tính]`. |
| **Cổng duyệt** | Bắt buộc: chọn 3/6 clip; kiểm không spoil; xem trước. |
| **Rủi ro** | Bắt nhầm menu/loading/chết lặp; không có facecam tracking nên khung dọc dễ cắt mất hành động; bản quyền game/stream; âm thanh vỡ. |

### 2.5. E — Top N đếm ngược

| Mục | Nội dung |
|---|---|
| **Ví dụ thực tế** | Top 5 pha hài trong stream; Top 7 sự thật về một tựa game; Top 3 mẹo Photoshop. |
| **Đầu vào** | Nhiều clip ngắn hoặc 1 video dài + tiêu chí xếp hạng. |
| **Đầu ra** | 45–90 giây, thẻ số đếm ngược, N cảnh, phụ đề, giọng đọc hoặc tiếng gốc. |
| **Các bước** | 1) Phân tích. 2) LLM chọn/ xếp hạng + viết lời. 3) Người duyệt danh sách. 4) Chọn cảnh. 5) Thẻ số ASS. 6) Render + QA. |
| **Sublix ĐÃ có** | `lab/allocate.rs`; `lab/narration.rs`; ASS có thể vẽ số lớn, fade/scale; TTS; ffmpeg. |
| **Sublix CÒN thiếu** | Logic xếp hạng + prompt; thiết kế thẻ số (3 mẫu); chọn cảnh nhất quán; nhịp đếm ngược; canvas dọc. |
| **Ước tính** | MVP **3–4 thợ-ngày**; đủ tốt **6–7 thợ-ngày** `[ước tính]`. |
| **Cổng duyệt** | Bắt buộc: duyệt danh sách + thứ hạng; xem trước. |
| **Rủi ro** | Xếp hạng chủ quan; thiết kế lặp lại kiểu "AI slop"; bản quyền nguồn; thiếu clip đủ đẹp cho vị trí top 1. |

### 2.6. F — Tin nhanh/sự thật thú vị từ văn bản (giọng đọc + ảnh/cảnh nền)

| Mục | Nội dung |
|---|---|
| **Ví dụ thực tế** | "3 sự thật về giấc ngủ trong 45 giây"; "5 điều chưa biết về Hà Nội"; kênh faceless dùng giọng đọc + nền màu + chữ lớn. |
| **Đầu vào** | 1 đoạn văn bản (người dùng dán), danh sách nguồn; ảnh/video nền do người dùng cung cấp hoặc nền màu. |
| **Đầu ra** | 30–60 giây, 1080×1920, TTS, phụ đề, nền màu/gradient hoặc ảnh có giấy phép, có thể có icon. |
| **Các bước** | 1) LLM tách 4–6 sự thật + hook. 2) Người duyệt facts/ nguồn. 3) TTS. 4) Nền + chữ. 5) Render + QA. |
| **Sublix ĐÃ có** | TTS (`lab/draft_tts.rs`, `dubbing/tts_*`); ASS writer; ffmpeg; LLM provider hiện có. |
| **Sublix CÒN thiếu** | Prompt text → short; thư viện nền/ảnh có giấy phép; xử lý ảnh (Ken Burns/zoompan); canvas dọc; kiểm facts/nguồn. |
| **Ước tính** | MVP **2–3 thợ-ngày** (chỉ nền màu/gradient); đủ tốt **5–6 thợ-ngày** nếu có thư viện ảnh `[ước tính]`. |
| **Cổng duyệt** | Bắt buộc: duyệt facts + nguồn + lời; xem trước. |
| **Rủi ro** | Sai facts; **bản quyền ảnh**; chất lượng thị giác thấp (chỉ chữ + nền); "AI slop"; nền tảng yêu cầu nhãn nội dung AI `[cần kiểm]`. |

### 2.7. G — Trích câu nói/quote của podcast hoặc phỏng vấn

| Mục | Nội dung |
|---|---|
| **Ví dụ thực tế** | Trích 1 câu nói hay trong podcast 2 giờ, thêm tên người nói, phụ đề, 25 giây; clip phỏng vấn có câu chốt. |
| **Đầu vào** | Podcast/phỏng vấn (video hoặc audio) + transcript; chọn 1–3 quote. |
| **Đầu ra** | 20–40 giây, 1080×1920, khung người nói (nền mờ hoặc crop), quote chữ lớn, tên/vai trò, phụ đề. |
| **Các bước** | 1) STT. 2) Chấm câu đáng trích. 3) Người chọn quote + ngữ cảnh. 4) Cắt đúng câu. 5) Canvas dọc. 6) Quote + attribution. 7) Render + QA. |
| **Sublix ĐÃ có** | `lab/transcript.rs`; STT hiện có; ASS; ffmpeg; `lab/allocate.rs`; `dubbing/speaker_assign.rs`. |
| **Sublix CÒN thiếu** | Chấm quote (độc lập, cảm xúc, có số liệu); khung theo người nói (chưa có face tracking); mẫu attribution; canvas dọc. |
| **Ước tính** | **1–2 thợ-ngày** nếu làm sau A như một preset; **3–4 thợ-ngày** nếu làm độc lập `[ước tính]`. |
| **Cổng duyệt** | Bắt buộc: duyệt quote + ngữ cảnh + tên người nói; xem trước. |
| **Rủi ro** | Trích sai ngữ cảnh; fair use/ bản quyền; gán sai người nói; câu quá dài; khung dọc cắt mất mặt. |

### 2.8. Bảng so sánh nhanh

| Loại | Thời lượng | Đầu vào chính | Việc mới | AMD không GPU | Rủi ro bản quyền |
|---|---|---:|---|---|---|
| A — Cắt clip + phụ đề | 15–45s | Video dài | Vừa | ✅ | Vừa–cao |
| B — Lồng tiếng/dịch | ≤ 60s | Clip nước ngoài | Thấp–vừa | ✅ | Cao |
| C — Recap 60–90s | 60–90s | Video dài + văn bản | Vừa | ✅ | Vừa |
| D — Highlight hành động | 15–45s | Gameplay/stream | Cao | ✅ | Vừa–cao |
| E — Top N | 45–90s | Nhiều clip | Cao | ✅ | Vừa |
| F — Tin nhanh/sự thật | 30–60s | Văn bản + nền | Vừa | ✅ | Vừa (ảnh) |
| G — Quote podcast | 20–40s | Podcast/phỏng vấn | Thấp (sau A) | ✅ | Cao |

---

## 3. Bảng xếp hạng và 3 loại làm trước

### 3.1. Bảng xếp hạng

Thang điểm: **Giá trị** 1–5 (5 = tốt nhất cho người làm nội dung Việt); **Việc mới** 1–5 (5 = nhiều việc phải làm); **AMD** = chạy được trên máy Ryzen AI Max 390 không GPU NVIDIA.

| Hạng | Loại | Giá trị | Việc mới | AMD | Ra video đầu | Rủi ro | Kết luận |
|---:|---|---:|---:|---|---:|---|---|
| **1** | **A — Cắt clip + phụ đề** | 5 | 3 | ✅ CPU | **2–3 ngày** | Vừa–cao | Làm ngay; đường ngắn nhất tới video dọc thật |
| **2** | **B — Lồng tiếng/dịch** | 4 | 2 | ✅ CPU | 2–3 ngày | Cao | Làm ngay; tái dùng pipeline Studio mạnh nhất |
| **3** | **C — Recap 60–90s** | 5 | 3 | ✅ CPU | 3–4 ngày | Vừa | Làm ngay; là "mặt tiền" của Xưởng AI |
| 4 | G — Quote podcast | 4 | 1 (sau A) | ✅ | 1–2 ngày sau A | Cao | Preset của A, không cần engine riêng |
| 5 | F — Tin nhanh/sự thật | 3 | 3 | ✅ | 2–3 ngày | Vừa | Làm sau A; cần thư viện nền/ảnh |
| 6 | D — Highlight hành động | 4 | 4 | ✅ | 4–5 ngày | Vừa–cao | Đợi chấm highlight; chưa có face tracking |
| 7 | E — Top N | 3 | 4 | ✅ | 4–5 ngày | Vừa | Đợi engine A + thiết kế thẻ số |

### 3.2. Vì sao chọn A, B, C

- **A trước hết vì "ra được video" nhanh nhất.** Không cần model AI mới: đã có phân tích, ASS nhảy chữ, burn libass, ffmpeg. Việc mới chủ yếu là canvas dọc + chọn cửa sổ + chia dòng phụ đề. Đây cũng là nhu cầu lớn nhất của creator Việt (podcast, talkshow, stream, clip dạy học).
- **B vì Sublix đã có gần đủ pipeline khó nhất.** `dubbing_export` đã làm TTS → `atempo` → ducking → burn ASS → trộn âm thanh; `translate` có glossary/đại từ. Chỉ còn thiếu khung dọc và màn hình cho clip ngắn. Đây là điểm khác biệt khó copy của Sublix.
- **C vì là mục tiêu gốc của Xưởng AI.** Chuỗi phân tích → chương → lời bình → TTS → khớp cảnh → Studio đã chạy; chỉ cần profile 60–90 giây + canvas dọc + hook. Giá trị thương hiệu cao hơn A/B nhưng chậm hơn 1–2 ngày.
- **G làm ngay sau A** vì chỉ là preset "quote" của A (cùng chọn cửa sổ, cùng phụ đề, thêm attribution). **F/D/E để sau** vì cần thư viện ảnh, chấm highlight, hoặc thiết kế đồ hoạ — chưa phải ít việc nhất.

---

## 4. Shorts engine dùng chung

### 4.1. Nguyên tắc

- **Một engine, nhiều mẫu.** Mọi loại video ngắn đều sinh ra cùng một `ShortPlan`: danh sách clip, canvas, phụ đề, hook, âm thanh, profile xuất. Mẫu chỉ khác cách điền `ShortPlan`, không fork engine.
- **Một lần render cho một đầu ra.** Không render trung gian rồi render lại (trừ B bản MVP re-frame file đã xuất — chấp nhận để không sửa `dubbing/mod.rs`).
- **Tái dùng, không chép:** ASS/kinetic, burn, ducking, TTS, đo thời lượng, ffmpeg cancel, probe.
- **Thuần trước, I/O sau:** mọi hàm dựng kế hoạch/đồ thị filter là hàm thuần, test không cần app; chỉ `render.rs` gọi ffmpeg.
- **Không có GPU NVIDIA vẫn chạy:** encode `libx264` CPU; không thêm dependency CUDA; có thể thêm `h264_amf` sau nếu đo thấy nhanh hơn.

Luồng chung:

```
Nguồn → Phân tích (đã có) → Chọn cảnh/ý → Người duyệt → ShortPlan → Render → QA → Xuất + manifest
```

### 4.2. Module cần có

Tất cả file mới nằm trong `src-tauri/src/shorts/`, mỗi file **< 300 dòng** (quy tắc AGENTS.md). TS chỉ làm UI/preview, không sinh chuỗi ffmpeg.

| File | Vai trò | Cỡ dự kiến | Test |
|---|---|---:|---|
| `mod.rs` | Khai báo module + tài liệu ngắn | < 80 | — |
| `spec.rs` | `OutputProfile` (1080×1920, 30/60 fps), `SafeArea`, `CaptionStyle`, `EncodeSettings`; hằng số duy nhất cho toàn engine | < 200 | Pure: giá trị hợp lệ, profile Reels/Shorts |
| `layout.rs` | Tính hình chữ nhật cho nền mờ, ảnh foreground, crop, split; bảo đảm số chẵn | < 180 | Pure: 16:9, 9:16, 4:3, 1:1 |
| `canvas.rs` | Dựng đồ thị filter canvas dọc: `blur` (mặc định), `crop`, `split` | < 250 | Golden string + render thật |
| `caption_layout.rs` | Chia câu thành cue 2 dòng, giới hạn ký tự/dòng, ưu tiên ngắt nghĩa | < 180 | Bảng ngắt câu tiếng Việt |
| `caption.rs` | Sinh ASS 1080×1920 qua `subtitles::build_ass`, set `MarginV`, font, preset | < 220 | Snapshot ASS + đếm event |
| `overlay.rs` | Hook 3 giây, thanh tiến trình, logo kênh (tuỳ chọn) | < 220 | Golden graph + khung hình |
| `select.rs` | Chấm cửa sổ ứng viên từ `LabAnalysis`: mật độ thoại, cắt cảnh, im lặng, rác | < 260 | Synthetic + fixture thật |
| `highlight.rs` | Chấm highlight (D): năng lượng âm thanh, mật độ cắt, thoại dồn dập | < 240 | Fixture + so sánh thứ hạng |
| `plan.rs` | Ghép input/clip/canvas/caption/overlay/audio thành `ShortPlan` và đồ thị ffmpeg | < 280 | Golden graph, map đủ nhãn |
| `render.rs` | Chạy ffmpeg, tiến trình, huỷ, log; dùng `proc_kill::kill_pid_tree` | < 240 | Real ignored test |
| `batch.rs` | Render N clip, đặt tên, ghi manifest, dọn file tạm | < 200 | Temp dir + manifest |
| `qa.rs` | ffprobe (khung/codec/audio), `ebur128` (loudness), trích khung kiểm tra | < 220 | Chạy trên output thật |
| `commands.rs` | Lệnh Tauri + event `shorts:progress/done/error` + cancel | < 250 | Gọi `build_shorts_in` không cần AppHandle |
| `dub_bridge.rs` | Mẫu B: gọi pipeline lồng tiếng hiện có rồi re-frame dọc (MVP) | < 200 | Real ignored |
| `recap_short.rs` | Mẫu C: prompt 60–90 giây + adapter `NarrationOptions` | < 200 | Budget + real ignored |

**File dùng chung chỉ được sửa thêm, không đổi cấu trúc:**

| File | Thay đổi | Lưu ý |
|---|---|---|
| `src-tauri/src/lib.rs` | Thêm `mod shorts;` + đăng ký lệnh cuối danh sách | Chỉ thêm; đọc lại trước khi sửa |
| `src/lib/tauri.ts` | Thêm type + wrapper cuối file | Chỉ thêm; không đổi hàm cũ |
| `src/views/lab/templates.ts` | Thêm 3 mục A/B/C (và bật `reel-highlight`) | Sửa nhỏ; giữ mô tả hiện có |
| `src/views/lab/LabView.tsx` | Rẽ nhánh `templateId` sang `ShortsWizard` | Một nhánh; không sửa `LabWizard` lớn |
| `src/views/lab/shorts/*` | Component mới: chọn nguồn, chọn clip, preview, danh sách output | Mỗi file < 300 dòng |

**Phát hiện khi đọc code:** `LabView.tsx` có truyền `templateId` vào `LabWizard`, nhưng `LabWizard` không dùng tham số này — mọi mẫu đang chạy vào cùng luồng recap. Vì vậy việc 07 phải thêm rẽ nhánh ở `LabView.tsx` (hoặc trong `LabWizard`) trước khi mẫu "Reel highlight" hoạt động thật.

### 4.3. Đồ thị dựng (mô tả, không viết code)

Thứ tự bắt buộc:

1. **Cắt nguồn:** `trim` + `setpts` cho video; `atrim` + `asetpts` cho audio; mọi đoạn cùng fps/kích thước trước khi ghép.
2. **Canvas dọc:**
   - **Blur (mặc định):** nhân bản video, phóng to phủ 1080×1920, làm mờ nền; video gốc thu về 1080×608 (với nguồn 16:9), đặt giữa; thêm lớp tối nhẹ để chữ nổi.
   - **Crop:** phóng to phủ 1080×1920 rồi cắt theo tâm (hoặc `focus_x` 0–1 do người dùng chọn). Chỉ dùng khi chủ thể ở giữa; cắt mất 60–70% khung ngang với nguồn 16:9.
   - **Split:** nửa trên là mặt/người nói, nửa dưới là gameplay; làm sau, cần căn khung thủ công.
3. **Phụ đề:** burn ASS **sau** canvas để hệ toạ độ là 1080×1920. Dùng `ass=filename=...:fontsdir=...`; escape đường dẫn Windows bằng hàm sẵn có.
4. **Overlay:** hook 3 giây ở dải trên; thanh tiến trình (nếu bật) ở y ≈ 296–304, rộng 816 px; logo kênh góc trên trái (tuỳ chọn). Không đè vùng phụ đề.
5. **Âm thanh:** giọng (TTS hoặc tiếng gốc) + nền hạ 25% hoặc ducking 8–12 dB; nhạc nền tuỳ chọn; `loudnorm` cuối; `atrim`/`apad` để mọi đoạn cùng độ dài.
6. **Encode:** `libx264`, preset `medium`, CRF 19, maxrate 12M, bufsize 24M, `-profile:v high`, `-pix_fmt yuv420p`, `-r 30`, GOP = fps/2 (15 ở 30 fps), AAC 256k, 48 kHz, `+faststart`.

**Lưu ý kỹ thuật đã gặp trong repo:**

- FFmpeg 8+ đã bỏ `-filter_complex_script`; đồ thị dài phải ghi ra file và dùng `-/filter_complex <file>` (mẫu BUG-H12 trong `dubbing/mod.rs`).
- Mọi nhãn tạo trong `filter_complex` phải được `-map`, nếu không ffmpeg báo "unconnected" (mẫu `ExportPlan::dangling_labels`).
- Không thêm `-level` khi dùng NVENC (không áp dụng cho CPU, nhưng ghi nhớ nếu sau này thêm AMF/NVENC).
- `fontsdir` bắt buộc để libass không quét `C:\Windows\Fonts` (chậm 15–45 giây).
- Ảnh/video nguồn có SAR khác 1:1 phải chuẩn hoá trước khi overlay, tránh méo.

### 4.4. Kiểu phụ đề và overlay

| Thành phần | Mặc định | Cho chỉnh |
|---|---|---|
| Font | Montserrat Black (display), Be Vietnam Pro SemiBold (body) | 2 font có sẵn trong `resources/fonts` |
| Cỡ chữ phụ đề | 82 px | 72–96 |
| Số dòng | Tối đa 2 | 1–2 |
| Ký tự/dòng | 14–18 ký tự | Theo preset |
| Màu | Trắng, từ đang nói vàng `#FFC83D` | 3 preset: vàng nảy, karaoke xanh, hiện dần |
| Viền | 6–8 px đen | 4–10 |
| Vị trí | Đáy hộp an toàn, `MarginV` 672 | Theo profile Shorts/Reels |
| Hook | 96–120 px, 2 dòng, fade/slide 0,25 giây, hiện 0–3 giây | Nội dung do LLM hoặc người dùng |
| Thanh tiến trình | 6–8 px, màu nhấn, bán trong suốt | Bật/tắt |
| Logo kênh | Không mặc định | Ảnh PNG người dùng |

Không dùng "hộp cam" `BorderStyle=3` của libass (chỉ vẽ một hộp cho cả dòng, đã có bằng chứng trong `docs/ui-mockups/shots/v014-ass-box-libass-khong-dat.png`). Nếu muốn hộp theo từng từ, phải đo layout font — ngoài phạm vi MVP.

### 4.5. Cách thử tự động không cần mở app

| Lớp | Cách chạy | Kiểm gì |
|---|---|---|
| Hàm thuần | `cargo test --lib shorts_` | `spec`, `layout`, `caption_layout`, `select`, `overlay`, `plan` — không gọi ffmpeg |
| Golden graph | Cùng bộ test trên | Chuỗi filter ổn định cho 3 layout × 3 tỉ lệ; không có nhãn thừa |
| Real ffmpeg | `cargo test --lib shorts_that -- --ignored` | Sinh fixture bằng `lavfi` (`testsrc2` + `sine`), render 1–3 clip, ffprobe đúng 1080×1920/30fps/H.264/AAC, duration ±0,3 giây |
| QA | `qa.rs` + script `scripts/shorts-tests/qa.ps1` (tuỳ chọn) | ffprobe, `ebur128` −14 LUFS ±1, có audio, không khung đen ở 1s/5s, file < 30 MB/phút `[ước tính]` |
| TS | `node --test scripts/shorts-tests/*.test.ts` | Format số giây, nhãn trạng thái, tính vùng an toàn ở preview (nếu TS có tính) |
| Mắt người | Trích 3 khung/layout vào `%TEMP%\shorts-frames` | Chữ không bị UI che, không méo, hook không đè mặt |

Fixture **không dùng video có bản quyền**: sinh bằng ffmpeg tại chỗ (màu + tiếng bíp + chữ), hoặc dùng clip 30 giây do PO tự quay và để ngoài repo. Không tải mạng trong test.

**Tiêu chí "xong" đo được cho mọi task render:**

- File MP4 mở được, `ffprobe` báo đúng `width=1080`, `height=1920`, `codec_name=h264`, `pix_fmt=yuv420p`, có stream audio.
- Thời lượng lệch ≤ 0,3 giây so với kế hoạch.
- Có ít nhất 1 cue ASS và 1 khung hình tại thời điểm cue cho thấy chữ (kiểm bằng mắt hoặc so sánh điểm ảnh vùng chữ).
- Không có khung đen toàn phần ở 1s và 5s (mean luma > ngưỡng).
- Manifest JSON có nguồn, thời gian, profile, phiên bản engine.

### 4.6. Kỷ luật file và rủi ro tích hợp

- Không sửa `dubbing/mod.rs` (hơn 4.000 dòng, đang có nhiều thay đổi chưa commit) trong MVP. B dùng `dub_bridge.rs` gọi hàm xuất hiện có rồi re-frame; nếu PO muốn tích hợp dọc thẳng, làm task riêng sau khi đo.
- Không sửa `src-tauri/src/downloader/*`, `CapturePanel.tsx`, `DownloaderView.*` (ràng buộc chung).
- Không copy code/văn bản OpenMontage (AGPLv3); chỉ dùng ý tưởng cổng duyệt/checkpoint.
- Không thêm crate mới nếu chưa có sự đồng ý của leader; ưu tiên ffmpeg + crate sẵn có.
- Mỗi file < 300 dòng; hàm thuần không `unwrap()` trong production; log bằng `tracing`.
- Hai thợ không sửa cùng file; file dùng chung chỉ thêm cuối và phải đọc lại trước khi sửa.

---

## 5. Lộ trình giao thợ

### 5.1. Danh sách 12 việc

| ID | Việc | File dự kiến chạm | Xong khi (đo được) | Cách kiểm | Phụ thuộc | Ước tính |
|---|---|---|---|---|---|---:|
| **TSK-SHORTS-01** | **Smoke video dọc thật** | `shorts/{mod,spec,canvas,caption,render}.rs`; `lib.rs` (1 dòng) | 1 MP4 1080×1920, 15–20s, có phụ đề burn, audio; test ignored chạy 0 | `cargo test --lib shorts_smoke -- --ignored` + ffprobe + xem 1 khung | — | **1–1,5** |
| TSK-SHORTS-02 | Chọn cửa sổ clip từ phân tích | `shorts/select.rs` | 3–6 cửa sổ 15–45s, không trùng, không rác, có lý do chọn; test synthetic + fixture | `cargo test --lib shorts_select` | 01 (module) | 1,5 |
| TSK-SHORTS-03 | Phụ đề dọc + vùng an toàn | `shorts/caption_layout.rs`, `caption.rs` | ASS 1080×1920, `MarginV` 672, ≤ 2 dòng, 14–18 ký tự/dòng, 3 preset; test + khung | `cargo test --lib shorts_caption` | 01 | 1,5–2 |
| TSK-SHORTS-04 | Canvas 3 chế độ | `shorts/layout.rs`, `canvas.rs` | 3 chế độ × 3 tỉ lệ nguồn; golden graph; 3 MP4 đúng 1080×1920, không méo | `cargo test --lib shorts_canvas` + ffprobe | 01 | 1,5 |
| TSK-SHORTS-05 | Hook 3 giây + thanh tiến trình | `shorts/overlay.rs` | Hook hiện 0–3s đúng dải; thanh chạy; không đè phụ đề; test + 2 khung | `cargo test --lib shorts_overlay` | 03 | 1 |
| TSK-SHORTS-06 | Lệnh backend + huỷ + manifest | `shorts/commands.rs`, `batch.rs`; `lib.rs` | `build_shorts_in` chạy fixture, phát stage, huỷ < 1s, manifest JSON; không cần `AppHandle` | `cargo test --lib shorts_build` + ignored | 01–05 | 1,5 |
| TSK-SHORTS-07 | **Clip factory E2E (A)** | `shorts/plan.rs`, `batch.rs`; `views/lab/shorts/*`; `LabView.tsx` | 3 clip từ 1 video, 15–45s, có caption/hook, manifest; UI chọn 3/8 + preview | Real ignored + UI smoke | 02–06 | 2–3 |
| TSK-SHORTS-08 | **Dub short dọc (B)** | `shorts/dub_bridge.rs`; `views/lab/shorts/DubShortPanel.tsx` | 1 clip nước ngoài 30s → dub Việt 1080×1920, giọng rõ, nền hạ, caption; duyệt dịch | Real ignored + người nghe | 01, 04 | 2–3 |
| TSK-SHORTS-09 | **Recap 60–90s (C)** | `shorts/recap_short.rs`; `lab/prompts/short_recap.md` | 1 bản 60s + 1 bản 90s; lời 120–200 từ; TTS ±10%; caption/hook | Pure budget + real ignored + duyệt lời | 03, 05, 06 | 3–4 |
| TSK-SHORTS-10 | Chấm highlight (D) | `shorts/highlight.rs` | Top 3 cửa sổ không rác/không trùng; quét < 1/10 thời lượng video; test fixture | `cargo test --lib shorts_highlight` | 02 | 2–3 |
| TSK-SHORTS-11 | Batch + QA + manifest | `shorts/qa.rs`, `batch.rs` | 3 output + manifest; QA bắt sai 1080×1920/thiếu audio/loudness lệch; test output lỗi | `cargo test --lib shorts_qa` | 07 | 1,5–2 |
| TSK-SHORTS-12 | Đo thật AMD + chốt vùng an toàn | `shorts/spec.rs` (hằng số); báo cáo trong `docs/` | Bảng đo render 30/60s, size, loudness; ảnh chụp UI Shorts/Reels; chốt số | Script đo + ảnh | 01 | 1–2 |

### 5.2. Thứ tự và song song

- **Đường găng:** 01 → 03 → 05 → 06 → 07 → 11 (khoảng **9–11 ngày** với 2 thợ).
- **Thợ 1:** 01 → 04 → 07 → 11.
- **Thợ 2:** 02 → 03 → 05 → 06 → 08 hoặc 09 (chọn theo PO).
- **Song song được:** 02 với 01 (chỉ cần `LabAnalysis`); 03 với 04; 08/09/10 với nhau sau khi 03/04/06 xong; 12 chạy song song từ sau 01.
- **Việc đầu tiên bắt buộc cho ra video:** 01. Không làm UI trước 01; không làm 3 mẫu trước khi có engine.
- **Demo sớm:** sau 01 có 1 video dọc thật; sau 07 có 3 clip từ 1 video dài; sau 08/09 có 2 mẫu khác.

### 5.3. Định nghĩa "xong" chung

- Code mới < 300 dòng/file; không `unwrap()` trong production; log `tracing`; comment tiếng Việt ngắn.
- Test thuần + test thật (ignored) chạy được; báo cáo kèm **số đo ffprobe** và đường dẫn output.
- Không mở app, không build bản cài, không commit/push trong lúc làm task (leader kiểm và commit sau).
- Không đụng downloader, `PROJECT_STATE.md`, `AGENT_CHAT.md`.
- Nếu kẹt quyết định lớn (đổi kiến trúc, thêm dependency, sửa file > 300 dòng), dừng và báo leader thay vì tự quyết.

---

## 6. Câu hỏi mở cho PO (tối đa 5)

1. **Chốt profile mặc định:** 9:16 1080×1920 cho cả Shorts và Reels, mặc định 60 giây, cho chọn 30/90/180?
   *Đề xuất mặc định:* Có. 180 chỉ dành cho Shorts; Reels vẫn xuất 9:16 dù Meta nhận mọi hướng.
2. **Chốt 3 loại làm trước:** A (cắt clip + phụ đề), B (lồng tiếng/dịch), C (recap 60–90s)?
   *Đề xuất mặc định:* Có. G làm preset sau A; D/E/F để giai đoạn sau.
3. **Kiểu phụ đề mặc định:** vàng nảy, 82 px, tối đa 2 dòng, 14–18 ký tự/dòng, cho đổi theo từng kênh?
   *Đề xuất mặc định:* Có; preset mặc định "vàng nảy", nhưng lưu preset riêng cho từng kênh/loại video.
4. **Nhạc nền:** mặc định **không nhạc** (tránh bản quyền), người dùng tự chọn file có quyền; ducking bật khi có nhạc?
   *Đề xuất mặc định:* Có. Sau này mới làm thư viện nhạc có giấy phép.
5. **Cổng duyệt:** bắt buộc duyệt cửa sổ clip + lời bình/bản dịch trước khi render; không tự đăng lên nền tảng?
   *Đề xuất mặc định:* Có. Chỉ xuất file + manifest; đăng là việc của người dùng.

---

## 7. Nguồn và phần chưa kiểm

### 7.1. Nguồn chính thức đã đọc (10/11/2026)

| Nguồn | Dùng cho |
|---|---|
| [YouTube Help — Upload YouTube Shorts](https://support.google.com/youtube/answer/12779649?hl=en) | Shorts tối đa 3 phút, tỷ lệ vuông/dọc, tối đa 1080p |
| [YouTube Help — Recommended upload encoding settings](https://support.google.com/youtube/answer/1722171?hl=en) | H.264 High, 4:2:0, GOP, 8/12 Mbps, AAC 48 kHz stereo 384 kbps, MP4 fast start, BT.709 |
| [Meta for Creators — Reels](https://creators.facebook.com/tools/reels/) | Reels: tối thiểu 3 giây, không giới hạn tối đa, nhận mọi hướng, .mp4 |

### 7.2. Nguồn thứ cấp / chưa đọc được trang gốc

| Nguồn | Dùng cho | Trạng thái |
|---|---|---|
| Meta Business Help `1197310377458196` (Requirements for Facebook Reels) | Reels không giới hạn thời lượng/hướng | Trang gốc không tải được trong lần này; xác nhận qua creators.facebook.com `[nguồn]`, phần chi tiết `[cần kiểm]` |
| Meta Ads Guide — vùng an toàn 9:16 (14% trên, 35% dưới, 6% mỗi bên) | Vùng an toàn Reels | Trích dẫn qua nhiều nguồn 2026; trang gốc không tải được `[cần kiểm]` |
| Mẫu vùng an toàn quảng cáo dọc của Google (288/672/48/192) | Vùng an toàn Shorts | Nguồn thứ cấp; chưa đối chiếu template gốc `[cần kiểm]` |
| EBU R128 / thông lệ −14 LUFS | Chuẩn âm lượng | Chuẩn ngành, không phải công bố nền tảng `[ước tính]` |

### 7.3. Phần phải kiểm bằng máy thật

- **Vùng an toàn organic** trên YouTube/Facebook phiên bản hiện tại (chụp iPhone + Android, đo pixel).
- **Tốc độ render** 1080×1920 trên Ryzen AI Max 390 (30s/60s, blur/crop/split).
- **Loudness sau khi upload** (nền tảng có chuẩn hoá lại hay không).
- **Chất lượng STT/TTS trên CPU** với clip 30–60 giây tiếng Việt/tiếng Anh.
- **Chính sách nhãn nội dung AI** của YouTube/Meta với giọng đọc TTS và hình ảnh tổng hợp `[cần kiểm]`.
- **Quyền sử dụng nguồn** theo từng nhà phát hành game/phim; tài liệu này không phải tư vấn pháp lý.

### 7.4. Mã nguồn đã đọc để viết kế hoạch

`src-tauri/src/lab/{mod,commands,draft_commands,analyze,analysis_types,probe,probe_parse,cutscene,junk_filter,transcript,narration,narration_write,recap_script,allocate,draft,draft_plan,draft_tts,draft_build,draft_render,to_studio}.rs`; `src-tauri/src/subtitles/{ass_writer,ass_style,ass_effects,kinetic_timing}.rs`; `src-tauri/src/dubbing/{mod,export_video_graph,subtitle_burn,burn_ass,ducking_export}.rs`; `src-tauri/src/file_sub.rs`; `src-tauri/src/translate/mod.rs`; `src/views/lab/{LabView,TemplateLibrary,templates,labApi}.tsx`; `src/views/lab/wizard/LabWizard.tsx`.
