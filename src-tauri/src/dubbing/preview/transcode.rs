//! Điều phối job transcode: probe → chọn chiến lược → thử từng phương án.

use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tracing::{error, info, warn};

use super::args::transcode_arg_variants;
use super::ffmpeg::run_ffmpeg_transcode;
use super::gpu::gpu_encoder_available;
use super::job::{running_job_finished, running_job_started, update_job};
use super::probe::{probe_media_info, MediaInfo};
use super::strategy::{
    available_cores, choose_strategy_for_file, cpu_thread_budget, TranscodeStrategy,
};

pub(super) fn run_transcode_job(
    id: u64,
    input: PathBuf,
    out: PathBuf,
    cancel: Arc<AtomicBool>,
) {
    running_job_started();
    let result = transcode_inner(id, &input, &out, &cancel);
    match result {
        Ok(final_path) => {
            info!("[preview] transcode xong: {final_path}");
            update_job(id, |job| {
                job.state = "done".to_string();
                job.percent = 100.0;
                job.output_path = Some(final_path);
                job.pid = 0;
            });
        }
        Err(err) => {
            if cancel.load(Ordering::SeqCst) {
                info!("[preview] transcode đã bị huỷ");
                update_job(id, |job| {
                    job.state = "cancelled".to_string();
                    job.pid = 0;
                });
            } else {
                error!("[preview] transcode thất bại: {err}");
                update_job(id, |job| {
                    job.state = "error".to_string();
                    job.pid = 0;
                });
            }
        }
    }
    running_job_finished();
}

fn transcode_inner(
    id: u64,
    input: &Path,
    out: &Path,
    cancel: &Arc<AtomicBool>,
) -> Result<String> {
    let ext = input
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_string();
    let probed = probe_media_info(input);
    let probe_failed = probed.is_none();
    let info = probed.unwrap_or_else(|| {
        warn!(
            "[preview] ffprobe không đọc được {} ⇒ dùng mặc định",
            input.display()
        );
        MediaInfo {
            duration_s: 0.0,
            width: 0,
            height: 0,
            video_codec: String::new(),
            audio_codec: String::new(),
            container_ext: String::new(),
        }
    });
    let gpu = gpu_encoder_available();
    let mut strategy = choose_strategy_for_file(&info, &ext, gpu.is_some());
    if probe_failed {
        // Probe lỗi ⇒ không biết codec: ưu tiên GPU (nhanh), fallback CPU.
        strategy = if gpu.is_some() {
            TranscodeStrategy::GpuEncode
        } else {
            TranscodeStrategy::CpuEncodeBounded
        };
    }

    if strategy == TranscodeStrategy::NotNeeded {
        // WebView2 phát được native ⇒ KHÔNG transcode (tiết kiệm 6–13 phút GPU).
        let native = input.to_string_lossy().to_string();
        info!("[preview] không cần transcode (phát native): {native}");
        return Ok(native);
    }

    if let Some(parent) = out.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let threads = cpu_thread_budget(available_cores());
    let variants = transcode_arg_variants(strategy, &info, input, out, threads, gpu);
    if variants.is_empty() {
        anyhow::bail!("Không có phương án encode nào khả dụng cho {}", input.display());
    }

    // Thử từng phương án theo thứ tự ưu tiên, dừng khi cái nào thành công.
    let mut last_err: Option<anyhow::Error> = None;
    for (idx, args) in variants.iter().enumerate() {
        match run_ffmpeg_transcode(id, args, out, info.duration_s, cancel) {
            Ok(()) => return Ok(out.to_string_lossy().to_string()),
            Err(err) => {
                if cancel.load(Ordering::SeqCst) {
                    return Err(err);
                }
                warn!(
                    "[preview] phương án {}/{} thất bại: {err:#} ⇒ thử phương án tiếp theo",
                    idx + 1,
                    variants.len()
                );
                last_err = Some(err);
            }
        }
    }
    Err(last_err.unwrap_or_else(|| anyhow::anyhow!("Transcode thất bại")))
}
