//! TSK-SHORTS-05 — hook 3 giây, thanh tiến trình và logo kênh cho video dọc.
//!
//! Module **thuần**: trả nội dung ASS của hook và chuỗi filter cho thanh tiến
//! trình/logo. Nơi gọi tự ghi file ASS và ghép filter vào `-filter_complex`.
//!
//! - Hook: chữ lớn ở dải trên (`y ≈ 360`), hiện 0–3 giây, không đè phụ đề ở đáy.
//! - Thanh tiến trình: `drawbox` ở `y = 296`, rộng dần theo `t` đến hết clip.
//! - Logo: ảnh PNG tuỳ chọn, góc trên trái, có độ mờ.

use crate::subtitles::ass_writer::escape_ass;
use crate::subtitles::FONT_DISPLAY;

use super::caption_layout::wrap_lines;
use super::spec::{OUT_W, SAFE_LEFT, SAFE_RIGHT, SAFE_TOP};

/// Hook hiện tối đa 3 giây.
pub const HOOK_SECS: f64 = 3.0;
/// Thanh tiến trình nằm ngay dưới mép an toàn trên.
pub const PROGRESS_Y: u32 = SAFE_TOP + 8;
/// Chiều cao thanh tiến trình.
pub const PROGRESS_H: u32 = 8;

/// Tuỳ chọn logo kênh.
#[derive(Debug, Clone, PartialEq)]
pub struct LogoOptions {
    /// Chiều rộng logo (px), luôn làm chẵn.
    pub width: u32,
    /// Toạ độ góc trên trái.
    pub x: u32,
    pub y: u32,
    /// Độ mờ 0–1.
    pub opacity: f32,
}

impl Default for LogoOptions {
    fn default() -> Self {
        Self {
            width: 120,
            x: SAFE_LEFT,
            y: SAFE_TOP + 40,
            opacity: 0.85,
        }
    }
}

/// Tuỳ chọn overlay.
#[derive(Debug, Clone, PartialEq)]
pub struct OverlayOptions {
    /// Tiêu đề/hook hiện 0–3 giây; rỗng = không có hook.
    pub hook_text: String,
    /// Số giây hook hiện.
    pub hook_secs: f64,
    /// Bật thanh tiến trình.
    pub show_progress: bool,
    /// Logo kênh (tuỳ chọn).
    pub logo: Option<LogoOptions>,
}

impl Default for OverlayOptions {
    fn default() -> Self {
        Self {
            hook_text: String::new(),
            hook_secs: HOOK_SECS,
            show_progress: true,
            logo: None,
        }
    }
}

/// Kết quả overlay: ASS hook + chuỗi filter từ nhãn vào đến nhãn ra.
#[derive(Debug, Clone, PartialEq)]
pub struct OverlayPlan {
    pub hook_ass: String,
    pub filter: String,
    pub duration_sec: f64,
}

fn fmt_time(seconds: f64) -> String {
    let cs = if seconds.is_finite() {
        (seconds.max(0.0) * 100.0).round() as u64
    } else {
        0
    };
    format!(
        "{}:{:02}:{:02}.{:02}",
        cs / 360_000,
        (cs / 6_000) % 60,
        (cs / 100) % 60,
        cs % 100
    )
}

fn hook_text_lines(text: &str) -> Vec<String> {
    // Hook chữ lớn 104 px: 14 ký tự/dòng để không tràn vùng an toàn 936 px.
    let lines = wrap_lines(text, 14, 8);
    let truncated = lines.len() > 2;
    let mut out: Vec<String> = lines.into_iter().take(2).collect();
    if truncated {
        if let Some(last) = out.last_mut() {
            last.push('…');
        }
    }
    out
}

/// Sinh file ASS chỉ có hook (0–3 giây); rỗng nếu không có hook.
pub fn build_hook_ass(options: &OverlayOptions) -> String {
    let lines = hook_text_lines(&options.hook_text);
    let hook_secs = if options.hook_secs.is_finite() {
        options.hook_secs.clamp(0.1, 10.0)
    } else {
        HOOK_SECS
    };

    let mut out = String::with_capacity(512);
    out.push_str("[Script Info]\n");
    out.push_str("; Sublix — hook video ngắn\n");
    out.push_str("ScriptType: v4.00+\n");
    out.push_str("WrapStyle: 0\n");
    out.push_str("ScaledBorderAndShadow: yes\n");
    out.push_str("YCbCr Matrix: TV.709\n");
    out.push_str(&format!("PlayResX: {OUT_W}\nPlayResY: {}\n\n", super::spec::OUT_H));
    out.push_str("[V4+ Styles]\n");
    out.push_str(concat!(
        "Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, ",
        "BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, ",
        "BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n"
    ));
    out.push_str(&format!(
        "Style: Hook,{font},104,&H00FFFFFF,&H00FFFFFF,&H00000000,&H64000000,-1,0,0,0,\
         100,100,0,0,1,8.0,0,8,72,192,0,1\n\n",
        font = FONT_DISPLAY
    ));
    out.push_str("[Events]\n");
    out.push_str("Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n");
    if !lines.is_empty() {
        let text = lines
            .iter()
            .map(|line| escape_ass(line.trim()))
            .collect::<Vec<_>>()
            .join("\\N");
        out.push_str(&format!(
            "Dialogue: 0,{},{},Hook,,0,0,0,,{{\\an8\\pos({},360)\\fad(250,400)}}{}\n",
            fmt_time(0.0),
            fmt_time(hook_secs),
            OUT_W / 2,
            text
        ));
    }
    out
}

/// Dựng filter tiến trình/logo từ `in_label` → `out_label`.
///
/// `logo_input_label` là nhãn input ảnh logo (ví dụ `1:v`) nếu có logo.
/// Nếu không có input logo, bỏ qua logo dù `options.logo` có giá trị.
pub fn build_overlay_filter(
    options: &OverlayOptions,
    total_secs: f64,
    in_label: &str,
    out_label: &str,
    logo_input_label: Option<&str>,
) -> String {
    let duration = if total_secs.is_finite() {
        total_secs.max(0.1)
    } else {
        1.0
    };
    let mut parts: Vec<String> = Vec::new();
    let mut current = in_label.to_string();

    if options.show_progress {
        // `drawbox` không ổn định khi dùng `t` trong biểu thức `w` (ffmpeg 8 hiểu
        // `t` là độ dày), nên chia thành các đoạn ngắn: mỗi đoạn một hộp rộng cố
        // định, chỉ bật trong khoảng thời gian của nó. 0,1 giây/đoạn, tối đa 120.
        let bar_w = OUT_W.saturating_sub(SAFE_LEFT + SAFE_RIGHT);
        let segments = ((duration * 10.0).ceil() as u32).clamp(1, 120);
        for index in 0..segments {
            let start = duration * f64::from(index) / f64::from(segments);
            let end = duration * f64::from(index + 1) / f64::from(segments);
            let width = (bar_w * (index + 1) / segments).max(2);
            let label = if index + 1 == segments {
                "vprogress".to_string()
            } else {
                format!("vp{index}")
            };
            parts.push(format!(
                "[{current}]drawbox=x={left}:y={PROGRESS_Y}:w={width}:h={PROGRESS_H}:\
                 color=0xFFC83D@0.85:t=fill:enable='between(t,{start:.3},{end:.3})'[{label}]",
                left = SAFE_LEFT
            ));
            current = label;
        }
    }

    if let (Some(logo), Some(logo_input)) = (&options.logo, logo_input_label) {
        let width = logo.width.max(2) & !1;
        let opacity = if logo.opacity.is_finite() {
            logo.opacity.clamp(0.0, 1.0)
        } else {
            0.85
        };
        parts.push(format!(
            "[{logo_input}]scale={width}:-2:flags=lanczos,format=rgba,colorchannelmixer=aa={opacity:.2}[vlogo]"
        ));
        parts.push(format!(
            "[{current}][vlogo]overlay={}:{}:format=auto[{out_label}]",
            logo.x, logo.y
        ));
    } else if current == in_label {
        parts.push(format!("[{in_label}]null[{out_label}]"));
    } else {
        parts.push(format!("[{current}]null[{out_label}]"));
    }
    parts.join(";")
}

/// Dựng cả ASS hook + filter; `total_secs` dùng cho thanh tiến trình.
pub fn build_overlay_plan(
    options: &OverlayOptions,
    total_secs: f64,
    in_label: &str,
    out_label: &str,
    logo_input_label: Option<&str>,
) -> OverlayPlan {
    OverlayPlan {
        hook_ass: build_hook_ass(options),
        filter: build_overlay_filter(options, total_secs, in_label, out_label, logo_input_label),
        duration_sec: total_secs,
    }
}

#[cfg(test)]
#[path = "overlay_tests.rs"]
mod shorts_overlay_tests;
