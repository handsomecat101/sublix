//! Cache key + đường dẫn output của bản xem trước.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Tên folder cache preview trong `%TEMP%`.
pub const PREVIEW_DIR_NAME: &str = "sublix_preview";

/// Cache key = (đường dẫn, size, mtime). `None` khi đọc metadata lỗi.
pub fn preview_cache_key(path: &Path) -> Option<(String, u64, u64)> {
    let meta = fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Some((path.to_string_lossy().to_string(), meta.len(), mtime))
}

/// Khoá cache dạng chuỗi để so sánh nhanh.
pub fn cache_key_string(path: &str, size: u64, mtime: u64) -> String {
    format!("{path}|{size}|{mtime}")
}

/// Tên file output **có cache** (KHÔNG nonce): `{stem}_{size}_{mtime}.mp4`.
pub fn preview_output_path(path: &Path, size: u64, mtime: u64) -> PathBuf {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("preview")
        .chars()
        .take(32)
        .collect::<String>();
    std::env::temp_dir()
        .join(PREVIEW_DIR_NAME)
        .join(format!("{stem}_{size}_{mtime}.mp4"))
}
