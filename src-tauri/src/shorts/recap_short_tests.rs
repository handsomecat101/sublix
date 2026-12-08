//! Test cho `shorts/recap_short.rs`.

use std::path::Path;
use std::process::Command;
use std::sync::atomic::AtomicBool;

use super::*;
use crate::lab::analysis_types::{LabAnalysis, LabSource};
use crate::lab::cutscene::{SceneFeatures, SceneSegment};
use crate::lab::recap_script::RecapItem;
use crate::shorts::render::{self, RenderOptions};

fn words(count: usize) -> String {
    let base = "một hai ba bốn năm sáu bảy tám chín mười";
    let mut out = String::new();
    while word_count(&out) < count {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(base);
    }
    let taken: Vec<&str> = out.split_whitespace().take(count).collect();
    taken.join(" ")
}

fn item(id: u32, text: String, tts: f64) -> RecapItem {
    RecapItem {
        id,
        source_idx: 0,
        start: 0.0,
        end: 60.0,
        picture: String::new(),
        narration: text,
        keep_original: false,
        tts_secs: Some(tts),
    }
}

fn analysis(path: &str) -> LabAnalysis {
    let source = LabSource {
        id: "s0".to_string(),
        path: path.to_string(),
        name: "source.mp4".to_string(),
        duration_sec: 60.0,
        size_mb: 1.0,
        fps: 30.0,
        resolution: "1280x720".to_string(),
        has_subtitles: false,
        studio_project_name: None,
    };
    let scenes = (0..6)
        .map(|index| SceneSegment {
            source_idx: 0,
            start: f64::from(index) * 10.0,
            end: f64::from(index + 1) * 10.0,
            score: 0.8,
            features: SceneFeatures {
                letterbox_cover: 0.0,
                letterbox_strength: 0.0,
                hardsub_cover: 0.0,
                dialogue_density: 0.9,
                silence_cover: 0.0,
            },
        })
        .collect();
    LabAnalysis {
        sources: vec![source],
        scenes,
        ..LabAnalysis::default()
    }
}

fn valid_items() -> Vec<RecapItem> {
    (1..=3)
        .map(|id| item(id, words(50), 19.5))
        .collect()
}

#[test]
fn ngan_sach_tu_60_va_90() {
    assert_eq!(word_budget(60.0), (120, 200));
    assert_eq!(word_budget(90.0), (180, 260));
    assert_eq!(normalize_target(70.0), 60.0);
    assert_eq!(normalize_target(80.0), 90.0);
    assert_eq!(tts_budget(60.0), (54.0, 66.0));
}

#[test]
fn dem_tu_va_ngan_sach_tts() {
    assert_eq!(word_count("một hai ba"), 3);
    let (min, max) = tts_budget(90.0);
    assert!(min < 90.0 && max > 90.0);
}

#[test]
fn prompt_co_ngan_sach_60_90() {
    let prompt = include_str!("../lab/prompts/short_recap.md");
    assert!(prompt.contains("120–200 từ"));
    assert!(prompt.contains("180–260 từ"));
    assert!(prompt.contains("${target_duration_seconds}"));
}

#[test]
fn plan_hop_le_co_du_nhan_va_caption() {
    let analysis = analysis("source.mp4");
    let items = valid_items();
    let options = RecapShortOptions::default();
    let plan = build_recap_short_plan(&RecapShortInput {
        analysis: &analysis,
        items: &items,
        voice_path: Path::new("voice.wav"),
        output: Path::new("out.mp4"),
        captions_ass: Path::new("captions.ass"),
        hook_ass: Path::new("hook.ass"),
        options: &options,
    })
    .expect("recap hợp lệ");
    assert_eq!(plan.script.items.len(), 3);
    assert!((plan.total_sec - 58.5).abs() < 0.01);
    assert!(plan.plan.filter_complex.contains("[vcat]"));
    assert!(plan.plan.filter_complex.contains("[vout]"));
    assert!(plan.plan.filter_complex.contains("[aout]"));
    assert!(plan.plan.filter_complex.contains("ass=filename='captions.ass'"));
    assert!(plan.plan.filter_complex.contains("ass=filename='hook.ass'"));
    assert!(plan.plan.filter_complex.contains("boxblur="));
    assert!(plan.captions_ass.contains("PlayResX: 1080"));
    assert!(plan.hook_ass.contains("Style: Hook"));
}

#[test]
fn tu_choi_sai_so_tu() {
    let analysis = analysis("source.mp4");
    let items = vec![item(1, words(10), 20.0)];
    let options = RecapShortOptions::default();
    let err = build_recap_short_plan(&RecapShortInput {
        analysis: &analysis,
        items: &items,
        voice_path: Path::new("voice.wav"),
        output: Path::new("out.mp4"),
        captions_ass: Path::new("c.ass"),
        hook_ass: Path::new("h.ass"),
        options: &options,
    })
    .expect_err("phải từ chối");
    assert!(err.contains("từ"), "{err}");
}

#[test]
fn tu_choi_tts_ngoai_ngan_sach() {
    let analysis = analysis("source.mp4");
    let items = (1..=3)
        .map(|id| item(id, words(50), 5.0))
        .collect::<Vec<_>>();
    let options = RecapShortOptions::default();
    let err = build_recap_short_plan(&RecapShortInput {
        analysis: &analysis,
        items: &items,
        voice_path: Path::new("voice.wav"),
        output: Path::new("out.mp4"),
        captions_ass: Path::new("c.ass"),
        hook_ass: Path::new("h.ass"),
        options: &options,
    })
    .expect_err("phải từ chối");
    assert!(err.contains("TTS"), "{err}");
}

fn unique_suffix() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

fn make_source(ffmpeg: &Path, path: &Path) -> Result<(), String> {
    let status = Command::new(ffmpeg)
        .arg("-y")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-f")
        .arg("lavfi")
        .arg("-i")
        .arg("testsrc2=size=1280x720:rate=30:duration=60")
        .arg("-f")
        .arg("lavfi")
        .arg("-i")
        .arg("sine=frequency=440:sample_rate=48000:duration=60")
        .arg("-c:v")
        .arg("libx264")
        .arg("-preset")
        .arg("ultrafast")
        .arg("-pix_fmt")
        .arg("yuv420p")
        .arg("-c:a")
        .arg("aac")
        .arg("-b:a")
        .arg("128k")
        .arg("-shortest")
        .arg(path)
        .status()
        .map_err(|err| format!("không chạy được ffmpeg tạo nguồn: {err}"))?;
    if !status.success() {
        return Err(format!("ffmpeg tạo nguồn thất bại: {status:?}"));
    }
    Ok(())
}

fn make_voice(ffmpeg: &Path, path: &Path) -> Result<(), String> {
    let status = Command::new(ffmpeg)
        .arg("-y")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-f")
        .arg("lavfi")
        .arg("-i")
        .arg("sine=frequency=220:sample_rate=48000:duration=60")
        .arg("-c:a")
        .arg("pcm_s16le")
        .arg(path)
        .status()
        .map_err(|err| format!("không chạy được ffmpeg tạo voice: {err}"))?;
    if !status.success() {
        return Err(format!("ffmpeg tạo voice thất bại: {status:?}"));
    }
    Ok(())
}

#[test]
#[ignore = "chạy thật bằng: cargo test --lib shorts_recap -- --ignored --nocapture"]
fn shorts_recap_that() {
    let ffmpeg = crate::dubbing::find_ffmpeg();
    let dir = std::env::temp_dir().join(format!("sublix-shorts-recap-{}", unique_suffix()));
    std::fs::create_dir_all(&dir).expect("tạo thư mục tạm");
    let source = dir.join("source_60s.mp4");
    let voice = dir.join("voice_60s.wav");
    let output = dir.join("recap_60s.mp4");
    let captions = dir.join("captions.ass");
    let hook = dir.join("hook.ass");
    make_source(&ffmpeg, &source).expect("tạo source");
    make_voice(&ffmpeg, &voice).expect("tạo voice");

    let analysis = analysis(&source.to_string_lossy());
    let items = valid_items();
    let options = RecapShortOptions::default();
    let plan = build_recap_short_plan(&RecapShortInput {
        analysis: &analysis,
        items: &items,
        voice_path: &voice,
        output: &output,
        captions_ass: &captions,
        hook_ass: &hook,
        options: &options,
    })
    .expect("dựng recap");
    std::fs::write(&captions, &plan.captions_ass).expect("ghi caption");
    std::fs::write(&hook, &plan.hook_ass).expect("ghi hook");
    let render_plan = plan.plan.to_render_plan();
    let render_options = RenderOptions {
        duration_sec: plan.total_sec,
        preset: "veryfast".to_string(),
        ..RenderOptions::default()
    };
    let log = dir.join("ffmpeg.log");
    render::run_render(
        &render_plan,
        &render_options,
        &AtomicBool::new(false),
        &log,
    )
    .expect("render recap");

    let info = crate::dubbing::preview::probe_media_info(&output).expect("probe output");
    assert_eq!((info.width, info.height), (1080, 1920));
    assert!((58.0..=59.0).contains(&info.duration_s), "duration={}", info.duration_s);
    assert!(!info.audio_codec.is_empty());
    println!(
        "shorts_recap ffprobe: {}x{} {:.2}s {} {}",
        info.width, info.height, info.duration_s, info.video_codec, info.audio_codec
    );
    println!("MP4: {}", output.display());
    println!("ASS: {}", captions.display());
    println!("HOOK: {}", hook.display());
}

