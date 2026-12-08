//! TSK-SHORTS-01 — khung xương engine video ngắn (Shorts/Reels 1080×1920).
//!
//! Phạm vi việc này **chỉ là smoke**: một video dọc thật có phụ đề burn và
//! audio. Chưa có chọn cảnh, hook, thanh tiến trình, crop/split, Tauri command.
//!
//! | File | Vai trò |
//! |---|---|
//! | [`spec`] | Kích thước, vùng an toàn, kiểu phụ đề mặc định |
//! | [`canvas`] | Dựng filter canvas dọc chế độ nền mờ (blur) |
//! | [`caption`] | Sinh ASS nhảy chữ + filter `ass=` |
//! | [`render`] | Kế hoạch ffmpeg + chạy render, huỷ được |
//!
//! Luồng: `probe nguồn → build_render_plan → write_ass → run_render → ffprobe`.
//! Render dùng `libx264` CPU; không thêm dependency, không cần GPU NVIDIA.

pub mod batch;
pub mod canvas;
pub mod caption;
pub mod caption_layout;
pub mod commands;
pub mod dub_bridge;
pub mod highlight;
pub mod layout;
pub mod overlay;
pub mod plan;
pub mod qa;
pub mod recap_short;
pub mod render;
pub mod select;
pub mod spec;
