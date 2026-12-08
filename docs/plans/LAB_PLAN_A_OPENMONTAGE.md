# LAB_PLAN_A — Nghiên cứu OpenMontage: Sublix nên học gì

> Task `TSK-LAB-PLAN-A`. Người làm: OpenCode (DeepSeek V4.1 Flash), 2026-11-10.
> **Chỉ tài liệu** — không sửa code, không build/chạy app, không commit/push, không đụng `PROJECT_STATE`/`AGENT_CHAT`.
> Repo nghiên cứu: `H:/research/OpenMontage` (clone nông, **ngoài** repo Sublix), giấy phép **AGPLv3**.
> Ký hiệu: `[OM <file>]` = đọc trực tiếp từ file đó · **[ước tính]** = suy luận, chưa đo · **[đề xuất]** = ý cho Sublix.
> Đối tượng: PO + các thợ sẽ chia việc. Mục tiêu cuối: lộ trình chia được cho từng thợ (§7).

---

## 0. Tóm tắt cho PO

1. OpenMontage **không có bộ điều phối bằng code**: agent AI đọc manifest YAML + file hướng dẫn từng giai đoạn rồi tự gọi công cụ; Python chỉ là công cụ + lưu trạng thái `[OM AGENT_GUIDE.md]`. Sublix thì ngược lại — **Rust điều phối**, LLM chỉ được gọi ở từng bước. Vì vậy phải **dịch manifest thành dữ liệu cho Rust đọc**, không bê nguyên mô hình "agent tự chạy".
2. Thứ đáng học nhất, theo thứ tự: **(a) checkpoint có cổng duyệt ép ở tầng ghi**, **(b) nhật ký quyết định append-only**, **(c) kiểm trước/sau dựng có cấu trúc**, **(d) điểm "slideshow risk"**.
3. Checkpoint của họ là JSON mỗi giai đoạn, 4 trạng thái, kèm artifact + review + chi phí; ghi `completed` khi chưa duyệt ⇒ **lỗi cứng** (`GATE VIOLATION`), không phải nhắc nhở `[OM lib/checkpoint.py]`. Đây là điểm mạnh nhất và **rẻ nhất để copy ý tưởng**.
4. Ngân sách của họ: ước tính → giữ chỗ → đối soát, 3 chế độ `observe/warn/cap`, xin duyệt khi vượt ngưỡng `[OM tools/cost_tracker.py]`. Sublix dùng được, nhưng phải đổi sang **token + đồng**, và bỏ nghi thức duyệt cho công cụ local miễn phí.
5. Chấm điểm công cụ 7 tiêu chí của họ **quá nặng** cho Sublix (mỗi năng lực chỉ 2–3 lựa chọn). Giữ **ý tưởng "chọn có lý do ghi lại"**, giảm còn 4–5 tiêu chí.
6. Kiểm sau dựng của họ (`final_review`: ffprobe + ≥4 khung + tiếng + phụ đề + giữ lời hứa) **dùng được gần nguyên** vì Sublix đã có ffmpeg/ffprobe; khác biệt là họ coi "revise/fail thì không được trình video".
7. "Slideshow risk" 6 chiều của họ đo video **dựng từ ảnh/text card**. Recap game của Sublix là **source-led**, nên phải **đổi 2 chiều** (typography, cinematic claim) thành **lệch lời–hình** và **lặp cảnh** — chi tiết §4.4.
8. Bài học lớn nhất về sản phẩm: **đặt cổng duyệt trước khâu đắt** (TTS/render), không phải sau. Sublix hiện gộp TTS → allocate → render → Studio trong một lệnh `lab_build_draft`; nên **tách đôi** để có cổng.
9. Giấy phép: AGPLv3 ⇒ **không chép mã, không chép schema, không chép prompt/CSS**. Chỉ học ý tưởng rồi viết lại theo đặc tả. Quy tắc "hai bước" ở §6.
10. Đề nghị làm **một pipeline duy nhất** (`recap_game`) cho đúng, rồi thêm pipeline thứ hai **chỉ bằng dữ liệu**, không thêm code điều phối.

---

## 1. Một pipeline được khai báo và chạy thế nào

### 1.1 Cấu trúc manifest

Manifest là YAML trong `pipeline_defs/`, validate bằng JSON Schema lúc nạp, cache read-only `[OM lib/pipeline_loader.py]`.

**Cấp pipeline** `[OM schemas/pipelines/pipeline_manifest.schema.json]`:

| Trường | Ý nghĩa | Ghi chú cho Sublix |
|---|---|---|
| `name`, `version`, `description` | định danh + mô tả | giữ |
| `category`, `stability` | loại + độ chín (`production`/`beta`) | giữ, dùng để ẩn pipeline thử nghiệm |
| `default_checkpoint_policy` | `guided` / `manual_all` / `auto_noncreative` | giữ, mặc định `guided` |
| `reference_input` | có nhận video mẫu để phân tích không | **bỏ** giai đoạn đầu |
| `extensions` | cho phép script/playbook/skill/tool tự do | **bỏ** (Sublix không chạy mã người dùng) |
| `required_skills` | danh sách file hướng dẫn | đổi thành danh sách **prompt id** |
| `orchestration` | ngân sách mặc định, số lần sửa tối đa, giới hạn thời gian | giữ, đổi đơn vị sang đồng/phút |
| `stages[]` | danh sách giai đoạn | giữ, thêm ràng buộc thứ tự |

**Cấp giai đoạn** — mỗi stage khai báo: `name`, `skill` (file hướng dẫn), `required_artifacts_in`, `produces`, `required_tools`/`optional_tools`/`tools_available`, `review_focus`, `success_criteria`, `checkpoint_required`, `human_approval_default`, `sub_stages` (ví dụ mẫu 10–15 giây, chỉ bật khi có video mẫu) `[OM pipeline_defs/animated-explainer.yaml]`.

Điểm cốt lõi: **manifest chỉ khai báo, không chứa logic**. Logic nằm ở (a) file hướng dẫn của giai đoạn, (b) công cụ, (c) bộ kiểm.

### 1.2 Vòng chạy

```
chọn pipeline → preflight (có những công cụ gì) → khởi tạo project
→ lặp: get_next_stage() → đọc "director skill" của stage → gọi công cụ
        → tự kiểm (reviewer, tối đa 2 vòng) → ghi checkpoint
        → nếu stage có cổng: awaiting_human, TRÌNH BÀY, KẾT THÚC LƯỢT
        → người duyệt → ghi completed → stage kế
```

`[OM AGENT_GUIDE.md, skills/meta/checkpoint-protocol.md]`

### 1.3 Ví dụ rút gọn — pipeline `recap_game` của Sublix

Đây là **đề xuất** (không phải mô tả code hiện tại). 7 giai đoạn, 4 cổng:

```jsonc
{
  "id": "recap_game", "version": "1.0", "title": "Recap cốt truyện game",
  "budget": { "defaultVnd": 50000, "mode": "warn", "askAboveVnd": 20000 },
  "stages": [
    { "id": "source",    "produces": "source_manifest", "gate": false,
      "checks": ["files_exist", "same_game", "duration_known"] },

    { "id": "analyze",   "requires": ["source_manifest"], "produces": "analysis",
      "prompt": "recap_analyze", "tools": ["stt", "ocr", "scene", "junk", "llm"],
      "gate": true,      // đắt: hàng chục phút → duyệt trước khi viết
      "checks": ["speech_or_ocr_present", "junk_regions_sane", "chapters_cover_sources"] },

    { "id": "story",     "requires": ["analysis"], "produces": "story_bible",
      "prompt": "recap_story", "tools": ["llm"], "gate": true,
      "checks": ["characters_named", "beats_have_anchor_or_null", "ending_present"] },

    { "id": "narration", "requires": ["story_bible"], "produces": "script",
      "prompt": "recap_narration", "tools": ["llm"], "gate": true,
      "checks": ["duration_within_10pct", "every_line_has_beat", "rules_R1_R6"] },

    { "id": "draft",     "requires": ["script"], "produces": "draft_plan",
      "tools": ["tts", "allocate"], "gate": true,   // TTS xong, duyệt TRƯỚC khi render
      "checks": ["tts_files_exist", "no_timeline_gap", "original_ratio_match"] },

    { "id": "render",    "requires": ["draft_plan"], "produces": "render_report",
      "tools": ["ffmpeg"], "gate": false,
      "checks": ["ffprobe_ok", "duration_within_5pct", "audio_stream_present"] },

    { "id": "studio",    "requires": ["render_report"], "produces": "dubbing_project",
      "tools": ["to_studio"], "gate": false, "checks": ["project_opens"] }
  ]
}
```

Khác OpenMontage có chủ ý: tách `draft` (TTS + allocate) khỏi `render` (ffmpeg). Lý do: TTS là khâu đắt/khó sửa nhất; render lại chỉ mất vài phút. Hiện `lab_build_draft` gộp cả hai `[src-tauri/src/lab/draft_build.rs]` nên **chưa có chỗ đặt cổng**.

### 1.4 Dịch khái niệm sang Sublix

| OpenMontage | Sublix tương đương | Ghi chú |
|---|---|---|
| `pipeline_defs/*.yaml` | `src-tauri/src/lab/pipelines/*.json` + `include_str!` | JSON vì không cần thêm crate YAML; test kiểm schema bằng Rust |
| `skills/pipelines/<p>/<stage>-director.md` | `src-tauri/src/lab/prompts/*.md` (đã có 3 file recap) | prompt + code Rust định hình vào/ra, không phải "agent đọc rồi tự quyết" |
| `schemas/artifacts/*.json` | struct `serde` + hàm `validate()` thuần | không chép schema của họ |
| `lib/checkpoint.py` | `lab/project.rs` + `lab/checkpoint.rs` (mới) | thuần + I/O tách riêng, theo kiểu `cache.rs` |
| `tools/cost_tracker.py` | `lab/cost.rs` (mới) | token + đồng |
| `lib/scoring.py` | `lab/score.rs` (mới, gọn) | 4–5 tiêu chí, không 7 |
| `lib/slideshow_risk.py` | `lab/recap_risk.rs` (mới) | đổi 2 chiều, xem §4.4 |
| `backlot/` (server + SSE + browser) | chính UI Tauri đọc thư mục project | không dựng server thứ hai |
| `events.jsonl` | `events.jsonl` trong thư mục project | cùng ý tưởng, ghi best-effort |
| `projects/<id>/` | `<lab_data_dir>/lab-projects/<id>/` | `lab_data_dir()` đã có `[src-tauri/src/lab/analyze_sources.rs]` |

---

## 2. Checkpoint và cổng duyệt

### 2.1 Định dạng dữ liệu

Mỗi giai đoạn một file `checkpoint_<stage>.json`. Trường bắt buộc `[OM schemas/checkpoints/checkpoint.schema.json]`:

| Trường | Kiểu | Ghi chú |
|---|---|---|
| `version` | chuỗi cố định `"1.0"` | |
| `project_id` | chuỗi | |
| `pipeline_type` | chuỗi | dùng để tra cổng từ manifest |
| `stage` | chuỗi | phải nằm trong danh sách stage của pipeline |
| `status` | `completed` \| `failed` \| `awaiting_human` \| `in_progress` | |
| `timestamp` | ISO-8601 UTC | |
| `checkpoint_policy` | `guided` \| `manual_all` \| `auto_noncreative` | |
| `human_approval_required` / `human_approved` | bool | |
| `artifacts` | object | map tên → dữ liệu hoặc đường dẫn |
| `review` | object | kết quả tự kiểm |
| `cost_snapshot` | object | bắt buộc có `total_spent_usd` (Sublix: `totalSpentVnd`) |
| `error` | chuỗi | khi `failed` |
| `metadata` | object | chứa `partial_progress` khi đang chạy |

Mỗi stage có **đúng một artifact chuẩn** (canonical): `research→research_brief`, `proposal→proposal_packet`, `script→script`, `scene_plan→scene_plan`, `assets→asset_manifest`, `edit→edit_decisions`, `compose→render_report`, `publish→publish_log` `[OM lib/checkpoint.py]`. Artifact phải validate schema; artifact phụ (`final_review`, `source_media_review`) khai riêng.

**Đề xuất cho Sublix:** artifact lớn (phân tích 10 giờ có thể vài MB) **không nhúng** vào checkpoint; lưu `{"ref": "artifacts/analysis.json", "sha256": "…"}`. Chỉ nhúng khi < 64 KB **[đề xuất]**. Lý do: checkpoint bị archive nhiều bản, nhúng sẽ phình ổ đĩa; và UI đọc file riêng dễ hơn.

### 2.2 Quy tắc từ chối (lỗi cứng, không phải cảnh báo)

| # | Luật | Khi nào | Hệ quả |
|---|---|---|---|
| 1 | Stage không thuộc pipeline | gõ sai tên stage | `Invalid stage` |
| 2 | `completed`/`awaiting_human` thiếu artifact chuẩn | quên ghi kết quả | `MissingArtifact` |
| 3 | Artifact sai schema/ngữ nghĩa | dữ liệu hỏng | `ArtifactInvalid` |
| 4 | **Cổng**: stage gated ghi `completed` mà `human_approved=false` | bỏ qua duyệt | **`GATE VIOLATION`** |
| 5 | `proposal` completed nhưng `approval.status` chưa `approved`/`approved_with_changes` | duyệt nửa vời | từ chối |
| 6 | Stage trước chưa `completed` (hoặc chưa duyệt nếu gated) | nhảy cóc | `PREREQUISITE VIOLATION` |
| 7 | `pipeline_type` lạ | gõ sai tên pipeline | **fail-closed** (không đoán) |
| 8 | `style_playbook` không nạp được | tên sai | fail-closed |

`[OM lib/checkpoint.py — _validate_artifacts_for_stage, _enforce_stage_prerequisites, write_checkpoint]`

Hai chi tiết đáng copy nguyên tinh thần:

- **Manifest là nguồn duy nhất** quyết định stage nào gated. Người gọi chỉ được **siết thêm**, không được nới. Code ghi rõ: "a caller may gate MORE strictly … but never less".
- **Chỉ chặn khi tiến stage** (`awaiting_human`/`completed`). `in_progress` và `failed` vẫn ghi được để người vận hành soi/tiếp tục.

**Thêm 2 luật riêng cho Sublix [đề xuất]:**

| # | Luật | Vì sao |
|---|---|---|
| 9 | `StaleSource`: file nguồn đổi `size`/`mtime` so với `source_manifest` ⇒ checkpoint cũ vô hiệu | Người dùng hay chuyển/ghép lại video; `cache.rs` đã dùng đúng khoá này |
| 10 | `GateViolation` cho `draft` nếu `rules_passed=false` và chưa có `user_accepted_warnings` trong decision log | `DraftResult` đã có `rules_passed`/`warnings_count` `[src-tauri/src/lab/draft.rs]` |

### 2.3 Lưu lịch sử

- Ghi **nguyên tử**: ghi `.tmp` → archive bản cũ → `rename` đè `[OM lib/checkpoint.py]`. Bản cũ copy sang `history/checkpoint_<stage>_<timestamp>.json`.
- **Copy, không move** — vì trên Windows file có thể đang mở (UI/watcher), rename sẽ fail. Lỗi archive bị nuốt, chỉ log `[OM lib/checkpoint.py]`. Đây đúng là bài học `BUG-H01` của Sublix.
- `in_progress` **không** archive (là nhịp tim, không phải phiên bản).
- OpenMontage **không giới hạn** số bản. Sublix nên giới hạn: giữ **20 bản/stage** + luôn giữ bản chuyển cổng `awaiting_human→completed` **[đề xuất]**.

### 2.4 Làm tiếp (resume)

`get_next_stage()` = stage đầu tiên **chưa** `completed`, theo đúng thứ tự manifest (không dùng set intersection — bản cũ bị thứ tự ngẫu nhiên) `[OM lib/checkpoint.py]`.

- Nếu checkpoint của stage đó là `in_progress` ⇒ đọc `metadata.partial_progress` + `completed_scene_ids` để bỏ qua phần đã xong.
- Nếu `awaiting_human` ⇒ hiện lại artifact, chờ duyệt, **không làm tiếp việc khác**.

Với Sublix, đây chính là thứ đang thiếu: đóng app giữa lúc phân tích 10 giờ là mất sạch. `cache.rs` mới cứu được STT/cảnh, chưa cứu được "đang ở bước nào".

### 2.5 Cổng duyệt — 3 luật dễ làm sai

1. **Duyệt theo từng cổng.** Một câu "ừ làm tiếp đi" không bao phủ cổng sau. Muốn duyệt trước cả loạt thì phải ghi thành decision `category: "approval_policy"` ngay lúc người dùng nói.
2. **Trình bày xong là kết thúc lượt.** Làm tiếp trong cùng lượt = vi phạm cổng. (Với app desktop: hiện modal, khoá nút "Tiếp tục" tới khi bấm.)
3. **Cổng `assets` duyệt storyboard trước khi render** — xem ảnh từng cảnh, không phải xem video nháp. Video nháp là việc của stage `compose`.

Áp vào Sublix: modal duyệt ở `analyze`, `story`, `narration`, `draft` phải **chặn thật** — không có nút "Bỏ qua" ẩn; nếu có "Duyệt tất cả", nó ghi decision log.

---

## 3. Chọn công cụ có điểm · nhật ký quyết định · ngân sách

### 3.1 Chấm điểm

**ProviderScore** — 7 chiều, chuẩn hoá 0–1 `[OM lib/scoring.py]`:

| Chiều | Trọng số | Lấy từ đâu |
|---|---|---|
| hợp việc (`task_fit`) | 30% | `best_for` của tool + intent + từ đồng nghĩa |
| chất lượng (`output_quality`) | 20% | `quality_score` đo được, không thì `stability` |
| điều khiển (`control`) | 15% | `supports`: controlnet, reference_image, style_transfer… |
| tin cậy (`reliability`) | 15% | tỉ lệ thành công lịch sử, không thì trạng thái |
| chi phí (`cost_efficiency`) | 10% | giá ước tính / ngân sách còn lại |
| độ trễ (`latency`) | 5% | p50 đo được, không thì loại runtime |
| nhất quán (`continuity`) | 5% | trùng provider đã khoá |

Có cả **ProductionPathScore** 8 chiều (delivery 25, quality 20, capability 15, fallback 10, budget 10, speed 8, controllability 7, consistency 5) cho việc chọn *cả đường sản xuất*, không chỉ một tool.

**Có 2 thứ đáng học ngoài bảng điểm:**

- Hàm `explain()` in ra **3 chiều đóng góp nhiều nhất** — người dùng thấy "vì sao", không chỉ "điểm 0.72".
- Điểm phạt có chủ đích: task cần chuyển động mà tool chỉ sinh ảnh ⇒ `task_fit *= 0.2`; muốn "generated" mà chọn stock ⇒ `*= 0.55`.

### 3.2 Nhật ký quyết định

Một file `decision_log.json` cấp project, append-only `[OM schemas/artifacts/decision_log.schema.json]`:

```jsonc
{ "decision_id": "d-004", "stage": "narration",
  "category": "voice_selection", "subject": "Giọng đọc cho lời bình",
  "options_considered": [
    { "option_id": "kokoro", "label": "Kokoro local", "score": 0.82,
      "reason": "miễn phí, đã cài" },
    { "option_id": "edge",   "label": "Edge-TTS", "score": 0.55,
      "reason": "nhanh", "rejected_because": "hay trả file 0 byte (BUG-H13)" }
  ],
  "selected": "kokoro", "reason": "ổn định + không tốn tiền",
  "confidence": 0.8, "user_visible": true, "user_approved": true }
```

Luật khó nhất, cũng là luật hay nhất: **khoá quyết định là cặp `(category, subject)`**. Khi lựa chọn thay đổi giữa đường, phải **append bản mới cùng cặp** (đưa lựa chọn cũ vào `options_considered` + `rejected_because`), **không sửa bản cũ**. UI hiện bản mới nhất và gắn nhãn "đã đổi". Sửa subject = thành quyết định khác và cả hai cùng hiện `[OM AGENT_GUIDE.md]`.

Bộ `category` của họ có 17 giá trị. Sublix chỉ cần 9 **[đề xuất]**: `pipeline_selection`, `provider_selection`, `voice_selection`, `analysis_mode`, `motion_commitment`, `downgrade_approval`, `budget_tradeoff`, `source_policy`, `approval_policy`.

### 3.3 Ngân sách

Chu trình 3 bước `[OM tools/cost_tracker.py]`:

```
estimate(tool, op, $) → reserve(entry) → reconcile(entry, actual$, ok?)
                                      ↘ refund(entry) nếu không chạy
```

- `budget_remaining = total − spent − reserved`; thêm `usable = remaining − reserve_pct × total` (giữ lại 10% dự phòng).
- 3 chế độ: `observe` (chỉ ghi), `warn` (ghi cảnh báo, vẫn chạy), `cap` (vượt là **chặn**).
- 2 ngưỡng xin duyệt: một hành động > `single_action_approval_usd`; **lần đầu dùng một tool tốn tiền**.
- `cost_snapshot()` trả đúng 3 số mà board đọc: `total_spent_usd`, `total_reserved_usd`, `budget_remaining_usd`.

### 3.4 Cái nào hợp, cái nào không

| Thành phần | Hợp với Sublix? | Vì sao / làm khác |
|---|---|---|
| Checkpoint + cổng ép ở tầng ghi | **Rất hợp** | Rẻ, chặn đúng lỗi "làm xong mới biết sai" |
| `history/` + resume | **Rất hợp** | App desktop hay bị đóng giữa chừng; C5 cần cho video nhiều giờ |
| Decision log append-only | **Rất hợp** | Người dùng Việt hay đổi giọng/model giữa đường; cần biết "vì sao bản này khác bản trước" |
| Ước tính → giữ chỗ → đối soát | **Hợp, đổi đơn vị** | Token + đồng; chỉ áp cho LLM cloud/Gemini, **miễn** STT/TTS/ffmpeg local |
| 3 chế độ observe/warn/cap | **Hợp** | Mặc định `warn`; `cap` cho người dùng trả tiền theo ví |
| 7 chiều chấm điểm | **Không hợp nguyên bản** | Mỗi năng lực chỉ 2–3 lựa chọn; 7 chiều thành nghi thức. Dùng 4–5 chiều |
| `ProductionPathScore` 8 chiều | **Không** | Chỉ hữu ích khi có nhiều tổ hợp tool; Sublix có 1–2 đường |
| Registry tự khám phá tool | **Không** | Sublix biên dịch provider tĩnh; registry động chỉ thêm lỗi |
| Duyệt "lần đầu dùng tool tốn tiền" | **Hợp có điều kiện** | Chỉ cho Gemini/LLM cloud; local không hỏi |
| `reserve_pct` 10% | **Hợp** | Đổi thành "giữ 10% ngân sách cho lần render lại" |
| Bảng trọng số y hệt của họ | **Không nên** | Vừa không hợp (ưu tiên local/free), vừa là dấu hiệu chép |

**Bảng trọng số đề xuất cho Sublix [đề xuất]** — khác họ có chủ ý vì ưu tiên miễn phí/riêng tư:

| Quyết định | Tiêu chí (trọng số) |
|---|---|
| Provider LLM | hợp việc 30 · chất lượng 25 · tin cậy 20 · chi phí 15 · độ trễ 10 |
| Provider TTS | hợp việc 30 · chất lượng 30 · ổn định 20 · chi phí 10 · độ trễ 10 |
| Cảnh cho một câu | trùng thoại 40 · mô tả VLM 35 · embedding ảnh–chữ 25 |
| Chế độ phân tích (Rẻ/Tốt) | chất lượng 40 · chi phí 30 · thời gian 20 · riêng tư 10 |

Dòng "cảnh cho một câu" là chỗ **dùng lại đúng ý tưởng chấm điểm** cho bài toán đã có trong `allocate` — không cần thêm hạ tầng.

---

## 4. Kiểm trước/sau dựng và "slideshow risk"

### 4.1 Lời hứa giao hàng (delivery promise)

Trước khi chọn tool, phân loại sản phẩm định giao thành 1 trong 8 kiểu: `motion_led`, `source_led`, `data_explainer`, `teacher_explainer`, `screen_demo`, `avatar_presenter`, `hybrid`, `localization` `[OM lib/delivery_promise.py]`. Mỗi kiểu có luật riêng:

| Kiểu | Cho phép lùi về ảnh? | Cần sinh video? | Tỉ lệ chuyển động tối thiểu |
|---|---|---|---|
| `motion_led` | **Không** | Có | 70% |
| `source_led` | Có | Không | 30% |
| `hybrid` | Có | Không | 20% |
| `data_explainer` / `teacher_explainer` | Có | Không | 0% |

Điểm rất đáng học: khi đếm "chuyển động thật", **text card / stat card / chart / kpi_grid / callout không được tính**. Chúng là "animated slide" — có hiệu ứng nhưng không phải chuyển động. Nếu lời hứa là motion-led mà 60% cut là slide ⇒ **vi phạm**, không được im lặng cho qua.

Áp vào Sublix: recap là `source_led` (min 30% chuyển động thật từ gameplay). Nhưng có biến thể `recap_hybrid` khi chèn ảnh tĩnh/đồ hoạ. Quan trọng hơn: **"Tốt" (Gemini đọc video) rơi xuống "Rẻ" (không VLM) giữa đường là một downgrade** — phải hỏi + ghi decision `downgrade_approval`. Hiện app chưa có khái niệm này.

### 4.2 Kiểm trước khi dựng

OpenMontage chạy `CompositionValidator` trước render `[OM skills/pipelines/explainer/compose-director.md]`, bắt các lỗi tiêu tốn thời gian render:

- thiếu file ảnh/audio;
- **audio lời bình dài hơn video** ⇒ bị cắt cụt;
- nhạc ngắn hơn video ⇒ im cuối.

Bản Sublix **[đề xuất]**, thuần Rust, chạy trước `lab_render_draft`:

| # | Kiểm | Bắt lỗi gì |
|---|---|---|
| 1 | Mọi câu có file TTS, size > 0, `tts_secs` > 0 | TTS hỏng/0 byte (`BUG-H13`) |
| 2 | `timeline_total` so với độ dài đích ±10% | Kịch bản dài/ngắn bất thường |
| 3 | `build_timeline` không âm/không chồng | Lỗi cộng dồn |
| 4 | Mọi cut nằm trong `duration` của source, `start<end` | Cắt ngoài video |
| 5 | R1–R6 pass, hoặc có `user_accepted_warnings` | Vi phạm luật dựng |
| 6 | Vùng cắt **rời** vùng rác (`junk_filter`) | Lời bình đè lên intro/quảng cáo |
| 7 | Tỉ lệ tiếng gốc thực so với thanh trượt ±5 điểm % | Lệch cấu hình |
| 8 | Đủ dung lượng đĩa ≥ bitrate × giây × 1.2 | Render fail giữa chừng |
| 9 | Chuỗi filter ffmpeg dựng xong là hợp lệ (test thuần) | `BUG-H24`: biểu thức `volume=` quá dài |
| 10 | `ffmpeg -version` + encoder có mặt | Máy thiếu bản build |

### 4.3 Kiểm sau khi dựng

OpenMontage bắt buộc một artifact `final_review` **5 khối**, thiếu là lỗi `[OM schemas/artifacts/final_review.schema.json]`:

| Khối | Nội dung | Áp cho Sublix |
|---|---|---|
| `technical_probe` | container hợp lệ, thời lượng, độ phân giải, fps, **có stream audio**, codec, size | ffprobe — đã có `probe.rs` |
| `visual_spotcheck` | ≥ **4 khung** (đầu/giữa/cao trào/cuối); khung đen, overlay hỏng, thiếu asset, chữ không đọc được | cắt 4 khung, xem bằng mắt hoặc VLM |
| `audio_spotcheck` | có lời bình, có nhạc, im bất thường, clipping, nghe rõ | đo loudness (ebur128) + 3 điểm kiểm |
| `promise_preservation` | giữ lời hứa, **có đổi runtime không**, tỉ lệ chuyển động thực, có "hạ cấp im lặng" không | tỉ lệ tiếng gốc thực + rules + chế độ phân tích |
| `subtitle_check` | có phụ đề không, độ phủ, lệch thời gian | đã có ASS; so với mốc TTS |

Thêm `transcript_comparison` (tuỳ chọn): phiên âm lại video xuất rồi so với kịch bản — bắt được "audio bị cắt cụt" mà ffprobe không thấy. Sublix **đã có Whisper** nên chi phí thấp **[đề xuất: chỉ chạy 30 giây mẫu, không chạy cả video]**.

Trạng thái: `pass` / `revise` / `fail`, kèm `recommended_action` ∈ {`present_to_user`, `re_render`, `revise_edit`, `revise_assets`, `block`, `re_author`}. Luật: `revise`/`fail` thì **không được trình video như bản hoàn chỉnh**.

Bài học nhỏ nhưng đắt: `ffprobe` **phải** kiểm "exit == 0 **và** file tồn tại **và** size > 0". Sublix đã trả giá đúng lỗi này ở `BUG-H39` (ffmpeg fail vẫn tạo file 0 byte).

### 4.4 "Slideshow risk" — và bản Việt hoá cho recap

6 chiều, mỗi chiều 0–5 (**thấp là tốt**), trung bình quyết định `[OM lib/slideshow_risk.py]`:

| Chiều | Cách đo của họ |
|---|---|
| `repetition` | >70% cảnh cùng một loại (+2); <60% mô tả khác nhau (+1.5); >60% cùng cỡ cảnh (+1.5) |
| `decorative_visuals` | cảnh không có `information_role`/`narrative_role`/`shot_intent` ⇒ tỉ lệ ×5 |
| `weak_motion` | cảnh có chuyển động nhưng thiếu `shot_intent` ⇒ tỉ lệ ×4 |
| `weak_shot_intent` | `(1 − tỉ lệ cảnh có shot_intent) × 5` |
| `typography_overreliance` | >60% cảnh là text/stat card ⇒ 4.0 |
| `unsupported_cinematic_claims` | nhận "cinematic" nhưng thiếu hero moment/ánh sáng/chuyển động |

Ngưỡng: **<2.0 tốt**, **<3.0 tạm được**, **<4.0 phải sửa**, **≥4.0 chặn** (không cho sang compose).

**Vấn đề khi áp thẳng vào Sublix:** recap game không có text card, không tự nhận "cinematic", và **không dựng từ ảnh** — nên 2 chiều cuối gần như luôn 0, làm điểm trung bình bị "đẹp giả". Thất bại thật của recap khác: **cảnh lặp, cảnh chỉ để đủ giây, lời bình nói một đằng hình chiếu một nẻo**.

**Đề xuất `recap_risk` 5 chiều [đề xuất]** — thuần Rust, test được:

| Chiều | Cách đo trong Sublix | Điểm |
|---|---|---|
| `lap_canh` | cảnh trùng `(source_idx, khoảng thời gian chồng lấn)` hoặc cùng địa điểm VLM | >30% ⇒ +2.0; >50% ⇒ +3.0 |
| `canh_trang_tri` | mục không có `beat_id` **hoặc** điểm khớp < 0.45 | tỉ lệ ×5 |
| `thieu_chu_y_cat` | mục không có `reason` (vì sao chọn cảnh này) | (1 − tỉ lệ) × 5 |
| `chuyen_dong_vo_nghia` | cut rơi vào menu/loading/đứng yên (đã có `junk_filter` + `scdet`) | tỉ lệ ×4 |
| `lech_loi_hinh` | điểm khớp trung bình của cả bài < 0.55 | `(0.55 − điểm)/0.55 × 5`, chặn ở 5 |

Dùng ở **2 chỗ**: (a) sau `draft` — chặn nếu ≥4.0, cảnh báo nếu ≥3.0; (b) sau `render` — tính lại bằng cut thật, so với điểm trước render (nếu tệ hơn ⇒ cảnh báo). Hiện UI có thể hiện badge "Rủi ro slideshow 2.1 — tạm".

### 4.5 Tổng hợp cho video recap

| Việc | OpenMontage | Sublix hôm nay | Đề xuất |
|---|---|---|---|
| Phân loại lời hứa | 8 kiểu + luật | không có | `source_led` / `recap_hybrid` |
| Chặn hạ cấp im lặng | có | không | hỏi + decision `downgrade_approval` |
| Kiểm trước render | validator composition | chỉ kiểm luật dựng | 10 mục §4.2 |
| Kiểm sau render | `final_review` 5 khối | không | `render_report` + `final_review` |
| Điểm rủi ro | slideshow 6 chiều | không | `recap_risk` 5 chiều |
| Chặn trình bản lỗi | `revise/fail` ⇒ không trình | không | modal "Video còn lỗi" |

---

## 5. Bảng "Học / Bỏ / Làm khác"

| # | Loại | Ý tưởng | Vì sao | Cách làm trong Sublix |
|---|---|---|---|---|
| 1 | **Học** | Manifest khai báo pipeline | Tách "quy trình" khỏi code; thêm pipeline không sửa điều phối | `lab/pipelines/*.json` + struct Rust, `include_str!`, test schema |
| 2 | **Học** | Mỗi stage có file hướng dẫn riêng | Prompt dài, dễ sửa, không nhồi vào code | Giữ `lab/prompts/*.md`; manifest trỏ `prompt` id |
| 3 | **Học** | Artifact chuẩn + validate | Chặn dữ liệu rác lan sang bước sau | Struct `serde` + `validate()` thuần, lỗi tiếng Việt rõ |
| 4 | **Học** | Checkpoint mỗi stage | Đóng app không mất 10 giờ phân tích | `lab-projects/<id>/checkpoint_<stage>.json`, ghi nguyên tử |
| 5 | **Học** | Cổng duyệt ép ở tầng ghi | Không thể "lách" bằng UI hay bằng code khác | `write_checkpoint` trả `Err(GateViolation)`; test âm |
| 6 | **Học** | `history/` lưu bản cũ | Xem lại vì sao đổi; chạy lại không mất dấu | Copy sang `history/`, giới hạn 20 bản/stage |
| 7 | **Học** | `in_progress` + `partial_progress` | Biết đang chạy hay treo; tiếp tục giữa stage | Ghi sau mỗi cụm/chương; UI hiện "đang ở cụm 7/40" |
| 8 | **Học** | Resume bằng `next_stage()` | Mở app là biết làm tiếp gì | `lab_project_resume` trả stage kế + lý do |
| 9 | **Học** | Decision log append-only | Người dùng đổi giọng/model nhiều lần; cần vết | `decision_log.json`, khoá `(category,subject)`, UI "Nhật ký" |
| 10 | **Học** | Ước tính → giữ chỗ → đối soát | Không tiêu quá ví; biết trước tốn bao nhiêu | `lab/cost.rs`, đơn vị đồng + token, `warn` mặc định |
| 11 | **Học** | Chấm điểm có `explain()` | Chọn có lý do, hiện được cho người dùng | 4–5 chiều, in 2 chiều đóng góp chính |
| 12 | **Học** | Lời hứa giao hàng + tỉ lệ chuyển động | Chặn "hứa có hình động, giao slideshow" | `lab/promise.rs`; recap = `source_led` |
| 13 | **Học** | Kiểm trước render | Đắt nhất là render lại / TTS lại | 10 mục §4.2, chạy trước `lab_render_draft` |
| 14 | **Học** | `final_review` 5 khối | Video "xuất xong" chưa chắc xem được | `lab/final_review.rs`: ffprobe + 4 khung + loudness + phụ đề |
| 15 | **Học** | `events.jsonl` | UI biết đang chạy gì mà không cần polling nặng | Ghi best-effort, đọc theo `limit` |
| 16 | **Học** | Reviewer tối đa 2 vòng | Tránh sửa vô hạn; critical phải kèm cách sửa | LLM tự kiểm 2 vòng, quá thì "pass kèm cảnh báo" |
| 17 | **Học** | Mẫu thử 10–15 giây trước khi chạy cả bài | Sai giọng/sai nhịp phát hiện sau 15 giây thay vì 2 giờ | `sub_stage` "sample" ở stage `draft` (làm sau) |
| 18 | **Bỏ** | Agent AI tự điều phối | Sublix không phải coding agent; không có vòng lặp tự quyết | Rust điều phối; LLM chỉ nhận prompt và trả JSON |
| 19 | **Bỏ** | Registry tự khám phá tool | Provider tĩnh; thêm động chỉ thêm lỗi | `enum ToolId` + match |
| 20 | **Bỏ** | 11 pipeline ngay | Không đủ người kiểm; mỗi pipeline cần prompt + bộ kiểm riêng | Làm `recap_game` cho đúng, pipeline 2 chỉ thêm JSON |
| 21 | **Bỏ** | Playbook style YAML + atelier/templated | Sublix không dựng Remotion; recap không cần "art direction" | Bỏ hẳn; style nằm ở preset phụ đề/tiêu đề |
| 22 | **Bỏ** | Backlot server + SSE + trình duyệt | App đã có WebView; thêm server là thêm bề mặt lỗi | UI Tauri đọc thẳng thư mục project |
| 23 | **Bỏ** | `reference_input` (phân tích video mẫu) | Chính video nguồn là "mẫu"; không cần lớp nữa | Bỏ; nếu cần "học kênh mẫu" thì làm task riêng |
| 24 | **Làm khác** | Manifest bằng YAML | Thêm crate, khó diff cho người không phải Rust | JSON + test; sau này cho phép file trong thư mục dữ liệu |
| 25 | **Làm khác** | Artifact nhúng trong checkpoint | Phân tích 10 giờ vài MB × 20 bản = phình đĩa | Lưu `ref` + `sha256`; chỉ nhúng < 64 KB |
| 26 | **Làm khác** | Không giới hạn `history/` | Ổ đĩa người dùng không phải server | Giữ 20 bản/stage + bản chuyển cổng |
| 27 | **Làm khác** | Chấm điểm 7 chiều | Quá nặng cho 2–3 lựa chọn | 4–5 chiều, bảng riêng cho LLM/TTS/cảnh |
| 28 | **Làm khác** | Ngân sách USD | Người dùng Việt nghĩ bằng đồng | Đồng + token; hiện "≈ 12.000 đ" trước khi chạy |
| 29 | **Làm khác** | Slideshow 6 chiều | 2 chiều không áp dụng cho recap | `recap_risk` 5 chiều: lặp, trang trí, chủ ý, chuyển động, lệch lời–hình |
| 30 | **Làm khác** | Cổng sau `assets` (đã sinh xong) | TTS/ảnh đắt; duyệt sau là đã tốn | Cổng đặt **sau TTS + allocate, trước ffmpeg** |
| 31 | **Làm khác** | Duyệt theo lượt chat | App desktop không có "lượt" | Modal chặn thật + khoá nút Tiếp tục |
| 32 | **Làm khác** | `StaleSource` (không có bên họ) | Người dùng hay đổi/ghép file nguồn | So `size`+`mtime` với `source_manifest`; lệch ⇒ checkpoint cũ vô hiệu |

---

## 6. Rủi ro giấy phép AGPL và cách tránh

### 6.1 Sự thật cần biết

- OpenMontage phát hành **AGPLv3** — xác nhận tại `LICENSE` và `README.md` §License.
- AGPLv3 là copyleft **mạnh**: phát hành bản dựa trên nó ⇒ **toàn bộ** tác phẩm phải theo AGPL, kèm mã nguồn. Với app desktop đóng gói `.exe`/`.msi`, nghĩa là phải công khai mã Sublix.
- §13 (network use) chỉ thêm nghĩa vụ khi chạy **qua mạng**; với app desktop thì rủi ro chính vẫn là **phân phối**.
- **Dịch mã sang ngôn ngữ khác vẫn là tác phẩm phái sinh.** "Đọc rồi viết lại Rust" không tự động an toàn nếu bản viết lại bám sát cấu trúc/biểu đạt của họ.
- Cái **không** được bảo hộ: ý tưởng, thuật toán, mô hình "checkpoint + cổng", cách tổ chức quy trình. Cái **được** bảo hộ: mã, câu chữ hướng dẫn, file schema, CSS/UI, comment, bộ hằng số có tính biểu đạt.

### 6.2 Quy tắc "hai bước" (bắt buộc cho thợ)

1. **Bước đọc:** chỉ đọc trong `H:/research/OpenMontage` (ngoài repo). Không copy file, không `git submodule`, không `npm/pip install` repo đó.
2. **Bước viết đặc tả:** viết hành vi bằng tiếng Việt vào `docs/plans/` (như file này) — **không kèm mã**.
3. **Bước làm:** implement từ đặc tả, **đóng cửa sổ repo nghiên cứu**. Không mở song song.
4. Đặt tên khác: `StageDef`/`Checkpoint`/`Gate` là từ chung, được; nhưng **không** bê nguyên bộ tên + chữ ký hàm + chuỗi lỗi.
5. Prompt và schema **tự viết**. Không chép `skills/**/*.md`, `schemas/**/*.json`.
6. Không chép bảng trọng số y hệt (30/20/15/15/10/5/5). Bảng của Sublix đã khác ở §3.4.
7. Ghi nguồn ý tưởng trong mỗi file: *"Ý tưởng: OpenMontage (AGPLv3), không chép mã"*.
8. Nếu buộc phải dùng một đoạn cụ thể ⇒ **dừng, hỏi PO + xem pháp lý**, đừng tự quyết.

### 6.3 Dấu hiệu đã chép (tự kiểm trước khi commit)

| Dấu hiệu | Đánh giá |
|---|---|
| Tên hàm/struct giống hệt, cùng thứ tự tham số | Đỏ |
| Comment/dòng lỗi giống hệt | Đỏ |
| File schema JSON gần như trùng | Đỏ |
| Chuỗi prompt/tiêu đề mục giống | Đỏ |
| Bảng trọng số, ngưỡng giống hệt | Vàng — đổi có lý do |
| Cùng kiến trúc nhưng tên khác, tự viết, có test riêng | Xanh |

### 6.4 Ghi chú

Đây **không phải tư vấn pháp lý**. Nếu PO muốn phát hành đóng gói thương mại, giữ nguyên "bức tường" ở §6.2 là cách rẻ nhất; hỏi luật sư chỉ khi định dùng lại mã.

---

## 7. Lộ trình chia việc

Nguyên tắc: **thuần trước, I/O sau**; mỗi file < 300 dòng; test đi kèm; không hai thợ cùng chạm một file. Không đụng `downloader/*`, `CapturePanel.tsx`, `DownloaderView.*` (theo ràng buộc chung).

| ID | Việc | Phụ thuộc | Cỡ | File chạm |
|---|---|---|---|---|
| **L-A1** | Tài liệu này (đặc tả + lộ trình) | — | S | `docs/plans/LAB_PLAN_A_OPENMONTAGE.md` |
| **L-A2** | `pipeline.rs`: `PipelineDef`/`StageDef`, nạp JSON `include_str!`, kiểm thứ tự + gate | L-A1 | M | `lab/pipeline.rs`, `lab/pipelines/recap_game.json`, `lab/pipeline_tests.rs` |
| **L-A3** | `project.rs`: `project_id`, thư mục, `project.json`, ghi nguyên tử, `history/` (giới hạn 20), `StaleSource` | L-A1 | M | `lab/project.rs`, `lab/project_tests.rs` |
| **L-A4** | `checkpoint.rs`: ghi/đọc/validate, 10 luật từ chối (8 của họ + 2 riêng), `next_stage`, resume | L-A2, L-A3 | L | `lab/checkpoint.rs`, `lab/checkpoint_tests.rs` |
| **L-A5** | `decision_log.rs` + `cost.rs`: append-only theo `(category,subject)`, estimate/reserve/reconcile, 3 chế độ | L-A3 | M | `lab/decision_log.rs`, `lab/cost.rs`, test |
| **L-A6** | Nối lệnh Tauri: `lab_project_open`, `lab_checkpoint_get`, `lab_checkpoint_approve`, event `lab:checkpoint` | L-A4 | M | `lab/checkpoint_commands.rs`, `lib.rs` (1 dòng đăng ký) |
| **L-A7** | UI: dải giai đoạn, banner "Tiếp tục từ bước X", modal cổng chặn thật, panel nhật ký quyết định | L-A6 | L | `src/views/lab/wizard/*`, `src/views/lab/labApi.ts` |
| **L-A8** | `recap_risk.rs` 5 chiều + gắn vào `draft_plan` (trước render) và sau render | L-A2 | M | `lab/recap_risk.rs`, `lab/draft_plan.rs`, test |
| **L-A9** | `final_review.rs`: ffprobe + 4 khung + loudness + phụ đề + `render_report` | L-A4 | L | `lab/final_review.rs`, `lab/draft_render.rs`, test |
| **L-A10** | `promise.rs`: `source_led`/`recap_hybrid`, chặn hạ cấp im lặng (VLM → không VLM) | L-A5 | S | `lab/promise.rs`, `lab/analyze.rs` (1 chỗ gọi) |
| **L-A11** | Tách `lab_build_draft` → `lab_build_plan` (TTS+allocate, ghi checkpoint `draft`) và `lab_render_draft` | L-A4, L-A7 | M | `lab/draft_build.rs`, `lab/draft_commands.rs` |
| **L-A12** | Kiểm thật: 1 game ~1–2 giờ, đo thời gian/chi phí, so trước–sau khi có cổng | L-A8..L-A11 | L | không sửa code; báo cáo `docs/plans/` |

**Thứ tự thi công đề xuất:** L-A2 → L-A3 → L-A4 → (L-A5 song song L-A6) → L-A7 → L-A11 → L-A8 → L-A9 → L-A10 → L-A12.

**Đường găng:** L-A4 (checkpoint) là trung tâm; mọi thứ khác chờ nó. Nếu chỉ làm được 1 việc: làm **L-A3 + L-A4** — riêng resume đã cứu được rất nhiều thời gian người dùng.

**Không làm ở đợt này:** pipeline thứ hai, mẫu thử 15 giây, replay, series, VLM/Gemini (đang là R3-6/R3-7 trong `docs/RECAP_WORKFLOW.md`).

---

## 8. Điểm cần PO chốt

| # | Câu hỏi | Đề xuất của tôi |
|---|---|---|
| 1 | Ngân sách mặc định mỗi dự án? | 50.000 đ; hỏi khi một lần > 20.000 đ |
| 2 | Giữ checkpoint bao lâu? | 20 bản/stage; xoá project là xoá hết |
| 3 | 4 cổng (`analyze`, `story`, `narration`, `draft`) có đúng? | Đúng; `source`/`render`/`studio` không cổng |
| 4 | Có cho "Duyệt tất cả" không? | Có, nhưng ghi decision `approval_policy` |
| 5 | Tab Xưởng AI vẫn là "Thử nghiệm"? | Giữ nhãn thử nghiệm tới khi L-A12 xong |

---

## 9. Nguồn đã đọc

| File trong `H:/research/OpenMontage` | Dùng cho |
|---|---|
| `AGENT_GUIDE.md` | vòng chạy, luật cổng, luật đổi quyết định, preflight |
| `pipeline_defs/animated-explainer.yaml`, `documentary-montage.yaml` | cấu trúc manifest, ví dụ stage/cổng |
| `schemas/pipelines/pipeline_manifest.schema.json` | trường bắt buộc của manifest |
| `lib/pipeline_loader.py` | nạp + validate + các hàm tra stage |
| `lib/checkpoint.py`, `schemas/checkpoints/checkpoint.schema.json` | định dạng checkpoint, luật từ chối, history, resume |
| `skills/meta/checkpoint-protocol.md` | trình tự duyệt, `in_progress`, resume, cổng `assets` |
| `skills/meta/reviewer.md` | 4 mức finding, tối đa 2 vòng, CHAI (accurate/complete/constructive) |
| `lib/scoring.py` | 7 chiều + 8 chiều, `explain()`, điểm phạt |
| `schemas/artifacts/decision_log.schema.json` | cấu trúc + 17 category |
| `tools/cost_tracker.py` | estimate/reserve/reconcile, 3 chế độ, snapshot |
| `lib/delivery_promise.py` | 8 kiểu lời hứa + luật tỉ lệ chuyển động |
| `lib/slideshow_risk.py` | 6 chiều + ngưỡng |
| `schemas/artifacts/final_review.schema.json`, `skills/pipelines/explainer/compose-director.md` | 5 khối kiểm sau dựng, validator trước render |
| `lib/events.py`, `backlot/README.md` | nhật ký hoạt động, board đọc từ đĩa |
| `LICENSE`, `README.md` | xác nhận AGPLv3 |
| Nội bộ Sublix: `docs/RECAP_WORKFLOW.md`, `docs/XUONG_AI_PLAN.md`, `src-tauri/src/lab/{mod,draft,cache,commands}.rs`, `src/views/lab/**` | đối chiếu hiện trạng |

## 10. Chưa kiểm chứng

- **Chưa chạy** OpenMontage lần nào; mọi mô tả hành vi là đọc mã/tài liệu, không phải quan sát runtime.
- Chưa đo chi phí/thời gian thật của `recap_risk` hay `final_review` trên video 10 giờ — các con số ngưỡng là **[ước tính]**, phải chỉnh sau L-A12.
- Kích thước artifact phân tích 10 giờ (để quyết định "nhúng hay tham chiếu") chưa đo; 64 KB là ngưỡng tạm.
- Cách hiểu AGPLv3 ở §6 là theo văn bản giấy phép, **không phải tư vấn pháp lý**.
- Chưa xem nhánh `wip/lab-c5`; nếu C5 đã có một phần checkpoint thì L-A3/L-A4 cần rà lại để không làm trùng.
