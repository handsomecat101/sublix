//! TSK-SHORTS-01 — thông số đầu ra dùng chung cho engine video ngắn.
//!
//! Mọi kích thước trong engine tính theo khung **1080×1920**. Vùng an toàn lấy
//! theo `docs/plans/LAB_PLAN_D_SHORTS.md` §1.2 (biên thận trọng, sẽ chốt lại
//! bằng ảnh chụp app thật ở TSK-SHORTS-12).
//!
//! File này **thuần**: không gọi ffmpeg, không đọc file.

use crate::subtitles::AssStyle;

/// Chiều rộng đầu ra (px).
pub const OUT_W: u32 = 1080;
/// Chiều cao đầu ra (px).
pub const OUT_H: u32 = 1920;
/// Khung hình mặc định.
pub const OUT_FPS: u32 = 30;

/// Chừa mép trên (px) — vùng UI/tiêu đề của nền tảng.
pub const SAFE_TOP: u32 = 288;
/// Chừa mép dưới (px) — vùng tiêu đề/kênh/thanh tiến trình của nền tảng.
pub const SAFE_BOTTOM: u32 = 672;
/// Chừa mép trái (px).
pub const SAFE_LEFT: u32 = 65;
/// Chừa mép phải (px) — vùng nút tương tác.
pub const SAFE_RIGHT: u32 = 192;

/// `MarginV` của ASS: đáy khối chữ cách đáy khung 672 px.
pub const CAPTION_MARGIN_V: u32 = SAFE_BOTTOM;
/// Lề trái của phụ đề (px).
pub const CAPTION_MARGIN_L: u32 = 72;
/// Lề phải của phụ đề (px).
pub const CAPTION_MARGIN_R: u32 = SAFE_RIGHT;
/// Cỡ chữ phụ đề mặc định (px trong hệ PlayRes 1080×1920).
pub const CAPTION_FONT_SIZE: u32 = 82;
/// Độ dày viền phụ đề (px).
pub const CAPTION_OUTLINE: f32 = 7.0;

/// Thời lượng tối thiểu của một clip smoke (giây).
pub const MIN_CLIP_SEC: f64 = 15.0;
/// Thời lượng tối đa của một clip smoke (giây).
pub const MAX_CLIP_SEC: f64 = 20.0;

/// Hộp an toàn cho chữ/phụ đề, tính bằng pixel trong khung 1080×1920.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SafeBox {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// Hộp an toàn giao giữa Shorts và Reels (xem kế hoạch §1.2).
pub fn safe_box() -> SafeBox {
    SafeBox {
        x: SAFE_LEFT,
        y: SAFE_TOP,
        w: OUT_W - SAFE_LEFT - SAFE_RIGHT,
        h: OUT_H - SAFE_TOP - SAFE_BOTTOM,
    }
}

/// Profile đầu ra tối thiểu của engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputProfile {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

impl OutputProfile {
    /// Profile Shorts/Reels mặc định.
    pub fn shorts() -> Self {
        Self {
            width: OUT_W,
            height: OUT_H,
            fps: OUT_FPS,
        }
    }
}

/// Kiểu phụ đề mặc định: vàng nảy, 2 dòng, nằm trong vùng an toàn.
pub fn caption_style() -> AssStyle {
    let mut style = AssStyle::pop_amber();
    style.size = CAPTION_FONT_SIZE;
    style.outline_w = CAPTION_OUTLINE;
    style.margin_v = CAPTION_MARGIN_V;
    style.margin_l = CAPTION_MARGIN_L;
    style.margin_r = CAPTION_MARGIN_R;
    style
}

#[cfg(test)]
#[path = "spec_tests.rs"]
mod spec_tests;
