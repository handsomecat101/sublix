# Đánh giá repo `howznguyen/shorts-kit` (2026-11-10)

> Người đánh giá: leader (Claude). Bản lưu tạm: `H:/research/shorts-kit` (clone nông, ngoài repo Sublix).
> Đã đọc: README, cây thư mục, `SOUL.md` (grep), `docs/soul/05-captions.md`, `06-audio.md` (phần số liệu). **Chưa đọc kỹ code `src/shared/` và `scripts/`, chưa chạy thử.** Số liệu "kết quả kênh" trong README là lời tác giả, chưa kiểm.

## Là gì
- Bộ công cụ MIT (v2.0.0, 09/11/2026, 1 tác giả người Việt) để làm video dọc có lời đọc (TikTok/Shorts/Reels) và video quảng cáo sản phẩm, **do một coding agent điều khiển** (Claude Code, Codex, OpenCode) trên nền **Remotion + Bun + ffmpeg**.
- Gồm: 10 skill của agent (pipeline từng bước), `SOUL.md` (luật kênh: giọng, câu, vùng an toàn, âm lượng, ảnh bìa, bàn giao), 20 "flow" kể chuyện, sổ sự thật có linter, thư viện Remotion (phụ đề theo từng từ, chữ chuyển động, bản đồ/địa cầu, đồ hoạ), 160+ công thức chuyển động, TTS (edge, **VieNeu cho tiếng Việt**, ElevenLabs), nhập giọng/video tự quay qua whisper.cpp để cắt từ thừa/im lặng, chuẩn hoá âm lượng và encode, bảng điều khiển xem trước. Không tự đăng bài.

## Hợp với Sublix đến đâu
| Khía cạnh | Shorts-kit | Sublix | Kết luận |
|---|---|---|---|
| Hình thức | Công cụ cho lập trình viên, cần Bun + Node + agent | Ứng dụng desktop Tauri cho người dùng cuối | **Không nhúng được nguyên bộ** |
| Dựng hình | Remotion (React render qua Chrome headless) | ffmpeg + ASS trong Rust | Khác nền; chuyển sang sẽ nặng và đổi kiến trúc |
| Giấy phép | MIT | — | **Mượn ý tưởng/số liệu an toàn**; chép code phải giữ ghi công. Riêng Remotion có điều khoản thương mại riêng `[cần kiểm]` |
| Tiếng Việt | Có VieNeu, bản đồ VN | Có Kokoro/VieNeu | Cùng hướng, ít khác biệt |

## Nên học (ưu tiên)
1. **Vùng an toàn do tác giả đo trên UI thật** (`docs/soul/05-captions.md` §7a). Số của họ trên khung 1080×1920: mép trên **212**, cột nút phải bắt đầu **x 927 từ y 803**, đáy khối phụ đề cao hơn mép dưới khoảng **24 % (≈ 460 px)**. Kế hoạch D của ta đang dùng số thận trọng hơn: trên 288, phải x > 888 từ y > 1200, phụ đề `MarginV` 672 (35 %). Việc: đối chiếu và chốt lại trong `shorts/spec.rs` (đang `[cần kiểm]`), nên đo thêm bằng ảnh chụp thật.
2. **Âm lượng và encode**: chuẩn hoá về **−13 LUFS**, trần −1 dBTP, nhận xét render thô hay nằm ~−20 LUFS; encode yuv420p, BT.709, 48 kHz, faststart. Ta đang đặt −14 LUFS và `qa.rs` đã đo `ebur128`; thêm bước chuẩn hoá nếu chưa có.
3. **Kiểu phụ đề**: CHỮ HOA rất đậm ~64 px, viền dày; từ nhấn theo từng từ. So với preset "vàng nảy" của `caption.rs`.
4. **Luật kể chuyện cho recap ngắn**: 20 flow (mỗi flow có beat, khi nào dùng, bẫy) và sổ sự thật + linter chặn câu chưa có nguồn. Dùng làm khuôn cho `lab/prompts/short_recap.md` và một bước kiểm lời bình trước khi đọc.
5. **Cổng duyệt storyboard** trước khi dựng và `thresholds.json` (kiểm độ dài/nhịp kịch bản bằng máy): khớp với cổng duyệt đã chốt cho Shorts.
6. **Cắt từ thừa/im lặng từ giọng tự quay** (`ingest`/`cut`): ta đã có Whisper; có thể thành tính năng của "Clip factory".

## Không nên
- Dùng Remotion/Three.js/Blender/bản đồ vệ tinh làm engine (nặng, khác kiến trúc, khó chạy trên máy AMD không GPU).
- Phụ thuộc "coding agent làm bộ điều phối": người dùng cuối của Sublix không có.

## Rủi ro
- Repo rất mới, 1 tác giả; chất lượng code và độ ổn định chưa kiểm. Chưa rõ test.
- Số "122K view" là kết quả riêng của kênh tác giả; không suy ra rằng luật nào cũng hiệu quả cho người dùng Sublix.

## Việc đề xuất (chưa giao)
- `SHORTS-13`: đối chiếu vùng an toàn và kiểu phụ đề với shorts-kit §7a, cập nhật `spec.rs` + test, ghi nguồn.
- `SHORTS-14`: chuẩn hoá âm lượng (−13/−14 LUFS) và encode chuẩn nền tảng sau render; đưa vào `qa.rs` ngưỡng tương ứng.
- `SHORTS-15`: đưa các flow kể chuyện + luật viết cho giọng đọc vào `short_recap.md`, thêm kiểm "câu chưa có nguồn" ở bước duyệt lời bình.
