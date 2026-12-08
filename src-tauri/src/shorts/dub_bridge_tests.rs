//! Test thuần cho `shorts/dub_bridge.rs` (không TTS/ffmpeg/GPU).

use std::path::{Path, PathBuf};

use super::*;
use crate::dubbing::{DubbingProject, DubbingSegment, DubbingSpeaker, HardSubConfig, SubStyle};
use crate::shorts::canvas::Focus;

#[rustfmt::skip]
fn speaker() -> DubbingSpeaker {
    DubbingSpeaker { id: "speaker_0".into(), label: "Người nói 1".into(), voice: "kokoro:vi_female".into(),
        pitch: "+0Hz".into(), rate: "+0%".into(), gender: "female".into(), sample_audio_data: None }
}

#[rustfmt::skip]
fn segment(id: usize, start: f64, end: f64, original: &str, dubbed: &str, status: &str) -> DubbingSegment {
    DubbingSegment { id, speaker_id: "speaker_0".into(), start_sec: start, end_sec: end,
        original_text: original.into(), dubbed_text: dubbed.into(), audio_duration_sec: None,
        status: status.into() }
}

#[rustfmt::skip]
fn project_with(segments: Vec<DubbingSegment>, media_duration: f64) -> DubbingProject {
    DubbingProject { input_path: "source.mp4".into(), media_duration_sec: media_duration,
        speakers: vec![speaker()], segments, bgm_volume: 0.2, voice_volume: 1.25,
        dubbing_mode: "ducking".into(), time_limit_sec: None, diarization_engine: None,
        transcript_source: Some("srt:en".into()), peaks: None, filmstrip_thumbs: None,
        sub_export_mode: None, audio_export_mode: None, target_lang: Some("vi".into()),
        sub_style: SubStyle::default(), hardsub: HardSubConfig::default() }
}

#[rustfmt::skip]
fn demo_segments() -> Vec<DubbingSegment> {
    vec![
        segment(1, 0.0, 4.0, "Hello", "Xin chào", "ready"),
        segment(2, 4.0, 8.0, "This is a test", "Đây là bản dịch tiếng Việt", "ready"),
        segment(3, 8.0, 12.0, "Missing", "Lỗi dịch", "translate_failed"),
        segment(4, 12.0, 18.0, "Long sentence", "Một câu khá dài để kiểm tra việc chia thành hai dòng phụ đề", "ready"),
        segment(5, 18.0, 24.0, "Last", "Câu cuối trong clip", "ready"),
        segment(6, 24.0, 30.0, "Outside", "Câu ngoài cửa sổ", "ready"),
    ]
}

#[rustfmt::skip]
fn options() -> DubShortOptions {
    DubShortOptions { voice_audio: Some(PathBuf::from("voice.wav")), ass_path: Some(PathBuf::from("captions.ass")),
        canvas: CanvasMode::Crop(Focus::new(0.4, 0.5)), ..DubShortOptions::default() }
}

#[test]
fn plan_30s_co_caption_va_audio_ha() {
    let project = project_with(demo_segments(), 30.0);
    let plan = build_dub_short_plan(
        &project,
        &DubShortSource::new("source.mp4", 1920, 1080),
        0.0,
        30.0,
        Path::new("out.mp4"),
        &options(),
    )
    .unwrap();

    assert_eq!(plan.profile.width, 1080);
    assert_eq!(plan.profile.height, 1920);
    assert_eq!(plan.profile.fps, 30);
    assert_eq!(plan.duration_sec, 30.0);
    assert_eq!(plan.output, Path::new("out.mp4"));
    assert!(plan
        .captions
        .iter()
        .any(|cue| cue.text.contains("Xin chào")));
    assert!(!plan
        .captions
        .iter()
        .any(|cue| cue.text.contains("Lỗi dịch")));
    assert!(plan
        .captions
        .iter()
        .all(|cue| cue.start >= 0.0 && cue.end <= 30.0 + 1e-6));

    assert_eq!(plan.audio.original_gain, 0.2);
    assert_eq!(plan.audio.voice_gain, 1.25);
    assert_eq!(plan.audio.voice_track, Some(PathBuf::from("voice.wav")));
    assert_eq!(plan.inputs.len(), 2);

    assert!(plan.filter_complex.contains("trim=start=0:end=30"));
    assert!(plan.filter_complex.contains("crop=1080:1920"));
    assert!(plan.filter_complex.contains("ass=filename='captions.ass'"));
    assert!(plan.filter_complex.contains("[1:a]"));
    assert!(plan.filter_complex.contains("volume=0.20"));
    assert!(plan.filter_complex.contains("volume=1.25"));
    assert!(plan.filter_complex.contains("amix=inputs=2"));
    assert!(plan.filter_complex.contains("normalize=0"));
    assert!(plan.filter_complex.contains("[vout]"));
    assert!(plan.filter_complex.contains("[aout]"));
    assert!(plan.ass_content.contains("PlayResX: 1080"));
    assert!(plan.ass_content.contains("MarginV"));
}

#[test]
fn cat_cua_so_va_chia_toi_da_hai_dong() {
    let project = project_with(demo_segments(), 30.0);
    let plan = build_dub_short_plan(
        &project,
        &DubShortSource::new("source.mp4", 1920, 1080),
        10.0,
        25.0,
        Path::new("out.mp4"),
        &options(),
    )
    .unwrap();

    assert_eq!(plan.duration_sec, 15.0);
    assert!(plan
        .captions
        .iter()
        .all(|cue| cue.start >= 0.0 && cue.end <= 15.0 + 1e-6));
    assert!(!plan
        .captions
        .iter()
        .any(|cue| cue.text.contains("Xin chào")));
    assert!(!plan
        .captions
        .iter()
        .any(|cue| cue.text.contains("Ngoài cửa sổ")));
    for cue in &plan.captions {
        let lines: Vec<&str> = cue.text.lines().collect();
        assert!(lines.len() <= 2, "quá 2 dòng: {cue:?}");
        for line in lines {
            assert!(line.chars().count() <= 18, "dòng quá dài: {line}");
        }
    }
}

#[test]
fn thieu_ban_dich_bi_bo_va_co_ghi_chu() {
    let project = project_with(demo_segments(), 30.0);
    let plan = build_dub_short_plan(
        &project,
        &DubShortSource::new("source.mp4", 1920, 1080),
        0.0,
        30.0,
        Path::new("out.mp4"),
        &options(),
    )
    .unwrap();

    assert!(plan.notes.iter().any(|note| note.contains("Bỏ qua 1 đoạn")));
    assert!(!plan
        .captions
        .iter()
        .any(|cue| cue.text.contains("Lỗi dịch")));
}

#[test]
fn video_da_tron_khong_mix_lai_audio() {
    let project = project_with(demo_segments(), 30.0);
    let mut opts = options();
    opts.dubbed_video = Some(PathBuf::from("dubbed.mp4"));
    let plan = build_dub_short_plan(
        &project,
        &DubShortSource::new("source.mp4", 1920, 1080),
        0.0,
        30.0,
        Path::new("out.mp4"),
        &opts,
    )
    .unwrap();

    assert_eq!(plan.inputs, vec![PathBuf::from("dubbed.mp4")]);
    assert_eq!(plan.audio.original_gain, 1.0);
    assert_eq!(plan.audio.voice_gain, 1.0);
    assert!(plan.audio.voice_track.is_none());
    assert!(!plan.filter_complex.contains("[1:a]"));
    assert!(plan.notes.iter().any(|note| note.contains("đã trộn")));
}

#[test]
fn khong_co_voice_van_ha_tieng_goc() {
    let project = project_with(demo_segments(), 30.0);
    let opts = DubShortOptions {
        voice_audio: None,
        ass_path: None,
        ..DubShortOptions::default()
    };
    let plan = build_dub_short_plan(
        &project,
        &DubShortSource::new("source.mp4", 1920, 1080),
        0.0,
        30.0,
        Path::new("out.mp4"),
        &opts,
    )
    .unwrap();

    assert!(plan.audio.voice_track.is_none());
    assert!(!plan.filter_complex.contains("[1:a]"));
    assert!(plan.filter_complex.contains("volume=0.20"));
    assert!(plan.filter_complex.contains("[aorig]anull[aout]"));
    assert!(plan.notes.iter().any(|note| note.contains("Chưa có track")));
}

#[test]
fn canvas_ba_che_do_deu_co_trong_plan() {
    let project = project_with(demo_segments(), 30.0);
    for mode in [
        CanvasMode::Blur,
        CanvasMode::Crop(Focus::center()),
        CanvasMode::Split(Focus::center()),
    ] {
        let opts = DubShortOptions {
            canvas: mode,
            ..options()
        };
        let plan = build_dub_short_plan(
            &project,
            &DubShortSource::new("source.mp4", 1920, 1080),
            0.0,
            30.0,
            Path::new("out.mp4"),
            &opts,
        )
        .unwrap();
        assert!(plan.filter_complex.contains("[vcanvas]"), "{mode:?}");
        assert!(plan.filter_complex.contains("[vout]"), "{mode:?}");
    }
}

#[test]
fn cua_so_khong_hop_le_bao_loi() {
    let project = project_with(demo_segments(), 30.0);
    let long_project = project_with(demo_segments(), 300.0);
    let source = DubShortSource::new("source.mp4", 1920, 1080);

    assert!(build_dub_short_plan(
        &project,
        &source,
        10.0,
        10.0,
        Path::new("out.mp4"),
        &options()
    )
    .is_err());
    assert!(build_dub_short_plan(
        &project,
        &source,
        31.0,
        32.0,
        Path::new("out.mp4"),
        &options()
    )
    .is_err());
    assert!(build_dub_short_plan(
        &long_project,
        &source,
        0.0,
        181.0,
        Path::new("out.mp4"),
        &options()
    )
    .is_err());
    assert!(build_dub_short_plan(
        &project,
        &DubShortSource::new("source.mp4", 0, 1080),
        0.0,
        10.0,
        Path::new("out.mp4"),
        &options()
    )
    .is_err());
}

#[test]
fn render_plan_va_options_dung_du_lieu() {
    let project = project_with(demo_segments(), 30.0);
    let plan = build_dub_short_plan(
        &project,
        &DubShortSource::new("source.mp4", 1920, 1080),
        5.0,
        20.0,
        Path::new("out.mp4"),
        &options(),
    )
    .unwrap();

    let render = plan.to_render_plan();
    assert_eq!(render.inputs, plan.inputs);
    assert_eq!(render.output, Path::new("out.mp4"));
    assert_eq!(render.duration_sec, 15.0);
    assert_eq!(render.filter_complex, plan.filter_complex);
    let options = plan.render_options();
    assert_eq!(options.duration_sec, 15.0);
    assert_eq!(options.start_sec, 0.0);
    assert_eq!(options.fps, 30);
}
