//! TSK-SHORTS-04 — canvas dọc 1080×1920 với 3 chế độ **blur / crop / split**.
//!
//! - `blur`: nhân bản video, phóng to phủ kín khung rồi làm mờ làm nền; video
//!   gốc thu vừa khung, đặt giữa.
//! - `crop`: phóng to phủ kín 1080×1920 rồi cắt theo tâm `Focus` (0..1).
//! - `split`: nửa trên cận cảnh quanh `Focus`, nửa dưới toàn khung.
//!
//! File này **thuần**: chỉ sinh chuỗi filter, không gọi ffmpeg. Kích thước lấy
//! từ [`super::layout`] nên luôn chẵn; crop/split dùng offset chẵn.

use super::layout;
use super::spec::{OUT_H, OUT_W};

pub use super::layout::{CanvasMode, Focus};

/// Nhãn đầu ra của canvas (dùng tiếp cho lớp phụ đề).
pub const CANVAS_LABEL: &str = "vcanvas";

/// Kích thước nền mờ trung gian (nửa khung).
const BG_W: u32 = OUT_W / 2;
/// Chiều cao nền mờ trung gian.
const BG_H: u32 = OUT_H / 2;

/// Kích thước ảnh foreground sau khi thu vừa khung.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForegroundSize {
    pub width: u32,
    pub height: u32,
}

/// Chiều cao foreground khi giữ tỉ lệ và thu vừa khung 1080×1920.
///
/// Nguồn quá cao (ví dụ 1080×2400) thu cả hai chiều để **không bị méo**.
pub fn foreground_size(src_w: u32, src_h: u32) -> ForegroundSize {
    let (width, height) = layout::contain_size(src_w, src_h, OUT_W, OUT_H);
    ForegroundSize { width, height }
}

/// Dựng chuỗi filter từ `[0:v]` → `[vcanvas]` cho chế độ blur.
///
/// Thứ tự: split → nền mờ → foreground → overlay → chuẩn hoá `yuv420p`.
pub fn build_blur_filter(src_w: u32, src_h: u32) -> String {
    let fg = foreground_size(src_w, src_h);
    format!(
        "[0:v]split=2[bg][fg];\
         [bg]scale={BG_W}:{BG_H}:force_original_aspect_ratio=increase,\
         crop={BG_W}:{BG_H},\
         boxblur=luma_radius=10:luma_power=2:chroma_radius=5:chroma_power=1,\
         scale={OUT_W}:{OUT_H},setsar=1[bgblur];\
         [fg]scale={}:{}:flags=lanczos,setsar=1[fgscaled];\
         [bgblur][fgscaled]overlay=(W-w)/2:(H-h)/2:format=auto,\
         format=yuv420p,setsar=1[{CANVAS_LABEL}]",
        fg.width, fg.height
    )
}

/// Dựng filter crop đầy khung theo tâm.
pub fn build_crop_filter(src_w: u32, src_h: u32, focus: Focus) -> String {
    let g = layout::cover_crop(src_w, src_h, OUT_W, OUT_H, focus);
    format!(
        "[0:v]setsar=1,scale={}:{}:flags=lanczos,\
         crop={}:{}:{}:{},setsar=1,format=yuv420p[{CANVAS_LABEL}]",
        g.scaled_w, g.scaled_h, g.w, g.h, g.x, g.y
    )
}

/// Dựng filter split: nửa trên cận cảnh, nửa dưới toàn khung.
pub fn build_split_filter(src_w: u32, src_h: u32, focus: Focus) -> String {
    let top = layout::split_top_region(src_w, src_h, focus);
    let bottom = layout::split_bottom_crop(src_w, src_h);
    let half_h = OUT_H / 2;
    format!(
        "[0:v]setsar=1,split=2[topin][botin];\
         [topin]crop={}:{}:{}:{},scale={OUT_W}:{half_h}:flags=lanczos,setsar=1[top];\
         [botin]scale={}:{}:flags=lanczos,\
         crop={}:{}:{}:{},setsar=1[bot];\
         [top][bot]vstack=inputs=2,format=yuv420p,setsar=1[{CANVAS_LABEL}]",
        top.w,
        top.h,
        top.x,
        top.y,
        bottom.scaled_w,
        bottom.scaled_h,
        bottom.w,
        bottom.h,
        bottom.x,
        bottom.y
    )
}

/// Dựng filter canvas theo chế độ.
pub fn build_canvas_filter(src_w: u32, src_h: u32, mode: CanvasMode) -> String {
    match mode {
        CanvasMode::Blur => build_blur_filter(src_w, src_h),
        CanvasMode::Crop(focus) => build_crop_filter(src_w, src_h, focus),
        CanvasMode::Split(focus) => build_split_filter(src_w, src_h, focus),
    }
}

#[cfg(test)]
#[path = "canvas_tests.rs"]
mod canvas_tests;

#[cfg(test)]
#[path = "shorts_canvas_tests.rs"]
mod shorts_canvas_tests;
