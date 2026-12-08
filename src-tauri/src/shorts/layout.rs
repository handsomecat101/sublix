//! TSK-SHORTS-04 — hình học canvas dọc cho 3 chế độ `blur` / `crop` / `split`.
//!
//! Mọi hàm **thuần**: không gọi ffmpeg, không đọc file. Kích thước và offset
//! luôn là số chẵn để `yuv420p` không lỗi và không bị lệch màu.
//!
//! - `blur`: video gốc thu vừa khung 1080×1920, nền phóng to làm mờ.
//! - `crop`: phóng to phủ kín 1080×1920 rồi cắt theo tâm `Focus`.
//! - `split`: nửa trên cận cảnh quanh `Focus`, nửa dưới toàn khung.

use super::spec::{OUT_H, OUT_W};

/// Tâm cắt chuẩn hoá 0..1 (0 = trái/trên, 1 = phải/dưới).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Focus {
    pub x: f64,
    pub y: f64,
}

impl Focus {
    /// Tâm giữa khung.
    pub const CENTER: Self = Self { x: 0.5, y: 0.5 };

    /// Tạo tâm mới, tự kẹp về 0..1 và thay NaN bằng 0,5.
    pub fn new(x: f64, y: f64) -> Self {
        Self {
            x: clamp01(x),
            y: clamp01(y),
        }
    }

    /// Tâm giữa khung.
    pub fn center() -> Self {
        Self::CENTER
    }
}

impl Default for Focus {
    fn default() -> Self {
        Self::CENTER
    }
}

/// Chế độ dựng canvas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CanvasMode {
    /// Nền mờ + video gốc đặt giữa.
    Blur,
    /// Cắt đầy khung theo tâm.
    Crop(Focus),
    /// Nửa trên cận cảnh, nửa dưới toàn khung.
    Split(Focus),
}

impl CanvasMode {
    /// Crop giữa khung.
    pub fn crop_default() -> Self {
        Self::Crop(Focus::center())
    }

    /// Split với tâm cận cảnh hơi cao (ưu tiên mặt người nói).
    pub fn split_default() -> Self {
        Self::Split(Focus::new(0.5, 0.4))
    }
}

/// Hình chữ nhật pixel, góc trên trái.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// Hình học của một lần scale-cover rồi crop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoverCrop {
    pub scaled_w: u32,
    pub scaled_h: u32,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// Tỉ lệ vùng cận cảnh của `split` so với chiều cao nguồn.
pub const SPLIT_ZOOM: f64 = 0.7;
/// Tâm dọc của nửa dưới khi `split` (0 = trên, 1 = dưới).
pub const SPLIT_BOTTOM_Y: f64 = 0.72;

/// Kẹp về 0..1; NaN/∞ ⇒ 0,5.
fn clamp01(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.5
    }
}

/// Làm tròn **lên** số chẵn, tối thiểu 2.
pub fn even_ceil(value: u32) -> u32 {
    let n = value.max(2);
    if n % 2 == 0 {
        n
    } else {
        n.saturating_add(1)
    }
}

/// Làm tròn **xuống** số chẵn, tối thiểu 2.
pub fn even_floor(value: u32) -> u32 {
    let n = value.max(2);
    if n % 2 == 0 {
        n
    } else {
        n.saturating_sub(1).max(2)
    }
}

/// Offset được phép bằng 0 (khác `even_floor`), luôn chẵn.
pub fn even_offset(value: u32) -> u32 {
    value & !1
}

/// Kích thước `contain`: giữ tỉ lệ, nằm trong `max_w × max_h`, số chẵn.
pub fn contain_size(src_w: u32, src_h: u32, max_w: u32, max_h: u32) -> (u32, u32) {
    let sw = f64::from(src_w.max(2));
    let sh = f64::from(src_h.max(2));
    let max_w = max_w.max(2);
    let max_h = max_h.max(2);
    let factor = (f64::from(max_w) / sw).min(f64::from(max_h) / sh);

    let mut w = even_ceil((sw * factor).round() as u32);
    let mut h = even_ceil((sh * factor).round() as u32);
    if w > max_w {
        w = even_floor(max_w);
    }
    if h > max_h {
        h = even_floor(max_h);
    }
    (w.max(2).min(max_w), h.max(2).min(max_h))
}

/// Kích thước `cover`: giữ tỉ lệ, phủ kín `dst_w × dst_h`, số chẵn.
pub fn cover_size(src_w: u32, src_h: u32, dst_w: u32, dst_h: u32) -> (u32, u32) {
    let sw = f64::from(src_w.max(2));
    let sh = f64::from(src_h.max(2));
    let dst_w = even_ceil(dst_w);
    let dst_h = even_ceil(dst_h);
    let factor = (f64::from(dst_w) / sw).max(f64::from(dst_h) / sh);

    let w = even_ceil((sw * factor).ceil() as u32).max(dst_w);
    let h = even_ceil((sh * factor).ceil() as u32).max(dst_h);
    (w, h)
}

/// Offset trên một trục: `0..=(scaled - dst)` theo tâm `focus`, luôn chẵn.
fn axis_offset(scaled: u32, dst: u32, focus: f64) -> u32 {
    let max = scaled.saturating_sub(dst);
    let raw = (f64::from(max) * clamp01(focus)).round() as u32;
    even_offset(raw.min(max))
}

/// Scale-cover rồi crop đúng `dst_w × dst_h` theo tâm.
pub fn cover_crop(src_w: u32, src_h: u32, dst_w: u32, dst_h: u32, focus: Focus) -> CoverCrop {
    let (scaled_w, scaled_h) = cover_size(src_w, src_h, dst_w, dst_h);
    let w = even_ceil(dst_w);
    let h = even_ceil(dst_h);
    CoverCrop {
        scaled_w,
        scaled_h,
        x: axis_offset(scaled_w, w, focus.x),
        y: axis_offset(scaled_h, h, focus.y),
        w,
        h,
    }
}

/// Hình chữ nhật foreground của chế độ `blur` (đặt giữa khung).
pub fn blur_foreground_rect(src_w: u32, src_h: u32) -> Rect {
    let (w, h) = contain_size(src_w, src_h, OUT_W, OUT_H);
    Rect {
        x: even_offset((OUT_W - w) / 2),
        y: even_offset((OUT_H - h) / 2),
        w,
        h,
    }
}

/// Vùng nguồn cho nửa trên của `split` (cận cảnh quanh `focus`).
///
/// Vùng có tỉ lệ đúng 9:8 để scale lên 1080×960 không bị méo: chọn `k` chẵn,
/// rộng `9k`, cao `8k`.
pub fn split_top_region(src_w: u32, src_h: u32, focus: Focus) -> Rect {
    let sw = src_w.max(2);
    let sh = src_h.max(2);

    let mut k = even_ceil((f64::from(sh) * SPLIT_ZOOM / 8.0).round() as u32);
    if 9 * k > sw {
        k = even_floor(sw / 9);
    }
    let (mut rw, mut rh) = (9 * k, 8 * k);
    if rw > sw || rh > sh {
        rw = even_floor(sw);
        rh = even_floor((f64::from(rw) * 8.0 / 9.0).round() as u32).min(sh);
    }

    Rect {
        x: axis_offset(sw, rw, focus.x),
        y: axis_offset(sh, rh, focus.y),
        w: rw,
        h: rh,
    }
}

/// Hình học nửa dưới của `split`: toàn khung, tâm hơi thấp.
pub fn split_bottom_crop(src_w: u32, src_h: u32) -> CoverCrop {
    cover_crop(
        src_w,
        src_h,
        OUT_W,
        OUT_H / 2,
        Focus::new(0.5, SPLIT_BOTTOM_Y),
    )
}

#[cfg(test)]
#[path = "shorts_layout_tests.rs"]
mod shorts_layout_tests;
