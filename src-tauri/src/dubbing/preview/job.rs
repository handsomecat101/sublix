//! Job manager transcode preview: nền, huỷ được, single-flight, có cache.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use tracing::info;

use super::cache::{cache_key_string, preview_cache_key, preview_output_path};
use super::media::cancel_all_flights;
use super::process::cancel_current_preview_child;
use super::transcode::run_transcode_job;

/// Trạng thái job transcode (payload cho frontend).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscodeProgress {
    /// "running" | "done" | "cancelled" | "error"
    pub state: String,
    /// 0.0 ..= 100.0
    pub percent: f32,
    pub input_path: String,
    pub output_path: Option<String>,
}

pub(super) struct TranscodeJob {
    pub(super) id: u64,
    pub(super) key: String,
    pub(super) input_path: String,
    pub(super) output_path: Option<String>,
    pub(super) state: String,
    pub(super) percent: f32,
    pub(super) pid: u32,
    pub(super) cancel: Arc<AtomicBool>,
}

static JOB_ID_SEQ: AtomicU64 = AtomicU64::new(1);
static JOB: LazyLock<Mutex<Option<TranscodeJob>>> = LazyLock::new(|| Mutex::new(None));
/// Số job transcode đang chạy (để chờ job cũ thoát trước khi spawn job mới).
static RUNNING_JOBS: AtomicU64 = AtomicU64::new(0);

/// Bắt đầu (hoặc tái sử dụng) 1 job transcode preview. Trả về đường dẫn output.
///
/// - File output đã tồn tại ⇒ **cache hit**, KHÔNG spawn ffmpeg.
/// - Job đang chạy cho **cùng** key ⇒ single-flight, trả cùng đường dẫn.
/// - Job đang chạy cho **key khác** ⇒ huỷ job cũ (kill tiến trình con) rồi mới chạy.
pub fn start_transcode(input_path: &str) -> Result<String, String> {
    let input = Path::new(input_path);
    if !input.exists() {
        return Err(format!("Input file not found: {input_path}"));
    }
    let (key_path, size, mtime) = preview_cache_key(input)
        .ok_or_else(|| format!("Không đọc được metadata file: {input_path}"))?;
    let key = cache_key_string(&key_path, size, mtime);
    let out_path = preview_output_path(input, size, mtime);
    let out_str = out_path.to_string_lossy().to_string();

    // 1) CACHE HIT — file output đã tồn tại (size > 0) ⇒ không spawn ffmpeg.
    if let Ok(meta) = fs::metadata(&out_path) {
        if meta.len() > 0 {
            info!("[preview] cache hit: {out_str}");
            // Nếu đang có job cho file KHÁC ⇒ huỷ nó (không để 2 ffmpeg chạy song song).
            if let Ok(mut guard) = JOB.lock() {
                if let Some(job) = guard.as_mut() {
                    if job.key != key && job.state == "running" {
                        cancel_job(job);
                    }
                }
            }
            mark_job_done(&key, input_path, &out_str);
            return Ok(out_str);
        }
    }

    // 2) SINGLE-FLIGHT / huỷ job khác.
    {
        let mut guard = JOB
            .lock()
            .map_err(|_| "[preview] job lock poisoned".to_string())?;
        if let Some(job) = guard.as_mut() {
            if job.key == key {
                info!("[preview] single-flight: job đang chạy cho cùng file");
                return Ok(out_str);
            }
            cancel_job(job);
        }
    }
    // Chờ job cũ thoát (ngắn) để không chạy 2 ffmpeg cùng lúc trên máy.
    wait_no_running_jobs(Duration::from_secs(5));

    // 3) Đăng ký job mới + chạy nền.
    let id = JOB_ID_SEQ.fetch_add(1, Ordering::SeqCst);
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut guard = JOB
            .lock()
            .map_err(|_| "[preview] job lock poisoned".to_string())?;
        *guard = Some(TranscodeJob {
            id,
            key: key.clone(),
            input_path: input_path.to_string(),
            output_path: Some(out_str.clone()),
            state: "running".to_string(),
            percent: 0.0,
            pid: 0,
            cancel: cancel.clone(),
        });
    }

    let input_owned = input.to_path_buf();
    let out_owned = out_path.clone();
    std::thread::Builder::new()
        .name("sublix-transcode".to_string())
        .spawn(move || run_transcode_job(id, input_owned, out_owned, cancel))
        .map_err(|e| format!("Không spawn được thread transcode: {e}"))?;

    Ok(out_str)
}

/// Chờ job transcode hiện tại kết thúc; trả đường dẫn output khi "done".
pub fn wait_for_transcode(timeout: Duration) -> Result<String, String> {
    let start = Instant::now();
    loop {
        let snapshot = {
            let guard = JOB
                .lock()
                .map_err(|_| "[preview] job lock poisoned".to_string())?;
            guard.as_ref().map(|j| (j.state.clone(), j.output_path.clone()))
        };
        match snapshot {
            Some((state, out)) if state != "running" => {
                return match state.as_str() {
                    "done" => out.ok_or_else(|| "[preview] job xong nhưng thiếu file output".to_string()),
                    "cancelled" => Err("[preview] Transcode đã bị huỷ".to_string()),
                    other => Err(format!("[preview] Transcode thất bại (state={other})")),
                };
            }
            Some(_) => {}
            None => return Err("[preview] Không có job transcode nào".to_string()),
        }
        if start.elapsed() > timeout {
            return Err("[preview] Transcode quá thời gian cho phép".to_string());
        }
        std::thread::sleep(Duration::from_millis(120));
    }
}

/// Huỷ job transcode preview đang chạy (và tiến trình trích xuất media).
pub fn cancel_transcode() -> bool {
    let mut cancelled = false;
    if let Ok(mut guard) = JOB.lock() {
        if let Some(job) = guard.as_mut() {
            if job.state == "running" {
                cancel_job(job);
                cancelled = true;
            }
        }
    }
    if cancel_current_preview_child() {
        cancelled = true;
    }
    cancel_all_flights();
    if cancelled {
        info!("[preview] Đã huỷ job preview");
    }
    cancelled
}

/// Trạng thái job transcode hiện tại (None nếu chưa có job nào).
pub fn transcode_progress() -> Option<TranscodeProgress> {
    let guard = JOB.lock().ok()?;
    let job = guard.as_ref()?;
    Some(TranscodeProgress {
        state: job.state.clone(),
        percent: job.percent,
        input_path: job.input_path.clone(),
        output_path: job.output_path.clone(),
    })
}

fn cancel_job(job: &mut TranscodeJob) {
    job.cancel.store(true, Ordering::SeqCst);
    if job.pid > 0 {
        super::process::kill_pid_tree(job.pid);
    }
    job.state = "cancelled".to_string();
}

fn mark_job_done(key: &str, input_path: &str, output_path: &str) {
    if let Ok(mut guard) = JOB.lock() {
        *guard = Some(TranscodeJob {
            id: JOB_ID_SEQ.fetch_add(1, Ordering::SeqCst),
            key: key.to_string(),
            input_path: input_path.to_string(),
            output_path: Some(output_path.to_string()),
            state: "done".to_string(),
            percent: 100.0,
            pid: 0,
            cancel: Arc::new(AtomicBool::new(false)),
        });
    }
}

/// Cập nhật job nếu `id` vẫn là job hiện hành (tránh job cũ ghi đè job mới).
pub(super) fn update_job<F: FnOnce(&mut TranscodeJob)>(id: u64, f: F) {
    if let Ok(mut guard) = JOB.lock() {
        if let Some(job) = guard.as_mut() {
            if job.id == id {
                f(job);
            }
        }
    }
}

fn wait_no_running_jobs(timeout: Duration) {
    let start = Instant::now();
    while RUNNING_JOBS.load(Ordering::SeqCst) > 0 && start.elapsed() < timeout {
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Tăng/giảm bộ đếm job đang chạy (transcode runner giữ cân bằng).
pub(super) fn running_job_started() {
    RUNNING_JOBS.fetch_add(1, Ordering::SeqCst);
}

pub(super) fn running_job_finished() {
    RUNNING_JOBS.fetch_sub(1, Ordering::SeqCst);
}
