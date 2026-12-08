//! TSK-SHORTS-06 — lệnh backend cho engine Shorts + huỷ + manifest.
//!
//! Lõi [`build_shorts_in`] không cần `AppHandle` để test được bằng thư mục tạm.
//! Lệnh Tauri chỉ bọc mỏng: tạo run_id, phát `shorts:progress`, `shorts:done`,
//! `shorts:error`, và cho huỷ qua [`shorts_cancel`].

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use super::batch::{self, BatchInput, BatchOptions, BatchResult};
use super::caption::CaptionCue;
use super::overlay::OverlayOptions;
use super::plan::{self, CanvasInput, CaptionInput};
use super::render::RenderOptions;
use super::select::ClipWindow;

/// Sự kiện tiến trình.
pub const EVENT_PROGRESS: &str = "shorts:progress";
/// Sự kiện xong.
pub const EVENT_DONE: &str = "shorts:done";
/// Sự kiện lỗi.
pub const EVENT_ERROR: &str = "shorts:error";

/// Yêu cầu render Shorts từ UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortsBuildRequest {
    pub source: String,
    #[serde(default)]
    pub source_width: u32,
    #[serde(default)]
    pub source_height: u32,
    pub windows: Vec<ClipWindow>,
    pub output_dir: String,
    #[serde(default)]
    pub work_dir: Option<String>,
    #[serde(default)]
    pub canvas: CanvasInput,
    #[serde(default)]
    pub captions: Vec<CaptionInput>,
    #[serde(default = "default_preset")]
    pub caption_preset: String,
    #[serde(default)]
    pub hook_text: String,
    #[serde(default = "default_true")]
    pub show_progress: bool,
    #[serde(default)]
    pub render_preset: Option<String>,
}

fn default_preset() -> String {
    "pop-amber".to_string()
}

fn default_true() -> bool {
    true
}

/// Lõi render: test được, không cần app; `emit` nhận `(stage, percent, message)`.
pub fn build_shorts_in(
    request: &ShortsBuildRequest,
    cancel: &AtomicBool,
    emit: &mut dyn FnMut(&str, u32, String),
) -> Result<BatchResult, String> {
    let source = Path::new(&request.source);
    if !source.is_file() {
        return Err(format!("không thấy video nguồn: {}", source.display()));
    }
    if request.output_dir.trim().is_empty() {
        return Err("chưa chọn thư mục đầu ra".to_string());
    }
    let (width, height) = if request.source_width >= 2 && request.source_height >= 2 {
        (request.source_width, request.source_height)
    } else {
        let info = crate::dubbing::preview::probe_media_info(source)
            .ok_or_else(|| format!("không đọc được kích thước video: {}", source.display()))?;
        (info.width, info.height)
    };

    let captions: Vec<CaptionCue> = request
        .captions
        .iter()
        .map(CaptionCue::from)
        .collect();
    let overlay = OverlayOptions {
        hook_text: request.hook_text.clone(),
        hook_secs: super::overlay::HOOK_SECS,
        show_progress: request.show_progress,
        logo: None,
    };
    let work_dir = request
        .work_dir
        .as_ref()
        .map(|path| Path::new(path).to_path_buf())
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("sublix-shorts-{}", unique_suffix()))
        });
    let options = BatchOptions {
        canvas: request.canvas.clone(),
        captions,
        caption_preset: plan::preset_from_str(&request.caption_preset),
        overlay,
        render: RenderOptions {
            preset: request
                .render_preset
                .clone()
                .unwrap_or_else(|| "medium".to_string()),
            crf: 19,
            ..RenderOptions::default()
        },
    };
    batch::render_batch(
        &BatchInput {
            source: source.to_path_buf(),
            source_width: width,
            source_height: height,
            windows: request.windows.clone(),
            output_dir: Path::new(&request.output_dir).to_path_buf(),
            work_dir,
            options,
        },
        cancel,
        emit,
    )
}

/// Payload `shorts:progress`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortsProgressEvent {
    pub run_id: String,
    pub stage: String,
    pub percent: u32,
    pub message: String,
}

/// Payload `shorts:done`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortsDoneEvent {
    pub run_id: String,
    pub manifest_path: String,
    pub clips: usize,
}

/// Payload `shorts:error`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortsErrorEvent {
    pub run_id: String,
    pub message: String,
}

fn runs() -> &'static Mutex<HashMap<String, Arc<AtomicBool>>> {
    static RUNS: OnceLock<Mutex<HashMap<String, Arc<AtomicBool>>>> = OnceLock::new();
    RUNS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn unique_suffix() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

fn new_run_id() -> String {
    format!("shorts-{}", unique_suffix())
}

/// Lệnh Tauri: render Shorts chạy nền, trả `run_id`.
#[tauri::command]
pub async fn shorts_build(app: AppHandle, request: ShortsBuildRequest) -> Result<String, String> {
    let run_id = new_run_id();
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut map = runs()
            .lock()
            .map_err(|_| "bảng run Shorts bị khoá".to_string())?;
        map.insert(run_id.clone(), Arc::clone(&cancel));
    }

    let task_run_id = run_id.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut emit = |stage: &str, percent: u32, message: String| {
            let _ = app.emit(
                EVENT_PROGRESS,
                ShortsProgressEvent {
                    run_id: task_run_id.clone(),
                    stage: stage.to_string(),
                    percent,
                    message,
                },
            );
        };
        match build_shorts_in(&request, &cancel, &mut emit) {
            Ok(result) => {
                let _ = app.emit(
                    EVENT_DONE,
                    ShortsDoneEvent {
                        run_id: task_run_id.clone(),
                        manifest_path: result.manifest_path.to_string_lossy().to_string(),
                        clips: result.manifest.clips.len(),
                    },
                );
            }
            Err(message) => {
                let _ = app.emit(
                    EVENT_ERROR,
                    ShortsErrorEvent {
                        run_id: task_run_id.clone(),
                        message: message.clone(),
                    },
                );
                tracing::warn!("shorts: render lỗi ({message})");
            }
        }
        if let Ok(mut map) = runs().lock() {
            map.remove(&task_run_id);
        }
    });
    Ok(run_id)
}

/// Huỷ lượt render đang chạy (giết ffmpeg của chính lượt đó).
#[tauri::command]
pub fn shorts_cancel(run_id: String) {
    if let Ok(map) = runs().lock() {
        if let Some(cancel) = map.get(&run_id) {
            cancel.store(true, Ordering::SeqCst);
            tracing::info!("shorts: yêu cầu huỷ lượt {run_id}");
        }
    }
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod shorts_build_tests;

#[cfg(test)]
#[path = "build_real_tests.rs"]
mod shorts_build_real_tests;
