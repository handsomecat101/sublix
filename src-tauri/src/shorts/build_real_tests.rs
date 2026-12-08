//! Test thật cho `shorts/commands.rs` (TSK-SHORTS-06).

use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::{build_shorts_in, ShortsBuildRequest};
use crate::shorts::plan::{CanvasInput, CaptionInput};
use crate::shorts::select::ClipWindow;

fn window(start: f64, end: f64, score: f64) -> ClipWindow {
    ClipWindow {
        source_idx: 0,
        start,
        end,
        score,
        cutscene_score: 0.8,
        dialogue_ratio: 0.6,
        cut_count: 12,
        silence_ratio: 0.1,
        reasons: vec!["test".to_string()],
    }
}

fn unique_suffix() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

fn make_source(ffmpeg: &Path, path: &Path, secs: u32) -> Result<(), String> {
    let status = Command::new(ffmpeg)
        .arg("-y")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-f")
        .arg("lavfi")
        .arg("-i")
        .arg(format!("testsrc2=size=1280x720:rate=30:duration={secs}"))
        .arg("-f")
        .arg("lavfi")
        .arg("-i")
        .arg(format!("sine=frequency=440:sample_rate=48000:duration={secs}"))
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

#[test]
#[ignore = "chạy thật bằng: cargo test --lib shorts_build -- --ignored --nocapture"]
fn shorts_build_that() {
    let ffmpeg = crate::dubbing::find_ffmpeg();
    let dir = std::env::temp_dir().join(format!("sublix-shorts-build-{}", unique_suffix()));
    std::fs::create_dir_all(&dir).expect("tạo thư mục tạm");
    let source = dir.join("source_60s.mp4");
    make_source(&ffmpeg, &source, 60).expect("tạo nguồn 60s");
    let info = crate::dubbing::preview::probe_media_info(&source).expect("probe nguồn");

    let output_dir = dir.join("out");
    let work_dir = dir.join("work");
    let request = ShortsBuildRequest {
        source: source.to_string_lossy().to_string(),
        source_width: info.width,
        source_height: info.height,
        windows: vec![window(2.0, 17.0, 0.9), window(20.0, 35.0, 0.8)],
        output_dir: output_dir.to_string_lossy().to_string(),
        work_dir: Some(work_dir.to_string_lossy().to_string()),
        canvas: CanvasInput::default(),
        captions: vec![
            CaptionInput {
                start: 3.0,
                end: 8.0,
                text: "Phụ đề clip một".to_string(),
            },
            CaptionInput {
                start: 21.0,
                end: 26.0,
                text: "Phụ đề clip hai".to_string(),
            },
        ],
        caption_preset: "pop-amber".to_string(),
        hook_text: "HOOK TEST".to_string(),
        show_progress: true,
        render_preset: Some("veryfast".to_string()),
    };
    let cancel = AtomicBool::new(false);
    let mut stages: Vec<String> = Vec::new();
    let result = build_shorts_in(&request, &cancel, &mut |stage, _percent, message| {
        stages.push(format!("{stage}:{message}"));
    })
    .expect("render 2 clip");
    assert_eq!(result.manifest.clips.len(), 2);
    assert!(result.manifest_path.is_file());
    assert!(stages.iter().any(|s| s.starts_with("render:")));
    for clip in &result.manifest.clips {
        let path = Path::new(&clip.file);
        assert!(path.is_file(), "clip bị xoá dù QA lỗi: {}", clip.file);
        let out = crate::dubbing::preview::probe_media_info(path).expect("probe output");
        assert_eq!((out.width, out.height), (1080, 1920));
        assert!((14.5..=15.5).contains(&out.duration_s), "duration={}", out.duration_s);
        assert!(!out.audio_codec.is_empty());
        let qa = clip.qa.as_ref().expect("manifest phải có kết quả QA");
        assert_eq!((qa.info.width, qa.info.height), (1080, 1920));
        assert!(qa.info.min_luma.is_some(), "QA chưa đọc được khung");
        println!(
            "clip {}: {}x{} {:.2}s {} {} -> {} | QA ok={} errors={:?}",
            clip.index,
            out.width,
            out.height,
            out.duration_s,
            out.video_codec,
            out.audio_codec,
            clip.file,
            qa.ok,
            qa.errors
        );
    }
    println!("MANIFEST: {}", result.manifest_path.display());

    // Huỷ giữa chừng: clip 45 giây, đặt cờ sau 50 ms.
    let cancel_dir = dir.join("cancel_out");
    let cancel_work = dir.join("cancel_work");
    let long = ShortsBuildRequest {
        windows: vec![window(5.0, 50.0, 0.7)],
        output_dir: cancel_dir.to_string_lossy().to_string(),
        work_dir: Some(cancel_work.to_string_lossy().to_string()),
        ..request.clone()
    };
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let setter = Arc::clone(&cancel_flag);
    let handle = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(50));
        setter.store(true, Ordering::SeqCst);
    });
    let cancelled = build_shorts_in(&long, &cancel_flag, &mut |_s, _p, _m| {});
    let _ = handle.join();
    let message = cancelled.expect_err("lượt dài phải bị huỷ");
    assert!(
        message.contains("huỷ") || message.contains("hủy"),
        "thông báo huỷ lạ: {message}"
    );
    println!("CANCEL: {message}");
    println!("DIR: {}", dir.display());
}
