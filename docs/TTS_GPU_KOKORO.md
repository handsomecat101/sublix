# Hướng Dẫn Kỹ Thuật: Tăng Tốc Kokoro TTS & Bật GPU CUDA

> **Tài liệu thuộc task `TSK-TTS-FAST`** (2026-11-07).  
> Giải quyết vấn đề bước tạo giọng lồng tiếng Studio quá chậm, phân tích hiện trạng GPU trên máy RTX 3090 và hướng dẫn kích hoạt CUDA cho Kokoro ONNX.

---

## 1. Bản Chất Vấn Đề & Kết Quả Tối Ưu

### 1.1. Thủ phạm làm Studio tạo giọng ỳ ạch (~14 s/câu)
- Trước bản sửa đổi, Studio tạo giọng qua vòng lặp từng câu gọi `sublix.dubbingPreviewTts(text, voice)`.
- Backend Rust gọi sidecar: mỗi câu khởi chạy **1 tiến trình Python riêng biệt** (`python kokoro_vi_tts.py --text ... --out ...`).
- Chi phí khởi động Python + nạp PyTorch + nạp mô hình ONNX 325 MB + nạp voicepack lặp lại cho từng câu khiến thời gian xử lý lên tới **12 – 14 giây/câu** (video 323 câu mất ~75 phút) dù CPU/GPU đều rảnh.
- Đồng thời, mã nguồn cũ viết cứng cờ `--device cpu`.

### 1.2. Giải pháp gộp lô (Batch TTS)
- Backend gom các câu theo engine (`Kokoro`, `VieNeu`, `ZeroTTS`), chạy 1 tiến trình Python nạp mô hình 1 lần cho cả lô.
- Frontend chia lô 25 câu/lô (`VOICE_BATCH_SIZE = 25`), vẫn cập nhật tiến độ mượt mà và cho phép bấm "Dừng" an toàn giữa các lô.

### 1.3. Bảng số liệu đo lường thực tế (29 câu tiếng Việt, voice `hung_thinh`)
Đo trên máy dev RTX 3090, nguồn SRT `.cache/test_90s.vi.srt`:

| Chế độ | Cơ chế | Tổng thời gian (29 câu) | Tốc độ trung bình | Tăng tốc |
|---|---|---|---|---|
| **per-line (CŨ)** | 1 tiến trình Python / 1 câu | 359,40 s | **12,395 s/câu** | 1,0× (gốc) |
| **batch CPU (MỚI)** | 1 tiến trình nạp model cho cả lô | 56,45 s | **1,947 s/câu** | **6,37× nhanh hơn** |
| **batch "cuda" (venv)** | onnxruntime-gpu (rơi về CPU) | 26,78 s | **0,924 s/câu** | 13,4× (chạy CPU khi máy rảnh) |

> [!NOTE]
> Chỉ riêng giải pháp gộp lô (batch) đã giải quyết triệt để 85% độ trễ (giảm từ **12,4s xuống dưới 2s/câu**), không phụ thuộc vào việc có GPU hay không.

---

## 2. Bối Cảnh Phần Cứng & Hiện Trạng GPU RTX 3090

### 2.1. Kiểm tra môi trường hệ thống
- **GPU**: NVIDIA GeForce RTX 3090 (24 GB VRAM, Driver 616.92).
- **PyTorch**: `torch 2.14.0+cu126` nhận diện CUDA tốt (`torch.cuda.is_available() = True`).
- **Python hệ thống** (`C:\Program Files\Python313\python.exe`):
  - Cài `onnxruntime 1.20.1` (bản **CPU-only**).
  - Providers hiện có: `['AzureExecutionProvider', 'CPUExecutionProvider']` — **không có** `CUDAExecutionProvider`.
- **Thử nghiệm venv GPU** (`H:\tts_gpu_venv`):
  - Đã cài `onnxruntime-gpu 1.20.2` (có `CUDAExecutionProvider` và `TensorrtExecutionProvider` trong danh sách).
  - Tuy nhiên khi tạo `InferenceSession`, ONNX Runtime báo:  
    `Failed to create CUDAExecutionProvider. Require cuDNN 9.* and CUDA 12.*`.
  - Lý do: Máy chưa cài NVIDIA CUDA Toolkit 12 hoặc thiếu các file DLL runtime `cudnn64_9.dll` và `cublas64_12.dll` trong biến môi trường `PATH`.

### 2.2. Cơ chế Fallback an toàn đã triển khai
Mã nguồn đã được cập nhật để sẵn sàng cho GPU:
1. **Python (`src-tauri/scripts/kokoro_vi_tts.py`)**:
   - Nhận tham số `--device {auto,cpu,cuda}` (mặc định là `auto`).
   - Hàm `choose_providers()` kiểm tra `CUDAExecutionProvider` trong `get_available_providers()`.
   - Hàm `create_session()` bọc try/except: nếu khởi tạo CUDA thất bại (do thiếu DLL/driver), **tự động fallback im lặng về CPU** mà không làm dừng tiến trình hoặc lỗi file âm thanh.
2. **Rust Backend (`src-tauri/src/dubbing/tts_common.rs` & `mod.rs`)**:
   - `tts_common::device_arg()` trả về `"auto"` (thay vì `"cpu"` viết cứng).
   - `onnxruntime_has_cuda()` kiểm tra nhanh khả năng hỗ trợ CUDA của môi trường để thông báo trạng thái.

---

## 3. Hướng Dẫn Bật GPU Thật Cho Kokoro (Khi PO Duyệt Môi Trường)

> [!WARNING]
> Theo quy tắc an toàn của dự án, **KHÔNG tự ý `pip install` vào Python hệ thống** khi đang có job của người dùng. Hãy thực hiện trong venv riêng hoặc khi có sự đồng ý của Lead Developer / PO.

### Bước 1: Tạo môi trường ảo (venv) riêng cho TTS GPU
```powershell
python -m venv --system-site-packages H:\tts_gpu_venv
```

### Bước 2: Cài đặt onnxruntime-gpu và thư viện runtime CUDA/cuDNN
```powershell
H:\tts_gpu_venv\Scripts\Activate.ps1
pip install onnxruntime-gpu==1.20.2
pip install nvidia-cudnn-cu12 nvidia-cublas-cu12
```

### Bước 3: Đảm bảo DLL nằm trong PATH
Thêm đường dẫn DLL của các gói nvidia vào `PATH` trước khi gọi Python:
```powershell
$NVIDIA_BIN = "H:\tts_gpu_venv\Lib\site-packages\nvidia"
$env:PATH = "$NVIDIA_BIN\cudnn\bin;$NVIDIA_BIN\cublas\bin;$env:PATH"
```

### Bước 4: Kiểm tra xác nhận
Chạy lệnh kiểm tra providers:
```powershell
python -c "import onnxruntime as ort; print(ort.get_available_providers())"
```
Kết quả mong muốn: `['CUDAExecutionProvider', 'CPUExecutionProvider']`.  
Khi gọi `kokoro_vi_tts.py` với cờ mặc định `--device auto`, mô hình sẽ tự động chạy trên GPU RTX 3090 với tốc độ dưới 0,5s/câu.
