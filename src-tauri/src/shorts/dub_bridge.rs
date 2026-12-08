//! TSK-SHORTS-08 (backend) — cầu nối kết quả lồng tiếng sang ShortPlan dọc.
//!
//! Module **thuần**: nhận `DubbingProject` đã có bản dịch + cửa sổ clip, sinh
//! caption tiếng Việt (đã chia tối đa 2 dòng) và đồ thị ffmpeg 1080×1920.
//! Không gọi TTS/Whisper/ffmpeg, không đọc/ghi đĩa.
//!
//! - `dubbed_video`: video đã được `dubbing_export` trộn sẵn (MVP re-frame).
//! - `voice_audio`: track lồng tiếng riêng; bridge trộn với tiếng gốc đã hạ
//!   theo `bgm_volume`/`voice_volume` của dự án.
//!
//! Track `voice_audio` phải đã được TTS + atempo/căn thời gian từ pipeline
//! lồng tiếng và bắt đầu đúng mốc đầu clip. Bridge không chạy TTS.

use std::path::{Path, PathBuf};

use crate::dubbing::DubbingProject;

use super::canvas::{self, CanvasMode};
use super::caption::{self, CaptionCue};
use super::caption_layout::{self, CaptionLayoutOptions, CaptionPreset};
use super::render::{RenderOptions, RenderPlan};
use super::spec::OutputProfile;

/// Clip ngắn tối đa theo chuẩn Shorts (giây).
pub const MAX_DUB_SHORT_SEC: f64 = 180.0;
/// Clip ngắn tối thiểu để còn ý nghĩa (giây).
pub const MIN_DUB_SHORT_SEC: f64 = 0.1;
const EPS: f64 = 1e-6;

/// Nguồn video đầu vào (đã probe kích thước).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DubShortSource {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
}

#[rustfmt::skip]
impl DubShortSource {
    /// Tạo nguồn mới.
    pub fn new(path: impl Into<PathBuf>, width: u32, height: u32) -> Self {
        Self { path: path.into(), width, height }
    }
}

/// Tuỳ chọn dựng bản dub ngắn.
#[derive(Debug, Clone, PartialEq)]
pub struct DubShortOptions {
    /// Video đã trộn sẵn tiếng lồng (ưu tiên nếu có).
    pub dubbed_video: Option<PathBuf>,
    /// Track lồng tiếng riêng, đã căn đúng mốc clip.
    pub voice_audio: Option<PathBuf>,
    /// Nơi sẽ ghi ASS; `None` thì plan chỉ giữ nội dung, chưa burn.
    pub ass_path: Option<PathBuf>,
    /// Thư mục font cho libass.
    pub fonts_dir: Option<PathBuf>,
    /// Cách đặt khung dọc.
    pub canvas: CanvasMode,
    /// Kiểu phụ đề.
    pub caption_preset: CaptionPreset,
    /// Chia dòng phụ đề.
    pub caption_layout: CaptionLayoutOptions,
}

#[rustfmt::skip]
impl Default for DubShortOptions {
    fn default() -> Self {
        Self { dubbed_video: None, voice_audio: None, ass_path: None, fonts_dir: None,
               canvas: CanvasMode::Blur, caption_preset: CaptionPreset::default(),
               caption_layout: CaptionLayoutOptions::default() }
    }
}

/// Chính sách audio của plan.
#[derive(Debug, Clone, PartialEq)]
pub struct DubShortAudio {
    /// Hệ số tiếng gốc (0..1), lấy từ `project.bgm_volume`.
    pub original_gain: f32,
    /// Hệ số giọng lồng (0..2), lấy từ `project.voice_volume`.
    pub voice_gain: f32,
    /// `ducking` hoặc `vocal_isolation` của dự án nguồn.
    pub mode: String,
    /// Track lồng tiếng riêng (nếu trộn tại đây).
    pub voice_track: Option<PathBuf>,
    /// Video đầu vào đã trộn sẵn, không trộn lại.
    pub reuses_mixed_video: bool,
}

/// Kế hoạch dựng 1 clip dub dọc từ dự án lồng tiếng.
#[derive(Debug, Clone, PartialEq)]
pub struct DubShortPlan {
    /// Video đầu vào thực tế (`dubbed_video` hoặc nguồn gốc).
    pub source: PathBuf,
    pub source_width: u32,
    pub source_height: u32,
    pub start_sec: f64,
    pub duration_sec: f64,
    pub output: PathBuf,
    pub profile: OutputProfile,
    pub canvas: CanvasMode,
    /// Caption đã chia dòng, thời gian tính từ đầu clip.
    pub captions: Vec<CaptionCue>,
    /// Nội dung ASS đã sinh (kể cả khi chưa có `ass_path`).
    pub ass_content: String,
    /// Đồ thị ffmpeg đầy đủ (video + audio).
    pub filter_complex: String,
    pub inputs: Vec<PathBuf>,
    pub audio: DubShortAudio,
    /// Cảnh báo/ghi chú tiếng Việt cho UI.
    pub notes: Vec<String>,
}

#[rustfmt::skip]
impl DubShortPlan {
    /// Chuyển sang `RenderPlan` để `render::run_render` dùng lại.
    pub fn to_render_plan(&self) -> RenderPlan {
        RenderPlan { inputs: self.inputs.clone(), filter_complex: self.filter_complex.clone(),
                     output: self.output.clone(), duration_sec: self.duration_sec }
    }

    /// Tuỳ chọn encode mặc định cho clip ngắn.
    pub fn render_options(&self) -> RenderOptions {
        RenderOptions { start_sec: 0.0, duration_sec: self.duration_sec,
                        fps: self.profile.fps, ..RenderOptions::default() }
    }
}

#[rustfmt::skip]
fn clamp_gain(value: f32, fallback: f32, max: f32) -> f32 {
    if value.is_finite() { value.clamp(0.0, max) } else { fallback }
}

/// Số giây gọn: `0`, `12`, `12.5` (tối đa 3 chữ số thập phân).
#[rustfmt::skip]
fn fmt_secs(value: f64) -> String {
    if !value.is_finite() || value <= 0.0 { return "0".to_string(); }
    format!("{value:.3}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}

#[rustfmt::skip]
fn push_once(notes: &mut Vec<String>, note: impl Into<String>) {
    let note = note.into();
    if !notes.iter().any(|existing| existing == &note) { notes.push(note); }
}

/// Gom các đoạn dịch trong cửa sổ, đổi mốc thời gian về đầu clip.
#[rustfmt::skip]
fn collect_cues(project: &DubbingProject, start: f64, end: f64, notes: &mut Vec<String>) -> Vec<CaptionCue> {
    let mut cues: Vec<CaptionCue> = Vec::new();
    let mut missing = 0usize;
    let mut partial = 0usize;
    for segment in &project.segments {
        if !segment.start_sec.is_finite() || !segment.end_sec.is_finite() { continue; }
        if segment.end_sec <= segment.start_sec { continue; }
        let seg_start = segment.start_sec.max(start);
        let seg_end = segment.end_sec.min(end);
        if seg_end - seg_start <= 0.05 { continue; }
        if segment.start_sec < start - EPS || segment.end_sec > end + EPS { partial += 1; }
        let text = segment.dubbed_text.trim();
        if segment.status == "translate_failed" || text.is_empty() { missing += 1; continue; }
        cues.push(CaptionCue::new(seg_start - start, seg_end - start, text));
    }
    cues.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.end.total_cmp(&b.end)));
    if missing > 0 { push_once(notes, format!("Bỏ qua {missing} đoạn chưa có bản dịch tiếng Việt.")); }
    if partial > 0 { push_once(notes, format!("Có {partial} đoạn dịch bị cắt ở mép cửa sổ clip.")); }
    cues
}

/// Dựng plan dub ngắn từ dự án lồng tiếng.
///
/// `start_sec`/`end_sec` là mốc trên timeline video nguồn (không phải mốc
/// trong file đã xuất). Hàm không chạy TTS/ffmpeg.
#[rustfmt::skip]
pub fn build_dub_short_plan(
    project: &DubbingProject,
    source: &DubShortSource,
    start_sec: f64,
    end_sec: f64,
    output: &Path,
    options: &DubShortOptions,
) -> Result<DubShortPlan, String> {
    if source.path.as_os_str().is_empty() { return Err("Chưa có đường dẫn video nguồn.".to_string()); }
    if source.width == 0 || source.height == 0 { return Err("Kích thước video nguồn không hợp lệ.".to_string()); }
    if !start_sec.is_finite() || !end_sec.is_finite() { return Err("Mốc cửa sổ clip không hợp lệ.".to_string()); }

    let mut notes: Vec<String> = Vec::new();
    let mut start = start_sec.max(0.0);
    if start_sec < 0.0 { push_once(&mut notes, "Đã kẹp mốc đầu clip về 0 giây."); }
    let mut end = end_sec;
    let media = project.media_duration_sec;
    if media.is_finite() && media > 0.0 {
        if end > media {
            end = media;
            push_once(&mut notes, format!("Cửa sổ vượt video nguồn; đã kẹp còn {:.2} giây.", media - start));
        }
        if start >= media { return Err("Cửa sổ clip bắt đầu sau khi video nguồn kết thúc.".to_string()); }
    }
    if end <= start { return Err("Cửa sổ clip phải có thời lượng dương.".to_string()); }

    let duration = end - start;
    if duration < MIN_DUB_SHORT_SEC {
        return Err(format!("Clip quá ngắn ({duration:.2} giây); cần ít nhất {MIN_DUB_SHORT_SEC:.1} giây."));
    }
    if duration > MAX_DUB_SHORT_SEC {
        return Err(format!("Clip dài {duration:.1} giây; Shorts chỉ nhận tối đa {MAX_DUB_SHORT_SEC:.0} giây."));
    }

    let raw_cues = collect_cues(project, start, end, &mut notes);
    if raw_cues.is_empty() { push_once(&mut notes, "Không có câu dịch nào trong cửa sổ clip."); }
    let captions = caption_layout::layout_cues(&raw_cues, options.caption_layout);
    let ass_content = caption::build_ass_content_preset(&raw_cues, options.caption_preset, options.caption_layout);

    let reuses_mixed_video = options.dubbed_video.is_some();
    let video_input = options.dubbed_video.clone().unwrap_or_else(|| source.path.clone());
    let voice_track = if reuses_mixed_video { None } else { options.voice_audio.clone() };
    let (original_gain, voice_gain) = if reuses_mixed_video {
        (1.0, 1.0)
    } else {
        (clamp_gain(project.bgm_volume, 0.25, 1.0), clamp_gain(project.voice_volume, 1.25, 2.0))
    };

    let mut inputs = vec![video_input.clone()];
    if let Some(voice) = &voice_track {
        inputs.push(voice.clone());
    } else if !reuses_mixed_video {
        push_once(&mut notes, "Chưa có track lồng tiếng: plan chỉ hạ tiếng gốc, chưa có giọng Việt.");
    }
    if reuses_mixed_video { push_once(&mut notes, "Dùng video đã trộn tiếng lồng sẵn; không trộn lại audio."); }
    if project.dubbing_mode == "vocal_isolation" {
        push_once(&mut notes, "Dự án chọn tách giọng (Demucs); bridge chỉ hạ volume, cần track nhạc nền đã tách nếu muốn đúng.");
    }
    if duration > 60.0 { push_once(&mut notes, "Clip dài hơn 60 giây; Shorts vẫn nhận tới 180 giây."); }
    if options.ass_path.is_none() {
        push_once(&mut notes, "Chưa có đường dẫn ASS: nội dung caption đã sinh nhưng chưa burn.");
    }

    let start_text = fmt_secs(start);
    let end_text = fmt_secs(end);
    let duration_text = fmt_secs(duration);
    let canvas_filter = canvas::build_canvas_filter(source.width, source.height, options.canvas)
        .replacen("[0:v]", "[vsrc]", 1);
    let caption_step = match &options.ass_path {
        Some(path) => format!("[vcanvas]{}[vout]", caption::ass_filter(path, options.fonts_dir.as_deref())),
        None => "[vcanvas]null[vout]".to_string(),
    };
    let original_audio = format!(
        "[0:a]atrim=start={start_text}:end={end_text},asetpts=PTS-STARTPTS,\
         apad,atrim=0:{duration_text},asetpts=PTS-STARTPTS,volume={original_gain:.2}[aorig]"
    );
    let audio_step = if reuses_mixed_video {
        format!("[0:a]atrim=start={start_text}:end={end_text},asetpts=PTS-STARTPTS,\
                 apad,atrim=0:{duration_text},asetpts=PTS-STARTPTS,volume=1.00[aout]")
    } else if voice_track.is_some() {
        format!("{original_audio};[1:a]atrim=0:{duration_text},asetpts=PTS-STARTPTS,\
                 apad,atrim=0:{duration_text},asetpts=PTS-STARTPTS,volume={voice_gain:.2}[avoice];\
                 [aorig][avoice]amix=inputs=2:duration=first:normalize=0[aout]")
    } else {
        format!("{original_audio};[aorig]anull[aout]")
    };
    let filter_complex = format!(
        "[0:v]trim=start={start_text}:end={end_text},setpts=PTS-STARTPTS[vsrc];\
         {canvas_filter};{caption_step};{audio_step}"
    );

    Ok(DubShortPlan {
        source: video_input, source_width: source.width, source_height: source.height,
        start_sec: start, duration_sec: duration, output: output.to_path_buf(),
        profile: OutputProfile::shorts(), canvas: options.canvas, captions, ass_content,
        filter_complex, inputs,
        audio: DubShortAudio {
            original_gain, voice_gain,
            mode: if project.dubbing_mode.trim().is_empty() { "ducking".to_string() } else { project.dubbing_mode.clone() },
            voice_track, reuses_mixed_video,
        },
        notes,
    })
}

#[cfg(test)]
#[path = "dub_bridge_tests.rs"]
mod shorts_dub_bridge_tests;
