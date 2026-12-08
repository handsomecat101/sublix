# Kế hoạch bộ cài đặt Sublix cho nhiều máy / nhiều người dùng

> Trạng thái: **tài liệu định hướng — chưa triển khai** (PO hỏi 2026-10-30, chưa giao làm).
> Mục tiêu: người dùng tải 1 file `Sublix-Setup.exe`, bấm Next, mở app là chạy — không cần Node, Rust, Python hay mã nguồn, không cấu hình tay.

---

## 1. Hiện trạng (khảo sát code 2026-10-30)

Cách chạy hiện tại (`Chay-Sublix.bat` → `npm run tauri dev`) là **chế độ lập trình viên**. Những điểm sẽ hỏng khi cài sang máy người dùng:

| # | Vấn đề | Chỗ trong code | Hậu quả trên máy khác |
|---|---|---|---|
| 1 | Bộ cài chỉ đóng gói font | `src-tauri/tauri.conf.json` → `bundle.resources: ["resources/fonts/*"]` | Thiếu whisper (CPU/CUDA), sherpa, llama… → không nhận dạng được giọng |
| 2 | Tìm thư mục gốc dựa vào `binaries/` hoặc `models/` nằm cạnh exe, nếu không thấy thì rơi về **đường dẫn mã nguồn lúc biên dịch** | `src-tauri/src/config.rs` → `app_base_dir()` (`CARGO_MANIFEST_DIR`) | Máy người dùng không có thư mục đó → mọi đường dẫn model/binary sai |
| 3 | Model tải về ghi vào thư mục cạnh exe | `app_base_dir()` + trung tâm tải model | Cài vào `C:\Program Files` thì **không có quyền ghi** → tải model lỗi |
| 4 | ffmpeg: đường dẫn cứng `C:\Program Files\AI Automation\bin\ffmpeg.exe`, không có thì gọi `ffmpeg` trong PATH | `src-tauri/src/dubbing/mod.rs` → `find_ffmpeg()` | Máy chưa cài ffmpeg → không xuất được video |
| 5 | Python / edge-tts: dò cứng `Python311–313` ở vài thư mục | `dubbing/mod.rs` → `find_python()`, `find_edge_tts()` | Máy không có Python 3.11–3.13 → Kokoro / Edge / VieNeu không chạy |
| 6 | yt-dlp lấy từ PATH (cài qua WinGet trên máy dev) | `src-tauri/src/downloader/` | Tải video lỗi |
| 7 | Chưa có tự cập nhật | `Cargo.toml` chỉ có `tauri-plugin-opener` | Phát hành bản mới phải chép tay từng máy |
| 8 | Dung lượng: `src-tauri/binaries` ≈ 5,2 GB, `src-tauri/models` ≈ 6,8 GB | — | Không thể nhét hết vào bộ cài |

## 2. Kiến trúc đề xuất

**Bộ cài gọn (~200–400 MB) + Thiết lập lần đầu tải phần nặng theo cấu hình máy.**

### 2.1 Bộ cài (Tauri NSIS, `bundle.targets: ["nsis"]`)
- Cài **theo người dùng** (`installMode: currentUser`, vào `%LOCALAPPDATA%\Programs\Sublix`) → không cần quyền admin, ghi được.
- Đóng gói sẵn (dạng `externalBin` / `resources`): `ffmpeg.exe`, `yt-dlp.exe`, whisper **CPU**, sherpa-onnx, font.
- WebView2: `webviewInstallMode: downloadBootstrapper` (Win10 cũ chưa có WebView2).
- Ký số exe (code signing) — tránh SmartScreen / Smart App Control chặn (xem `BUG-H09`).

### 2.2 Tách thư mục chương trình và dữ liệu
| Loại | Vị trí |
|---|---|
| Chương trình (chỉ đọc, thay khi cập nhật) | thư mục cài đặt |
| Model, giọng, engine tải thêm, môi trường Python | `%LOCALAPPDATA%\Sublix\` |
| Cấu hình người dùng (khóa API, giọng ưa thích) | `app_config_dir()` (đã dùng sẵn trong `config.rs`) |

→ Sửa `app_base_dir()` tách đôi: `program_dir()` (resource Tauri) và `data_dir()` (ghi được). Bỏ fallback `CARGO_MANIFEST_DIR` ở bản release.

### 2.3 Thiết lập lần đầu (màn hình mới)
1. **Dò phần cứng:** GPU NVIDIA + driver (`nvidia-smi`), VRAM, RAM, CPU, dung lượng ổ trống.
2. **Gợi ý gói** — người dùng chỉ cần bấm "Cài gói đề xuất":
   | Máy | Gói |
   |---|---|
   | NVIDIA ≥ 8 GB VRAM | whisper CUDA + large-v3-turbo + Kokoro + VieNeu |
   | NVIDIA < 8 GB | whisper CUDA + model nhỏ hơn + Kokoro |
   | Không NVIDIA | whisper CPU + model nhỏ + Kokoro (cảnh báo chậm với video dài) |
3. **Tải qua trung tâm tải model sẵn có**, verify SHA-256 (bài học `BUG-H14`), tải tiếp được khi rớt mạng.
4. **Python nhúng:** tải Python embeddable / `uv` vào `data_dir()\python`, cài `onnxruntime`, `edge-tts`… vào venv riêng → thay toàn bộ dò cứng `Python311–313`.
5. Nhập khóa API (xem mục 3).

### 2.4 Tự chọn thiết bị lúc chạy (không cấu hình tay)
- Có sẵn: chọn CUDA/CPU theo `stt_engine_preference` (`BUG-H11`), ước tính theo thiết bị thật (`BUG-H27`).
- Bổ sung: CUDA chạy lỗi (driver cũ, thiếu DLL — `BUG-H05`) → **tự lùi về CPU** và báo nhẹ, không chặn công việc.

### 2.5 Tự cập nhật
- `tauri-plugin-updater` + file `latest.json` trên GitHub Releases, ký bằng khóa updater.
- Cập nhật chỉ thay chương trình; `data_dir()` giữ nguyên → không mất model/cấu hình.
- Phiên bản model đi kèm manifest riêng → cập nhật model độc lập với app.

### 2.6 "Kiểm tra hệ thống"
Nút trong Cài đặt: liệt kê GPU/driver, ffmpeg, yt-dlp, Python env, từng model (có/thiếu/hỏng hash), kết nối MiniMax. Có nút **"Sao chép báo cáo"** để người dùng gửi khi báo lỗi.

## 3. Việc PO cần quyết trước khi làm

1. **Khóa API MiniMax:** mỗi người tự nhập khóa riêng *(đơn giản, khuyến nghị cho giai đoạn đầu)* hay dùng chung khóa của PO *(cần máy chủ trung gian để không lộ khóa trong app, có tính phí/giới hạn theo người)*.
2. **Hỗ trợ máy không có NVIDIA?** Nếu có: chấp nhận chậm, hoặc gợi ý dịch/nhận dạng qua dịch vụ đám mây.
3. **Kênh phát hành:** GitHub Releases (repo private cần token) hay máy chủ riêng.
4. **Ký số:** mua chứng chỉ code signing (~vài trăm USD/năm) hay chấp nhận cảnh báo SmartScreen.

## 4. Lộ trình gợi ý (khi được giao)

| Bước | Việc | Kiểm chứng |
|---|---|---|
| B1 | Tách `program_dir` / `data_dir`; ffmpeg, yt-dlp, whisper CPU đóng gói kèm | Cài vào thư mục sạch, máy chưa có ffmpeg/Python → STT + xuất video chạy |
| B2 | Python nhúng + venv cho Kokoro/Edge/VieNeu | Máy chưa cài Python → lồng tiếng được |
| B3 | Màn hình Thiết lập lần đầu + gói theo phần cứng | Test trên PC 3090 và laptop AMD |
| B4 | CUDA lỗi → tự lùi CPU | Giả lập thiếu DLL CUDA |
| B5 | Tự cập nhật + Kiểm tra hệ thống | Phát hành 2 bản liên tiếp, máy cũ tự lên |
| B6 | Ký số + bộ cài NSIS cuối | Cài trên Windows 10/11 sạch (máy ảo) |
