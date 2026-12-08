# TSK-LAB-PLAN-C — Trải nghiệm & mô hình trạng thái "Xưởng AI" kiểu workflow

> **Loại việc:** chỉ lập kế hoạch, **không sửa code, không build/chạy app**.
> **Người làm:** thợ C (OpenCode) · **Ngày:** 2026-11-10 · **Nhánh tham chiếu:** `pc3090-version`
> **Đọc trước:** `docs/RECAP_WORKFLOW.md`, `docs/XUONG_AI_PLAN.md`, `docs/UI_REDESIGN_PLAN.md §4.14`, `src/views/lab/*`, `src-tauri/src/lab/*`.
> **Ký hiệu:** `[ước tính]` = chưa đo trên máy thật · `[đã có]` = đọc thấy trong repo · `[nguồn]` = có trong tài liệu nội bộ/nguồn dẫn.
> **Về OpenMontage:** chỉ học **ý tưởng** (giai đoạn, cổng duyệt, checkpoint, nhật ký quyết định, ngân sách). Không chép code/văn bản — giấy phép AGPLv3.

---

## 0. Tóm tắt 10 dòng cho PO

1. Giữ nguyên **trình hướng dẫn từng bước** đang có; thêm một **"Bảng quy trình"** nhìn được toàn dự án, hai chế độ xem chung một trạng thái.
2. Bảng gồm 5 vùng: đầu dự án (chế độ + chi phí/thời gian), dải giai đoạn, bảng giai đoạn, panel **cổng duyệt**, ngăn kéo **nhật ký quyết định**.
3. Mỗi giai đoạn có 9 trạng thái: chưa làm · sẵn sàng · đang chạy · chờ duyệt · cần sửa · đã duyệt · lỗi · đã dừng · **cũ**.
4. **Cổng duyệt** chia 4 loại: ★ bắt buộc · ☆ tuỳ chọn (chỉ câu yếu) · ⚙ tự động · — không cổng. Duyệt gắn với **hash của artifact**, sửa nội dung là duyệt tự hết hiệu lực.
5. Sửa giai đoạn trước ⇒ các giai đoạn sau thành **"cũ"**, không xoá; hiện "dựa trên bản v2" + nút chạy lại từ đây. Không tự động chạy lại.
6. Dự án lưu ở `lab-projects/<id>/`: `project.json` (chỉ mục + trạng thái), `checkpoints/<stage>@vN.json` (kết quả), `decisions.jsonl` (nhật ký), `budget.json` (ngân sách). Ghi atomic + `.bak`; mở lại là làm tiếp.
7. Ba pipeline ưu tiên: **Recap game** (giá trị cao, đã có ~60–70 % khâu), **Lồng tiếng/Dịch lại video có sẵn** (tái dùng nhiều nhất, nên làm sớm), **Cắt clip ngắn** (mới nhiều, để sau).
8. Chế độ **Rẻ** (máy này, 0 đ API) / **Tốt** (API), cho phép **ghi đè từng giai đoạn**. Trước mỗi giai đoạn tốn tiền, app báo **khoảng giá + thời gian**, xin xác nhận; ngân sách có 3 mức observe/warn/cap.
9. Máy **AMD không NVIDIA vẫn chạy được toàn bộ đường Rẻ** bằng CPU/iGPU: STT whisper.cpp CPU, TTS Kokoro ONNX CPU, render ffmpeg CPU, Ollama qua ROCm; chỉ VLM lớn / Demucs / tracking là phải hạ cấp hoặc bỏ.
10. Cần PO chốt 6 điểm ở §1–§5 (bảng mặc định hay wizard mặc định, có chặn xuất khi "cũ" không, mức ngân sách mặc định, thứ tự pipeline, cách xử lý Demucs trên AMD, giá có tự cập nhật không).

---

## 1. Bảng quy trình (Workflow Board)

### 1.1 Nguyên tắc

1. **Một dự án = một bảng**, không phải một wizard câm. Người quay lại sau 2 ngày phải thấy ngay: đang ở đâu, cái gì chờ mình, cái gì đã cũ.
2. **Không hộp đen một bấm.** Mọi giai đoạn có cổng ★ đều dừng chờ người; máy chỉ được tự chạy tiếp qua cổng ⚙.
3. **Không có trình dựng thứ hai.** Kết quả cuối vẫn mở sang Studio; bảng chỉ điều phối và duyệt.
4. **Chỉ dùng token Cinema Dark** đang có (`--ac`, `--ok`, `--warn`, `--dang`, `--step-sub`, `--bg-card`…). Không màu mới, không "✨ Magic".
5. **Bảng và wizard là hai cách xem cùng một dự án**: bảng để giám sát/duyệt; wizard để sửa nội dung từng bước. Chuyển đổi không mất dữ liệu.

### 1.2 Bố cục tổng (màn ≥ 1440 px)

```
┌─ Xưởng AI › Recap — Elden Ring ─────────────────────────────────────────────────────────────┐
│ [Rẻ ▾] 10 phút · 3 video · 10:32:10       ⏱ 02:14:20 / ước 03:10     💵 0 đ / ngân sách 5 $ │
│ Tiến độ  ██████████████░░░░░░  5/8 giai đoạn · 2 cổng chờ bạn · 1 giai đoạn CŨ             │
│                                                    [Xem từng bước] [Nhật ký ▾] [⋯]          │
├─ DẢI GIAI ĐOẠN ─────────────────────────────────────────────────────────────────────────────┤
│ ①Nguồn ✓ ── ②Quét ✓ ── ③Hiểu ✓ ── ④Hồ sơ ★◆ ── ⑤Lời bình ★◆ ── ⑥Dựng ☆○ ── ⑦Studio ○ ─ ⑧QC ○│
├─ BẢNG GIAI ĐOẠN ────────────────────────────────────────────────────────────────────────────┤
│ # │ Giai đoạn        │ Trạng thái    │ Kết quả        │ Thời gian │ Chi phí │ Cổng   │ Việc  │
│ ① │ Nguồn & tuỳ chọn │ ✓ Đã duyệt    │ 3 file · 10:32 │ 0:00      │ 0 đ     │ ★      │ Xem   │
│ ② │ Quét             │ ✓ Đã duyệt    │ 3 cache · 41 cảnh│ 1:42:10 │ 0 đ     │ ⚙      │ Xem   │
│ ③ │ Hiểu video       │ ✓ Đã duyệt    │ 612 sự kiện    │ 0:18:44   │ 0 đ     │ ☆      │ Xem   │
│ ④ │ Hồ sơ cốt truyện │ ◆ Chờ duyệt   │ 18 nhân vật · 9 beat│ 0:01:11│ 300 đ  │ ★      │ Duyệt │
│ ⑤ │ Lời bình         │ ⧗ CŨ (v3)     │ 46 đoạn · 10:24│ 0:02:20  │ 0 đ     │ ★      │ Chạy  │
│ ⑥ │ Dựng nháp        │ ○ Chưa làm    │ —              │ —         │ —       │ ☆      │ —     │
│ ⑦ │ Studio           │ ○ Chưa làm    │ —              │ —         │ —       │ —      │ —     │
│ ⑧ │ Kiểm & xuất      │ ○ Chưa làm    │ —              │ —         │ —       │ ⚙      │ —     │
├─ CHI TIẾT GIAI ĐOẠN ĐANG CHỌN (⑤ Lời bình) ──────────────────────────────────────────────────┤
│ Bản v3 · dựa trên Hồ sơ v2 · 46 đoạn · 10:24 / 10:00 (±2,4 %) · R1–R6 ✓ · 2 câu khớp yếu     │
│ [Xem 46 đoạn] [So sánh v2→v3] [Mở trong Studio]                    [Chạy lại ▾] [Duyệt ›]    │
└─────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Panel "Cổng duyệt"** là panel phải (hoặc ngăn kéo 420 px khi hẹp), mở khi chọn một giai đoạn đang `chờ duyệt` / `cần sửa`:

```
┌─ Cổng duyệt · ④ Hồ sơ cốt truyện · v2 ───────────────┐
│ Checklist                                             │
│ ✓ Có nguồn ngoài (wiki 62 %)                          │
│ ✓ 18 nhân vật, không trùng tên                        │
│ ✓ 9 beat đều có mốc hoặc "không có cảnh"              │
│ ! 2 tên Hán-Việt chưa đối chiếu                       │
│                                                       │
│ So với v1: +3 nhân vật, +2 beat, sửa 5 tên            │
│ [Xem thay đổi]                                        │
│                                                       │
│ Ghi chú: [........................................]   │
│ [✓ Duyệt giai đoạn] [↺ Yêu cầu sửa] [Chạy lại ▾]      │
│ Duyệt có điều kiện ⋯ (bắt buộc ghi lý do)              │
└───────────────────────────────────────────────────────┘
```

### 1.3 Từng vùng & nội dung

**A. Đầu dự án (cao 76–92 px)**
- Tên dự án + pipeline (sửa được tên).
- Chip chế độ **Rẻ / Tốt / Tuỳ chỉnh** (mở popover đổi nhanh, xem §4).
- Tóm tắt nguồn: số file, tổng thời lượng; cảnh báo file mất.
- **Thanh chi phí**: `đã dùng / ngân sách`, chia đoạn theo giai đoạn; màu `--ok` < 80 %, `--warn` 80–100 %, `--dang` > 100 %. Bấm mở `budget.json` dạng bảng.
- **Thanh thời gian**: `đã chạy / ước còn lại`; tách "máy chờ" và "chờ bạn duyệt" (thời gian người dùng không tính vào ETA máy).
- Nút chuyển **Xem từng bước** (wizard cũ) · **Nhật ký** · menu `⋯` (Nhân bản dự án, Xuất nhật ký, Dọn dung lượng, Lưu trữ).
- Dải cảnh báo toàn cục khi: mất file nguồn, thiếu model, thiếu API key, ngân sách vượt, có giai đoạn cũ.

**B. Dải giai đoạn**
- Mỗi giai đoạn 1 nút: số thứ tự/vòng trạng thái + tên ngắn + badge cổng (`★` `☆` `⚙`).
- Vạch nối: xám = chưa qua; xanh = đã duyệt; **vàng gạch chéo = cũ**; đỏ = lỗi.
- Bấm để chọn; `←/→` di chuyển; `Enter` mở chi tiết.
- Cuộn ngang chỉ trong dải này khi < 1280 px; không cuộn ngang cả trang.
- Giai đoạn đang chạy có vòng % và nhịp thở nhẹ (giảm chuyển động nếu `prefers-reduced-motion`).

**C. Bảng giai đoạn (vùng chính)**
- 8 cột như ASCII trên. Cột "Việc" đổi theo trạng thái: `Bắt đầu` · `Duyệt` · `Sửa` · `Chạy lại` · `Xem lỗi` · `Mở Studio`.
- Chỉ **một nút chính** trên màn hình tại một thời điểm: nút của giai đoạn đang chờ người. Các nút khác là nút phụ.
- Hàng đang chọn mở rộng ngay dưới (accordion), không mở modal trừ khi xem thay đổi/so sánh.
- Cột Kết quả hiện **artifact cụ thể** (số đoạn, số beat, đường dẫn tương đối), bấm mở xem trước; không hiện hash kỹ thuật ở chế độ thường (chỉ trong "Chi tiết kỹ thuật").
- Cột Thời gian: `thực tế / ước` + nguồn đo (`máy này`, `API`, `chờ duyệt`).
- Cột Chi phí: `0 đ` cho giai đoạn local; `~18.000 đ` cho giai đoạn API; tooltip bảng token.

**D. Panel chi tiết / cổng duyệt**
- Tiêu đề: giai đoạn + phiên bản + hash rút gọn (trong tooltip).
- **Checklist** chia 3 nhóm: nội dung (người), kỹ thuật (máy), nguồn/license.
- **So sánh** với bản trước: văn bản (diff), bảng (nhân vật/beat), danh sách cảnh (thêm/xoá/đổi).
- **Ghi chú duyệt** (tuỳ chọn, bắt buộc khi duyệt có điều kiện/yêu cầu sửa).
- **Nút:**
  - `✓ Duyệt giai đoạn` — chỉ bật khi đủ điều kiện bắt buộc hoặc đã ghi lý do override.
  - `↺ Yêu cầu sửa` — mở ô lý do + chọn phạm vi: *chỉ giai đoạn này* / *kèm ghi chú cho các giai đoạn sau*.
  - `Chạy lại ▾` — menu: *Chạy lại giai đoạn này* · *Chạy lại từ đây đến hết* · *Chạy lại và giữ chỉnh tay ở Studio* (chỉ khi có Studio).
  - `Huỷ` (danger) khi đang chạy.
- Không cho duyệt bằng phím tắt đơn; `Ctrl+Enter` chỉ dùng khi panel đang mở và không ở ô ghi chú.

**E. Nhật ký quyết định**
- Ngăn kéo dưới (cao 260 px) hoặc panel phải tuỳ chỗ; mở bằng nút "Nhật ký".
- Mỗi dòng: giờ · giai đoạn + phiên bản · hành động (Duyệt / Yêu cầu sửa / Chạy lại / Duyệt ngân sách / AI chọn model / Đánh dấu cũ) · người thực hiện (bạn/AI) · lý do · chi phí phát sinh · liên kết artifact.
- Lọc theo giai đoạn/hành động; tìm chữ; nút **Xuất .md** để gửi hỗ trợ.
- Nhật ký **chỉ ghi thêm**, không sửa/xoá. Sửa sai thì ghi thêm dòng "đính chính".

**F. Trạng thái rỗng / lỗi / mất file**
- Không có dự án: dùng lại `TemplateLibrary` (thư viện mẫu) + `DraftList` (dự án gần đây) — đổi nhãn "Bản nháp" → "Dự án".
- Chưa cấu hình LLM: `MissingAIState` + nút mở Cài đặt.
- Lỗi giai đoạn: `LabErrorState` + "Thử lại từ giai đoạn dở dang" + chi tiết kỹ thuật thu gọn.
- Mất file nguồn: banner đỏ, nút "Chọn lại file…" khớp theo thời lượng/kích thước; chặn các giai đoạn cần file, không chặn sửa lời bình.

### 1.4 Ngôn ngữ trạng thái (icon + chữ, không chỉ màu)

| Trạng thái | Icon | Nhãn | Màu | Hành vi |
|---|---|---|---|---|
| Chưa làm | ○ | Chưa làm | `--t4` | Chờ giai đoạn trước |
| Sẵn sàng | ◇ | Sẵn sàng | `--t3` | Có thể bắt đầu |
| Đang chạy | ◐ + % | Đang chạy 42 % | `--ac` | Có huỷ, xem tiến trình |
| Chờ duyệt | ◆ | Chờ duyệt | `--ac` | Mở panel cổng |
| Cần sửa | ↺ | Cần sửa | `--warn` | Mở ghi chú + chạy lại |
| Đã duyệt | ✓ | Đã duyệt | `--ok` | Xem kết quả, chạy lại |
| Lỗi | ! | Lỗi | `--dang` | Xem lỗi, thử lại |
| Đã dừng | ⏸ | Đã dừng | `--t3` | Tiếp tục từ checkpoint |
| Cũ | ⧗ | Cũ · dựa trên v2 | `--warn` + sọc chéo | Chạy lại / duyệt lại |
| Bỏ qua | – | Bỏ qua | `--t4` | Chỉ giai đoạn tuỳ chọn |

**Quy ước màu:** không dùng màu mới; "cũ" dùng `--warn` + nền sọc chéo giống đoạn bị lọc trong `lab.css`; "chờ duyệt" dùng `--ac` (không dùng đỏ, tránh hiểu là lỗi).

### 1.5 Tái dùng component & CSS `[đã có]`

| Vùng mới | Dùng lại | Cách dùng |
|---|---|---|
| Đầu dự án | `wizard/WizardStepBar.tsx` (khung `.lab-wizard-stepbar`), `recap/NarrationSidebar.tsx` (hộp thống kê) | Giữ chiều cao 58–92, token màu; thêm thanh chi phí |
| Dải giai đoạn | `WizardStepBar` (`.lab-step-item`, `.lab-step-circle`, `.lab-step-divider`) | Đổi dữ liệu 4 bước → mảng stage của pipeline; giữ nguyên trạng thái active/completed |
| Tiến trình trong hàng | `recap/AnalyzeProgress.tsx` | Tái dùng danh sách giai đoạn con + thanh %; truyền mảng stage con thay vì 5 bước cố định |
| Bảng giai đoạn | `DraftList.tsx` (`.lab-draft-item`, `.lab-draft-meta`) + `AnalyzeProgress` | Hàng chọn được, grid; bọc `role="list"` |
| Xem kết quả | `recap/DraftResult.tsx`, `.lab-player-mock` | Khung xem trước + danh sách đoạn; không viết player mới |
| Duyệt hồ sơ | `recap/ChapterList.tsx`, `CharacterTable.tsx`, `JunkList.tsx` | Dùng cho diff/sửa nhanh nhân vật, beat, đoạn lọc |
| Duyệt lời bình | `recap/NarrationEditor.tsx`, `NarrationBlock.tsx`, `RewritePopover.tsx`, `NarrationSidebar.tsx` | Mở từ bảng khi bấm "Xem 46 đoạn"; giữ nguyên roving focus |
| Nút & footer | `wizard/StepFooter.tsx`, `.lab-btn-primary`, `.lab-btn-secondary` | Một nút chính; nút phụ cùng hàng |
| Trạng thái lỗi | `recap/LabStates.tsx` (`MissingAIState`, `LabErrorState`) | Mở rộng thêm `PausedState`, `StaleState`, `MissingSourceState` |
| Chế độ xem | `LabView.tsx` | `activeTemplateId` + thêm `viewMode: "board" \| "wizard"`; giữ nguyên `onOpenStudioProject` |
| Logic thuần | `labModel.ts` (`formatDur`, `processingEstimate`, `checkRecapRules`, `ratioToMinutes`) | Dùng lại, không viết lặp; thêm module thuần mới cho state machine |

**Quy ước code khi làm thật (để sau, không làm bây giờ):** mỗi file < 300 dòng; state machine là module thuần có test; không đổi `lab.css` toàn cục nếu chỉ cần class mới `lab-flow-*`.

### 1.6 Co giãn & bàn phím

- **≥ 1440 px:** bảng 8 cột + panel phải 420 px.
- **1024–1439 px:** panel phải thành ngăn kéo; bảng ẩn cột "Chi phí" gộp vào "Thời gian"; dải giai đoạn cuộn ngang trong khung.
- **< 1024 px:** bảng chuyển thành danh sách dọc (mỗi giai đoạn 1 thẻ), mặc định mở wizard.
- **Bàn phím:** `↑/↓` chọn giai đoạn; `←/→` đổi giai đoạn trong dải; `Enter` mở chi tiết; `Ctrl+Enter` nút chính của panel; `Esc` đóng ngăn kéo, **không** huỷ chạy; `Alt+←/→` chuyển bảng ↔ wizard.
- **ARIA:** dải giai đoạn `nav aria-label="Giai đoạn dự án"`; mỗi nút `aria-current="step"` khi chọn; trạng thái đọc được (`aria-label="Giai đoạn 5, Lời bình, chờ duyệt"`); tiến trình `role="progressbar"` + `aria-live="polite"` chỉ khi đổi giai đoạn.

### 1.7 Câu hỏi mở cho PO — mục 1

1. **Mặc định mở bảng hay wizard?** Đề xuất: người mới mở wizard, dự án đã có kết quả mở bảng; nhớ lựa chọn theo dự án.
2. **Có cho duyệt ngay trên hàng bảng không?** Đề xuất: không, chỉ duyệt trong panel để tránh bấm nhầm.
3. **Nhật ký để ngăn kéo dưới hay tab riêng?** Đề xuất: ngăn kéo dưới, mở rộng được; tab riêng chỉ khi cần audit sâu.
4. **Có hiện hash/đường dẫn kỹ thuật ở chế độ thường không?** Đề xuất: ẩn sau "Chi tiết kỹ thuật".

---

## 2. Mô hình trạng thái

### 2.1 Máy trạng thái của dự án

Trạng thái dự án là **trạng thái suy ra** từ các giai đoạn + việc đang chạy, không phải người dùng tự đặt.

```
                 ┌──────────┐
                 │  draft   │  (mới tạo, chưa chạy gì)
                 └────┬─────┘
                      │ bắt đầu giai đoạn
                      ▼
              ┌───────────────┐   mọi cổng ★ đã duyệt + QC xong
              │  in_progress  │ ───────────────────────────────► ┌──────────┐
              └───┬───────┬───┘                                  │ complete │
        lỗi       │       │  không còn job chạy, có cổng chờ     └────┬─────┘
                  ▼       ▼                                          │ lưu trữ
           ┌──────────┐  ┌────────────┐                             ▼
           │ blocked  │  │ needs_user │                        ┌──────────┐
           │ _error   │  │ (chờ bạn)  │ ── người xử lý xong ──► │ archived │
           └────┬─────┘  └─────┬──────┘                        └──────────┘
                │              │ người dừng / đóng app
                │              ▼
                │         ┌──────────┐
                └────────►│  paused  │── tiếp tục ──► in_progress
                          └──────────┘
```

| Trạng thái dự án | Điều kiện | UI |
|---|---|---|
| `draft` | Chưa giai đoạn nào chạy | Nút "Bắt đầu" + ước tính |
| `in_progress` | Có ít nhất 1 giai đoạn `running` | Vòng % trên tab, chặn tắt app? (chỉ cảnh báo) |
| `needs_user` | Không chạy, có `awaiting_review` / `needs_changes` / `stale` / vượt ngân sách | Banner vàng + nút chính |
| `blocked_error` | Có `failed` và không có job khác | Banner đỏ + thử lại |
| `paused` | Người dùng dừng / app đóng giữa chừng | Banner xám + tiếp tục |
| `complete` | Tất cả cổng ★ duyệt, QC cuối đạt, đã xuất | Nút "Mở Studio / Xuất bản / Nhân bản" |
| `archived` | Người dùng lưu trữ | Ẩn khỏi danh sách chính |

**Bất biến:**
- Tối đa **1 giai đoạn chạy** trong một dự án (tránh tranh CPU/GPU với Studio và giữ thứ tự). Dự án khác vẫn xếp hàng chờ.
- Không sửa/ chạy lại giai đoạn trước khi giai đoạn sau đang chạy; phải dừng giai đoạn sau trước (UI hỏi 1 lần).
- `complete` không thể quay lại trực tiếp; sửa bất kỳ gì ⇒ `in_progress`/`needs_user`.

### 2.2 Máy trạng thái của một giai đoạn

```
                  ┌─────────┐   đủ điều kiện   ┌────────┐   bắt đầu   ┌─────────┐
                  │ planned │ ───────────────► │ ready  │ ──────────► │ running │
                  └─────────┘                  └────────┘             └──┬───┬──┘
                                                                          │   │
                        ┌─────────────── cổng ⚙ pass ────────────────────┘   │ lỗi
                        ▼                                                      ▼
                   ┌──────────┐   cổng ★/☆     ┌──────────────────┐     ┌────────┐
                   │ approved │ ◄────────────── │ awaiting_review  │     │ failed │
                   └────┬─────┘   duyệt         └────────┬─────────┘     └───┬────┘
                        │                                  │ yêu cầu sửa       │ thử lại
                        │                                  ▼                   │
                        │                          ┌────────────────┐          │
                        │                          │ needs_changes  │──────────┘
                        │                          └────────────────┘
                        │ người dùng dừng khi đang chạy
                        ▼
                   ┌──────────┐
                   │cancelled │── tiếp tục ──► running
                   └──────────┘

  approved / awaiting_review / needs_changes ── upstream đổi ──► stale
  stale ── chọn bản cũ + duyệt lại ──► awaiting_review
  stale ── chạy lại ──► running
```

| Sự kiện | Từ | Đến | Ghi chú |
|---|---|---|---|
| `start` | planned, ready, failed, cancelled, needs_changes, stale | running | Chặn nếu upstream chưa duyệt hoặc còn cũ, trừ khi override có lý do |
| `progress` | running | running | Cập nhật %, ETA; ghi heartbeat mỗi 5 s |
| `complete_auto` | running | approved | Cổng `auto`/`none` và checklist máy đạt |
| `complete_review` | running | awaiting_review | Cổng ★/☆ |
| `approve` | awaiting_review, needs_changes | approved | Gắn `approvedArtifact` + `approvedHash` |
| `request_changes` | awaiting_review, approved | needs_changes | Thu hồi duyệt; **không** làm cũ downstream ngay |
| `fail` | running | failed | Lưu mã lỗi + log; checkpoint giữ nguyên |
| `cancel` | running | cancelled | Giữ checkpoint; "Tiếp tục" dùng lại |
| `invalidate` | approved, awaiting_review, needs_changes, failed | stale | Khi upstream artifact đổi version/hash |
| `restore` | stale | awaiting_review | Chọn artifact cũ để duyệt lại (không chạy lại) |
| `skip` | planned, ready | skipped | Chỉ giai đoạn `optional` |

**Quy tắc "một cửa":**
- Chỉ được `approve` khi mọi mục checklist `required` đạt, **hoặc** người dùng chọn "Duyệt có điều kiện" + ghi lý do (ghi vào nhật ký, gắn cờ vàng).
- `approvedHash` phải khớp hash artifact hiện tại. Artifact bị ghi đè (dù chỉ 1 ký tự) ⇒ tự chuyển `awaiting_review` + ghi "duyệt bị thu hồi".
- Cổng ★ **không** cho "Duyệt tất cả" hàng loạt. Cổng ☆ cho phép "Duyệt tất cả câu đạt, chỉ xem câu yếu".

### 2.3 Quy tắc cổng duyệt

| Loại | Ký hiệu | Ai duyệt | Ví dụ | Bỏ qua được? |
|---|---|---|---|---|
| Bắt buộc | ★ | Người | Hồ sơ cốt truyện, Lời bình, chọn clip | Không (trừ override có lý do, ghi log) |
| Tuỳ chọn | ☆ | Người, chỉ mục bị gắn cờ | Câu khớp cảnh yếu, mẫu giọng | Có, "Để máy chọn" |
| Tự động | ⚙ | Máy | Kiểm ffprobe, loudness, R1–R6, coverage | Không, fail = lỗi |
| Không | — | — | Studio handoff | — |

**Checklist mẫu (đề xuất, chốt khi làm):**

| Giai đoạn | Bắt buộc | Cảnh báo (không chặn) |
|---|---|---|
| Hồ sơ cốt truyện | ≥1 nguồn hoặc xác nhận "chỉ gameplay"; tên nhân vật không trùng; beat có mốc | Tên Hán-Việt chưa đối chiếu; twist chưa chọn "nói/không nói" |
| Lời bình | Thời lượng trong ±25 %; R1–R6 = 0 vi phạm; không đoạn rỗng | Ngoài ±10 %; câu khớp cảnh yếu; tỷ lệ thoại gốc lệch gợi ý |
| Dựng nháp | Render xong; map đủ cảnh; không đè lời lên rác | Cảnh trùng; cảnh ngắn < 1,2 s; câu chưa có cảnh |
| QC xuất | File mở được; đúng độ phân giải/fps; có tiếng; phụ đề khớp | Loudness lệch; black frame; drift phụ đề |

**Duyệt có điều kiện:** chỉ dành cho mục `required` không đạt nhưng người dùng chấp nhận; bắt buộc nhập lý do ≥ 10 ký tự; hiện badge vàng trên hàng giai đoạn và trong file xuất (metadata). PO có thể yêu cầu cấm hoàn toàn — xem câu hỏi mở.

### 2.4 Sửa giai đoạn trước ⇒ giai đoạn sau "cũ" thế nào

**Cơ chế:** mỗi artifact có `artifactId@version` + `contentHash`. Mỗi giai đoạn ghi rõ đầu vào:

```
build.inputs = [
  { stage: "script", version: 2, hash: "sha256:aaa" },
  { stage: "story",  version: 1, hash: "sha256:bbb" }
]
```

Khi `script` lên v3 với hash mới:
1. Mọi giai đoạn có input trỏ tới `script@v2` ⇒ `status = stale`, `staleReason = "Lời bình v3"`, `builtOn = "script@v2"`.
2. Duyệt cũ **không bị xoá**; ghi thêm quyết định `revoke` ("duyệt cũ không còn hiệu lực cho bản xuất").
3. UI hiện chip **⧗ Cũ · dựa trên Lời bình v2**; nút "Chạy lại từ đây" và "Xem bản đã làm".
4. Không tự chạy lại, không tự xoá video/dự án Studio cũ.

| Thay đổi | Bị đánh dấu cũ | Không ảnh hưởng |
|---|---|---|
| Sửa 1 câu lời bình (v2→v3) | Dựng nháp, Studio, QC | Hồ sơ, Quét, Hiểu |
| Đổi tên 1 nhân vật trong Hồ sơ | Lời bình, Dựng, Studio, QC | Quét, Hiểu |
| Thêm/xoá video nguồn | Quét, Hiểu, Hồ sơ, Lời bình, Dựng, Studio, QC | — |
| Đổi giọng TTS | Dựng, Studio, QC | Hồ sơ, Lời bình |
| Đổi nhãn ghi chú / tên dự án | Không (metadata không bump hash) | Tất cả |
| Khôi phục 1 đoạn bị lọc | Quét (bản mới), Hiểu, Hồ sơ, Lời bình, Dựng… | — |

**Chạy lại từ đây:** chạy lần lượt các giai đoạn sau, **dừng ở cổng ★ kế tiếp** (mặc định), trừ khi người dùng chọn "chạy đến hết". Trước khi chạy, hiện bảng "cái gì sẽ làm lại / cái gì giữ" + chi phí/thời gian.

**Giữ chỉnh tay:** nếu Studio đã được sửa tay, chạy lại tạo **dự án Studio phiên bản mới**; bản cũ giữ nguyên, không ghi đè. Cảnh báo: "Bản Studio v1 không nhận các thay đổi mới; mở bản v2 nếu muốn."

**Chặn xuất:** nếu còn bất kỳ giai đoạn ★ nào `stale` hoặc chưa duyệt trên hash hiện tại ⇒ chặn "Xuất chính thức"; vẫn cho "Xuất nháp" và "Mở Studio" kèm banner. (PO chốt — xem câu hỏi mở.)

### 2.5 Thư mục & file dự án

```
<app_data_dir>/lab-projects/<projectId>/
├── project.json                 # chỉ mục + trạng thái + settings + decisionsRef
├── project.json.bak             # bản trước, phục hồi khi hỏng
├── lock                         # pid + timestamp khi đang mở (tránh 2 cửa sổ ghi)
├── checkpoints/
│   ├── source@v1.json
│   ├── scan@v1.json
│   ├── story@v2.json
│   ├── script@v3.json
│   └── build@v2.json
├── artifacts/
│   ├── draft-v2.mp4             # video nháp (nếu có)
│   ├── draft-v2.sublix-dubbing.json
│   └── previews/…               # ảnh khoá/thumbnail (nếu làm)
├── decisions.jsonl              # append-only, 1 dòng/quyết định
├── budget.json                  # ngân sách + bảng giá đã dùng
└── logs/
    └── run-2026-11-10T09-31-02.log
```

- **Không lưu API key** trong bất kỳ file dự án nào; chỉ lưu `providerId` + `modelId`.
- Đường dẫn artifact **tương đối** so với thư mục dự án; đường dẫn nguồn **tuyệt đối** (có thể mất file → cơ chế "chọn lại").
- Tên file/đường dẫn Windows Unicode: ghi UTF-8, không dùng ký tự cấm; hiển thị đường dẫn đầy đủ trong "Chi tiết kỹ thuật".
- Dung lượng: `artifacts/` là phần lớn nhất (video nháp); `checkpoints/` chỉ JSON. Hiện "Dung lượng dự án" + nút dọn.

### 2.6 `project.json` — ví dụ (rút gọn, đủ để làm tiếp)

```json
{
  "schema": 1,
  "id": "lab_20261110_093102_ab12",
  "title": "Recap — Elden Ring",
  "pipeline": { "id": "recap-game", "version": 1 },
  "createdAt": "2026-11-10T09:31:02Z",
  "updatedAt": "2026-11-10T10:12:33Z",
  "status": "needs_user",
  "mode": "cheap",
  "settings": {
    "gameName": "Elden Ring",
    "targetMinutes": 10,
    "originalRatio": 0.3,
    "voiceId": "kokoro:vi_female",
    "language": "vi",
    "branch": "main",
    "qualityOverrides": { "understand": "local", "script": "auto" }
  },
  "sources": [
    {
      "id": "s1",
      "path": "D:\\Game\\EldenRing\\part1.mp4",
      "name": "part1.mp4",
      "durationSec": 12845.2,
      "sizeBytes": 9123456789,
      "hash": "sha256:1f2a…",
      "role": "main",
      "missing": false
    }
  ],
  "stages": [
    {
      "id": "story",
      "index": 3,
      "status": "approved",
      "gate": "blocking",
      "version": 2,
      "attempt": 1,
      "startedAt": "2026-11-10T09:52:10Z",
      "endedAt": "2026-11-10T09:53:21Z",
      "inputs": [
        { "stage": "understand", "version": 1, "hash": "sha256:9c1d…" }
      ],
      "outputs": [
        {
          "artifactId": "story@v2",
          "path": "checkpoints/story@v2.json",
          "hash": "sha256:7be3…"
        }
      ],
      "metrics": {
        "elapsedSec": 71,
        "queueSec": 0,
        "costUsd": 0.01,
        "tokensIn": 18400,
        "tokensOut": 2100
      },
      "review": {
        "state": "approved",
        "approvedAt": "2026-11-10T09:58:02Z",
        "approvedArtifact": "story@v2",
        "approvedHash": "sha256:7be3…",
        "note": "đã sửa 2 tên Hán-Việt"
      },
      "error": null,
      "stale": null
    },
    {
      "id": "script",
      "index": 4,
      "status": "stale",
      "gate": "blocking",
      "version": 3,
      "attempt": 2,
      "startedAt": "2026-11-10T10:02:00Z",
      "endedAt": "2026-11-10T10:04:20Z",
      "inputs": [
        { "stage": "story", "version": 1, "hash": "sha256:OLD…" }
      ],
      "outputs": [
        {
          "artifactId": "script@v3",
          "path": "checkpoints/script@v3.json",
          "hash": "sha256:aa11…"
        }
      ],
      "metrics": {
        "elapsedSec": 140,
        "queueSec": 0,
        "costUsd": 0,
        "tokensIn": 0,
        "tokensOut": 0
      },
      "review": {
        "state": "approved",
        "approvedAt": "2026-11-10T10:05:00Z",
        "approvedArtifact": "script@v3",
        "approvedHash": "sha256:aa11…",
        "note": ""
      },
      "error": null,
      "stale": {
        "reason": "Hồ sơ cốt truyện v3",
        "builtOn": "story@v2",
        "detectedAt": "2026-11-10T10:12:00Z"
      }
    }
  ],
  "artifacts": [],
  "budgetRef": "budget.json",
  "decisionsRef": "decisions.jsonl",
  "ui": {
    "selectedStage": "script",
    "viewMode": "board",
    "density": "comfortable"
  }
}
```

> `stages` ở ví dụ chỉ giữ 2 mục; bản thật có đủ 8 (hoặc theo pipeline). `artifacts` có thể để rỗng và suy ra từ `outputs`, hoặc liệt kê đầy đủ để tra cứu nhanh — chọn 1 cách khi làm, đừng lưu trùng lặp hai nơi.

### 2.7 `checkpoints/<stage>@vN.json` — ví dụ

```json
{
  "stage": "script",
  "version": 3,
  "createdAt": "2026-11-10T10:04:20Z",
  "inputHash": "sha256:9c1d…",
  "tool": { "id": "lab.narration", "version": "0.16.0" },
  "settingsSnapshot": {
    "targetMinutes": 10,
    "originalRatio": 0.3,
    "voiceId": "kokoro:vi_female",
    "mode": "cheap"
  },
  "data": {
    "items": [
      {
        "id": 1,
        "sourceIdx": 0,
        "start": 0.0,
        "end": 12.4,
        "picture": "Arthur nhìn về phía lâu đài",
        "narration": "Mọi chuyện bắt đầu từ một lời hứa…",
        "keepOriginal": false,
        "ttsSecs": 4.8,
        "beatId": "b1",
        "sceneHint": ["Arthur", "tuyết", "lâu đài"]
      }
    ]
  },
  "checks": {
    "duration": { "totalSec": 624, "targetSec": 600, "diffPct": 0.04 },
    "rules": { "R1": true, "R2": true, "R3": true, "R4": true, "R5": true, "R6": true },
    "weakMatches": [17, 42]
  }
}
```

- `data` giữ **đúng kiểu hiện có** của `RecapItem` (`id, sourceIdx, start, end, picture, narration, keepOriginal, ttsSecs`) để map qua lại không mất dữ liệu `[đã có]`.
- Checkpoint **bất biến**: không sửa file cũ; sửa = tạo `@vN+1`.
- Nếu checkpoint hỏng: thử `@vN-1`; ghi cảnh báo; không chặn cả dự án.

### 2.8 `decisions.jsonl` — mỗi dòng một quyết định

```json
{"id":"d_0001","at":"2026-11-10T09:58:02Z","stage":"story","stageVersion":2,"action":"approve","actor":"user","artifact":"story@v2","artifactHash":"sha256:7be3…","reason":"đã sửa 2 tên Hán-Việt","checks":{"sources":true,"duplicates":true,"beatsAnchor":true},"costDeltaUsd":0.0}
{"id":"d_0002","at":"2026-11-10T10:05:00Z","stage":"script","stageVersion":3,"action":"approve","actor":"user","artifact":"script@v3","artifactHash":"sha256:aa11…","reason":"","checks":{"R1":true,"R2":true,"durationPct":2.4},"costDeltaUsd":0.0}
{"id":"d_0003","at":"2026-11-10T10:12:00Z","stage":"script","stageVersion":3,"action":"revoke","actor":"system","artifact":"script@v3","artifactHash":"sha256:aa11…","reason":"Hồ sơ cốt truyện v3 làm đầu vào thay đổi","costDeltaUsd":0.0}
{"id":"d_0004","at":"2026-11-10T10:12:30Z","stage":"understand","stageVersion":1,"action":"choose_model","actor":"ai","chosen":"qwen3-vl-8b-local","alternatives":["gemini-3.1-flash-lite"],"reason":"chế độ Rẻ, đủ 6 GB VRAM","confidence":0.72,"costDeltaUsd":0.0}
```

**Trường bắt buộc:** `id, at, stage, stageVersion, action, actor, reason`. `actor` = `user` | `ai` | `system`.
**Hành động chuẩn:** `start, approve, request_changes, revoke, rerun, cancel, fail, override_budget, choose_model, choose_candidate, restore_version, export, archive`.
**Nhật ký không chứa:** prompt đầy đủ, API key, nội dung bản quyền dài. Chỉ lưu tóm tắt + hash + đường dẫn.

### 2.9 `budget.json` — ví dụ

```json
{
  "currency": "USD",
  "displayCurrency": "VND",
  "fxVndPerUsd": 26000,
  "priceTable": { "id": "gemini-2026-10-28", "checkedAt": "2026-10-28" },
  "mode": "warn",
  "capUsd": 5.0,
  "estimate": { "lowUsd": 0.9, "expectedUsd": 2.1, "highUsd": 3.5 },
  "reservedUsd": 0.0,
  "spentUsd": 0.42,
  "stages": {
    "understand": {
      "estimateUsd": 1.0,
      "spentUsd": 0.42,
      "tokensIn": 2100000,
      "tokensOut": 80000,
      "actualKnown": true
    }
  }
}
```

- `estimate` là khoảng, không phải một số; UI hiện `~2,1 $ (0,9–3,5 $)` và quy đổi VND.
- `reservedUsd` > 0 khi đang gọi API; xong thì settle (trừ thật, trả phần dư). App crash giữa chừng: giữ reservation, lần mở sau hỏi "lần chạy trước có thể đã tiêu ~X, đối soát?".
- `actualKnown=false` khi nhà cung cấp không trả usage; UI ghi "~" và cho nhập tay nếu cần.

### 2.10 Quy tắc ghi / khôi phục

| Tình huống | Cách xử lý |
|---|---|
| Ghi `project.json` | Ghi `project.json.tmp` → `fsync` → `rename`; giữ `.bak` bản trước; debounce settings 1 s, ghi ngay sau mỗi quyết định/kết thúc giai đoạn |
| App tắt đột ngột | Lần mở sau: stage `running` không có heartbeat < 30 s ⇒ `cancelled`/`interrupted`; hiện "Tiếp tục từ checkpoint" |
| `project.json` hỏng | Thử `.bak`; nếu hỏng nốt ⇒ mở chế độ "khôi phục" liệt kê checkpoint có thể dùng; không tự xoá |
| Checkpoint thiếu/hỏng | Fallback bản trước; nếu không có ⇒ giai đoạn `failed` với lỗi "mất kết quả", cho chạy lại |
| Mất file nguồn | Đánh dấu `missing`; banner; cho "Chọn lại file" khớp theo thời lượng/kích thước; nếu khác file ⇒ yêu cầu chạy lại từ Quét |
| Mở 2 cửa sổ cùng dự án | `lock` file: cửa sổ thứ hai mở **chỉ đọc** + banner "dự án đang mở ở cửa sổ khác" |
| Nâng schema | `schema` tăng; migrate khi mở; giữ file gốc `.v1.bak`; không hạ cấp |
| Dọn dung lượng | Chỉ xoá artifact cũ khi người dùng chọn; mặc định giữ 3 phiên bản/giai đoạn + bản đang duyệt; cảnh báo nếu xoá bản đang được tham chiếu |
| Quyền riêng tư | Không gửi `project.json`/nhật ký ra ngoài; xuất .md chỉ khi người dùng bấm |

### 2.11 Câu hỏi mở cho PO — mục 2

1. **Chặn xuất khi có giai đoạn "cũ" không?** Đề xuất: chặn "Xuất chính thức", cho "Xuất nháp" + ghi cảnh báo vào tên file.
2. **"Yêu cầu sửa" có làm cũ downstream ngay không?** Đề xuất: không; chỉ khi có bản mới được duyệt/ chạy lại.
3. **Giữ bao nhiêu phiên bản mỗi giai đoạn?** Đề xuất: 3 bản gần nhất + bản đang duyệt; người dùng pin được.
4. **Cho "duyệt có điều kiện" không?** Đề xuất: có, nhưng bắt buộc lý do và gắn cờ trong file xuất.
5. **Một dự án chạy một lúc hay cho chạy song song 2 dự án?** Đề xuất: 1 giai đoạn/dự án, tối đa 1 job nặng toàn app (tránh tranh GPU với Studio).

---

## 3. Danh sách pipeline cho Sublix (xếp theo giá trị so với phần đã có)

### 3.1 Bảng xếp hạng

| Hạng | Pipeline | Vì sao | Đã có | Việc mới | Cổng ★ | Máy AMD |
|---|---|---|---|---|---|---|
| 1 | **Recap cốt truyện game** | Giá trị nội dung cao nhất, PO đang tập trung; đã có 4 bước chạy thật | ~60–70 % khâu (STT, cảnh, lọc rác, tóm tắt, lời bình, TTS, khớp cảnh, render, Studio) | Hồ sơ cốt truyện, nguồn ngoài, VLM/Gemini, khớp cảnh theo nội dung, project.json | 2 (Hồ sơ, Lời bình) + 1 ☆ | Chạy được đường Rẻ, chậm |
| 2 | **Lồng tiếng / Dịch lại video có sẵn** | Tái dùng nhiều nhất, thời gian ra sản phẩm ngắn; người dùng đã có (video nước ngoài) | ~80 % (STT, phân vai, dịch, TTS, ducking, demucs, phụ đề, xuất) | Cổng duyệt dịch, ước chi phí TTS, pipeline manifest, QC sync | 2 (Transcript, Bản dịch) + 1 ☆ | Rất tốt; Demucs là điểm nghẽn |
| 3 | **Cắt clip ngắn từ video dài** | Nhu cầu cao (TikTok/Reels/Shorts), nhưng mới | ~35 % (cảnh, transcript, ffmpeg, phụ đề, xuất) | Chấm điểm highlight, chọn ứng viên, reframe 9:16, batch export | 1 (chọn clip) + 1 ☆ | Trung bình; không tracking thì crop giữa |

> **Lưu ý chiến lược:** nếu xét **giá trị/công sức**, Lồng tiếng đứng số 1; nếu xét **giá trị nội dung/định vị**, Recap đứng số 1. Đề xuất làm **Lồng tiếng trước như quả nhanh** để có pipeline thật chạy qua bảng/cổng/project.json, rồi mới mở Recap. PO chốt — xem §3.6.

### 3.2 Pipeline 1 — Recap cốt truyện game

**Các giai đoạn:**

| # | Giai đoạn | Máy làm | Người làm | Cổng | Công cụ Sublix dùng lại |
|---|---|---|---|---|---|
| 0 | Nguồn & tuỳ chọn | Probe, ước thời gian | Chọn file, thứ tự, tên game, độ dài, tỷ lệ gốc, giọng, chế độ | ★ (xác nhận nguồn) | `SourceStep`, `OriginalRatioSlider`, `processingEstimate`, `probe.rs` |
| 1 | Quét | STT/OCR/khoanh vùng cutscene/lọc rác/cache | Kiểm nhanh đoạn lọc, khôi phục | ⚙ | `transcript_for`, `probe`, `cutscene`, `junk_filter`, `cache.rs`, `AnalyzeProgress` |
| 2 | Hiểu video (tuỳ chọn) | VLM cục bộ hoặc Gemini ⇒ nhật ký sự kiện | Xem đoạn bị bỏ, sửa loại | ☆ | `scenes.rs`, `cutscene`; **mới**: VLM/Gemini |
| 3 | Hồ sơ cốt truyện | LLM + nguồn ngoài ⇒ nhân vật/hồi/beat/twist/kết | **★ DUYỆT 1**: sửa tên, gộp/xoá, kéo beat, chọn twist, kết | ★ | `analyze_summary` (đổi thành story bible), `ChapterList`, `CharacterTable`; **mới**: `story_bible`, nguồn ngoài |
| 4 | Lời bình | LLM viết theo beat + ngân sách thời lượng | **★ DUYỆT 2**: sửa văn, giữ thoại gốc, kiểm luật | ★ | `narration_write`, `narration`, `NarrationEditor`, `RewritePopover`, `NarrationSidebar` |
| 5 | Dựng nháp | TTS thật + khớp cảnh + kiểm luật + render | **☆ DUYỆT 3**: chỉ câu khớp yếu | ☆ | `draft_tts`, `allocate`, `recap_script`, `draft_render`, `DraftResult` |
| 6 | Studio | — | Chỉnh tinh, xuất | — | `to_studio`, `lab_load_draft_project`, Studio |
| 7 | QC & xuất | ffprobe, loudness, phụ đề, black frame | Xem mẫu, duyệt xuất | ⚙ + ☆ | `probe`, `draft_render`; **mới**: module QC |

**Điểm khác biệt so với hiện tại (theo `RECAP_WORKFLOW §4`):**
- Tách "Quét" và "Hiểu" khỏi "Tóm tắt chương": tóm tắt chương hiện tại trở thành **Hồ sơ cốt truyện**.
- Lời bình có `beat_id` + `scene_hint`; khớp cảnh chấm điểm nội dung, không chỉ thời lượng.
- Thêm nguồn ngoài + ghi nguồn + cảnh báo giấy phép NC.
- Giữ nguyên luật R1–R6 và màn duyệt lời bình hiện có.

**Tái dùng UI:** `LabWizard` giữ 4 bước cũ; bảng mới ánh xạ 8 giai đoạn → 4 bước khi mở wizard. Không phá luồng đang chạy.

### 3.3 Pipeline 2 — Lồng tiếng / Dịch lại video có sẵn

**Các giai đoạn:**

| # | Giai đoạn | Máy làm | Người làm | Cổng | Công cụ Sublix dùng lại |
|---|---|---|---|---|---|
| 0 | Nguồn & đích | Probe, nhận ngôn ngữ | Chọn file, ngôn ngữ đích, chế độ thuyết minh/lồng tiếng, giọng, giữ nhạc | ★ | `SourceStep`, `stt_select`, `probe` |
| 1 | Nghe & phân vai | STT + speaker diarization | Sửa câu, gán vai, nghe mẫu | ★ (duyệt nhanh) | `dubbing/mod.rs`, `speaker_assign`, `stt_select`, Studio transcript |
| 2 | Dịch kịch bản | LLM + glossary + ngân sách âm tiết | **★ DUYỆT**: sửa bản dịch, giữ tên riêng, chọn văn phong | ★ | `translate`, `vi_normalize`, `dubbing` |
| 3 | Chọn giọng | Gợi ý theo giới tính/vai | Nghe 3 câu mẫu, đổi giọng từng vai | ☆ | `tts_batch`, `VoicePicker`, `voice_samples` |
| 4 | Lồng tiếng | TTS batch + atempo khớp thời lượng | Chỉ sửa câu lỗi | ⚙ | `tts_batch_*`, `tts_cloud`, `tts_vieneu`, Kokoro |
| 5 | Trộn | Ducking hoặc Demucs + loudness | Chọn chế độ, nghe thử | ⚙ | `ducking`, `dubbing/mod.rs` (Demucs), `export_video_graph` |
| 6 | QC | Đo sync, loudness, phụ đề | Nghe mẫu 30 s | ⚙ + ☆ | `probe`, `export_video_graph`, `subtitles/*` |
| 7 | Xuất / Studio | — | Sửa timeline, xuất | — | Studio, `burn_ass`, `subtitle_burn` |

**Ghi chú:**
- Đây là pipeline **ít rủi ro nhất** để thử mô hình bảng/cổng vì mọi khâu đã chạy thật trong Studio `[đã có]`.
- Cổng transcript ★ có thể gây mệt; đề xuất "duyệt nhanh": chỉ bắt xem 10 câu đầu/cuối + cảnh báo câu nghi ngờ, không bắt đọc hết.
- Demucs cần Python + torch; trên máy AMD không NVIDIA chạy CPU rất chậm — mặc định **ducking**, Demucs là tuỳ chọn có cảnh báo.

### 3.4 Pipeline 3 — Cắt clip ngắn từ video dài

**Các giai đoạn:**

| # | Giai đoạn | Máy làm | Người làm | Cổng | Công cụ Sublix dùng lại |
|---|---|---|---|---|---|
| 0 | Nguồn & đích | Probe | Chọn video, nền tảng (9:16/1:1/16:9), số clip, độ dài | ★ | `SourceStep`, `probe` |
| 1 | Quét tín hiệu | Cảnh, thoại, năng lượng âm, chuyển động | — | ⚙ | `scenes`, `cutscene`, `transcript`, `probe` |
| 2 | Chấm điểm ứng viên | Heuristic + LLM (hook, trọn ý, cao trào) ⇒ 2× số clip cần | — | ⚙ | **mới**: `highlight_score`; dùng `narration`/LLM |
| 3 | Chọn clip | — | **★ DUYỆT**: nghe/xem, chọn 3–10, sửa tiêu đề | ★ | **mới**: UI chọn ứng viên; tái dùng `DraftResult` |
| 4 | Reframe & phụ đề | Crop 9:16, tracking (nếu có), phụ đề | Chọn kiểu phụ đề | ☆ | `subtitles/*`, ffmpeg; **mới**: tracking |
| 5 | Xuất hàng loạt | Cắt + ghép + loudness + đặt tên | Xem 1–2 clip mẫu | ⚙ + ☆ | `export_video_graph`, `probe`; **mới**: batch export |

**Ghi chú:**
- Bản v1 **không cần** tracking: crop giữa + safe area; tracking (RT-DETR/TransNetV2) là nâng cấp sau `[ước tính]`.
- Chấm điểm highlight có thể làm hoàn toàn offline bằng heuristic (mật độ thoại, biến thiên hình, âm lượng) + LLM local; API chỉ để xếp hạng tốt hơn.
- "Reel highlight" đã có thẻ mẫu trong `templates.ts` nhưng chưa có luồng `[đã có]`; pipeline này chính là bản đầy đủ.

### 3.5 Định nghĩa pipeline dưới dạng dữ liệu

Để bảng không hard-code 8 giai đoạn recap, mỗi pipeline là một manifest (TS/JSON — chốt khi làm):

```json
{
  "id": "recap-game",
  "version": 1,
  "title": "Recap cốt truyện game",
  "output": "Video ngang 5/10/15/20 phút",
  "stages": [
    { "id": "source", "index": 0, "kind": "human",  "gate": "blocking", "dependsOn": [], "optional": false },
    { "id": "scan",   "index": 1, "kind": "machine","gate": "auto",     "dependsOn": ["source"] },
    { "id": "understand","index":2,"kind":"machine","gate":"advisory", "dependsOn": ["scan"], "optional": true },
    { "id": "story",  "index": 3, "kind": "mixed",  "gate": "blocking", "dependsOn": ["understand"] },
    { "id": "script", "index": 4, "kind": "mixed",  "gate": "blocking", "dependsOn": ["story"] },
    { "id": "build",  "index": 5, "kind": "machine","gate": "advisory", "dependsOn": ["script"] },
    { "id": "studio", "index": 6, "kind": "human",  "gate": "none",     "dependsOn": ["build"] },
    { "id": "qc",     "index": 7, "kind": "machine","gate": "auto",     "dependsOn": ["studio"] }
  ],
  "settings": [
    { "key": "targetMinutes", "type": "enum", "values": [5, 10, 15, 20], "default": 10 },
    { "key": "originalRatio", "type": "range", "min": 0, "max": 0.6, "default": 0.3 }
  ]
}
```

- `kind`: `machine` (máy làm), `human` (người làm), `mixed` (máy tạo + người duyệt/sửa).
- `gate`: `blocking` ★ · `advisory` ☆ · `auto` ⚙ · `none` —.
- `optional`: giai đoạn có thể bỏ qua, hiện nút "Bỏ qua giai đoạn".
- Thêm pipeline = thêm manifest + vài component đặc thù; bảng/duyệt/ngân sách dùng chung.

### 3.6 Câu hỏi mở cho PO — mục 3

1. **Làm Lồng tiếng trước để có "quả nhanh", hay giữ Recap là số 1?** Đề xuất: Lồng tiếng trước về kỹ thuật (để kiểm mô hình bảng/cổng), Recap vẫn là pipeline chủ lực.
2. **Cắt clip v1 có cần reframe/tracking không?** Đề xuất: v1 crop giữa + an toàn, tracking để v2.
3. **Cổng transcript của Lồng tiếng có bắt buộc đọc hết không?** Đề xuất: duyệt nhanh (mẫu + câu nghi ngờ).
4. **Có pipeline thứ 4 (Top 10 / Lore) trong năm nay không?** Đề xuất: không; đóng băng như `templates.ts` đang ghi "Sắp có".

---

## 4. Chọn chất lượng / chi phí và báo trước chi phí API

### 4.1 Hai chế độ + ghi đè từng giai đoạn

| Giai đoạn | **Rẻ — Máy này** | **Tốt — API** | Ghi chú |
|---|---|---|---|
| STT | whisper.cpp CPU (hoặc dự án Studio có sẵn) | như Rẻ (không có API STT) | Chất lượng như nhau trên cùng model |
| Nghe/nhìn | Qwen3-VL-8B Q4 qua Ollama | Gemini video (3.1 Flash-Lite / 3.8 Flash) | Tốn token nhiều nhất |
| Hồ sơ + lời bình | Ollama 27B / MiniMax-M3 theo Cài đặt | MiniMax-M3 / Gemini / DeepSeek | Chất lượng văn khác nhau |
| Dịch | Ollama local | MiniMax/Gemini/DeepSeek | Cần glossary |
| TTS | Kokoro local (ONNX) | Google Chirp 3 HD / FPT.AI | Cloud TTS cần key riêng `[đã có]` |
| Demucs | CPU rất chậm / bỏ | không có API trong app | Mặc định ducking |
| Render | ffmpeg CPU | ffmpeg CPU (không có API render) | Không đổi |

**Ghi đè:** mỗi hàng có segmented `Máy | API | Tắt`. Mặc định theo chế độ; đổi thì ghi vào `settings.qualityOverrides` và hiện chip "Tuỳ chỉnh". Không cho đổi giữa lúc giai đoạn đang chạy.

### 4.2 Ước tính chi phí (10 giờ gameplay recap)

| Khâu | Rẻ | Tốt | Nguồn |
|---|---|---|---|
| Quét (STT + cảnh + lọc) | 23–37 phút + STT ~30–60 phút `[ước tính]` · 0 đ | như Rẻ · 0 đ | `RECAP_WORKFLOW §3` |
| Hiểu video | Qwen3-VL-8B ~40–70 phút `[ước tính]` · 0 đ | Gemini 3.1 Flash-Lite ≈ **$0,9** (+ ra ~$0,3); 3.8 Flash ≈ **$3,5**; batch ≈ ½ | `RECAP_WORKFLOW §3`, giá 28/10/2026 |
| Hồ sơ + lời bình | vài phút · 0 đ | Gemini Flash ~$0,1–0,3 (hoặc MiniMax theo key) | `[ước tính]` |
| Dựng nháp | TTS + ffmpeg ~10–20 phút · 0 đ | như Rẻ · 0 đ (trừ khi dùng cloud TTS) | `[ước tính]` |
| **Tổng** | **~2–3 giờ máy · ~0 đ** | **~1–1,5 giờ · ~30–90 nghìn đ** | tỷ giá 26k/USD `[ước tính]` |

**Lồng tiếng 10 phút video:** STT local 0 đ; dịch ~5–20k token ⇒ **< $0,05** `[ước tính]`; TTS local 0 đ, cloud tính theo ký tự (bảng giá Google/FPT không có trong repo — `[chưa kiểm]`); Demucs local 0 đ nhưng chậm.

**Cắt clip:** quét + chấm điểm local gần như 0 đ; nếu dùng LLM xếp hạng ⇒ **< $0,1/video dài** `[ước tính]`.

> Mọi số API là **giá tham chiếu 28/10/2026** từ `RECAP_WORKFLOW §7` (Gemini 3.8 Flash $0,75/$3,75; 3.1 Flash-Lite $0,25/$1,50; 2.5 Flash-Lite $0,10/1M; batch ½). Trang giá Google báo một số model tăng giá từ 1/12/2026 hoặc 1/1/2027 — phải kiểm lại trước khi ghi số cứng vào UI.

### 4.3 Luồng báo trước chi phí

```
┌─ Giai đoạn "Hiểu video" sẽ gọi API ─────────────────────────────┐
│ Nhà cung cấp: Gemini 3.1 Flash-Lite                              │
│ Đầu vào: ~6 giờ đã giữ · ~2,2M token · Đầu ra: ~0,1M token       │
│ Giá 28/10/2026: $0,25 vào / $1,50 ra mỗi 1M token                │
│ Ước tính: $0,65 – $1,10  (≈ 17.000 – 29.000 đ)                   │
│ Ngân sách dự án: đã dùng $0,42 / $5,00                           │
│ Thời gian ước: 20–40 phút (tải proxy + xử lý song song)          │
│ [ ] Không hỏi lại cho giai đoạn này trong dự án                  │
│ [Huỷ]                                   [Chạy với API ›]         │
└──────────────────────────────────────────────────────────────────┘
```

**Quy tắc:**
- Báo trước **trước khi gửi request đầu tiên**, không phải sau.
- Hiện **khoảng** (low–high) + giả định (số giờ, token/giây, giá). Nếu chưa đủ dữ liệu: "không ước được — sẽ dừng và báo khi vượt $X".
- Bắt buộc xác nhận khi: lần đầu dùng API trong dự án; ước tính vượt 50 % ngân sách còn lại; đổi model/giá; chạy lại giai đoạn đã duyệt.
- Sau khi xong: hiện **thực tế** (token, tiền) cạnh ước tính; nếu lệch > 30 % ghi nhật ký + gợi ý cập nhật ước tính.
- Nút "Không hỏi lại" chỉ áp cho **giai đoạn đó** và **model đó**, không áp toàn dự án.

### 4.4 Ngân sách: ước tính → giữ chỗ → đối soát

| Bước | Việc | Ghi vào |
|---|---|---|
| Ước tính | Trước khi chạy: token/giây × giá; TTS × ký tự | `budget.estimate`, hiện modal |
| Giữ chỗ | Trước request: `reservedUsd += expected` | `budget.reservedUsd` |
| Đối soát | Sau request: `spent += actual`, `reserved -= expected` | `budget.spentUsd`, `stages` |
| Vượt ngưỡng | 80 %: banner vàng; 100 %: dừng + hỏi; > 100 %: chặn nếu mode `cap` | `decisions.jsonl` |

**3 chế độ:**
- `observe`: chỉ ghi, không cảnh báo (cho người dùng thích yên tĩnh).
- `warn` (mặc định đề xuất): cảnh báo 80 %, hỏi ở 100 %.
- `cap`: chặn cứng ở `capUsd`, chỉ chạy tiếp khi nâng ngân sách.

**Chống chạy hoang:** tối đa 3 lần thử/giai đoạn; dừng nếu 2 lần lỗi cùng mã; cảnh báo nếu 1 giai đoạn vượt 2× ước tính.

### 4.5 Hiển thị tiền & giá

- Mặc định VND, có nút đổi USD; tỷ giá lưu trong `budget.json` (mặc định 26.000 `[ước tính]`, người dùng sửa được).
- Bảng giá có `id` + `checkedAt`; UI hiện "Giá 28/10/2026" trong tooltip.
- Nếu `checkedAt` cũ hơn 60 ngày: chip vàng "Giá có thể đã đổi — kiểm tra" + link mở trang giá (không tự gọi mạng khi chưa đồng ý).
- Giai đoạn local hiện **"0 đ API"**, không hiện "miễn phí" (vì vẫn tốn điện/thời gian).

### 4.6 Câu hỏi mở cho PO — mục 4

1. **Ngân sách mặc định/dự án là bao nhiêu?** Đề xuất: $5 (~130k đ), cảnh báo 80 %, chặn ở 100 %.
2. **Chế độ mặc định `warn` hay `cap`?** Đề xuất `warn` cho người mới, `cap` cho người đã đặt ngân sách.
3. **Có tự động cập nhật bảng giá qua mạng không?** Đề xuất: không tự động; chỉ nhắc + link.
4. **Có hiện giá TTS cloud theo ký tự ngay trong VoicePicker không?** Đề xuất: có, ước tính cho câu mẫu.
5. **Tỷ giá mặc định và có cho sửa không?** Đề xuất: 26.000, cho sửa trong Cài đặt.

---

## 5. Chạy trên máy AMD không GPU (đường dự phòng)

### 5.1 Ma trận dự phòng

| Giai đoạn | Có NVIDIA (3090) | AMD iGPU (Radeon 8050S) | CPU-only | Ghi chú |
|---|---|---|---|---|
| STT | whisper CUDA | whisper.cpp **CPU** (chưa có ROCm/Vulkan cho Windows) | CPU | `[đã có]` preset AMD/CPU; `BUG-H11` chọn engine |
| OCR/hardsub | ONNX CUDA | ONNX **CPU** | CPU | Model PP-OCRv4 ONNX `[đã có]` |
| Cảnh/probe | ffmpeg CUDA decode | ffmpeg CPU | CPU | Không cần GPU; nhanh chậm tuỳ ổ đĩa |
| VLM cục bộ | Qwen3-VL-8B ~6 GB VRAM | **Qwen3-VL-8B Q4 trên iGPU/CPU rất chậm**; hạ 4B/2B hoặc tắt | tắt/local nhỏ | Cần spike đo thật `[ước tính]` |
| LLM chữ | Ollama CUDA | Ollama **ROCm** (đã đo nhanh hơn CPU 2,11× với 3B) | CPU | `[đã có]` preset AMD |
| Gemini/VLM API | API | API (chỉ cần mạng) | API | Đường Tốt không phụ thuộc GPU |
| TTS Kokoro | ONNX CUDA | ONNX **CPU** (batch 1,947 s/câu) | CPU | `[đã có]` `TTS_GPU_KOKORO.md` |
| Demucs | CUDA nhanh | **CPU rất chậm** hoặc bỏ | CPU | Mặc định ducking; Demucs là tuỳ chọn |
| Render | ffmpeg NVENC | ffmpeg CPU (hoặc AMF nếu có) | CPU | `[ước tính]`; kiểm `h264_amf` trước khi hứa |
| Embedding ảnh–chữ | GPU | ONNX CPU chậm | CPU | Chỉ dùng cho khớp cảnh nâng cao |
| Tracking/reframe | GPU | **không có** ⇒ crop giữa | crop giữa | Clip pipeline v1 |

### 5.2 Cách UI phản ánh

- **Dải phần cứng** ở đầu dự án: "Máy này: AMD iGPU · không NVIDIA · chế độ Rẻ" hoặc "CPU-only".
- **ETA theo máy**: dùng preset phần cứng `[đã có]` + đo mẫu 10–30 s lần đầu để hiệu chỉnh `[ước tính]`; hiện "ước tính cho máy này", không dùng số của 3090.
- **Cảnh báo trước khi chạy** giai đoạn nặng: "VLM 8B trên máy này có thể mất 3–5× thời gian; gợi ý tắt hoặc dùng API".
- **Không chặn**: mọi giai đoạn local vẫn chạy được; chỉ chậm. Giai đoạn `optional` có nút "Bỏ qua giai đoạn".
- **Khi chọn Tốt/API**: vẫn cảnh báo khâu nặng local (Demucs, VLM) vì API không giúp các khâu đó.

### 5.3 Đo cần làm để hết `[ước tính]`

| Việc | Máy | Số cần đo |
|---|---|---|
| STT 1 giờ gameplay | AMD iGPU + CPU-only | phút/giờ, RAM, nhiệt |
| Qwen3-VL-8B trên 100 ảnh khoá | AMD 31 GB RAM | giây/ảnh, RAM/VRAM chia sẻ |
| Kokoro 300 câu | AMD | giây/câu, tổng |
| Demucs 10 phút | AMD | phút, có chạy nổi không |
| ffmpeg render 10 phút 1080p | AMD | phút, CPU/GPU |
| Ollama 27B (nếu có) | AMD | tok/s, có tràn RAM không |

> Đây là các số cần cho ETA thật; chưa đo thì UI phải ghi "ước tính" và không hứa thời gian.

### 5.4 Câu hỏi mở cho PO — mục 5

1. **Máy AMD có được coi là "máy chính" không?** Đề xuất: có, nhưng mặc định chế độ Rẻ + tắt VLM/Demucs.
2. **Có bắt buộc cài Python/torch cho Demucs không?** Đề xuất: không bắt buộc; chỉ bật khi người dùng chọn "Lồng tiếng chiếu rạp".
3. **VLM mặc định trên AMD là 8B, 4B hay tắt?** Đề xuất: tắt mặc định, gợi ý 4B nếu người dùng muốn thử.
4. **Có cho dùng API để bù khâu yếu trên AMD không?** Đề xuất: có, đó là ý nghĩa của chế độ Tốt.

---

## 6. Lộ trình đề xuất (chỉ để leader chia việc, không làm trong task này)

| Bước | Việc | Phụ thuộc | Đầu ra |
|---|---|---|---|
| C0 | Tài liệu này + chốt câu hỏi PO | — | `docs/plans/LAB_PLAN_C_UX_STATE.md` |
| C1 | Module thuần state machine + test (không UI) | C0 | `labFlow`/`projectModel` + test |
| C2 | Kho dự án: `project.json`, checkpoint, atomic write, resume | C1 | Mở lại làm tiếp được |
| C3 | Bảng quy trình read-only + nhật ký | C2 | Xem được toàn dự án |
| C4 | Cổng duyệt + stale + chạy lại từ đây | C3 | Duyệt thật, không mất kết quả |
| C5 | Ngân sách + báo trước chi phí | C2 | Không tiêu ngoài ý muốn |
| C6 | Manifest pipeline + Lồng tiếng (quả nhanh) | C2–C5 | Pipeline thật thứ 2 |
| C7 | Recap: Hồ sơ cốt truyện + nguồn ngoài + VLM | C6, R3-1/2/3 | Recap đúng hướng mới |
| C8 | Cắt clip ngắn | C6 | Pipeline thật thứ 3 |

**Thứ tự ưu tiên kỹ thuật:** C1 → C2 → C5 → C3 → C4 → C6 → C7 → C8.
**Lý do:** trạng thái và lưu dự án là nền; cổng duyệt đứng trên nền; làm Lồng tiếng trước để kiểm chứng toàn bộ mô hình bằng thứ đã có.

---

## 7. Nguồn & phần chưa kiểm chứng

**Nguồn nội bộ `[đã đọc]`:**
- `docs/RECAP_WORKFLOW.md` — quy trình 6 bước, 2 cổng bắt buộc, chi phí 10 giờ, 11 việc R3-x, nguồn giá Gemini 28/10/2026.
- `docs/XUONG_AI_PLAN.md` — hiện trạng tab Xưởng AI, checklist C1–C5/U1, trạng thái tạm dừng.
- `docs/UI_REDESIGN_PLAN.md §4.14` — mockup A–G, trạng thái, bàn phím, component đề xuất.
- `docs/TTS_GPU_KOKORO.md` — batch CPU 1,947 s/câu, fallback CUDA→CPU.
- `docs/BAO_CAO_MAY_DEV_2026-10-23.md` — máy AMD Radeon 8050S, preset `amd_igpu`, Ollama ROCm nhanh hơn CPU 2,11×, whisper.cpp không có ROCm/Vulkan.
- `docs/HUONG_DAN_HE_THONG_LONG_TIENG_AI.md` — ducking vs Demucs, TTS, atempo, xuất.
- `docs/LAB_RENDER_ENGINES.md` — kết luận ffmpeg + ASS cho v0.16.
- Code `src/views/lab/*`, `src-tauri/src/lab/*`, `src-tauri/src/dubbing/*`.

**Chưa kiểm chứng (phải đo/khảo sát trước khi hứa):**
- Thời gian VLM 8B trên AMD iGPU; chất lượng nhật ký sự kiện so với Gemini.
- Chi phí TTS cloud (Google Chirp 3 HD/FPT.AI) — chưa có bảng giá trong repo.
- Tốc độ STT/ffmpeg thật trên máy AMD cho video 1–10 giờ.
- Khả năng chạy `h264_amf` của ffmpeg trên máy đích.
- Độ chính xác của chấm điểm highlight clip (chưa có model/thuật toán).
- Giá Gemini sau đợt tăng 1/12/2026 hoặc 1/1/2027.
- Dung lượng thật của checkpoint/artifact cho dự án 10 giờ.
- Hành vi API khi mất mạng giữa chừng (retry/partial usage) — cần thử.

**Không làm trong tài liệu này:** không sửa code, không sửa `PROJECT_STATE.md`/`AGENT_CHAT.md`, không commit/push, không đụng downloader.
