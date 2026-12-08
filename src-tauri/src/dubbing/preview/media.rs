//! Media preview (peaks + filmstrip): cache LRU + single-flight.

use anyhow::Result;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, LazyLock, Mutex};
use std::time::{Duration, Instant};
use tracing::info;

use crate::dubbing::MediaPreviewPayload;
use super::cache::{cache_key_string, preview_cache_key};
use super::media_extract::compute_media_preview;

/// Số entry tối đa của cache media-preview (LRU).
const MEDIA_PREVIEW_CACHE_MAX: usize = 8;

struct Inflight {
    result: Mutex<Option<Result<MediaPreviewPayload, String>>>,
    cv: Condvar,
    cancel: Arc<AtomicBool>,
}

static MEDIA_CACHE: LazyLock<Mutex<Vec<(String, MediaPreviewPayload)>>> =
    LazyLock::new(|| Mutex::new(Vec::new()));
static MEDIA_INFLIGHT: LazyLock<Mutex<HashMap<String, Arc<Inflight>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Trích xuất peaks + filmstrip, có cache LRU + single-flight.
///
/// `duration_sec = None` ⇒ tự probe duration ⇒ trả về **cả** peaks **và**
/// filmstrip trong **1 lần gọi** (trước đây lần 1 không có filmstrip, lần 2 phải
/// chạy lại ⇒ giải mã audio 2 lần).
pub fn extract_media_preview_cached(
    input_path: &str,
    duration_sec: Option<f64>,
) -> Result<MediaPreviewPayload> {
    let input = Path::new(input_path);
    if !input.exists() {
        return Err(anyhow::anyhow!("File không tồn tại: {}", input_path));
    }
    let (key_path, size, mtime) = preview_cache_key(input)
        .ok_or_else(|| anyhow::anyhow!("Không đọc được metadata file: {}", input_path))?;
    let key = cache_key_string(&key_path, size, mtime);

    // 1) Cache hit (LRU 8 entry).
    if let Some(payload) = cache_get(&key) {
        info!("[preview] media preview cache hit: {key}");
        return Ok(payload);
    }

    // 2) Single-flight: cùng key đang chạy ⇒ chờ, KHÔNG spawn thêm bộ ffmpeg.
    let (flight, owner) = {
        // `unwrap_or_else(|e| e.into_inner())` thay cho `?`: không panic khi lock
        // bị poisoned (production code không dùng `unwrap()`).
        let mut map = MEDIA_INFLIGHT.lock().unwrap_or_else(|e| e.into_inner());
        match map.get(&key) {
            Some(existing) => (existing.clone(), false),
            None => {
                // File mới ⇒ huỷ job preview cũ (không chạy 2 bộ ffmpeg song song).
                for (other_key, other) in map.iter() {
                    if other_key != &key {
                        other.cancel.store(true, Ordering::SeqCst);
                    }
                }
                let created = Arc::new(Inflight {
                    result: Mutex::new(None),
                    cv: Condvar::new(),
                    cancel: Arc::new(AtomicBool::new(false)),
                });
                map.insert(key.clone(), created.clone());
                (created, true)
            }
        }
    };

    if !owner {
        let deadline = Instant::now() + Duration::from_secs(180);
        let mut guard = flight.result.lock().unwrap_or_else(|e| e.into_inner());
        while guard.is_none() {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            let wait_for = remaining.min(Duration::from_millis(500));
            match flight.cv.wait_timeout(guard, wait_for) {
                Ok((g, _)) => guard = g,
                Err(poisoned) => {
                    guard = poisoned.into_inner().0;
                    break;
                }
            }
        }
        return match guard.as_ref() {
            Some(Ok(payload)) => Ok(payload.clone()),
            Some(Err(err)) => Err(anyhow::anyhow!("{err}")),
            None => Ok(MediaPreviewPayload {
                peaks: Vec::new(),
                filmstrip_thumbs: Vec::new(),
            }),
        };
    }

    // 3) Chủ job: chạy việc nặng.
    let outcome = compute_media_preview(&key, input, duration_sec, &flight.cancel);
    {
        let mut guard = flight.result.lock().unwrap_or_else(|e| e.into_inner());
        *guard = Some(outcome.clone());
    }
    flight.cv.notify_all();
    if let Ok(mut map) = MEDIA_INFLIGHT.lock() {
        map.remove(&key);
    }
    outcome.map_err(|e| anyhow::anyhow!("{e}"))
}

fn cache_get(key: &str) -> Option<MediaPreviewPayload> {
    let mut cache = MEDIA_CACHE.lock().ok()?;
    let index = cache.iter().position(|(k, _)| k == key)?;
    let entry = cache.remove(index);
    let payload = entry.1.clone();
    cache.push(entry);
    Some(payload)
}

pub(super) fn cache_put(key: &str, payload: MediaPreviewPayload) {
    if let Ok(mut cache) = MEDIA_CACHE.lock() {
        cache.retain(|(k, _)| k != key);
        cache.push((key.to_string(), payload));
        while cache.len() > MEDIA_PREVIEW_CACHE_MAX {
            cache.remove(0);
        }
    }
}

/// Bật cờ huỷ cho mọi lượt trích xuất media đang chạy.
pub(super) fn cancel_all_flights() {
    if let Ok(map) = MEDIA_INFLIGHT.lock() {
        for flight in map.values() {
            flight.cancel.store(true, Ordering::SeqCst);
        }
    }
}
