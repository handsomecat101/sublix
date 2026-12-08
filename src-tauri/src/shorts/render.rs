//! TSK-SHORTS-01 — dựng kế hoạch ffmpeg và chạy render video dọc.
//!
//! - [`build_render_plan`] là hàm **thuần**: nhận thông tin nguồn + file ASS,
//!   trả `inputs`, `-filter_complex`, file ra, thời lượng.
//! - [`run_render`] là phần I/O duy nhất: gọi ffmpeg, theo dõi tiến trình, huỷ
//!   bằng `proc_kill::kill_pid_tree` (chỉ giết PID do chính nó spawn).
//!
//! Encode mặc định `libx264` CPU để máy AMD không có NVIDIA vẫn chạy.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use super::canvas;
use super::caption;
use super::spec::OUT_FPS;

/// Nhãn video đầu ra.
pub const VIDEO_OUT: &str = "vout";
/// Nhãn audio đầu ra.
pub const AUDIO_OUT: &str = "aout";

/// Tuỳ chọn render.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderOptions {
    /// Bắt đầu cắt trong nguồn (giây).
    pub start_sec: f64,
    /// Độ dài clip (giây).
    pub duration_sec: f64,
    /// Chất lượng libx264 (CRF càng thấp càng nét).
    pub crf: u32,
    /// Preset libx264.
    pub preset: String,
    /// Bitrate audio AAC.
    pub audio_bitrate: String,
    /// Frame rate đầu ra.
    pub fps: u32,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            start_sec: 0.0,
            duration_sec: 18.0,
            crf: 19,
            preset: "medium".to_string(),
            audio_bitrate: "256k".to_string(),
            fps: OUT_FPS,
        }
    }
}

/// Thông tin nguồn + đích của một lần dựng.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderInput {
    pub source: PathBuf,
    pub source_width: u32,
    pub source_height: u32,
    pub ass_path: Option<PathBuf>,
    pub fonts_dir: Option<PathBuf>,
    pub output: PathBuf,
}

/// Kế hoạch ffmpeg (thuần).
#[derive(Debug, Clone, PartialEq)]
pub struct RenderPlan {
    pub inputs: Vec<PathBuf>,
    pub filter_complex: String,
    pub output: PathBuf,
    pub duration_sec: f64,
}

/// Kết quả render.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderOutcome {
    pub output: PathBuf,
    pub elapsed_sec: f64,
}

/// Số giây gọn: `0`, `18`, `18.5` (tối đa 3 chữ số thập phân).
fn fmt_secs(value: f64) -> String {
    if !value.is_finite() || value <= 0.0 {
        return "0".to_string();
    }
    let mut text = format!("{value:.3}");
    while text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    if text.is_empty() {
        "0".to_string()
    } else {
        text
    }
}

/// Dựng kế hoạch render: canvas mờ → ASS → audio → encode.
pub fn build_render_plan(input: &RenderInput, options: &RenderOptions) -> RenderPlan {
    let start = options.start_sec.max(0.0);
    let duration = options.duration_sec.max(0.1);
    let end = start + duration;
    let canvas_filter = canvas::build_blur_filter(input.source_width, input.source_height);

    let video_filter = match input.ass_path.as_deref() {
        Some(ass_path) => format!(
            "[{}]{}[{}]",
            canvas::CANVAS_LABEL,
            caption::ass_filter(ass_path, input.fonts_dir.as_deref()),
            VIDEO_OUT
        ),
        None => format!("[{}]null[{}]", canvas::CANVAS_LABEL, VIDEO_OUT),
    };

    let audio_filter = format!(
        "[0:a]atrim=start={}:end={},asetpts=PTS-STARTPTS,apad,atrim=0:{},asetpts=PTS-STARTPTS[{}]",
        fmt_secs(start),
        fmt_secs(end),
        fmt_secs(duration),
        AUDIO_OUT
    );

    RenderPlan {
        inputs: vec![input.source.clone()],
        filter_complex: format!("{canvas_filter};{video_filter};{audio_filter}"),
        output: input.output.clone(),
        duration_sec: duration,
    }
}

/// Chạy ffmpeg; huỷ được; trả lỗi kèm 4 dòng cuối log khi ffmpeg fail.
pub fn run_render(
    plan: &RenderPlan,
    options: &RenderOptions,
    cancel: &AtomicBool,
    log_path: &Path,
) -> Result<RenderOutcome, String> {
    if cancel.load(Ordering::SeqCst) {
        return Err("Đã huỷ render video ngắn.".to_string());
    }
    let log = std::fs::File::create(log_path)
        .map_err(|err| format!("tạo log ffmpeg: {err}"))?;

    let mut command = Command::new(crate::dubbing::find_ffmpeg());
    command
        .arg("-y")
        .arg("-nostdin")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("info");
    for input in &plan.inputs {
        command.arg("-i").arg(input);
    }
    command
        .arg("-filter_complex")
        .arg(&plan.filter_complex)
        .arg("-map")
        .arg(format!("[{VIDEO_OUT}]"))
        .arg("-map")
        .arg(format!("[{AUDIO_OUT}]"))
        .arg("-c:v")
        .arg("libx264")
        .arg("-preset")
        .arg(&options.preset)
        .arg("-crf")
        .arg(options.crf.to_string())
        .arg("-profile:v")
        .arg("high")
        .arg("-pix_fmt")
        .arg("yuv420p")
        .arg("-r")
        .arg(options.fps.to_string())
        .arg("-g")
        .arg((options.fps / 2).max(1).to_string())
        .arg("-c:a")
        .arg("aac")
        .arg("-b:a")
        .arg(&options.audio_bitrate)
        .arg("-ar")
        .arg("48000")
        .arg("-ac")
        .arg("2")
        .arg("-movflags")
        .arg("+faststart")
        .arg("-t")
        .arg(fmt_secs(plan.duration_sec))
        .arg(&plan.output)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(log));

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }

    tracing::info!(
        output = %plan.output.display(),
        duration_sec = plan.duration_sec,
        preset = %options.preset,
        "shorts: bắt đầu render"
    );

    let started = Instant::now();
    let mut child = command
        .spawn()
        .map_err(|err| format!("không chạy được ffmpeg: {err}"))?;

    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    let size = std::fs::metadata(&plan.output)
                        .map_err(|err| format!("không đọc được file ra: {err}"))?
                        .len();
                    if size == 0 {
                        return Err("ffmpeg báo thành công nhưng file ra rỗng.".to_string());
                    }
                    let elapsed_sec = started.elapsed().as_secs_f64();
                    tracing::info!(
                        output = %plan.output.display(),
                        size_bytes = size,
                        elapsed_sec,
                        "shorts: render xong"
                    );
                    return Ok(RenderOutcome {
                        output: plan.output.clone(),
                        elapsed_sec,
                    });
                }
                let tail = std::fs::read_to_string(log_path).unwrap_or_default();
                let tail: Vec<&str> = tail.lines().rev().take(4).collect();
                return Err(format!(
                    "ffmpeg render video ngắn thất bại (mã {:?}): {}",
                    status.code(),
                    tail.into_iter().rev().collect::<Vec<_>>().join(" | ")
                ));
            }
            Ok(None) => {
                if cancel.load(Ordering::SeqCst) {
                    crate::proc_kill::kill_pid_tree(child.id());
                    let _ = child.wait();
                    return Err("Đã huỷ render video ngắn.".to_string());
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(err) => return Err(format!("không đợi được ffmpeg: {err}")),
        }
    }
}

#[cfg(test)]
#[path = "render_tests.rs"]
mod render_tests;
