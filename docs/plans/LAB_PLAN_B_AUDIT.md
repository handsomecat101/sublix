# LAB_PLAN_B_AUDIT — Kiểm kê Xưởng AI hiện tại và khoảng trống

> **Mã việc:** TSK-LAB-PLAN-B · **Người làm:** OpenCode (DeepSeek V4.1 Flash) · **Ngày:** 2026-11-10
> **Phạm vi kiểm:** nhánh `pc3090-version` @ `40152b1`. Chỉ đọc mã + tài liệu, **không build/chạy app**, không sửa mã, không commit.
> **Cách đọc dẫn chứng:** mọi dòng dạng `file:dòng` là dẫn chứng đọc trực tiếp trong repo. Chỗ chưa đo được ghi **[ước tính]**.
> **Đối chiếu:** `brief_lab_common.md` + `openmontage_README.md` (chỉ đọc để so năng lực, không chép mã/văn bản — OpenMontage là AGPLv3).

---

## 0. Tóm tắt cho PO (8 dòng)

1. Xưởng AI hiện là **một pipeline recap cốt truyện game 4 bước** (Nguồn → Phân tích → Lời bình → Dựng nháp → mở Studio), không phải hệ nhiều pipeline.
2. Tầng máy là **thật**: lệnh Tauri, tiến trình nền, huỷ, STT/probe/lọc rác, LLM, TTS đo thật, ffmpeg, xuất `DubbingProject`.
3. Nhưng **dữ liệu khởi tạo và nhiều nhãn UI vẫn là mock**, kể cả trong chế độ thật; mock có thể lọt vào bản dựng thật (kịch bản 15 đoạn mẫu).
4. **Không có checkpoint/resume**: kết quả phân tích chỉ nằm RAM; rời wizard là mất; không có "tiếp tục từ bước N".
5. **Không có cổng duyệt thật**: bước sau tự chạy khi bấm Tiếp; sửa chương/nhân vật/đoạn rác ở bước A **không được gửi xuống backend**; mở Studio không kiểm luật.
6. Thiếu trọn 4 nhóm OpenMontage: **nhật ký quyết định, ngân sách/chi phí API, kiểm chất lượng sau dựng, chọn công cụ theo điểm**.
7. Nợ kỹ thuật chặn mở rộng: 5 file frontend >300 dòng; `templateId` bị bỏ qua; phụ thuộc LLM không có đường lui; STT/ffmpeg/TTS đều chạy CPU trên máy AMD.
8. Phần **đã đủ** để tái dùng: luật dựng R1–R6, `allocate` chống trùng/bỏ rác, TTS đo thời lượng thật, huỷ ffmpeg, xuất dự án Studio.

---

## 1. Bản đồ hiện tại

### 1.1 Sơ đồ tổng

```
Topbar tab "Xưởng AI"                    src/views/SublixStudioView.tsx:8086
  → tab "lab" trong SettingsView          src/views/SettingsView.tsx:1784-1792
                                           (LabView luôn mount, ẩn bằng display:none)
  → LabView                               src/views/lab/LabView.tsx:33-45
      ├─ TemplateLibrary (thẻ mẫu + bản nháp gần đây)   TemplateLibrary.tsx:46-55
      └─ LabWizard 4 bước                                wizard/LabWizard.tsx:487-704
           Nguồn → Phân tích → Lời bình → Dựng nháp
           → "Mở trong Studio" (prebuiltTab)            LabWizard.tsx:421-477
```

Lưu ý vị trí: `LabView` là **một tab con của `SettingsView`**, không phải view top-level; topbar chỉ là nút đổi `activeTab` (`SettingsView.tsx:196-208`).

### 1.2 Bảng luồng dữ liệu từng bước

| # | Bước / màn hình | Lệnh & sự kiện | Module Rust | Thật hay giả | Dẫn chứng |
|---|---|---|---|---|---|
| 0 | Thư viện mẫu + "Bản nháp gần đây" | không gọi backend | — | **Giả 100%**: 5 thẻ tĩnh, 3 bản nháp mẫu; bấm bản nháp bỏ qua `draftId` | `templates.ts:16-75` · `TemplateLibrary.tsx:46-55` · `labMock.ts:339-377` · `LabView.tsx:22-25` |
| 1 | Nguồn video | `selectMediaFile`, `downloaderFileMeta` | — | **Thật một phần**: chọn file thật, nhưng danh sách khởi tạo 3 video giả; thời lượng/cỡ/fps gán cứng | `LabWizard.tsx:66` · `LabWizard.tsx:165-211` · `labMock.ts:62-91` |
| 1b | "＋ Từ Studio" | `selectMediaFile` | — | **Giả**: không mở dự án Studio; gán `studioProjectName` = đường dẫn video vừa chọn | `LabWizard.tsx:213-240` |
| 1c | "Tra cứu bối cảnh trên mạng" | không có lệnh | — | **Giả**: chỉ chèn một câu văn bản vào prompt | `labApi.ts:190-192` · `SourceStep.tsx:260` |
| 2 | Phân tích | `lab_analyze` → `lab:progress` / `lab:done` / `lab:error` | `lab/commands.rs`, `analyze.rs`, `analyze_sources.rs`, `probe.rs`, `cutscene.rs`, `junk_filter.rs`, `analyze_summary.rs` | **Thật** cho STT/probe/lọc/tóm tắt; **không có OCR đọc chữ**; một nguồn lỗi probe làm hỏng cả lượt | `commands.rs:84-158` · `analyze.rs:112-258` · `analyze.rs:160-167` |
| 2b | Sửa chương / tên nhân vật / khôi phục rác | state React | — | **Thật hiển thị, giả tác dụng**: không gửi xuống backend | `LabWizard.tsx:561-572` |
| 3 | Viết lời bình | `lab_write_narration`, `lab_rewrite_segment` | `narration_write.rs`, `narration.rs` | **Thật** (LLM), nhưng đọc `analysis.chapters` trong RAM, không đọc bản đã sửa ở UI | `draft_commands.rs:75-104` · `narration_write.rs:30-40` |
| 4 | Dựng nháp | `lab_build_draft` → `lab:draft-done` | `draft_commands.rs`, `draft_build.rs`, `draft_tts.rs`, `draft_plan.rs`, `draft_render.rs` | **Thật** (TTS từng câu, đo WAV, ffmpeg, ghi dự án) | `draft_commands.rs:110-179` · `draft_build.rs:61-154` |
| 5 | Mở trong Studio | `lab_load_draft_project` → `DubbingProject` → `prebuiltTab` | `to_studio.rs` + `labModel.ts` | **Thật** đọc file `<draft>.sublix-dubbing.json`; **giả** khi mock | `draft_commands.rs:193-201` · `labApi.ts:600-628` · `labModel.ts:642-726` |

### 1.3 Các điểm dữ liệu giả nằm ngay trong luồng thật

1. **Seed mock khi vào wizard, không phụ thuộc chế độ mock.** `sources`, `chapters`, `characters`, `junkSegments`, `recapItems` đều khởi tạo bằng `MOCK_*` (`LabWizard.tsx:66-83`). Trong Tauri, `isLabMockMode()` trả `false` nếu localStorage chưa đặt (`labModel.ts:409-425`) ⇒ chế độ "thật" vẫn mở ra dữ liệu mẫu.
2. **Thông tin file giả sau khi chọn video thật.** `handleAddSource` gán `durationSec: 1800`, `sizeMb: 1024`, `fps: 60`; chỉ resolution và cờ phụ đề lấy từ metadata (`LabWizard.tsx:183-192`). Ước lượng thời gian/ổ đĩa ở bước Nguồn vì thế sai (`SourceStep.tsx:56-57`, `labModel.ts:113-133`).
3. **Tên game mặc định là game hư cấu** "Vương Miện Tro Tàn" (`LabWizard.tsx:67`); nếu người dùng quên sửa, prompt LLM và tên dự án đều sai.
4. **Tiến trình Phân tích hiển thị 5 giai đoạn, có "Đọc chữ trong game (OCR)" và "Tóm tắt chương bằng AI (MiniMax)"** (`AnalyzeProgress.tsx:9-15`) nhưng backend không có bước OCR đọc chữ; chỉ dò dải phụ đề cứng để chấm điểm cảnh (`analyze_sources.rs:130-144`). Giai đoạn 2 không bao giờ chạy nhưng vẫn được tô "Đã xong" khi giai đoạn 3 bắt đầu (`AnalyzeProgress.tsx:85-127`).
5. **"Từ Studio" không phải chọn dự án.** Nó mở hộp chọn video rồi đặt `studioProjectName` bằng đường dẫn video (`LabWizard.tsx:213-240`). Backend sẽ thử đọc video đó như JSON, lỗi thì bỏ qua và chuyển sang cache/SRT/STT (`analyze_sources.rs:44-50`).
6. **"Bản nháp gần đây" là mock và bấm vào không mở bản nháp.** `TemplateLibrary` truyền `MOCK_RECENT_DRAFTS`; `LabView.handleOpenDraft` bỏ qua id và luôn vào mẫu recap (`TemplateLibrary.tsx:55`, `LabView.tsx:22-25`, `DraftList.tsx:10`).
7. **Nhãn "💾 Tự lưu" không có mã lưu.** Chỉ có một key localStorage duy nhất là cờ mock (`WizardStepBar.tsx:85`, `labModel.ts:381-435`). Thiết kế ghi "tự lưu sau mỗi lần sửa, debounce 800 ms" (`UI_REDESIGN_PLAN.md:855`) nhưng mã không có.
8. **Kịch bản mock có thể lọt vào bản dựng thật.** Khi phân tích xong nhưng viết lời bình lỗi, `recapItems` vẫn là 15 đoạn mẫu (`LabWizard.tsx:83`, `335-338`); bấm "Dựng nháp timeline" sẽ gửi chính các đoạn mẫu đó xuống `lab_build_draft` cùng `runId` thật (`LabWizard.tsx:374-378`). Kết quả: video thật + lời bình hư cấu, không có dấu hiệu cảnh báo trong file nháp.
9. **Mock mode có nhánh trả kết quả không tạo file.** `buildDraft` mock trả `draftPath: undefined` và `notes: ["Bản dựng mẫu…"]` (`labApi.ts:422-452`); nút Mở Studio dùng đường dẫn giả `draft-crown-1.mp4` (`LabWizard.tsx:423`).
10. **`webSearch` chỉ là chuỗi, không có Tavily/HTTP client nào trong repo.** Nhãn UI ghi "Tavily Search" (`SourceStep.tsx:260`), nhưng toàn bộ phần xử lý chỉ là `supplementaryContext: "Đã bật tra cứu bối cảnh web cho tựa game: …"` (`labApi.ts:190-192`).

---

## 2. Dữ liệu đã lưu lại được gì và làm tiếp được đến đâu

### 2.1 Bảng lưu trữ

| Dữ liệu | Nơi lưu | Nội dung | Đọc lại được? | Hạn chế |
|---|---|---|---|---|
| Trạng thái lượt phân tích | RAM, `static RUNS: OnceLock<Mutex<HashMap<String, RunState>>>` | `cancel` + `LabAnalysis` đầy đủ (nguồn, chương, nhân vật, rác, cảnh, thoại) | `lab_get_analysis(run_id)` trong cùng phiên | Mất khi tắt app; `lab_forget_analysis` xoá hẳn (`commands.rs:57-70`, `171-182`) |
| Cache phân tích theo video | `<app_config_dir>/lab-cache/<hash>.json` | `saved_at`, `transcript`, `scenes` | Chỉ **transcript** được đọc lại; `scenes` ghi ra nhưng không dùng | Khoá = đường dẫn + size + mtime (`cache.rs:49-65`); đổi/move file là mất cache; không có TTL; không cache chương/nhân vật/lời bình (`analyze.rs:220-227`, `analyze_sources.rs:52-61`) |
| Video nháp + TTS + log | `<app_config_dir>/lab-drafts/<draft_run_id>/` | `draft.mp4`, `lab_tts_<id>.wav`, `ffmpeg-draft.log` | Chỉ khi biết đường dẫn | Không có danh sách/index; mỗi lần dựng là một `run_id` mới nên thư mục cũ tồn lại (`draft_commands.rs:58-64`, `122`, `204-211`; `draft_build.rs:136`) |
| Dự án Studio của bản nháp | `<draft>.sublix-dubbing.json` cạnh `draft.mp4` | `DubbingProject`: 2 speaker, segment theo timeline, text, thời lượng, style phụ đề | `lab_load_draft_project(draft_path)` | Segment **không có file audio riêng**; `to_studio` chỉ ghi text/thời lượng (`to_studio.rs:24-31`, `59-72`, `96-114`) |
| Phiên tab Studio | localStorage | `SessionManifest` + từng `PersistedTab` | Studio khôi phục tab đã mở | Không liên quan tới wizard Lab; chỉ giúp mở lại dự án đã mở trước đó (`sessionStore.ts:205-231`, `405-423`, `436`) |
| Trạng thái UI Lab (bước, chỉnh sửa, giọng, tỷ lệ) | React state | Tất cả | Chỉ khi component còn mount | Đổi tab trong app còn giữ (SettingsView mount `display:none`); bấm "‹ Thư viện" là unmount, mất sạch (`SettingsView.tsx:1784-1792`, `LabWizard.tsx:480-485`) |

### 2.2 Mức "làm tiếp" (resume)

| Mức | Tình huống | Kết quả | Dẫn chứng |
|---|---|---|---|
| **R0** | Đổi sang tab khác rồi quay lại trong cùng phiên app | Giữ nguyên bước và dữ liệu vì `LabView` không unmount | `SettingsView.tsx:1784-1792` |
| **R1** | Bấm "‹ Thư viện" hoặc đóng wizard | Mất toàn bộ state; `lab_forget_analysis(runId)` xoá kết quả phân tích khỏi RAM | `LabWizard.tsx:480-485` · `LabView.tsx:27-29` · `commands.rs:179-182` |
| **R2** | Tắt app rồi mở lại | Không có gì trong Lab; chỉ còn file cache/draft trên đĩa; không có lệnh liệt kê hay mở lại từ Lab | `commands.rs:63` (chỉ RAM) |
| **R3** | Muốn mở lại bản nháp đã dựng | Chỉ nếu biết đường dẫn `draft.mp4` và tự gọi `lab_load_draft_project`, hoặc tab Studio được khôi phục từ phiên | `draft_commands.rs:193-201` · `sessionStore.ts:436` |

Kết luận mục 2: **resume ở cấp quy trình = 0**. Tối đa hiện tại là "mở lại một dự án Studio đã dựng", không phải "làm tiếp pipeline từ giai đoạn dở".

### 2.3 Các điểm đứt cụ thể

- **Phân tích không lưu kết quả cuối**: chỉ cache thoại/cảnh theo từng nguồn; chương, nhân vật, tóm tắt, `run_id` không ghi ra đĩa (`commands.rs:129-142`, `cache.rs:23-35`).
- **Sửa ở bước A không được lưu và không có hiệu lực về sau**: `onUpdateChapter`, `onUpdateCharacterName`, `onToggleRestoreJunk` chỉ `setState` (`LabWizard.tsx:561-572`); `lab_write_narration` chỉ nhận `runId` + vài tuỳ chọn (`LabWizard.tsx:326-331`, `labApi.ts:361-366`), backend đọc `analysis.chapters` gốc (`narration_write.rs:30-40`).
- **Sửa lời bình không tự lưu**: không có autosave, không có lịch sử hoàn tác; rời bước là mất (đối chiếu thiết kế `UI_REDESIGN_PLAN.md:855`).
- **Dựng lại không tái dùng TTS**: `synthesize_items` đọc lại **mọi** câu (`draft_tts.rs:29-46`); thiết kế hứa "chỉ đọc lại câu đã đổi" (`UI_REDESIGN_PLAN.md:863`).
- **Không có khoá job**: bấm phân tích/dựng nhiều lần tạo nhiều `run_id` chạy song song (`commands.rs:93-107`, `draft_commands.rs:122-132`).
- **Huỷ không dừng được phần đang chạy**: `lab_cancel` chỉ đặt cờ; STT (`analyze_sources.rs:73-95`) và TTS (`draft_tts.rs:37-46`) không nhận cờ, nên chỉ dừng **sau khi** bước đó xong; cờ chỉ được kiểm giữa các nguồn/câu (`analyze.rs:131-134`, `draft_build.rs:90-92`).
- **FFmpeg xong không kiểm file**: chỉ kiểm exit code, không kiểm tồn tại/kích thước > 0 (`draft_build.rs:183-196`) — cùng dạng bẫy BUG-H39 đã ghi trong `ISSUE_LOG.md:56`.
- **Tổng thời lượng UI tự tính lại**, không dùng `totalSec` backend: `DraftResult` nhận `items` nhưng không nhận `totalSec` (`LabWizard.tsx:654-663`, `DraftResult.tsx:30-38`).
- **Tỷ lệ tiếng gốc không điều khiển âm lượng nền**: `originalRatio` chỉ đưa vào `allocate`; âm nền cố định `DEFAULT_BED_VOLUME = 0.25` (`draft_render.rs:128`, `draft_plan.rs:104-107`).

---

## 3. Đã có gì giống "giai đoạn + cổng duyệt" và thiếu gì so với OpenMontage

### 3.1 Cái đang có

- **Thanh 4 bước + mở khoá dần**: `source → analyze → narration → draft`, lưu trong `unlockedSteps` (`WizardStepBar.tsx:14-19`, `LabWizard.tsx:48`); bấm được bước đã mở.
- **Màn duyệt kết quả phân tích**: sửa tên/tóm tắt chương, bật/tắt chương, đổi tên nhân vật, khôi phục đoạn rác (`LabWizard.tsx:557-573`).
- **Màn duyệt lời bình**: sửa từng đoạn, đổi sang thoại gốc, chèn/tách/gộp/xoá, panel thời lượng + luật dựng (`NarrationEditor.tsx:27-31`, `33-76`, `NarrationSidebar.tsx`).
- **Màn duyệt bản dựng**: bảng đoạn, ghi chú tự sửa, cảnh báo, câu chưa đặt được cảnh, huy hiệu kiểm luật, xem video nháp (`DraftResult.tsx:49-283`).
- **Kiểm trước khi dựng (một phần)**: R1–R6 (`recap_script.rs:8-13`), `allocate` trả vi phạm + `unplaced` (`allocate.rs:192-206`), tự sửa vi phạm không cần viết chữ (`draft_plan.rs:137-170`).
- **Huỷ**: phân tích và dựng nháp đều có cờ huỷ + giết cây ffmpeg (`commands.rs:162-168`, `draft_build.rs:198-202`).

### 3.2 Bảng đối chiếu OpenMontage

| Năng lực OpenMontage | Sublix hiện tại | Mức | Dẫn chứng |
|---|---|---|---|
| Chuỗi 7 giai đoạn `research → proposal → script → scene_plan → assets → edit → compose` | Chỉ có 3 khâu thật: analyze (≈research), narration (≈script), draft (≈edit). Không có proposal, scene_plan độc lập, assets (BGM/SFX/ảnh), compose trong Lab | **Thiếu 4/7** | `openmontage_README.md:369-375` · `mod.rs:19-20` · `WizardStepBar.tsx:14-19` |
| Manifest YAML: giai đoạn, công cụ, tiêu chí duyệt | Chuỗi giai đoạn hardcode bằng `const STAGE_*` + danh sách bước trong TSX; không có manifest | **Thiếu một phần** | `analyze.rs:35-41` · `draft_build.rs:30-33` · `WizardStepBar.tsx:14-19` |
| Director skill markdown cho từng giai đoạn | Chỉ 2 prompt `.md` (`recap_analyze`, `recap_narration`) nhúng bằng `include_str!`; không có skill theo giai đoạn | **Thiếu một phần** | `llm_prompt.rs:14-15` · `narration.rs:18-19` · `mod.rs:1-21` |
| Agent là bộ điều phối; Python chỉ cung cấp công cụ | Rust **hardcode** trình tự trong `build_draft_in`; LLM chỉ sinh chữ/JSON, không quyết định bước | **Khác mô hình** (code orchestrator) | `draft_build.rs:61-154` |
| Checkpoint JSON resumable | Không có checkpoint; chỉ cache thoại/cảnh và file nháp | **Đang thiếu** | `cache.rs:23-35` · `commands.rs:57-70` |
| Cổng duyệt bắt buộc; checkpoint "hoàn thành" thiếu duyệt bị từ chối | Không có hành động "Duyệt/Từ chối"; bước sau **tự chạy** khi bấm Tiếp; mở Studio không bị chặn bởi luật | **Đang thiếu** | `LabWizard.tsx:349-351`, `415-417`, `421-427` · `DraftResult.tsx:270-283` |
| Nhật ký quyết định (lựa chọn, phương án khác, độ tin cậy, lý do) | Chỉ có `notes`/`unplaced` tạm thời trong kết quả dựng, hiển thị rồi mất; không lưu ai/duyệt gì/lúc nào | **Đang thiếu** | `draft_build.rs:144-153` · `DraftResult.tsx:196-251` |
| Ngân sách: ước tính → giữ chỗ → đối soát; observe/warn/cap | Không có chi phí/token; chỉ ước lượng thời gian + ổ đĩa tĩnh; `targetDurationSec` chỉ là gợi ý trong prompt, không chặn/không đối soát | **Đang thiếu** (chỉ có "ngân sách độ dài" một phần) | `labModel.ts:113-133` · `narration.rs:37-42`, `227-257` · `draft_commands.rs:121` |
| Kiểm trước dựng: "lời hứa giao hàng", nguy cơ slideshow | Có luật R1–R6 + `unplaced`; không kiểm tổng thời lượng so với đích, không phát hiện "slideshow" | **Thiếu một phần** | `recap_script.rs:8-13` · `allocate.rs:192-206` |
| Kiểm sau dựng: ffprobe, trích khung, âm lượng, phụ đề | Không có; chỉ `ffmpeg exit == 0` | **Đang thiếu** | `draft_build.rs:183-196` |
| Chọn công cụ theo điểm 7 tiêu chí (hợp việc 30 %, chất lượng 20 %, điều khiển 15 %, tin cậy 15 %, chi phí 10 %, độ trễ 5 %, nhất quán 5 %) | Không có lớp chọn công cụ. Provider LLM lấy từ config toàn cục; TTS theo tiền tố voice id; điểm cảnh chỉ là tiêu chí xếp hạng thứ 4 khi chọn cảnh | **Đang thiếu** | `scenes.rs:44-65` · `draft_tts.rs:40` · `narration.rs:192-205` |
| 11 pipeline | 5 thẻ mẫu, 2 thẻ bật, nhưng chỉ 1 luồng recap được nối; `templateId` bị bỏ qua | **Đang thiếu** | `templates.ts:16-75` · `LabWizard.tsx:42-46` |
| Web research là giai đoạn hạng nhất | Không có; `webSearch` chỉ là chuỗi trong prompt | **Đang thiếu** | `labApi.ts:187-192` |
| Hiển thị chi phí từng lần sản xuất | Không có đếm token/chi phí | **Đang thiếu** | không có tham chiếu `token/usage/cost` trong `src-tauri/src/lab/` |

### 3.3 Hành vi cổng duyệt cần ghi nhận chính xác

1. **Tự chạy khi vào bước**: vào bước Lời bình tự gọi `lab_write_narration` nếu có `runId` và chưa từng tạo (`LabWizard.tsx:349-351`); vào bước Dựng nháp tự gọi `lab_build_draft` nếu chưa có kết quả (`415-417`).
2. **Không có nút Duyệt**: chỉ có nút "Tiếp" của footer (`StepFooter` dùng `onNext`), không có trạng thái "đã duyệt/đã từ chối", không có người duyệt/thời điểm.
3. **"Mở trong Studio" không kiểm điều kiện**: nút luôn bật (`DraftResult.tsx:270-283`); handler chỉ kiểm có đường dẫn (`LabWizard.tsx:421-427`), nên mở được cả khi `rulesPassed=false`, còn `warningsCount`/`unplaced`.
4. **"Viết lại bằng AI" ghi đè không hỏi**: `handleGenerateNarration` thay toàn bộ `recapItems` (`LabWizard.tsx:323-340`), nút nằm ngay trong editor (`NarrationEditor.tsx:91-101`).
5. **Duyệt chương vô hiệu**: `included` của chương không được gửi xuống, backend vẫn viết lời bình cho mọi chương (`narration_write.rs:30-40`).
6. **Khôi phục rác vô hiệu**: `restored` chỉ đổi state UI (`LabWizard.tsx:570-572`); `draft_plan` dựng lại `JunkRange` từ `analysis.junk` gốc và bỏ qua `restored` (`draft_plan.rs:65-84`).

---

## 4. Nợ kỹ thuật chặn việc mở rộng

### 4.1 File > 300 dòng

| File | Số dòng | Ghi chú |
|---|---:|---|
| `src/views/lab/wizard/LabWizard.tsx` | **728** | Chứa cả state 4 bước, gọi API, auto-run, mock toggle, toast, mock project |
| `src/views/lab/labModel.ts` | **726** | Luật dựng TS + mapping + estimator + mock-mode + DubbingProject→Tab |
| `src/views/lab/labApi.ts` | **638** | API thật + mock + xử lý 2 bộ sự kiện + buffer |
| `src/views/lab/recap/SourceStep.tsx` | **382** | Toàn bộ form nguồn + tuỳ chọn |
| `src/views/lab/labMock.ts` | **378** | Dữ liệu mẫu |
| `src/views/lab/lab.css` | 565 | CSS của cả tab |

Backend giữ đúng quy tắc <300 dòng: file lớn nhất là `allocate_tests.rs` 296, `probe.rs` 293, `narration.rs` 288 (đã gồm test nhúng). **Nợ 300 dòng nằm ở frontend**, không phải Rust.

### 4.2 Cứng một loại video (recap game)

- `LabWizard` nhận `templateId` trong props nhưng **không dùng** (`LabWizard.tsx:33-46`).
- `LabView.handleOpenDraft` luôn đặt `recap-game` (`LabView.tsx:22-25`).
- Thanh bước ghi cứng "Recap game story" (`WizardStepBar.tsx:47`); toàn bộ copy (nguồn gameplay, chương, nhân vật, tỷ lệ thoại gốc) là ngữ nghĩa recap.
- 5 thẻ mẫu nhưng chỉ recap có luồng; `reel-highlight` bật nhưng bấm vào chạy đúng wizard recap (`templates.ts:29-39`, `LabWizard.tsx:42-46`). Ba thẻ còn lại `enabled: false`.
- Backend dùng kiểu đặc thù: `RecapItem`/`RecapScript`/R1–R6 (`recap_script.rs:8-13`, `78-108`), `source_idx` + `keep_original` (`recap_script.rs:83-102`), speaker cố định `narrator`/`orig` (`to_studio.rs:75-94`), prompt game (`narration.rs:18-19`).
- Cluster "recap" xuyên suốt `allocate`/`draft_plan`/`to_studio`; không có interface/registry pipeline để cắm loại video khác.

### 4.3 Phụ thuộc MiniMax/LLM

- Tóm tắt chương: gọi LLM **từng cụm ~10 phút**, thử lại 1 lần, timeout 180 s (`analyze_summary.rs:37-79`, `llm_prompt.rs:18`, `50-82`).
- Viết lời bình: gọi LLM **từng chương**, không có phương án dự phòng khi LLM hỏng; hết chương rỗng ⇒ lỗi "chưa có chương nào" (`narration_write.rs:49`, `85-87`).
- Nhãn UI mặc định "MiniMax-M3" (`LabWizard.tsx:55`), map provider ở `110-116`; label giai đoạn vẫn ghi "MiniMax" dù provider là Ollama (`AnalyzeProgress.tsx:14`).
- `isLlmConfigured` coi `local`/`ollama` là sẵn sàng **không kiểm tra sức khoẻ** (`labModel.ts:391-400`). Máy dev đang dùng Ollama iGPU (`PROJECT_STATE.md:20-21`); `llama-server.exe` từng bị Smart App Control chặn (`ISSUE_LOG.md:23`).
- Không có đếm token/chi phí, không streaming, không huỷ HTTP giữa chừng; huỷ chỉ được kiểm giữa các cụm/chương (`analyze_summary.rs:41-44`).
- OCR và web research được UI hứa nhưng không có ⇒ hiểu cốt truyện phụ thuộc **hoàn toàn** vào STT + LLM; game ít thoại (Souls, hành động) sẽ ra chương "Chưa tóm tắt được" (`analyze_summary.rs:100-119`).

### 4.4 Chạy trên máy AMD không có GPU NVIDIA

- STT dùng lại pipeline lồng tiếng, engine theo `stt_engine_preference`; không CUDA thì CPU/ROCm theo preset (`analyze_sources.rs:76-95`; `PROJECT_STATE.md:18-21`).
- Quét cảnh dùng ffmpeg CPU (`probe.rs:115-150`). Số đo C2: **2,3–3,7 s mỗi phút video** (`docs/XUONG_AI_PLAN.md:44`); 10 giờ ≈ 23–37 phút chỉ riêng quét (`docs/RECAP_WORKFLOW.md:94`). Số này là ffmpeg CPU nên áp dụng được cho máy AMD, nhưng chưa đo lại trên máy dev **[ước tính]**.
- Dựng nháp không truyền encoder GPU: `run_ffmpeg` chỉ `-y -i … -filter_complex … output` (`draft_build.rs:157-173`); ffmpeg mặc định libx264 CPU. Không thấy `h264_amf`/`h264_nvenc` trong `draft_render.rs`.
- TTS Kokoro chạy `--device auto`, fallback CPU (`docs/TTS_GPU_KOKORO.md`, BUG-H44 trong `ISSUE_LOG.md:61`).
- Rủi ro lớn nhất không phải tốc độ mà **không có resume**: cache chỉ ghi **sau khi xong cả một video nguồn** (`analyze.rs:219-227`); video 4 giờ lỗi giữa chừng thì mất toàn bộ phần đã nhận dạng. 10 giờ gameplay trên CPU có thể vượt nhiều giờ chạy **[ước tính]**.
- Không có hàng đợi/khoá job: hai lượt phân tích + một lượt dựng có thể tranh CPU/RAM/VRAM cùng lúc (`commands.rs:107`, `draft_commands.rs:132`).

### 4.5 Nợ khác đáng ghi

- `RUNS` giữ `LabAnalysis` (transcript + scenes) trong RAM đến khi `lab_forget_analysis`; rời wizard mới xoá, còn nếu không thì phình theo số lượt (`commands.rs:57-70`).
- Cache không có TTL/dọn dẹp; `scenes` trong cache là dữ liệu chết (`cache.rs:29-35`, `analyze_sources.rs:56-59`).
- `lab_data_dir` dùng `app_config_dir` chứ không phải data dir (`analyze_sources.rs:22-31`).
- Dự án nháp không có `schema_version`; gắn chặt vào `DubbingProject` (`to_studio.rs:96-114`).
- Mapping sang Studio đặt `hasAudio: false` cho mọi segment và `hadAudio: true` cho tab (`labModel.ts:696-724`): Studio thấy lời thoại dạng text, còn audio lời bình chỉ nằm trong `draft.mp4`; muốn sửa từng câu phải tạo lại TTS.
- Tiêu đề tab Studio thật lấy tên file `draft.mp4` (`labApi.ts:617-621`), không phải "Recap — …" như thiết kế (`UI_REDESIGN_PLAN.md:873`).
- Suất sự kiện `dubbing:progress` vẫn phát ra trong lúc phân tích Lab (do dùng lại `analyze_and_create_project_full`), nhưng không có listener Lab nào; chỉ gây nhiễu log/Process Center (`dubbing/mod.rs:2528-2544`).
- Không có lệnh liệt kê/xoá bản nháp; không có "mở lại bản nháp" thật (`DraftList` chỉ mock).
- Thiết kế yêu cầu chọn lại file nguồn khi mất file, chọn tuyến/lượt chơi, hàng đợi việc nặng — đều chưa có (`UI_REDESIGN_PLAN.md:882-888`).
- C5 (gộp hồi, ngân sách thời lượng, cache theo cụm) không có trong checkout này: `git branch` chỉ có `master`, `pc3090-version`, `temp-mavis-state`; `PROJECT_STATE.md:16` ghi nhánh `wip/lab-c5` là local, không thấy ở đây.

---

## 5. Bảng khoảng trống xếp theo mức ưu tiên

### 5.1 Cái đã đủ (nền tái dùng được)

| Hạng mục | Mức | Dẫn chứng |
|---|---|---|
| STT có thứ tự ưu tiên: dự án Studio → cache → SRT → engine của app | **Đủ** | `analyze_sources.rs:3-9`, `44-95` |
| Chấm điểm cutscene + lọc rác + luật dựng R1–R6 | **Đủ** (heuristic, thiếu tầng HUD) | `cutscene.rs:1-30`, `junk_filter.rs`, `recap_script.rs:8-13` |
| Khớp cảnh theo thời lượng TTS thật, chống trùng, tránh rác, tự sửa vi phạm không cần chữ | **Đủ** | `allocate.rs:133-207`, `draft_plan.rs:137-170` |
| TTS thật + đo WAV + ffmpeg + huỷ + xuất `DubbingProject` | **Đủ** | `draft_tts.rs:19-48`, `draft_build.rs:61-208`, `to_studio.rs:34-131` |
| Báo lỗi/tiến trình/huỷ ở mức người dùng | **Đủ một phần** (huỷ không cắt STT/TTS đang chạy) | `commands.rs:84-168`, `draft_commands.rs:110-189` |

### 5.2 Bảng khoảng trống

| # | Khoảng trống | Mức | Bằng chứng | Ưu tiên |
|---|---|---|---|---|
| 1 | Dữ liệu mock nằm trong luồng thật (nguồn, game, chương, kịch bản, nhãn "Tự lưu", "Từ Studio", web search) | **Đang thiếu** (dữ liệu thật/ranh giới mock) | `LabWizard.tsx:66-83`, `165-240`; `WizardStepBar.tsx:85`; `labApi.ts:190-192` | **P0** |
| 2 | Checkpoint thống nhất + resume theo giai đoạn/nguồn | **Đang thiếu** | `commands.rs:57-70`; `cache.rs:23-35` | **P0** |
| 3 | Sửa ở màn duyệt có hiệu lực xuống bước sau (chương, nhân vật, rác, thời lượng đích) | **Thiếu một phần** | `LabWizard.tsx:561-572`; `narration_write.rs:30-40`; `draft_plan.rs:65-84` | **P0** |
| 4 | Cổng duyệt thật (Duyệt/Từ chối, chặn bước sau, chặn mở Studio khi chưa đạt) | **Đang thiếu** | `LabWizard.tsx:349-351`, `415-417`, `421-427` | **P0** |
| 5 | Danh sách bản nháp thật + mở lại/làm tiếp | **Đang thiếu** | `TemplateLibrary.tsx:55`; `LabView.tsx:22-25` | **P0** |
| 6 | Nhật ký quyết định (chọn gì, phương án khác, độ tin cậy, lý do) | **Đang thiếu** | `draft_build.rs:144-153`; `DraftResult.tsx:196-251` | **P1** |
| 7 | Ngân sách/chi phí API: ước tính, giữ chỗ, đối soát, ngưỡng chặn | **Đang thiếu** | `labModel.ts:113-133`; không có token/cost trong `lab/` | **P1** |
| 8 | Kiểm chất lượng **sau** dựng (ffprobe, khung, âm lượng, phụ đề) | **Đang thiếu** | `draft_build.rs:183-196` | **P1** |
| 9 | Kiểm **trước** dựng: tổng thời lượng so với đích, nguy cơ slideshow | **Thiếu một phần** | `recap_script.rs:8-13`; `allocate.rs:192-206` | **P1** |
| 10 | Nhiều loại pipeline + định tuyến theo thẻ mẫu | **Đang thiếu** | `LabWizard.tsx:42-46`; `templates.ts:16-75` | **P1** |
| 11 | OCR đọc chữ trong game + research web thật | **Đang thiếu** | `AnalyzeProgress.tsx:9-15`; `analyze_sources.rs:130-144`; `labApi.ts:190-192` | **P1** |
| 12 | Manifest giai đoạn + tiêu chí duyệt dạng dữ liệu (không hardcode) | **Thiếu một phần** | `analyze.rs:35-41`; `draft_build.rs:30-33` | **P1** |
| 13 | Lỗi giữa chừng: thử lại từ chương/cụm, giữ phần đã xong | **Thiếu một phần** (có fallback chương, nhưng chạy lại cả lượt) | `analyze_summary.rs:68-88`; `commands.rs:128-155` | **P1** |
| 14 | Chọn cảnh theo nội dung + top-3 ứng viên cho câu khớp yếu | **Đang thiếu** (chỉ thứ tự/thời lượng, score là tie-break) | `scenes.rs:44-65` | **P2** |
| 15 | Chọn công cụ theo điểm 7 tiêu chí | **Đang thiếu** | `draft_tts.rs:40`; `narration.rs:192-205` | **P2** |
| 16 | Bước assets (BGM/SFX/ảnh) và compose trong Lab | **Đang thiếu** (đẩy hết sang Studio) | `WizardStepBar.tsx:14-19`; `to_studio.rs:34-115` | **P2** |
| 17 | Hàng đợi job nặng + ETA thật + khoá một-lượt | **Thiếu một phần** (chỉ ước lượng tĩnh) | `labModel.ts:113-133`; `commands.rs:107` | **P2** |
| 18 | Chọn lại file nguồn khi mất file, chọn tuyến/lượt chơi | **Đang thiếu** | `UI_REDESIGN_PLAN.md:882-888`; không có mã | **P2** |
| 19 | Vòng đời cache/dữ liệu: TTL, dọn nháp cũ, đọc lại `scenes` | **Thiếu một phần** | `cache.rs:80-97`; `draft_commands.rs:204-211` | **P2** |
| 20 | Đo hiệu năng thật trên máy AMD (STT/quét/TTS/encode) | **Đang thiếu số đo** | `PROJECT_STATE.md:18`; `XUONG_AI_PLAN.md:44` | **P2** |

---

## 6. Nguồn đã đọc và giới hạn của lần kiểm

### 6.1 Mã đã đọc

- Backend: `src-tauri/src/lab/mod.rs`, `commands.rs`, `analyze.rs`, `analyze_sources.rs`, `analyze_summary.rs`, `analysis_types.rs`, `cache.rs`, `transcript.rs`, `llm_prompt.rs`, `llm_json.rs`, `narration.rs`, `narration_write.rs`, `draft.rs`, `draft_commands.rs`, `draft_build.rs`, `draft_tts.rs`, `draft_plan.rs`, `draft_render.rs`, `allocate.rs`, `recap_script.rs`, `scenes.rs`, `original.rs`, `cutscene.rs`, `probe.rs`, `to_studio.rs`, `junk_filter.rs`.
- Frontend: `src/views/lab/*` (LabView, labApi, labModel, labMock, templates, TemplateLibrary, TemplateCard, DraftList, `wizard/*`, `recap/*`), `src/views/SettingsView.tsx` (tab lab), `src/views/SublixStudioView.tsx` (topbar), `src/views/studio/StudioTabsHost.tsx`, `src/lib/studio/sessionStore.ts`, `src/lib/tauri.ts` (lab bindings).
- Tích hợp: `src-tauri/src/lib.rs:379-387` (9 lệnh `lab_*`), `src-tauri/src/dubbing/mod.rs` (pipeline STT dùng lại), `src-tauri/src/config.rs` (provider mặc định `local`).

### 6.2 Tài liệu đã đọc

- `docs/XUONG_AI_PLAN.md` (kế hoạch v0.16, trạng thái tạm dừng, checklist C1–C5/U1).
- `docs/RECAP_WORKFLOW.md` (quy trình 4 vai, 2 điểm duyệt, chi phí 10 giờ, 11 việc R3-x).
- `docs/GAME_RECAP_RESEARCH.md` (công cụ, VLM, phân cảnh).
- `docs/LAB_RENDER_ENGINES.md` (FFmpeg+ASS vs Remotion/Revideo/HyperFrames).
- `docs/RECAP_TOOLS_DEEPDIVE.md` (NarratoAI, luật dựng, cấu trúc script).
- `docs/UI_REDESIGN_PLAN.md` §4.14 (đặc tả UI/gate/auto-save/trạng thái).
- `agent-team/PROJECT_STATE.md` (máy dev AMD, provider Ollama, C5 dở dang), `agent-team/ISSUE_LOG.md` (BUG-H09, H39, H44).
- `brief_lab_common.md`, `brief_lab_B.md`, `openmontage_README.md` (đối chiếu năng lực; không chép).

### 6.3 Chưa kiểm chứng / giới hạn

- **Không chạy app, không build, không đo**. Mọi con số thời gian/CPU/GPU ngoài tài liệu đều là **[ước tính]**.
- Chưa kiểm hành vi thật của Ollama/Qwen trên máy AMD với prompt dài; chỉ đọc mã + trạng thái dự án.
- Chưa kiểm GUI thật của Studio sau khi mở `prebuiltTab` (chỉ đọc luồng `StudioTabsHost` + `lab_load_draft_project`).
- Số dòng file lấy tại checkout hiện tại; có thể lệch nếu thợ khác đang sửa (working tree đang có thay đổi của việc khác).
- Nhánh `wip/lab-c5` không có trong checkout này; mọi kết luận về C5 (arcs/budget/cache theo cụm) chỉ dựa trên tài liệu, không dựa trên mã.
