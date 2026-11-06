//! Sublix Multi-Platform Video Downloader Module
//! Reuses proven extractor flags, platform regex, format selectors, and progress parsing
//! from hermes-downloader.
//! Ported from hermes-downloader (MIT, © Hermes Agent).

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use tauri::{AppHandle, Emitter, Manager};
use tracing::{info, warn};

pub mod batch;
pub mod capture;
pub mod capture_rules;
pub mod progress;
pub mod reup;

#[cfg(test)]
#[path = "reup_tests.rs"]
mod reup_tests;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

// R2-08.1: Windows Job Object types + functions for KILL_ON_JOB_CLOSE so any
// spawned yt-dlp / ffmpeg subprocess is guaranteed to die when our process
// (or its last Job handle) goes away. Non-Windows builds get a stub.
#[cfg(windows)]
use windows::Win32::Foundation::CloseHandle;
#[cfg(windows)]
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
    SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
#[cfg(windows)]
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_SET_QUOTA, PROCESS_TERMINATE,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoInfo {
    pub id: String,
    pub title: String,
    pub uploader: Option<String>,
    pub duration: Option<f64>,
    pub thumbnail: Option<String>,
    pub platform: String,
    pub url: String,
    pub description: Option<String>,
    /// Approximate total size in bytes (from yt-dlp `filesize_approx` /
    /// `filesize`). `None` when yt-dlp cannot estimate (live streams etc.).
    /// Used by the UI to warn about disk space (BUG-051).
    pub filesize_approx: Option<u64>,
    /// Luồng trực tiếp: tải sẽ không tự kết thúc, UI phải cảnh báo.
    #[serde(default)]
    pub is_live: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadRequest {
    pub id: String,
    pub url: String,
    pub format: String, // "1080p" | "720p" | "480p" | "360p" | "audio-mp3" | "audio-m4a" | "max"
    pub browser_cookies: Option<String>, // "edge" | "chrome" | "firefox" | "none"
    /// Optional path to a Netscape-format `cookies.txt`. Used as a fallback
    /// when `--cookies-from-browser` fails (BUG-057).
    #[serde(default)]
    pub cookies_file: Option<String>,
    pub extract_subtitles: bool,
    pub subtitle_langs: Option<Vec<String>>,
    /// TSK-FEAT-DL-PLATFORMS-REUP: tùy chọn reup (metadata .info.txt,
    /// download-archive, thumbnail, cắt đoạn). `Option` + `default` để payload
    /// cũ (thiếu field) hoặc gửi `null` đều chạy y như trước.
    #[serde(default)]
    pub reup: Option<reup::ReupOptions>,
    /// TSK-DL-CAPTURE: trang gốc của link bắt được, gửi kèm làm `--referer`.
    #[serde(default)]
    pub referer: Option<String>,
    /// TSK-DL-CAPTURE: tiêu đề trang, dùng đặt tên file thay cho `index.m3u8`.
    #[serde(default)]
    pub title_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadProgressPayload {
    pub id: String,
    pub status: String, // "downloading" | "paused" | "completed" | "error" | "cancelled"
    pub percent: f32,
    pub speed: String,
    pub eta: String,
    pub size_text: String,
    pub filename: String,
    pub file_path: Option<String>,
    pub error: Option<String>,
    #[serde(default)]
    pub run_id: Option<u64>,
}

#[allow(dead_code)]
struct ActiveJob {
    pub pid: u32,
    pub run_id: u64,
    pub req: DownloadRequest,
    pub save_dir: PathBuf,
    pub last_file_path: Option<PathBuf>,
    /// Actual destination file path captured from yt-dlp's "Destination:" line.
    /// `cancel_download` only ever touches this single path (plus its `.part`
    /// and `.ytdl` siblings) — never scans the whole save_dir. (BUG-047)
    pub dest_path: Option<PathBuf>,
    /// R2-08.1: raw Win32 HANDLE to the Job Object that owns this child
    /// process. Stored as `isize` so the struct stays platform-neutral
    /// (non-Windows builds always carry `None`). `KILL_ON_JOB_CLOSE` is set on
    /// the job, so closing this handle on app exit drags the whole tree down.
    #[cfg(windows)]
    pub job_handle: Option<isize>,
    #[cfg(not(windows))]
    pub job_handle: Option<isize>,
}

static ACTIVE_JOBS: LazyLock<Mutex<HashMap<String, ActiveJob>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// R3-02: Monotonic run-generation counter for atomic job ownership and stale worker suppression.
static NEXT_RUN_ID: AtomicU64 = AtomicU64::new(1);

/// R3-01: RAII guard to ensure uncommitted placeholder slots (pid: 0) are stripped
/// from ACTIVE_JOBS if spawning or setup fails prematurely.
struct PlaceholderGuard {
    id: String,
    run_id: u64,
    committed: bool,
}

impl Drop for PlaceholderGuard {
    fn drop(&mut self) {
        if !self.committed {
            if let Ok(mut jobs) = ACTIVE_JOBS.lock() {
                if let Some(job) = jobs.get(&self.id) {
                    if job.run_id == self.run_id {
                        warn!("⚠️ Cleaning up uncommitted downloader placeholder for job {}", self.id);
                        jobs.remove(&self.id);
                    }
                }
            }
        }
    }
}

/// R3-03: Helper to detect if a failure on stderr is caused by authentication / cookie issues.
fn is_cookie_or_login_error(stderr: &str) -> bool {
    let lower = stderr.to_lowercase();
    lower.contains("sign in to confirm")
        || lower.contains("cookie") // v0.9.10: "Could not copy Chrome cookie database" (yt-dlp#7271)
        || lower.contains("dpapi") // v0.9.10: "Failed to decrypt with DPAPI" (yt-dlp#10927)
        || lower.contains("decrypt")
        || lower.contains("login")
        || lower.contains("403")
        || lower.contains("forbidden")
        || lower.contains("private video")
        || lower.contains("authenticate")
        || lower.contains("permission denied")
        || lower.contains("account")
        || lower.contains("blocked")
        || lower.contains("bot")
        || lower.contains("could not send cookie")
}

/// v0.9.2 (429 bug): detect a failure that only hit subtitle downloads
/// (YouTube rate limit) while the media itself downloaded fine. Such jobs
/// are reported as completed with a visible warning instead of an error —
/// the video is already on disk and must not be thrown away.
fn is_subtitle_only_failure(extract_subtitles: bool, stderr: &str, has_own_output: bool) -> bool {
    if !extract_subtitles || !has_own_output {
        return false;
    }
    let lower = stderr.to_lowercase();
    lower.contains("unable to download video subtitles")
        || (lower.contains("429") && lower.contains("subtitle"))
}

/// Extract a YouTube video id from a watch / short / embed URL.
/// Used only by `recover_output_file` — non-YouTube URLs return `None`.
fn extract_video_id(url: &str) -> Option<String> {
    let u = url.trim();
    let candidate = if let Some(rest) = u.split_once("v=").map(|(_, r)| r) {
        Some(rest)
    } else if let Some(rest) = u.split_once("youtu.be/").map(|(_, r)| r) {
        Some(rest)
    } else if let Some(rest) = u.split_once("/shorts/").map(|(_, r)| r) {
        Some(rest)
    } else {
        u.split_once("/embed/").map(|(_, r)| r)
    }?;
    let id: String = candidate
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(11)
        .collect();
    if id.is_empty() {
        None
    } else {
        Some(id)
    }
}

/// v0.9.3: ground-truth recovery when yt-dlp exits successfully but the
/// destination path printed to stdout cannot be found on disk — e.g. the
/// console code page corrupted the printed path (`C:` -> `C#`, dropped
/// fullwidth chars, seen intermittently on Windows). Scan this job's own
/// save dir for a media file whose name carries the video id (`[<id>]`).
/// An id match guarantees the right video — a leftover complete file for
/// the same id is exactly what yt-dlp itself would report as "already
/// downloaded" — so a neighbouring job's file can never be picked up
/// (BUG-046 rule). The newest match wins when several exist.
fn recover_output_file(save_dir: &Path, url: &str) -> Option<PathBuf> {
    let id = extract_video_id(url)?;
    let tag = format!("[{}]", id);
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for entry in fs::read_dir(save_dir).ok()?.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.contains(&tag) {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if !matches!(
            ext.as_str(),
            "mp4" | "mkv" | "webm" | "mp3" | "m4a" | "opus" | "ogg" | "flac" | "wav" | "mov" | "avi"
        ) {
            continue;
        }
        let modified = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        if best.as_ref().map(|(t, _)| *t < modified).unwrap_or(true) {
            best = Some((modified, path));
        }
    }
    best.map(|(_, p)| p)
}

/// Validate URL is a safe http(s) URL. yt-dlp accepts anything starting with `-`
/// as a flag, so passing user input directly is a shell-injection vector.
/// Reject anything that isn't a syntactically valid http(s) URL.
/// (BUG-044 fix)
fn is_valid_http_url(url: &str) -> bool {
    let trimmed = url.trim();
    if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
        return false;
    }
    // Reject `--`, `-x`, etc. sneaking in past the scheme check.
    // (scheme check above already guarantees it starts with http(s)://)
    // Also reject embedded NUL bytes (defense in depth).
    if trimmed.contains('\0') {
        return false;
    }
    // Require at least one dot in the host (basic sanity check)
    let after_scheme = trimmed
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or("");
    let host = after_scheme.split('/').next().unwrap_or("");
    if !host.contains('.') {
        return false;
    }
    true
}

/// Detect yt-dlp executable. Search order (R2-06 — corrected from BUG-054):
///   1. `$PATH` (via `where yt-dlp` on Windows / `which yt-dlp` elsewhere)
///   2. Same directory as the running `sublix.exe` (portable bundle)
///   3. User-configured absolute path (`user_path`) — LAST so the user can
///      override when neither PATH nor the bundled copy is right (e.g. dev
///      build pointing at a fork), but the user's machine default wins on a
///      vanilla install.
///
/// Hardcoded machine paths like `C:\Program Files\AI Automation\...`
/// are forbidden — they break every other machine and conflict with
/// `BUG-001`/`BUG-017`.
pub fn find_ytdlp(user_path: Option<&str>) -> Result<PathBuf> {
    // 0. Python user scripts directory (where pip install -U installs updated releases)
    #[cfg(windows)]
    if let Ok(appdata) = std::env::var("APPDATA") {
        for py_dir in &["Python313", "Python312", "Python311", "Python310"] {
            let p = PathBuf::from(&appdata)
                .join("Python")
                .join(py_dir)
                .join("Scripts")
                .join("yt-dlp.exe");
            if p.exists() {
                return Ok(p);
            }
        }
    }

    // 1. System PATH via `where` (Windows) or `which` fallback
    #[cfg(windows)]
    {
        if let Ok(output) = Command::new("where")
            .arg("yt-dlp")
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                if let Some(first_line) = stdout.lines().next() {
                    let p = PathBuf::from(first_line.trim());
                    if p.exists() {
                        return Ok(p);
                    }
                }
            }
        }
    }
    #[cfg(not(windows))]
    {
        if let Ok(output) = Command::new("which").arg("yt-dlp").output() {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                if let Some(first_line) = stdout.lines().next() {
                    let p = PathBuf::from(first_line.trim());
                    if p.exists() {
                        return Ok(p);
                    }
                }
            }
        }
    }

    // 2. Same dir as `sublix.exe` (portable bundle case)
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for name in &["yt-dlp.exe", "yt-dlp"] {
                let p = dir.join(name);
                if p.exists() {
                    return Ok(p);
                }
            }
        }
    }

    // 3. User-configured path (LAST — escape hatch for forks / dev builds)
    if let Some(p) = user_path.map(str::trim).filter(|s| !s.is_empty()) {
        let path = PathBuf::from(p);
        if path.exists() {
            return Ok(path);
        } else {
            return Err(anyhow::anyhow!(
                "Đường dẫn yt-dlp cấu hình thủ công không tồn tại: {}",
                path.display()
            ));
        }
    }

    // 4. Last-resort fallback — spawn by name, rely on PATH at exec time.
    Ok(PathBuf::from(if cfg!(windows) { "yt-dlp.exe" } else { "yt-dlp" }))
}

/// Locate a JavaScript runtime for yt-dlp to bypass YouTube's anti-bot
/// challenges. As of yt-dlp 2024.10+ every YouTube extraction needs a JS
/// runtime + a challenge solver script; if neither is present YouTube
/// downloads return `Requested format is not available` or
/// `n challenge solving failed` and silently produce zero bytes.
///
/// We look, in order:
///   1. `node` (most common — bundled with most dev machines, Node 18+ LTS)
///   2. `deno` (the runtime yt-dlp's docs recommend; small ~15 MB download)
///
/// Returns `(runtime_name, full_path)` suitable for yt-dlp's
/// `--js-runtimes <name>:<path>` argument, or `Ok(None)` if neither
/// is on the PATH. The user then needs to install Node.js / Deno.
pub fn find_js_runtime() -> Result<Option<(String, PathBuf)>> {
    #[cfg(windows)]
    fn lookup(name: &str, exe: &str) -> Option<PathBuf> {
        // `where` lists every match on PATH. We take the first one; that
        // matches yt-dlp's own behaviour (PATH order = precedence).
        let out = Command::new("where")
            .arg(name)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let first = String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()?
            .trim()
            .to_string();
        if first.is_empty() {
            return None;
        }
        let p = PathBuf::from(first.clone());
        // sanity: verify it actually exists (PATH can dangle)
        if p.exists() {
            Some(p)
        } else {
            // try the .exe variant on Windows in case PATH lookup returned bare name
            let p_exe = PathBuf::from(format!("{}{}", first, exe));
            if p_exe.exists() {
                Some(p_exe)
            } else {
                None
            }
        }
    }

    #[cfg(not(windows))]
    fn lookup(name: &str, _exe: &str) -> Option<PathBuf> {
        let out = Command::new("which").arg(name).output().ok()?;
        if !out.status.success() {
            return None;
        }
        let first = String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()?
            .trim()
            .to_string();
        let p = PathBuf::from(first);
        p.exists().then_some(p)
    }

    #[cfg(windows)]
    {
        for candidate in &[
            r"C:\Program Files\nodejs\node.exe",
            r"C:\Program Files (x86)\nodejs\node.exe",
        ] {
            let p = PathBuf::from(candidate);
            if p.exists() {
                return Ok(Some(("node".to_string(), p)));
            }
        }
    }

    let exe_suffix = if cfg!(windows) { ".exe" } else { "" };
    if let Some(p) = lookup("node", exe_suffix) {
        return Ok(Some(("node".to_string(), p)));
    }
    if let Some(p) = lookup("deno", exe_suffix) {
        return Ok(Some(("deno".to_string(), p)));
    }
    Ok(None)
}

/// Platform detector matching regex patterns from hermes-downloader.
/// BUG-058: match against the *host* of the parsed URL, not raw substring
/// search — otherwise `u.contains("x.com")` happily matches
/// `https://www.fox.com/some-clip`.
pub fn get_platform(url: &str) -> &'static str {
    let u = url.trim().to_lowercase();
    let host = url::Url::parse(&u)
        .ok()
        .and_then(|parsed| parsed.host_str().map(|h| h.to_lowercase()))
        .unwrap_or_default();

    // Exact host match (no substring search — `facebook.com` won't false-match
    // `evil-facebook.com.scam.io`).
    let host_matches = |domain: &str| host == domain || host.ends_with(&format!(".{domain}"));

    if host_matches("youtube.com") || host_matches("youtu.be") {
        return "youtube";
    }
    if host_matches("tiktok.com") {
        return "tiktok";
    }
    if host_matches("douyin.com") || host_matches("iesdouyin.com") {
        return "douyin";
    }
    if host_matches("bilibili.com") || host_matches("b23.tv") {
        return "bilibili";
    }
    // --- Nền tảng Trung Quốc (yt-dlp 2026.08.19) ---
    // Mỗi nền tảng dùng bộ mã phụ đề riêng — xem `subtitle_lang_patterns`.
    if host_matches("kuaishou.com") || host_matches("gifshow.com") {
        return "kuaishou";
    }
    if host_matches("xiaohongshu.com") || host_matches("xhslink.com") {
        return "xiaohongshu";
    }
    if host_matches("ixigua.com") {
        return "ixigua";
    }
    if host_matches("huya.com") {
        return "huya";
    }
    if host_matches("douyu.com") {
        return "douyu";
    }
    if host_matches("youku.com") {
        return "youku";
    }
    if host_matches("iqiyi.com") {
        return "iqiyi";
    }
    if host_matches("weibo.com") {
        return "weibo";
    }
    if host_matches("acfun.cn") {
        return "acfun";
    }
    if host_matches("cctv.com") {
        return "cctv";
    }
    if host_matches("v.qq.com") {
        return "vqq";
    }
    if host_matches("mgtv.com") {
        return "mgtv";
    }
    if host_matches("migu.cn") {
        return "migu";
    }
    if host_matches("nicovideo.jp") {
        return "niconico";
    }
    if host_matches("wppilot.com") {
        return "wppilot";
    }
    if host_matches("facebook.com") || host_matches("fb.watch") || host_matches("fb.com") {
        return "facebook";
    }
    if host_matches("twitter.com") || host_matches("x.com") {
        return "twitter";
    }
    if host_matches("instagram.com") {
        return "instagram";
    }
    if host_matches("vimeo.com") {
        return "vimeo";
    }
    if host_matches("soundcloud.com") {
        return "soundcloud";
    }
    if host_matches("reddit.com") {
        return "reddit";
    }
    if host_matches("twitch.tv") {
        return "twitch";
    }
    // --- Nền tảng reup (TSK-FEAT-DL-PLATFORMS-REUP) ---
    if host_matches("kick.com") {
        return "kick";
    }
    if host_matches("dailymotion.com") || host_matches("dai.ly") {
        return "dailymotion";
    }
    if host_matches("vk.com") || host_matches("vk.ru") || host_matches("vkvideo.ru") {
        return "vk";
    }
    if host_matches("pinterest.com") || host_matches("pin.it") {
        return "pinterest";
    }
    if host_matches("snapchat.com") {
        return "snapchat";
    }
    "generic_video"
}

/// Ngôn ngữ phụ đề mặc định — GIỮ NGUYÊN để không đổi hành vi luồng YouTube.
pub const DEFAULT_SUBTITLE_LANGS: [&str; 4] = ["vi", "en", "ja", "zh"];

/// yt-dlp so khớp `--sub-langs` bằng regex **FULLMATCH** + không phân biệt hoa
/// thường (`yt_dlp/utils/_utils.py:5340` → `re.compile(val, re.I).fullmatch`).
/// Nên mã "en" KHÔNG khớp track "en-US" của Bilibili, mã "zh" cũng không khớp
/// "zh-CN" / "zh-Hans" / "ai-zh" — nếu dùng chung `vi,en,ja,zh` thì yt-dlp báo
/// "There are no subtitles for the requested languages" và KHÔNG tải được gì.
///
/// Vì vậy mỗi nền tảng cần bộ pattern riêng:
/// - Nền tảng dùng mã có hậu tố vùng (Bilibili: `zh-CN`, `en-US`, `en-orig`,
///   `ai-zh`…) → mỗi mã người dùng chọn được mở rộng thêm `mã.*` (giữ luôn
///   mã gốc) + các pattern riêng của nền tảng.
/// - YouTube và mặc định → GIỮ NGUYÊN `vi,en,ja,zh` (không đổi hành vi cũ).
///
/// `requested` = danh sách mã user chọn (rỗng → dùng mặc định).
pub fn subtitle_lang_patterns(platform: &str, requested: &[String]) -> Vec<String> {
    let base: Vec<String> = if requested.is_empty() {
        DEFAULT_SUBTITLE_LANGS.iter().map(|s| s.to_string()).collect()
    } else {
        requested.to_vec()
    };
    let mut out: Vec<String> = Vec::new();
    let mut push = |p: String| {
        if !out.contains(&p) {
            out.push(p);
        }
    };
    match platform {
        // Bilibili: API trả mã `zh-CN`, `zh-Hans`, `zh-Hant`, `en-US`, `en-orig`
        // và phụ đề AI tự sinh `ai-zh` / `ai-en` (mã "ai-*" KHÔNG bắt đầu bằng
        // "zh"/"en" nên cần pattern riêng). Nguồn: yt-dlp extractor
        // bilibili.py:255 `_get_subtitles` + issue yt-dlp/yt-dlp#10526.
        //
        // MangoTV (芒果TV): mã `vi`, `en`, `ja`… nhưng Trung Quốc là `zh_hk`
        // (gạch dưới) → cần `zh.*` mới khớp. Nguồn: yt-dlp --list-subs thật
        // cho https://w.mgtv.com/b/333652/7329822.html (lang: vi/en/ja/zh_hk).
        "bilibili" | "mgtv" => {
            for l in &base {
                push(l.clone());
                push(format!("{l}.*"));
            }
            if platform == "bilibili" {
                push("ai.*".to_string());
            }
        }
        // Douyin: mã do API Douyin trả về (`eng-us`, `chi_sim`…) — mở rộng rộng.
        "douyin" => {
            for l in &base {
                push(l.clone());
                push(format!("{l}.*"));
            }
            push("chi.*".to_string());
            push("zho.*".to_string());
            push("eng.*".to_string());
        }
        // Các nền tảng khác: giữ mã người dùng chọn, không mở rộng (chưa có
        // bằng chứng mã nền tảng dùng hậu tố vùng).
        _ => {
            for l in &base {
                push(l.clone());
            }
        }
    }
    out
}

/// Tên nền tảng hiển thị cho manifest phụ đề (dùng làm `source`).
/// Trả về `None` cho nền tảng không xác định.
pub fn platform_source_label(platform: &str) -> Option<&'static str> {
    match platform {
        "youtube" => Some("YouTube"),
        "tiktok" => Some("TikTok"),
        "douyin" => Some("Douyin"),
        "bilibili" => Some("Bilibili"),
        "kuaishou" => Some("Kuaishou"),
        "xiaohongshu" => Some("Xiaohongshu"),
        "ixigua" => Some("Xigua"),
        "huya" => Some("Huya"),
        "douyu" => Some("Douyu"),
        "youku" => Some("Youku"),
        "iqiyi" => Some("iQIYI"),
        "weibo" => Some("Weibo"),
        "acfun" => Some("AcFun"),
        "cctv" => Some("CCTV"),
        "vqq" => Some("Tencent Video"),
        "mgtv" => Some("MangoTV"),
        "migu" => Some("Migu"),
        "niconico" => Some("Niconico"),
        "wppilot" => Some("WeChat Channels"),
        // --- Nền tảng reup (TSK-FEAT-DL-PLATFORMS-REUP) ---
        "instagram" => Some("Instagram"),
        "facebook" => Some("Facebook"),
        "twitch" => Some("Twitch"),
        "kick" => Some("Kick"),
        "dailymotion" => Some("Dailymotion"),
        "vk" => Some("VK"),
        "pinterest" => Some("Pinterest"),
        "snapchat" => Some("Snapchat"),
        "vimeo" => Some("Vimeo"),
        "twitter" => Some("X / Twitter"),
        "reddit" => Some("Reddit"),
        "soundcloud" => Some("SoundCloud"),
        _ => None,
    }
}

/// Dịch lỗi yt-dlp đặc thù từng nền tảng sang tiếng Việt để user biết chính
/// xác phải làm gì (bật cookie, đổi mạng, cập nhật yt-dlp…).
/// Trả về `None` nếu không khớp lỗi nào đã biết.
pub fn platform_error_hint(platform: &str, stderr: &str) -> Option<String> {
    let s = stderr.to_lowercase();
    // Sublix không vượt DRM: báo rõ để người dùng khỏi thử lại vô ích.
    if s.contains("drm protected") {
        return Some(
            "Video này được bảo vệ bằng DRM nên Sublix không tải được (và sẽ không vượt DRM)."
                .to_string(),
        );
    }
    // Bilibili: "Subtitles are only available when logged in."
    if s.contains("only available when logged in") {
        return Some(
            "Phụ đề Bilibili chỉ tải được khi ĐĂNG NHẬP (cookie SESSDATA). Hãy chọn file cookies.txt \
             trong mục ⚙ Nâng cao, hoặc dùng \"Bắt video từ trang\" rồi đăng nhập trong đó."
                .to_string(),
        );
    }
    // Douyin: "Fresh cookies (not necessarily logged in) are needed"
    if s.contains("fresh cookies") {
        return Some(
            "Douyin cần cookie MỚI (đã đăng nhập) cho cả video lẫn phụ đề. Hãy chọn file cookies.txt \
             trong mục ⚙ Nâng cao, hoặc dùng \"Bắt video từ trang\" rồi đăng nhập trong đó."
                .to_string(),
        );
    }
    // Xigua (西瓜视频) & một số nền tảng khác:
    // "Cookies (not necessarily logged in) are needed"
    if s.contains("cookies") && s.contains("are needed") {
        let name = platform_source_label(platform).unwrap_or("Nền tảng này");
        return Some(format!(
            "{name} cần cookie (không nhất thiết phải đăng nhập) để tải video/phụ đề. \
             Hãy chọn file cookies.txt trong mục ⚙ Nâng cao rồi thử lại."
        ));
    }
    // Bilibili risk control: HTTP 412 (Precondition Failed) / 567 (Restricted Access)
    if s.contains("http error 412") || s.contains("http error 567") {
        return Some(
            "Bilibili chặn truy cập từ IP này (HTTP 412/567 — kiểm soát rủi ro). \
             Thử đổi mạng/VPN, hoặc bật cookie đăng nhập Bilibili rồi tải lại."
                .to_string(),
        );
    }
    // Vimeo (2025+): "The web client only works when logged-in."
    if s.contains("only works when logged-in") || s.contains("only works when logged in") {
        return Some(
            "Vimeo hiện yêu cầu ĐĂNG NHẬP mới tải được. Hãy xuất file cookies.txt \
             (đã đăng nhập Vimeo) rồi chọn trong mục ⚙ Nâng cao, sau đó thử lại."
                .to_string(),
        );
    }
    // Instagram: hồ sơ/kênh cần đăng nhập (Reels/bài đăng công khai vẫn tải được).
    if platform == "instagram"
        && (s.contains("instagram:user")
            || s.contains("unable to extract data")
            || s.contains("login required"))
    {
        return Some(
            "Instagram dạng HỒ SƠ/KÊNH cần ĐĂNG NHẬP. Reels hoặc bài đăng công khai vẫn \
             tải được — hãy dán link bài viết/reel cụ thể thay vì link hồ sơ."
                .to_string(),
        );
    }
    // Nền tảng yt-dlp chưa có extractor (Kuaishou/Migu…) → báo thẳng, KHÔNG gợi
    // ý "cập nhật yt-dlp" (vô ích vì upstream chưa hỗ trợ).
    if s.contains("unsupported url") {
        if platform == "generic_video" {
            return Some(
                "yt-dlp chưa nhận ra trang này. Hãy bấm \"Bắt video từ trang\", phát video \
                 trong cửa sổ mở ra rồi chọn link để tải."
                    .to_string(),
            );
        }
        let name = platform_source_label(platform).unwrap_or("Nền tảng này");
        return Some(format!(
            "{name} hiện chưa được yt-dlp hỗ trợ nên không tải được. Hãy thử nền tảng khác."
        ));
    }
    if s.contains("sign in to confirm you're not a bot") || s.contains("http error 403") {
        return Some(
            "Nền tảng yêu cầu xác minh người dùng (HTTP 403). Hãy chọn file cookies.txt \
             (đã đăng nhập) trong mục ⚙ Nâng cao rồi thử lại."
                .to_string(),
        );
    }
    None
}

/// Lỗi tải hiển thị cho người dùng. Link bắt từ trang đã gửi sẵn cookie và Referer
/// của phiên đang xem, nên 403 là máy chủ từ chối: bảo chọn cookies.txt là sai.
fn download_error_message(req: &DownloadRequest, stderr: String) -> String {
    if req.referer.is_some() && stderr.to_lowercase().contains("http error 403") {
        return "Máy chủ video từ chối tải ngoài trình duyệt (HTTP 403), dù Sublix đã gửi cookie và trang gốc. Trang này chặn tải và Sublix không vượt chặn; thử lại cũng không giúp được."
            .to_string();
    }
    platform_error_hint(get_platform(&req.url), &stderr).unwrap_or(stderr)
}

/// Build format selector arguments based on hermes-downloader
pub fn build_format_args(format: &str) -> Vec<String> {
    match format {
        "audio-mp3" => vec![
            "-x".to_string(),
            "--audio-format".to_string(),
            "mp3".to_string(),
            "--audio-quality".to_string(),
            "0".to_string(),
        ],
        "audio-m4a" => vec![
            "-x".to_string(),
            "--audio-format".to_string(),
            "m4a".to_string(),
            "--audio-quality".to_string(),
            "0".to_string(),
        ],
        "360p" => vec!["-f".to_string(), "bestvideo[height<=360]+bestaudio/best[height<=360]/best".to_string()],
        "480p" => vec!["-f".to_string(), "bestvideo[height<=480]+bestaudio/best[height<=480]/best".to_string()],
        "720p" => vec!["-f".to_string(), "bestvideo[height<=720]+bestaudio/best[height<=720]/best".to_string()],
        "1080p" => vec!["-f".to_string(), "bestvideo[height<=1080]+bestaudio/best[height<=1080]/best".to_string()],
        "1440p" | "2k" => vec![
            "-f".to_string(),
            // BUG-058: separate video + audio streams so a 1440p result
            // is genuinely 1440p; YouTube's pre-muxed stream tops out at
            // 1080p on most videos.
            "bestvideo[height<=1440]+bestaudio/bestvideo[height<=1080]+bestaudio/best".to_string(),
        ],
        "4k" | "2160p" => vec![
            "-f".to_string(),
            // BUG-058: same fix as 1440p — only way to get a real 4K file
            // out of yt-dlp is to grab video+audio separately and let
            // `--merge-output-format mp4` mux them.
            "bestvideo[height>=2160]+bestaudio/bestvideo[height>=1440]+bestaudio/best".to_string(),
        ],
        "max" => vec![
            "-f".to_string(),
            "bestvideo+bestaudio/best".to_string(),
        ],
        _ => vec![
            "-S".to_string(),
            "res:1080,ext:mp4:m4a,size:br".to_string(),
        ],
    }
}

/// Tên thư mục tải về, nằm ngay trong thư mục Downloads của Windows.
pub const DOWNLOADS_FOLDER_NAME: &str = "Sublix Downloads";

/// Thư mục chứa video tải về + thành phẩm lồng tiếng.
///
/// PO (2026-10-25): phải là chỗ **dễ thấy** — `%USERPROFILE%\Downloads\Sublix Downloads`
/// — không giấu trong `%APPDATA%`. Chỉ rơi về thư mục dữ liệu app khi Windows
/// không cho biết thư mục Downloads hoặc không tạo được thư mục.
pub fn get_downloads_dir(app: &AppHandle) -> PathBuf {
    let fallback = || {
        app.path()
            .app_data_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("downloads")
    };
    let preferred = app
        .path()
        .download_dir()
        .ok()
        .map(|d| downloads_dir_in(&d));
    if let Some(dir) = preferred {
        match fs::create_dir_all(&dir) {
            Ok(()) => return dir,
            Err(e) => warn!("Không tạo được {}: {e} — dùng thư mục dữ liệu app", dir.display()),
        }
    }
    let dir = fallback();
    let _ = fs::create_dir_all(&dir);
    dir
}

/// `<thư mục Downloads>\Sublix Downloads` (tách riêng để test được).
pub fn downloads_dir_in(user_downloads: &Path) -> PathBuf {
    user_downloads.join(DOWNLOADS_FOLDER_NAME)
}

/// v0.9.2 (EOF bug): extract the JSON object from yt-dlp `--dump-json`
/// stdout. yt-dlp occasionally surrounds the payload with informational
/// lines (e.g. first-run remote-component downloads), so parse from the
/// first `{` to the last `}` instead of demanding pure JSON. Returns `None`
/// when stdout carries no parsable JSON object at all.
fn extract_json_object(stdout: &str) -> Option<serde_json::Value> {
    let start = stdout.find('{')?;
    let rest = &stdout[start..];
    if let Ok(value) = serde_json::from_str(rest) {
        return Some(value);
    }
    let end = rest.rfind('}')?;
    serde_json::from_str(&rest[..=end]).ok()
}

/// Fast metadata inspection (--dump-json) without downloading video.
/// BUG-057: hard 60s watchdog — if yt-dlp hangs on a private/region-locked
/// URL the inspector used to lock the UI forever.
pub fn fetch_video_info(app: &AppHandle, url: &str, cookies_file: Option<&str>) -> Result<VideoInfo> {
    // BUG-044: Validate URL to prevent shell injection — yt-dlp treats
    // any `--foo` or `-x` token as a flag. Reject anything not http(s)://.
    if !is_valid_http_url(url) {
        return Err(anyhow::anyhow!(
            "Link không hợp lệ: chỉ chấp nhận URL http(s)://"
        ));
    }
    // TSK-FEAT-DL-PLATFORMS-REUP: chặn SỚM nền tảng yt-dlp chưa hỗ trợ
    // (Kuaishou/Migu) — không spawn yt-dlp, báo rõ tiếng Việt.
    let platform = get_platform(url);
    if let Some(msg) = reup::unsupported_platform_message(platform) {
        return Err(anyhow::anyhow!(msg));
    }
    let cfg = crate::config::AppConfig::load(app);
    let ytdlp_bin = find_ytdlp(Some(&cfg.ytdlp_path))?;
    let url_owned = url.to_string();
    // BUG-H33: xem thông tin phải dùng cùng cookies.txt với lúc tải.
    let cookies_owned = usable_cookies_file(cookies_file);

    // Find a JS runtime for yt-dlp. YouTube 2024+ requires it for
    // dump-json extraction too.
    let js_runtime_token: Option<String> = match find_js_runtime() {
        Ok(Some((runtime, path))) => Some(format!("{}:{}", runtime, path.display())),
        Ok(None) | Err(_) => None,
    };

    let (tx, rx) = std::sync::mpsc::channel::<Result<std::process::Output>>();
    // R2-08.3: shared PID slot. The worker writes the child's PID as soon as
    // it spawns; the main thread reads it on `recv_timeout` failure so we can
    // actually kill the orphan. If the worker hadn't even spawned yet, the
    // slot is empty and we accept the (extremely small) leak — documented.
    let pid_slot: std::sync::Arc<std::sync::Mutex<Option<u32>>> =
        std::sync::Arc::new(std::sync::Mutex::new(None));
    let pid_slot_w = pid_slot.clone();
    std::thread::spawn(move || {
        let mut cmd = Command::new(&ytdlp_bin);
        cmd.arg("--dump-json")
            .arg("--no-playlist")
            .arg("--no-warnings");

        // YouTube 2024+ anti-bot: JS runtime + remote challenge solver.
        if let Some(token) = &js_runtime_token {
            cmd.arg("--js-runtimes").arg(token);
        }
        if platform == "youtube" {
            cmd.arg("--remote-components").arg("ejs:github");
        }
        // v0.9.5: no forced player_client — see build_download_command.
        if let Some(agent) = capture_rules::declared_user_agent(&url_owned) {
            cmd.arg("--user-agent").arg(agent);
        }
        if let Some(file) = &cookies_owned {
            cmd.arg("--cookies").arg(file);
        }

        cmd.arg("--").arg(&url_owned);

        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        // v0.9.2 (EOF bug): `Child::wait_with_output()` only captures output
        // from PIPED handles. `Command::output()` used to pipe implicitly;
        // when R2-08.3 switched to manual `spawn()` for orphan-killing the
        // pipes were never re-added, so stdout/stderr always came back empty
        // — every successful fetch died on serde's "EOF while parsing a
        // value" and every failure lost its stderr message.
        // v0.9.3: deterministic UTF-8 output (see build_download_command).
        cmd.env("PYTHONIOENCODING", "utf-8");
        cmd.env("PYTHONUTF8", "1");

        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        info!("🔍 Inspecting video metadata via yt-dlp: {}", url_owned);

        // R2-08.3: spawn explicitly so we can stash the PID before waiting on
        // output. Without this the only way to get a `process::Output` was
        // `cmd.output()`, which has no way to surface it back to the caller
        // for orphan-killing on timeout.
        let child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let _ = tx.send(Err(
                    anyhow::Error::from(e).context("Không thể spawn yt-dlp")
                ));
                return;
            }
        };
        // R2-08.3: stash PID for the main thread's orphan-kill on timeout.
        // `Child::id()` returns `u32` on Windows and `Option<u32>` on Unix;
        // branch on platform to keep the project cross-platform-compilable.
        #[cfg(windows)]
        let pid: u32 = child.id();
        #[cfg(not(windows))]
        let pid: u32 = child.id().unwrap_or(0);
        if pid != 0 {
            *pid_slot_w.lock().expect("pid_slot lock") = Some(pid);
        }
        // If the main thread times out and kills the PID, this returns an
        // error which we simply discard via the channel — the caller is going to
        // bail out anyway with its own timeout error.
        let output_res = child
            .wait_with_output()
            .context("Thực thi yt-dlp metadata thất bại");
        let _ = tx.send(output_res);
    });

    let output = match rx.recv_timeout(std::time::Duration::from_secs(60)) {
        Ok(Ok(out)) => out,
        Ok(Err(e)) => return Err(e),
        Err(_) => {
            // R2-08.3: 60s watchdog fired. The worker thread is still alive
            // (or stuck on wait_with_output). If we have the PID, kill the
            // orphan; otherwise the spawn call hadn't returned yet and we
            // accept the (transient, sub-millisecond) leak.
            if let Some(pid) = pid_slot.lock().expect("pid_slot lock").take() {
                warn!(
                    "fetch_video_info: 60s timeout → killing orphan yt-dlp pid={}",
                    pid
                );
                kill_pid(pid);
            }
            return Err(anyhow::anyhow!(
                "Không lấy được thông tin video trong 60 giây (link chết, video riêng tư, hoặc bị chặn khu vực)"
            ));
        }
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if let Some(hint) = platform_error_hint(platform, &stderr) {
            warn!("fetch_video_info lỗi: {}", stderr.trim());
            return Err(anyhow::anyhow!(hint));
        }
        return Err(anyhow::anyhow!("Không thể lấy thông tin video: {}", stderr.trim()));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    // v0.9.2 (EOF bug): never surface serde's raw "EOF while parsing a
    // value" to the user. yt-dlp may exit 0 with an empty or banner-polluted
    // stdout; extract the JSON object and fall back to a human-readable
    // "video unavailable" message when there is none.
    let json = extract_json_object(&stdout).ok_or_else(|| {
        let stderr = String::from_utf8_lossy(&output.stderr);
        warn!(
            "fetch_video_info: yt-dlp exited 0 but stdout has no JSON (stdout {} bytes, stderr: {})",
            stdout.len(),
            stderr.trim()
        );
        let stderr_trimmed = stderr.trim();
        if stderr_trimmed.is_empty() {
            anyhow::anyhow!(
                "Không lấy được thông tin video. Video có thể không khả dụng (đã bị xóa, ở chế độ riêng tư hoặc bị chặn khu vực)."
            )
        } else {
            anyhow::anyhow!("Không thể lấy thông tin video: {}", stderr_trimmed)
        }
    })?;

    let title = json["title"]
        .as_str()
        .unwrap_or("Video không tên")
        .to_string();
    let uploader = json["uploader"]
        .as_str()
        .or_else(|| json["channel"].as_str())
        .map(|s| s.to_string());
    let duration = json["duration"].as_f64();
    let thumbnail = json["thumbnail"].as_str().map(|s| s.to_string());
    let id = json["id"].as_str().unwrap_or("").to_string();
    let description = json["description"].as_str().map(|s| s.to_string());
    let filesize_approx = json["filesize_approx"]
        .as_u64()
        .or_else(|| json["filesize"].as_u64());
    let is_live = json["is_live"].as_bool().unwrap_or(false);

    Ok(VideoInfo {
        id,
        title,
        uploader,
        duration,
        thumbnail,
        platform: platform.to_string(),
        url: url.to_string(),
        description,
        filesize_approx,
        is_live,
    })
}

/// Khuôn tên file. BUG-H32: với link không có extractor riêng, yt-dlp suy id từ
/// tên file trong URL nên mọi `.../index.m3u8` ra cùng 1 tên; link sau sẽ gặp
/// "already been downloaded" và báo thành công với video của link trước.
fn output_template(save_dir: &Path, req: &DownloadRequest) -> PathBuf {
    let hinted = req.title_hint.as_deref().and_then(capture_rules::safe_title);
    if hinted.is_none() && get_platform(&req.url) != "generic_video" {
        return save_dir.join("%(title)s [%(id)s].%(ext)s");
    }
    let stem = hinted.unwrap_or_else(|| "%(title).80B".to_string());
    save_dir.join(format!("{stem} [{}].%(ext)s", capture_rules::url_key(&req.url)))
}

/// Số phân mảnh HLS/DASH tải song song cho 1 video. Không để cao: hàng đợi đã
/// chạy 3 video cùng lúc. Bilibili hay chặn 412 nên giữ 1 luồng.
fn concurrent_fragments(platform: &str) -> u32 {
    if platform == "bilibili" {
        1
    } else {
        4
    }
}

/// Helper to construct the yt-dlp Command with proper argument ordering (R2-01).
/// All options precede `--`, and `--` is followed solely by the target URL.
///
/// `js_runtime`, if set, is the formatted `--js-runtimes` token, e.g.
/// `node:C:\Program Files\nodejs\node.exe` or `deno:/usr/local/bin/deno`.
/// yt-dlp 2024.10+ requires a JS runtime for every YouTube extraction; we
/// detect one in `start_download` and pass it here.
///
/// `youtube_remote_solver` controls `--remote-components` (the challenge-solver
/// script download). YouTube 2026 requires `ejs:github` even with a JS runtime;
/// we always set this for YouTube URLs.
fn build_download_command(
    ytdlp_bin: &Path,
    save_dir: &Path,
    req: &DownloadRequest,
    use_browser_cookie: Option<&str>,
    use_cookies_file: Option<&str>,
    js_runtime: Option<&str>,
) -> Command {
    let mut cmd = Command::new(ytdlp_bin);
    let out_template = output_template(save_dir, req);
    let platform = get_platform(&req.url);

    // YouTube 2024+ anti-bot: JS runtime + remote challenge solver.
    // Without both, downloads silently fail with
    // "Requested format is not available" or "n challenge solving failed".
    if let Some(token) = js_runtime {
        cmd.arg("--js-runtimes").arg(token);
    }
    if platform == "youtube" {
        cmd.arg("--remote-components").arg("ejs:github");
    }

    // Ensure yt-dlp knows where ffmpeg is for muxing video+audio and audio conversion
    let ffmpeg_bin = crate::dubbing::find_ffmpeg();
    if ffmpeg_bin.exists() {
        if let Some(ffmpeg_dir) = ffmpeg_bin.parent() {
            cmd.arg("--ffmpeg-location").arg(ffmpeg_dir);
        }
    }

    cmd.arg("-o")
        .arg(&out_template)
        .arg("--newline")
        .arg("--no-colors")
        .arg("--no-warnings")
        .arg("--no-playlist")
        .arg("--progress-template")
        .arg("download:%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s")
        .arg("--continue")
        .arg("--concurrent-fragments")
        .arg(concurrent_fragments(platform).to_string())
        .arg("--socket-timeout")
        .arg("30")
        .arg("--retry-sleep")
        .arg("http:exp=1:30")
        .arg("--retry-sleep")
        .arg("fragment:exp=1:20");

    if let Some(referer) = req.referer.as_deref().filter(|r| is_valid_http_url(r)) {
        cmd.arg("--referer").arg(referer);
    }
    if let Some(agent) = capture_rules::declared_user_agent(&req.url) {
        cmd.arg("--user-agent").arg(agent);
    }

    // v0.9.5: do NOT force legacy player clients for YouTube anymore.
    // The old `android,web_safari,ios` override made YouTube hide every
    // DASH format (SABR-only experiment) leaving only progressive 360p —
    // every download silently capped at 640x360. With the JS runtime +
    // `ejs:github` solver present, yt-dlp's default client selection
    // exposes the full format list (4K/1440p/1080p/720p DASH) again —
    // verified via `-F` diff and a real 720p download (1280x720).

    if let Some(b) = use_browser_cookie {
        cmd.arg("--cookies-from-browser").arg(b);
    } else if let Some(cf) = use_cookies_file {
        cmd.arg("--cookies").arg(cf);
    }

    // v0.9.11 (PO bug "chọn phụ đề không dùng được"): subtitles are NO LONGER
    // fetched inside the main download command. Real-world verification on
    // YouTube: uploader/ASR tracks (e.g. `en`) download fine, but the
    // auto-TRANSLATED tracks (`vi`, `zh` on an English video) answer
    // HTTP 429, and one 429 used to abort the whole subtitle phase. They are
    // now fetched by a separate pass (`fetch_subtitles_pass`) after the video
    // is safely on disk, where `--ignore-errors` skips blocked translated
    // tracks and the video stays untouched.

    let is_audio = req.format.starts_with("audio");
    if !is_audio {
        cmd.arg("--merge-output-format").arg("mp4");
    }
    for arg in build_format_args(&req.format) {
        cmd.arg(arg);
    }

    // TSK-FEAT-DL-PLATFORMS-REUP: chỉ thêm cờ khi người dùng BẬT tùy chọn →
    // hành vi cũ giữ nguyên tuyệt đối. `section_arg` đã được validate sớm ở
    // `start_download`; ở đây bỏ qua lỗi (không thể xảy ra) để hàm vẫn total.
    let reup_opts = req.reup.clone().unwrap_or_default();
    if reup_opts.write_info {
        cmd.arg("--write-info-json");
    }
    if reup_opts.thumbnail {
        cmd.arg("--write-thumbnail")
            .arg("--convert-thumbnails")
            .arg("jpg");
    }
    if reup_opts.archive {
        cmd.arg("--download-archive").arg(reup::archive_path(save_dir));
    }
    if let Ok(Some(section)) = reup::section_arg(&reup_opts) {
        cmd.arg("--download-sections")
            .arg(section)
            .arg("--force-keyframes-at-cuts");
    }

    cmd.arg("--").arg(&req.url);

    // v0.9.3: force UTF-8 output from yt-dlp's Python runtime. Without this,
    // Windows may use a locale code page for the output pipe and drop or
    // replace non-representable characters in printed paths (observed
    // `C:` -> `C#` plus vanishing fullwidth title chars), which broke the
    // "Destination:" line parsing in drain_child_process.
    cmd.env("PYTHONIOENCODING", "utf-8");
    cmd.env("PYTHONUTF8", "1");

    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    cmd
}

/// v0.9.11: extract the `[video_id]` tag from a yt-dlp output filename.
/// `Ti [abc def] ghi [uQnmfEka3vw].mp4` → `uQnmfEka3vw`.
pub(crate) fn extract_bracketed_video_id(filename: &str) -> Option<String> {
    let start = filename.rfind('[')?;
    let end = filename[start..].find(']')? + start;
    let id = filename[start + 1..end].trim();
    if id.is_empty() {
        None
    } else {
        Some(id.to_string())
    }
}

/// v0.9.11: langs of the `.srt` files that sit next to the video
/// (`... [<video_id>].<lang>.srt`), sorted and de-duplicated.
pub fn scan_subtitle_langs(save_dir: &Path, video_filename: &str) -> Vec<String> {
    let Some(id) = extract_bracketed_video_id(video_filename) else {
        return Vec::new();
    };
    let tag = format!("[{id}].");
    let mut langs: Vec<String> = fs::read_dir(save_dir)
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|entry| {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if !name.ends_with(".srt") {
                        return None;
                    }
                    let pos = name.find(&tag)?;
                    let lang = name[pos + tag.len()..].trim_end_matches(".srt");
                    if lang.is_empty() {
                        None
                    } else {
                        Some(lang.to_string())
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    langs.sort();
    langs.dedup();
    langs
}

/// v0.11.32 (PO — "ghi marking phụ đề YouTube cho dễ quản lý"): tên file
/// manifest nằm trong thư mục downloads, ghi dấu mọi phụ đề do app tải từ YouTube.
pub const SUBTITLE_MANIFEST_FILENAME: &str = "sublix_subtitles.json";

fn read_subtitle_manifest(save_dir: &Path) -> Vec<serde_json::Value> {
    fs::read_to_string(save_dir.join(SUBTITLE_MANIFEST_FILENAME))
        .ok()
        .and_then(|text| serde_json::from_str::<Vec<serde_json::Value>>(&text).ok())
        .unwrap_or_default()
}

/// Kiểm tra cặp (video_id, lang) có được ĐÁNH DẤU là phụ đề tải từ YouTube không.
pub fn is_youtube_subtitle(save_dir: &Path, video_id: &str, lang: &str) -> bool {
    subtitle_source(save_dir, video_id, lang).as_deref() == Some("youtube")
}

/// Nguồn đã ghi nhận của phụ đề (video_id, lang) trong manifest.
///
/// Trả về `Some("youtube")` cho manifest cũ, `Some("bilibili")` / `Some("douyin")`
/// … cho manifest mới, `None` khi không có trong manifest.
pub fn subtitle_source(save_dir: &Path, video_id: &str, lang: &str) -> Option<String> {
    read_subtitle_manifest(save_dir)
        .iter()
        .find(|entry| {
            entry.get("video_id").and_then(|v| v.as_str()) == Some(video_id)
                && entry.get("lang").and_then(|v| v.as_str()) == Some(lang)
        })
        .and_then(|entry| entry.get("source").and_then(|v| v.as_str()))
        .map(|s| s.to_string())
}

/// Ghi/refresh manifest đánh dấu các file `.srt` vừa tải từ YouTube
/// (video nào, ngôn ngữ nào, link gốc, tải lúc nào) để lần sau dễ quản lý.
/// Ghi/refresh manifest đánh dấu các file `.srt` vừa tải từ một nền tảng
/// (video nào, ngôn ngữ nào, nguồn nào, link gốc, tải lúc nào).
///
/// `platform` = id nền tảng ("youtube", "bilibili", "douyin"…). Manifest cũ
/// ghi `"source": "youtube"` nên vẫn đọc được bình thường (tương thích ngược).
fn mark_downloaded_subtitles(
    save_dir: &Path,
    video_filename: &str,
    url: &str,
    langs: &[String],
    platform: &str,
) {
    if langs.is_empty() {
        return;
    }
    let Some(video_id) = extract_bracketed_video_id(video_filename) else {
        return;
    };
    let stem = Path::new(video_filename)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| video_filename.to_string());
    let mut entries = read_subtitle_manifest(save_dir);
    entries.retain(|entry| entry.get("video_id").and_then(|v| v.as_str()) != Some(video_id.as_str()));
    let downloaded_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    for lang in langs {
        entries.push(serde_json::json!({
            "video_id": video_id,
            "lang": lang,
            "source": platform,
            "url": url,
            "file": format!("{stem}.{lang}.srt"),
            "downloaded_at": downloaded_at,
        }));
    }
    if let Ok(text) = serde_json::to_string_pretty(&entries) {
        let _ = fs::write(save_dir.join(SUBTITLE_MANIFEST_FILENAME), text);
    }
}

/// v0.9.11 (PO bug "chọn phụ đề không dùng được"): fetch subtitle tracks in a
/// SEPARATE yt-dlp run. Verified against real YouTube: uploader/ASR tracks
/// download fine, while auto-translated tracks answer HTTP 429.
/// `--ignore-errors` lets the good tracks land even when some are blocked.
/// Returns the langs found on disk (empty vec = ran fine, nothing available),
/// None when yt-dlp itself could not be executed.
/// Cookie dùng cho pass phụ đề — theo ĐÚNG quy tắc của `start_download`:
/// chỉ dùng `cookies.txt` (Chrome/Edge chặn đọc cookie — yt-dlp#7271/#10927)
/// và chỉ khi file thực sự tồn tại.
fn resolve_cookie_args(req: &DownloadRequest) -> (Option<String>, Option<String>) {
    (None, usable_cookies_file(req.cookies_file.as_deref()))
}

/// Đường dẫn cookies.txt dùng được (BUG-H33: mọi lệnh yt-dlp dùng chung hàm này).
pub(crate) fn usable_cookies_file(file: Option<&str>) -> Option<String> {
    file.map(str::trim)
        .filter(|cf| !cf.is_empty() && Path::new(cf).exists())
        .map(str::to_string)
}

fn fetch_subtitles_pass(
    ytdlp_bin: &Path,
    save_dir: &Path,
    url: &str,
    video_filename: &str,
    js_runtime: Option<&str>,
    langs: &[String],
    use_browser_cookie: Option<&str>,
    use_cookies_file: Option<&str>,
) -> Result<Vec<String>> {
    let platform = get_platform(url);
    let out_template = save_dir.join("%(title)s [%(id)s].%(ext)s");
    let mut cmd = Command::new(ytdlp_bin);
    if let Some(token) = js_runtime {
        cmd.arg("--js-runtimes").arg(token);
    }
    if platform == "youtube" {
        cmd.arg("--remote-components").arg("ejs:github");
    }
    // Douyin/Bilibili can require a logged-in session for both the video and
    // its subtitles — reuse the cookie mechanism the download command already
    // uses so the subtitle pass behaves like the download itself.
    if let Some(b) = use_browser_cookie {
        cmd.arg("--cookies-from-browser").arg(b);
    } else if let Some(cf) = use_cookies_file {
        cmd.arg("--cookies").arg(cf);
    }
    let ffmpeg_bin = crate::dubbing::find_ffmpeg();
    if ffmpeg_bin.exists() {
        if let Some(ffmpeg_dir) = ffmpeg_bin.parent() {
            cmd.arg("--ffmpeg-location").arg(ffmpeg_dir);
        }
    }
    // yt-dlp matches `--sub-langs` with a FULLMATCH regex, so a bare "en"
    // never matches Bilibili's "en-US" / "zh-CN" / "ai-zh" tracks.
    let patterns = subtitle_lang_patterns(platform, langs);
    cmd.arg("-o")
        .arg(&out_template)
        .arg("--skip-download")
        .arg("--write-subs")
        .arg("--write-auto-subs")
        .arg("--convert-subs")
        .arg("srt")
        // YouTube 429s the auto-translated tracks — skip them, keep the rest.
        .arg("--ignore-errors")
        .arg("--sleep-subtitles")
        .arg("2")
        .arg("--sub-langs")
        .arg(patterns.join(","))
        .arg("--no-colors")
        .arg("--no-warnings")
        .arg("--no-playlist")
        .arg("--")
        .arg(url);
    cmd.env("PYTHONIOENCODING", "utf-8");
    cmd.env("PYTHONUTF8", "1");
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = match cmd.output() {
        Ok(o) => o,
        Err(e) => {
            warn!("⚠️ subtitle pass could not run for {}: {}", url, e);
            return Err(anyhow::anyhow!(
                "Không chạy được yt-dlp để tải phụ đề (kiểm tra Python/yt-dlp): {e}"
            ));
        }
    };
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.trim().is_empty() {
        info!("📝 subtitle pass stderr for {}: {}", url, stderr.trim());
    }
    let langs_found = scan_subtitle_langs(save_dir, video_filename);
    mark_downloaded_subtitles(save_dir, video_filename, url, &langs_found, platform);
    if langs_found.is_empty() {
        // Không có phụ đề nào về — nếu stderr có lỗi đặc thù nền tảng thì báo
        // cho user biết cần làm gì (cookie đăng nhập, đổi IP, cập nhật yt-dlp).
        if let Some(hint) = platform_error_hint(platform, &stderr) {
            return Err(anyhow::anyhow!("{hint}"));
        }
    }
    Ok(langs_found)
}

/// v0.9.11: on-demand subtitle fetch for an already-downloaded video
/// (the "📝 Tải phụ đề" button + CLI path). Runs the same separate pass the
/// download flow uses; never touches the video file.
pub fn fetch_subtitles_now(
    app: &AppHandle,
    url: &str,
    video_filename: &str,
    browser_cookies: Option<&str>,
    cookies_file: Option<&str>,
) -> Result<Vec<String>> {
    if !is_valid_http_url(url) {
        anyhow::bail!("Link không hợp lệ: chỉ chấp nhận URL http(s)://");
    }
    let cfg = crate::config::AppConfig::load(app);
    let ytdlp_bin = find_ytdlp(Some(&cfg.ytdlp_path))?;
    let js_runtime_token: Option<String> = match find_js_runtime() {
        Ok(Some((runtime, path))) => Some(format!("{}:{}", runtime, path.display())),
        Ok(None) | Err(_) => None,
    };
    let save_dir = get_downloads_dir(app);
    fs::create_dir_all(&save_dir)?;
    let langs = DEFAULT_SUBTITLE_LANGS.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    fetch_subtitles_pass(
        &ytdlp_bin,
        &save_dir,
        url,
        video_filename,
        js_runtime_token.as_deref(),
        &langs,
        browser_cookies,
        cookies_file,
    )
}

struct DrainResult {
    is_success: bool,
    detected_filepath: Option<PathBuf>,
    detected_filename: String,
    stderr_text: String,
    current_size: String,
    last_percent: f32,
    /// TSK-FEAT-DL-PLATFORMS-REUP: yt-dlp bỏ qua vì đã có trong
    /// `--download-archive` (không tải lại) — UI báo "Đã tải trước đó".
    skipped_archive: bool,
}

/// Drains stdout/stderr of a child process, updates progress, and tracks destination paths.
fn drain_child_process(
    mut child: std::process::Child,
    app_clone: &AppHandle,
    job_id: &str,
    my_run_id: u64,
    size_prefix: Option<&str>,
) -> DrainResult {
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let stderr_buf: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let stderr_buf_for_reader = Arc::clone(&stderr_buf);
    let stderr_handle = std::thread::spawn(move || {
        if let Some(pipe) = stderr {
            let mut text = String::new();
            let _ = BufReader::new(pipe).read_to_string(&mut text);
            if let Ok(mut buf) = stderr_buf_for_reader.lock() {
                *buf = text;
            } else if let Err(poisoned) = stderr_buf_for_reader.lock() {
                *poisoned.into_inner() = text;
            }
        }
    });

    let mut last_percent: f32 = -1.0;
    let mut last_emitted_percent: f32 = -1.0;
    let mut current_speed = String::new();
    let mut current_eta = String::new();
    let mut current_size = String::new();
    // v0.9.6: latest raw downloaded byte count, so the progress row can
    // show "đã tải / tổng" and the user sees how far the download has come.
    let mut downloaded_now: u64 = 0;
    let mut detected_filename = String::new();
    let mut detected_filepath: Option<PathBuf> = None;
    let mut skipped_archive = false;
    let mut last_emit = std::time::Instant::now();

    if let Some(stdout_pipe) = stdout {
        let reader = BufReader::new(stdout_pipe);
        for line_res in reader.lines() {
            if let Ok(line) = line_res {
                // R3-02: Check if slot still belongs to our specific run_id
                let still_current = ACTIVE_JOBS
                    .lock()
                    .map(|jobs| {
                        jobs.get(job_id)
                            .map(|j| j.run_id == my_run_id)
                            .unwrap_or(false)
                    })
                    .unwrap_or(false);
                if !still_current {
                    break;
                }

                // v0.9.10 fix (PO: "đang tải không hiện tiến trình"): yt-dlp coi
                // "download:" trong --progress-template là LOẠI tiến trình và KHÔNG
                // in ra — dòng thật là "1024|223779|NA|407840.4|0". Parser chấp nhận
                // cả dòng CÓ lẫn KHÔNG có tiền tố (không phụ thuộc version yt-dlp);
                // chỉ nhận dòng mà 2 ô đầu là số byte hợp lệ để không dính câu khác.
                // BUG-H31: xem `progress.rs`. Tốc độ/ETA chưa biết thì giữ giá trị
                // gần nhất để giao diện không nhấp nháy giữa các phân mảnh.
                let pct: Option<f32> = progress::parse_progress_line(&line).map(|p| {
                    if let Some(speed) = p.speed {
                        current_speed = speed;
                    }
                    if let Some(eta) = p.eta {
                        current_eta = eta;
                    }
                    downloaded_now = p.downloaded;
                    match p.total {
                        Some(total) => {
                            current_size = format_size_text(total);
                            progress::percent_of(p.downloaded, total)
                        }
                        None => last_percent.max(0.0),
                    }
                });

                // Parse Destination / Merger (R2-03)
                if let Some(pos) = line.find("[Merger] Merging formats into \"") {
                    let after = &line[pos + 31..];
                    if let Some(end_quote) = after.find('"') {
                        let path_str = &after[..end_quote];
                        let p = PathBuf::from(path_str);
                        detected_filename = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                        detected_filepath = Some(p.clone());
                        if let Ok(mut jobs) = ACTIVE_JOBS.lock() {
                            if let Some(job) = jobs.get_mut(job_id) {
                                if job.run_id == my_run_id {
                                    job.dest_path = Some(p.clone());
                                    job.last_file_path = Some(p);
                                }
                            }
                        }
                    }
                } else if let Some(pos) = line.find("Destination: ") {
                    let path_str = line[pos + 13..].trim();
                    let p = PathBuf::from(path_str);
                    detected_filename = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                    detected_filepath = Some(p.clone());
                    if let Ok(mut jobs) = ACTIVE_JOBS.lock() {
                        if let Some(job) = jobs.get_mut(job_id) {
                            if job.run_id == my_run_id {
                                job.dest_path = Some(p.clone());
                                job.last_file_path = Some(p);
                            }
                        }
                    }
                } else if let Some(pos) = line.find("has already been downloaded") {
                    let before = line[..pos].trim_start_matches("[download]").trim();
                    let p = PathBuf::from(before);
                    detected_filename = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                    detected_filepath = Some(p.clone());
                    if let Ok(mut jobs) = ACTIVE_JOBS.lock() {
                        if let Some(job) = jobs.get_mut(job_id) {
                            if job.run_id == my_run_id {
                                job.dest_path = Some(p.clone());
                                job.last_file_path = Some(p);
                            }
                        }
                    }
                } else if let Some(pos) = line.find("has already been recorded in the archive") {
                    // TSK-FEAT-DL-PLATFORMS-REUP: `--download-archive` bỏ qua vì
                    // video đã tải ở lần trước. Thông báo thật:
                    // `[download] <file> has already been recorded in the archive`.
                    let before = line[..pos].trim_start_matches("[download]").trim();
                    if !before.is_empty() {
                        let p = PathBuf::from(before);
                        detected_filename =
                            p.file_name().unwrap_or_default().to_string_lossy().to_string();
                        detected_filepath = Some(p);
                    }
                    skipped_archive = true;
                }

                if let Some(p) = pct {
                    last_percent = p;
                }

                let percent_delta = (last_percent - last_emitted_percent).abs();
                let pct_changed = pct.is_some() && percent_delta >= 0.5;
                let time_elapsed = last_emit.elapsed();
                if pct_changed || time_elapsed.as_millis() >= 250 {
                    // v0.9.6: show "đã tải / tổng" so the user can see how
                    // far the download has come at a glance.
                    let size_display = if downloaded_now > 0 && !current_size.is_empty() {
                        format!("{} / {}", format_size_text(downloaded_now), current_size)
                    } else if !current_size.is_empty() {
                        current_size.clone()
                    } else if downloaded_now > 0 {
                        format_size_text(downloaded_now)
                    } else {
                        String::new()
                    };
                    let formatted_size = match size_prefix {
                        Some(prefix) if !size_display.is_empty() => format!("{} • {}", prefix, size_display),
                        Some(prefix) => prefix.to_string(),
                        None => size_display,
                    };
                    let _ = app_clone.emit(
                        "downloader:progress",
                        DownloadProgressPayload {
                            id: job_id.to_string(),
                            status: "downloading".to_string(),
                            percent: last_percent.max(0.0),
                            speed: current_speed.clone(),
                            eta: current_eta.clone(),
                            size_text: formatted_size,
                            filename: detected_filename.clone(),
                            file_path: detected_filepath.as_ref().map(|p| p.to_string_lossy().to_string()),
                            error: None,
                            run_id: Some(my_run_id),
                        },
                    );
                    last_emitted_percent = last_percent;
                    last_emit = std::time::Instant::now();
                }
            }
        }
    }

    let status_res = child.wait();
    let _ = stderr_handle.join();

    let stderr_text_raw = match stderr_buf.lock() {
        Ok(s) => s.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    };
    let mut stderr_text = stderr_text_raw.trim().to_string();
    if stderr_text.len() > 2048 {
        stderr_text.truncate(2048);
        stderr_text.push_str("\n…(đã cắt bớt)");
    }

    let is_success = status_res.map(|s| s.success()).unwrap_or(false);

    DrainResult {
        is_success,
        detected_filepath,
        detected_filename,
        stderr_text,
        current_size,
        last_percent,
        skipped_archive,
    }
}

/// Execute video download with real-time stdout streaming and pause/cancel support
pub fn start_download(app: AppHandle, req: DownloadRequest) -> Result<()> {
    // BUG-044: Validate URL (prevent shell injection via `--` / `-x`).
    if !is_valid_http_url(&req.url) {
        return Err(anyhow::anyhow!(
            "Link không hợp lệ: chỉ chấp nhận URL http(s)://"
        ));
    }

    // TSK-FEAT-DL-PLATFORMS-REUP: chặn SỚM nền tảng yt-dlp chưa hỗ trợ
    // (Kuaishou/Migu) — fail rõ ràng trước khi spawn yt-dlp.
    let platform = get_platform(&req.url);
    if let Some(msg) = reup::unsupported_platform_message(platform) {
        return Err(anyhow::anyhow!(msg));
    }
    // Validate mốc cắt đoạn TRƯỚC khi spawn để UI báo lỗi ngay (không tải dở).
    reup::section_arg(&req.reup.clone().unwrap_or_default()).map_err(anyhow::Error::msg)?;

    let cfg = crate::config::AppConfig::load(&app);
    let ytdlp_bin = find_ytdlp(Some(&cfg.ytdlp_path))?;
    let save_dir = get_downloads_dir(&app);

    // Find a JS runtime for yt-dlp. YouTube 2024+ requires it; without one
    // every YouTube URL returns "Requested format is not available".
    let js_runtime_token: Option<String> = match find_js_runtime() {
        Ok(Some((runtime, path))) => Some(format!("{}:{}", runtime, path.display())),
        Ok(None) => None,
        Err(_) => None,
    };

    // R3-02: Allocate monotonic run ID
    let my_run_id = NEXT_RUN_ID.fetch_add(1, Ordering::SeqCst);

    // R2-05 + R3-01: reserve the slot in ACTIVE_JOBS BEFORE spawning.
    // Use PlaceholderGuard (RAII) to remove the placeholder if spawn fails.
    {
        let mut jobs = ACTIVE_JOBS
            .lock()
            .map_err(|e| anyhow::anyhow!("ACTIVE_JOBS lock poisoned: {}", e))?;
        if jobs.contains_key(&req.id) {
            return Err(anyhow::anyhow!(
                "Việc tải này đang chạy (id: {})",
                req.id
            ));
        }
        jobs.insert(
            req.id.clone(),
            ActiveJob {
                pid: 0, // placeholder; real pid filled in after spawn
                run_id: my_run_id,
                req: req.clone(),
                save_dir: save_dir.clone(),
                last_file_path: None,
                dest_path: None,
                #[cfg(windows)]
                job_handle: None,
                #[cfg(not(windows))]
                job_handle: None,
            },
        );
    }

    let mut placeholder_guard = PlaceholderGuard {
        id: req.id.clone(),
        run_id: my_run_id,
        committed: false,
    };

    // Determine cookie options (R2-08.5 & R3-03)
    // v0.9.10 (PO 2026-10-07 — "tích cookie là không tải được gì"): Chrome/Edge bản mới
    // (App-Bound Encryption) khiến yt-dlp KHÔNG đọc/giải mã được cookie
    // (yt-dlp#7271 "Could not copy Chrome cookie database", #10927 "Failed to decrypt
    // with DPAPI") — đúng lỗi PO gặp. TẮT hẳn đường "cookie từ trình duyệt": mặc định
    // tải ẩn danh (hoạt động tốt cho video công khai); ai cần đăng nhập thì dùng file
    // cookies.txt (đường duy nhất đáng tin trên Windows mới).
    let browser_cookie_enabled: Option<String> = req
        .browser_cookies
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.to_lowercase() != "none")
        .map(|s| s.to_lowercase())
        .and_then(|b| {
            warn!(
                "Bỏ qua browser_cookies={}: Chrome/Edge mới chặn đọc cookie (yt-dlp#7271/#10927) — tải KHÔNG cookie",
                b
            );
            None
        });

    let valid_cookies_file = usable_cookies_file(req.cookies_file.as_deref());

    // Primary strategy:
    // If browser cookie configured, use it first.
    // If no browser cookie configured but cookies file exists, use cookies file.
    let (primary_browser, primary_file) = if let Some(ref b) = browser_cookie_enabled {
        (Some(b.as_str()), None)
    } else if let Some(ref cf) = valid_cookies_file {
        (None, Some(cf.as_str()))
    } else {
        (None, None)
    };

    // v0.9.10 (PO): chiến lược THỬ LẠI khi lỗi cookie/đăng nhập —
    //   lần 1 (nếu có dùng cookie) → lần 2: cookies.txt (nếu có) hoặc KHÔNG cookie.
    // Video công khai tải được ẩn danh: tuyệt đối không để người dùng chết vì cookie.
    let used_cookies = primary_browser.is_some() || primary_file.is_some();
    let retry_cookies_file: Option<String> = if primary_browser.is_some() {
        valid_cookies_file.clone()
    } else {
        None
    };

    let mut cmd = build_download_command(
        &ytdlp_bin,
        &save_dir,
        &req,
        primary_browser,
        primary_file,
        js_runtime_token.as_deref(),
    );

    let child = cmd.spawn().context("Không thể khởi động yt-dlp")?;
    let pid = child.id();

    #[cfg(windows)]
    let job_handle_raw: Option<isize> = unsafe { create_kill_on_close_job(pid) };
    #[cfg(not(windows))]
    let job_handle_raw: Option<isize> = None;

    let download_id = req.id.clone();

    if let Ok(mut jobs) = ACTIVE_JOBS.lock() {
        if let Some(job) = jobs.get_mut(&download_id) {
            if job.run_id == my_run_id {
                job.pid = pid;
                #[cfg(windows)]
                {
                    job.job_handle = job_handle_raw;
                }
                #[cfg(not(windows))]
                {
                    job.job_handle = job_handle_raw;
                }
            }
        }
    }

    // Now that PID and job handle are safely recorded, commit placeholder guard
    placeholder_guard.committed = true;

    // Spawn background worker thread
    let app_clone = app.clone();
    let job_id = download_id.clone();
    let req_clone = req.clone();
    let ytdlp_bin_clone = ytdlp_bin.clone();
    let save_dir_clone = save_dir.clone();

    std::thread::spawn(move || {
        let drain_res = drain_child_process(child, &app_clone, &job_id, my_run_id, None);

        // R3-03 + v0.9.10 (PO: "tích cookie là không tải được gì"): nếu lần 1 thất bại
        // vì cookie/đăng nhập → tự thử lại với cookies.txt (nếu có) hoặc KHÔNG dùng
        // cookie. Video công khai tải được ẩn danh — không bao giờ chết cứng vì cookie.
        let is_auth_fail = !drain_res.is_success && is_cookie_or_login_error(&drain_res.stderr_text);

        let final_res = if is_auth_fail && used_cookies {
            let retry_file = retry_cookies_file.clone();
            let retry_label: &'static str = if retry_file.is_some() {
                "Đang thử lại với cookie dự phòng (cookies.txt)..."
            } else {
                "Cookie không đọc được — Đang thử lại KHÔNG dùng cookie..."
            };
            info!(
                "⚠️ Downloader job {} failed with cookies ({}), {}",
                job_id, drain_res.stderr_text, retry_label
            );

            // Check if still current run before retrying
            let still_current = ACTIVE_JOBS
                .lock()
                .map(|jobs| jobs.get(&job_id).map(|j| j.run_id == my_run_id).unwrap_or(false))
                .unwrap_or(false);

            if still_current {
                let _ = app_clone.emit(
                    "downloader:progress",
                    DownloadProgressPayload {
                        id: job_id.clone(),
                        status: "downloading".to_string(),
                        percent: drain_res.last_percent.max(0.0),
                        speed: "".to_string(),
                        eta: "".to_string(),
                        size_text: retry_label.to_string(),
                        filename: drain_res.detected_filename.clone(),
                        file_path: drain_res.detected_filepath.as_ref().map(|p| p.to_string_lossy().to_string()),
                        error: None,
                        run_id: Some(my_run_id),
                    },
                );

                let mut retry_cmd = build_download_command(
                    &ytdlp_bin_clone,
                    &save_dir_clone,
                    &req_clone,
                    None,
                    retry_file.as_deref(),
                    js_runtime_token.as_deref(),
                );

                match retry_cmd.spawn() {
                    Ok(retry_child) => {
                        let retry_pid = retry_child.id();
                        #[cfg(windows)]
                        let retry_job_handle: Option<isize> = unsafe { create_kill_on_close_job(retry_pid) };
                        #[cfg(not(windows))]
                        let retry_job_handle: Option<isize> = None;

                        if let Ok(mut jobs) = ACTIVE_JOBS.lock() {
                            if let Some(job) = jobs.get_mut(&job_id) {
                                if job.run_id == my_run_id {
                                    job.pid = retry_pid;
                                    #[cfg(windows)]
                                    {
                                        job.job_handle = retry_job_handle;
                                    }
                                    #[cfg(not(windows))]
                                    {
                                        job.job_handle = retry_job_handle;
                                    }
                                }
                            }
                        }

                        drain_child_process(
                            retry_child,
                            &app_clone,
                            &job_id,
                            my_run_id,
                            Some(retry_label),
                        )
                    }
                    Err(e) => {
                        warn!("❌ Failed to spawn cookie-less retry for {}: {}", job_id, e);
                        drain_res
                    }
                }
            } else {
                drain_res
            }
        } else {
            drain_res
        };

        // R3-02: Check if this job still belongs to our run_id (not canceled or overwritten)
        let is_current_run = ACTIVE_JOBS
            .lock()
            .map(|jobs| jobs.get(&job_id).map(|j| j.run_id == my_run_id).unwrap_or(false))
            .unwrap_or(false);

        if !is_current_run {
            info!("ℹ️ Job {} worker finished but run_id {} is no longer active", job_id, my_run_id);
            return;
        }

        let has_own_output = final_res
            .detected_filepath
            .as_ref()
            .map(|p| p.exists())
            .unwrap_or(false);

        // TSK-DL-CAPTURE: tải xong thì xoá ngay cookie tạm của cửa sổ bắt video.
        // Giữ lại khi lỗi để nút Thử lại còn dùng được; khởi động app sẽ dọn nốt.
        if final_res.is_success {
            if let Some(file) = usable_cookies_file(req_clone.cookies_file.as_deref()) {
                if capture::is_temp_cookie_file(&app_clone, Path::new(&file)) {
                    let _ = fs::remove_file(&file);
                }
            }
        }

        // v0.9.3: if yt-dlp succeeded but the path it printed is unusable
        // (console-encoding corruption of the log line), recover the real
        // output file from the filesystem before reporting an error.
        let recovered_path: Option<PathBuf> = if final_res.is_success && !has_own_output {
            let found = recover_output_file(&save_dir_clone, &req_clone.url);
            if let Some(ref p) = found {
                info!(
                    "🔎 Recovered output file despite unreadable path in log: {}",
                    p.display()
                );
            }
            found
        } else {
            None
        };
        let effective_output: Option<PathBuf> = if has_own_output {
            final_res.detected_filepath.clone()
        } else {
            recovered_path.clone()
        };
        let effective_name: String = if effective_output.is_some() && !has_own_output {
            effective_output
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
        } else {
            final_res.detected_filename.clone()
        };

        // v0.9.11: separate subtitle pass — the video is already on disk, so a
        // YouTube 429 on translated tracks can never hurt the download result.
        let subs_langs: Option<Vec<String>> = if final_res.is_success
            && req_clone.extract_subtitles
            && effective_output.is_some()
        {
            let video_fname = effective_output
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| effective_name.clone());
            let langs: Vec<String> = req_clone
                .subtitle_langs
                .clone()
                .filter(|l| !l.is_empty())
                .unwrap_or_else(|| {
                    DEFAULT_SUBTITLE_LANGS.iter().map(|s| s.to_string()).collect()
                });
            info!(
                "🎬 job {}: fetching subtitle tracks (separate pass) for {}",
                job_id, video_fname
            );
            let (sub_browser, sub_file) = resolve_cookie_args(&req_clone);
            match fetch_subtitles_pass(
                &ytdlp_bin_clone,
                &save_dir_clone,
                &req_clone.url,
                &video_fname,
                js_runtime_token.as_deref(),
                &langs,
                sub_browser.as_deref(),
                sub_file.as_deref(),
            ) {
                Ok(found) => {
                    info!("📝 job {}: subtitle langs on disk: {:?}", job_id, found);
                    Some(found)
                }
                Err(e) => {
                    // Phụ đề hỏng KHÔNG được làm hỏng kết quả tải video.
                    warn!("⚠️ job {}: subtitle pass failed: {}", job_id, e);
                    None
                }
            }
        } else {
            None
        };

        // TSK-FEAT-DL-PLATFORMS-REUP: chuyển `.info.json` (do --write-info-json
        // tạo) thành `.info.txt` (UTF-8 BOM) để viết lại caption. Lỗi ở bước
        // này KHÔNG được làm hỏng kết quả tải video.
        if final_res.is_success && req_clone.reup.clone().unwrap_or_default().write_info {
            if let Some(ref out) = effective_output {
                match reup::finalize_info_txt(out) {
                    Ok(Some(p)) => info!("🧾 job {}: đã ghi metadata {}", job_id, p.display()),
                    Ok(None) => {
                        warn!("🧾 job {}: bật metadata nhưng không thấy file .info.json", job_id)
                    }
                    Err(e) => warn!("⚠️ job {}: không ghi được .info.txt: {:#}", job_id, e),
                }
            }
        }

        // v0.9.6: ground-truth size + resolution of the finished file, used
        // for the completed row and the `downloader:meta` event.
        let (probed_size, probed_resolution) = effective_output
            .as_ref()
            .map(|p| probe_media_meta(p))
            .unwrap_or((None, None));

        if final_res.is_success && final_res.skipped_archive {
            // TSK-FEAT-DL-PLATFORMS-REUP: `--download-archive` đã bỏ qua vì video
            // có trong sổ đã tải — báo "Đã tải trước đó", KHÔNG phải lỗi.
            info!("↩️ Downloader job {} bỏ qua: đã có trong sổ đã tải", job_id);
            let _ = app_clone.emit(
                "downloader:progress",
                DownloadProgressPayload {
                    id: job_id.clone(),
                    status: "completed".to_string(),
                    percent: 100.0,
                    speed: "0 B/s".to_string(),
                    eta: "00:00".to_string(),
                    size_text: "Đã tải trước đó".to_string(),
                    filename: final_res.detected_filename.clone(),
                    file_path: effective_output
                        .as_ref()
                        .map(|p| p.to_string_lossy().to_string()),
                    error: None,
                    run_id: Some(my_run_id),
                },
            );
            let _ = app_clone.emit(
                "downloader:meta",
                DownloadMetaPayload {
                    id: job_id.clone(),
                    size_text: None,
                    resolution: None,
                    subs_langs: None,
                },
            );
        } else if final_res.is_success && effective_output.is_some() {
            info!("✅ Downloader job {} finished successfully", job_id);
            let _ = app_clone.emit(
                "downloader:progress",
                DownloadProgressPayload {
                    id: job_id.clone(),
                    status: "completed".to_string(),
                    percent: 100.0,
                    speed: "0 B/s".to_string(),
                    eta: "00:00".to_string(),
                    size_text: probed_size.clone().unwrap_or_else(|| final_res.current_size.clone()),
                    filename: effective_name,
                    file_path: effective_output.as_ref().map(|p| p.to_string_lossy().to_string()),
                    error: None,
                    run_id: Some(my_run_id),
                },
            );
            let _ = app_clone.emit(
                "downloader:meta",
                DownloadMetaPayload {
                    id: job_id.clone(),
                    size_text: probed_size.clone(),
                    resolution: probed_resolution.clone(),
                    subs_langs: subs_langs.clone(),
                },
            );
        } else if is_subtitle_only_failure(req_clone.extract_subtitles, &final_res.stderr_text, has_own_output) {
            // v0.9.2 (429 bug): media file exists on disk; only subtitle
            // downloads were rate-limited. Complete the job with a visible
            // warning instead of discarding the video into an error state.
            let warning = "Video đã tải xong nhưng phụ đề chưa tải được do YouTube giới hạn tạm thời (HTTP 429). Thử lại sau vài phút để lấy phụ đề.";
            warn!("⚠️ Downloader job {} completed without subtitles: {}", job_id, warning);
            let _ = app_clone.emit(
                "downloader:progress",
                DownloadProgressPayload {
                    id: job_id.clone(),
                    status: "completed".to_string(),
                    percent: 100.0,
                    speed: "0 B/s".to_string(),
                    eta: "00:00".to_string(),
                    size_text: probed_size.clone().unwrap_or_else(|| final_res.current_size.clone()),
                    filename: final_res.detected_filename,
                    file_path: final_res.detected_filepath.as_ref().map(|p| p.to_string_lossy().to_string()),
                    error: Some(warning.to_string()),
                    run_id: Some(my_run_id),
                },
            );
            let _ = app_clone.emit(
                "downloader:meta",
                DownloadMetaPayload {
                    id: job_id.clone(),
                    size_text: probed_size.clone(),
                    resolution: probed_resolution.clone(),
                    subs_langs: None,
                },
            );
        } else {
            let err_msg = if !final_res.stderr_text.trim().is_empty() {
                final_res.stderr_text.trim().to_string()
            } else if final_res.is_success && !has_own_output {
                "yt-dlp đã thoát thành công nhưng không in ra đường dẫn file (có thể link chết hoặc bị chặn khu vực)".to_string()
            } else {
                "Tải video thất bại (kiểm tra kết nối mạng hoặc bản quyền)".to_string()
            };
            warn!("❌ Downloader job {} failed: {}", job_id, err_msg);
            let err_msg = download_error_message(&req_clone, err_msg);
            let _ = app_clone.emit(
                "downloader:progress",
                DownloadProgressPayload {
                    id: job_id.clone(),
                    status: "error".to_string(),
                    percent: final_res.last_percent,
                    speed: "0 B/s".to_string(),
                    eta: "--:--".to_string(),
                    size_text: final_res.current_size,
                    filename: final_res.detected_filename,
                    file_path: None,
                    error: Some(err_msg),
                    run_id: Some(my_run_id),
                },
            );
        }

        // R3-02: Only remove if still our run_id
        if let Ok(mut jobs) = ACTIVE_JOBS.lock() {
            if let Some(job) = jobs.get(&job_id) {
                if job.run_id == my_run_id {
                    jobs.remove(&job_id);
                }
            }
        }
    });

    Ok(())
}

/// Instant cancel of download: kills PID tree and purges ONLY the residual
/// `.part` / `.ytdl` files that belong to this job — never scans the whole
/// save directory. (BUG-047)
///
/// R2-08.2: pop the job out of the map FIRST and drop the mutex before
/// doing anything that could block (kill, file IO). Old code held the
/// lock across `kill_pid` (taskkill /T) and `fs::remove_file` which
/// deadlocked against the worker thread's own `ACTIVE_JOBS.lock()` in its
/// stdout reader loop.
///
/// R2-08.4: unknown id returns an explicit `Err` instead of silently
/// emitting a fake "cancelled" event for a job that never existed.
pub fn cancel_download(app: &AppHandle, id: &str) -> Result<()> {
    // 1. Remove from map and drop the lock immediately.
    let job = ACTIVE_JOBS
        .lock()
        .ok()
        .and_then(|mut jobs| jobs.remove(id));
    let job = match job {
        Some(j) => j,
        None => {
            return Err(anyhow::anyhow!("Không tìm thấy việc này (id: {})", id));
        }
    };

    // 2. Mutex is released here. Kill + IO happen without blocking the
    //    worker thread's progress reader.
    kill_pid(job.pid);
    #[cfg(windows)]
    if let Some(h_raw) = job.job_handle {
        let h = windows::Win32::Foundation::HANDLE(h_raw as _);
        unsafe {
            let _ = CloseHandle(h);
        }
    }

    // BUG-047: only delete the residual partial files for *this* job.
    let candidates: Vec<PathBuf> = if let Some(dest) = job.dest_path.as_ref() {
        let mut files = vec![
            dest.clone(),
            with_extension(dest, "part"),
            with_extension(dest, "ytdl"),
        ];
        files.extend(fragment_leftovers(dest));
        files
    } else {
        vec![]
    };
    for p in &candidates {
        let _ = fs::remove_file(p);
    }

    let _ = app.emit(
        "downloader:progress",
        DownloadProgressPayload {
            id: id.to_string(),
            status: "cancelled".to_string(),
            percent: 0.0,
            speed: "0 B/s".to_string(),
            eta: "--:--".to_string(),
            size_text: "".to_string(),
            filename: "".to_string(),
            file_path: None,
            error: None,
            run_id: Some(job.run_id),
        },
    );
    Ok(())
}

/// File phân mảnh dở của đúng 1 video (`<tên>.part-Frag12`, `<tên>.part-Frag12.part`).
/// Tải song song `--concurrent-fragments` mới sinh ra các file này. Chỉ so tiền tố
/// tên file của chính job, không quét bừa cả thư mục (BUG-047).
fn fragment_leftovers(dest: &Path) -> Vec<PathBuf> {
    let (Some(dir), Some(name)) = (dest.parent(), dest.file_name()) else {
        return Vec::new();
    };
    let prefix = format!("{}.part-Frag", name.to_string_lossy());
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(&prefix))
        .map(|e| e.path())
        .collect()
}

/// Append a partial-download extension to a path.
/// e.g. `clip.mp4` + `"part"` -> `clip.mp4.part`,
///      `clip.mp4` + `"ytdl"` -> `clip.mp4.ytdl`.
/// (R2-04: the previous version used `Path::set_extension`, which REPLACES
/// the extension. That meant `clip.mp4` + `"part"` collapsed to `clip.part`
/// and we never found the leftover partial download on cancel. yt-dlp keeps
/// the full original filename and appends the suffix.)
fn with_extension(path: &Path, ext: &str) -> PathBuf {
    let mut s = path.as_os_str().to_os_string();
    s.push(".");
    s.push(ext);
    PathBuf::from(s)
}

/// v0.9.6: human-friendly byte size ("309.7 MB", "1.20 GB", "512 KB").
fn format_size_text(bytes: u64) -> String {
    let mb = bytes as f64 / 1_048_576.0;
    if mb >= 1024.0 {
        format!("{:.2} GB", mb / 1024.0)
    } else if mb >= 1.0 {
        format!("{:.1} MB", mb)
    } else {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    }
}

/// v0.9.6: best-effort probe of a finished media file's video resolution
/// via the ffprobe shipped next to the app's ffmpeg. Returns `None` on any
/// failure so callers can simply skip displaying it.
fn probe_video_resolution(path: &Path) -> Option<String> {
    let ffprobe = crate::dubbing::find_ffmpeg().with_file_name(if cfg!(windows) {
        "ffprobe.exe"
    } else {
        "ffprobe"
    });
    let mut cmd = if ffprobe.exists() {
        Command::new(&ffprobe)
    } else {
        Command::new("ffprobe")
    };
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let out = cmd
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height",
            "-of",
            "csv=s=x:p=0",
        ])
        .arg(path)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// v0.9.6: size + resolution of a finished media file (best effort).
pub fn probe_media_meta(path: &Path) -> (Option<String>, Option<String>) {
    let size_text = fs::metadata(path).ok().map(|m| format_size_text(m.len()));
    let resolution = probe_video_resolution(path);
    (size_text, resolution)
}

/// v0.9.6: metadata emitted once per completed download (`downloader:meta`),
/// kept separate from the progress payload so nothing else has to change.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadMetaPayload {
    pub id: String,
    #[serde(default)]
    pub size_text: Option<String>,
    #[serde(default)]
    pub resolution: Option<String>,
    /// v0.9.11: subtitle langs that actually landed on disk (None = not asked).
    #[serde(default)]
    pub subs_langs: Option<Vec<String>>,
}

/// v0.9.6: on-demand metadata for the download list (lazy backfill for
/// items that completed before this feature existed).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMeta {
    pub size_text: Option<String>,
    pub resolution: Option<String>,
    /// v0.9.11: subtitle langs sitting next to this file (None when none).
    #[serde(default)]
    pub subs_langs: Option<Vec<String>>,
}

pub fn file_meta(path_str: &str) -> Option<FileMeta> {
    let p = Path::new(path_str);
    if !p.is_file() {
        return None;
    }
    let (size_text, resolution) = probe_media_meta(p);
    let file_name = p
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let subs_langs = p
        .parent()
        .map(|dir| scan_subtitle_langs(dir, &file_name))
        .filter(|langs| !langs.is_empty());
    Some(FileMeta {
        size_text,
        resolution,
        subs_langs,
    })
}

/// Pause download: gracefully stops the process while keeping .part file intact for resume
///
/// R2-08.2: same fix as `cancel_download` — pop from map, drop lock, then
/// kill. R2-08.4: unknown id returns `Err` so the UI can show the failure.
pub fn pause_download(app: &AppHandle, id: &str) -> Result<()> {
    let job = ACTIVE_JOBS
        .lock()
        .ok()
        .and_then(|mut jobs| jobs.remove(id));
    let job = match job {
        Some(j) => j,
        None => {
            return Err(anyhow::anyhow!("Không tìm thấy việc này (id: {})", id));
        }
    };

    kill_pid(job.pid);
    #[cfg(windows)]
    if let Some(h_raw) = job.job_handle {
        let h = windows::Win32::Foundation::HANDLE(h_raw as _);
        unsafe {
            let _ = CloseHandle(h);
        }
    }

    let _ = app.emit(
        "downloader:progress",
        DownloadProgressPayload {
            id: id.to_string(),
            status: "paused".to_string(),
            percent: 0.0,
            speed: "0 B/s".to_string(),
            eta: "Tạm dừng".to_string(),
            size_text: "".to_string(),
            filename: "".to_string(),
            file_path: None,
            error: None,
            run_id: Some(job.run_id),
        },
    );
    Ok(())
}

/// Kill process tree via taskkill on Windows
fn kill_pid(pid: u32) {
    if pid > 0 {
        #[cfg(windows)]
        {
            let _ = Command::new("taskkill")
                .args(["/PID", &pid.to_string(), "/T", "/F"])
                .creation_flags(CREATE_NO_WINDOW)
                .status();
        }
        #[cfg(not(windows))]
        {
            let _ = Command::new("kill")
                .args(["-9", &pid.to_string()])
                .status();
        }
    }
}

/// R2-08.1: create a Windows Job Object, set KILL_ON_JOB_CLOSE on it, and
/// assign the given PID to it. Returns the raw HANDLE as `isize` so callers
/// can stash it on `ActiveJob` and close it later. Returns `None` on any
/// failure (logged but non-fatal — `kill_pid` via taskkill still works as a
/// belt-and-braces backup).
#[cfg(windows)]
unsafe fn create_kill_on_close_job(pid: u32) -> Option<isize> {
    use windows::Win32::System::Threading::PROCESS_ACCESS_RIGHTS;

    // PROCESS_SET_QUOTA + PROCESS_TERMINATE — the rights Microsoft documents
    // as required for AssignProcessToJobObject().
    let desired = PROCESS_ACCESS_RIGHTS(PROCESS_SET_QUOTA.0 | PROCESS_TERMINATE.0);
    let proc_handle = match OpenProcess(desired, false, pid) {
        Ok(h) => h,
        Err(e) => {
            warn!(
                "JobObject: OpenProcess(pid={}) thất bại ({}); KILL_ON_JOB_CLOSE sẽ không hoạt động cho job này",
                pid, e
            );
            return None;
        }
    };

    let result = (|| -> Option<isize> {
        let job = CreateJobObjectW(None, None).ok()?;
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &mut info as *mut _ as *const _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
        .ok()?;
        AssignProcessToJobObject(job, proc_handle).ok()?;
        Some(job.0 as isize)
    })();

    // We don't need the process handle any more — closing it does NOT remove
    // the process from the job (Windows semantics).
    let _ = CloseHandle(proc_handle);

    if result.is_none() {
        warn!("JobObject: tạo/gán job cho pid={} thất bại; kill-on-exit dùng taskkill fallback", pid);
    }
    result
}

/// R2-08.1: gọi từ `RunEvent::Exit` hook trong `lib.rs`. Đóng tất cả Job
/// Object handle đang mở — `KILL_ON_JOB_CLOSE` đảm bảo mọi tiến trình con
/// cháu (yt-dlp, ffmpeg, ffprobe) đều bị kill khi handle cuối cùng đóng.
#[cfg(windows)]
pub fn shutdown_all_jobs() {
    if let Ok(jobs) = ACTIVE_JOBS.lock() {
        for (_id, job) in jobs.iter() {
            if let Some(h_raw) = job.job_handle {
                let h = windows::Win32::Foundation::HANDLE(h_raw as _);
                unsafe {
                    let _ = CloseHandle(h);
                }
            }
        }
    }
}

#[cfg(not(windows))]
pub fn shutdown_all_jobs() {
    // No-op on non-Windows: child processes are tracked by pid only and
    // `kill_pid` already ran on cancel/pause.
}

/// Open downloads folder in Windows Explorer
pub fn open_downloads_folder(app: &AppHandle) -> Result<()> {
    let dir = get_downloads_dir(app);
    #[cfg(windows)]
    {
        let mut cmd = Command::new("explorer.exe");
        cmd.arg(&dir);
        cmd.spawn()?;
    }
    Ok(())
}

/// R2-09.7: lightweight existence check so the UI can disable the
/// "Tạo Phụ Đề / Lồng Tiếng" pipeline-bridge buttons when the file yt-dlp
/// reported has since been deleted (or was never really written).
/// Cheap on Windows — just a `GetFileAttributesExW` underneath.
pub fn check_file_exists(path_str: &str) -> bool {
    if path_str.trim().is_empty() {
        return false;
    }
    Path::new(path_str).exists()
}

/// Reveal downloaded file in Windows Explorer with the file selected.
/// v0.9.4: use the shell API `SHOpenFolderAndSelectItems` instead of
/// spawning `explorer.exe /select,...`. The spawned form silently failed
/// (Rust argv quoting makes explorer mis-parse the `/select` argument —
/// the window never opened; verified via GUI test) while the shell API
/// handles exotic characters natively.
#[cfg(windows)]
pub fn reveal_downloaded_file(path_str: &str) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::UI::Shell::Common::ITEMIDLIST;
    use windows::Win32::UI::Shell::{ILFree, SHOpenFolderAndSelectItems, SHParseDisplayName};

    let p = Path::new(path_str);
    if !p.exists() {
        return Err(anyhow::anyhow!("File không tồn tại: {path_str}"));
    }
    let wide: Vec<u16> = p
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut pidl: *mut ITEMIDLIST = std::ptr::null_mut();
    unsafe {
        SHParseDisplayName(
            windows::core::PCWSTR(wide.as_ptr()),
            None,
            &mut pidl,
            0,
            None,
        )
        .map_err(|e| anyhow::anyhow!("Không phân giải được đường dẫn: {} ({e})", p.display()))?;
        let result = SHOpenFolderAndSelectItems(pidl as *const ITEMIDLIST, None, 0);
        ILFree(Some(pidl as *const ITEMIDLIST));
        result.map_err(|e| anyhow::anyhow!("Không mở được thư mục chứa file ({e})"))?;
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn reveal_downloaded_file(path_str: &str) -> Result<()> {
    let p = Path::new(path_str);
    if !p.exists() {
        return Err(anyhow::anyhow!("File không tồn tại: {path_str}"));
    }
    Ok(())
}

/// v0.9.4: open a downloaded file with its default application (media
/// player for videos). Uses ShellExecuteW("open") on Windows so file
/// associations and exotic characters in the path are handled by the shell
/// itself instead of fragile command-line quoting.
#[cfg(windows)]
pub fn open_downloaded_file(path_str: &str) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let p = Path::new(path_str);
    if !p.exists() {
        return Err(anyhow::anyhow!("File không tồn tại: {path_str}"));
    }
    let file_wide: Vec<u16> = p
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let verb_wide: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
    let result = unsafe {
        ShellExecuteW(
            None,
            windows::core::PCWSTR(verb_wide.as_ptr()),
            windows::core::PCWSTR(file_wide.as_ptr()),
            windows::core::PCWSTR::null(),
            windows::core::PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // Per Win32 docs a return value <= 32 indicates failure.
    if result.0 as usize <= 32 {
        return Err(anyhow::anyhow!("Không mở được file: {path_str}"));
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn open_downloaded_file(path_str: &str) -> Result<()> {
    let p = Path::new(path_str);
    if !p.exists() {
        return Err(anyhow::anyhow!("File không tồn tại: {path_str}"));
    }
    Command::new("xdg-open").arg(p).spawn()?;
    Ok(())
}

/// BUG-051: how many bytes are free on the volume that would hold `path`.
/// Returns `None` on non-Windows platforms.
#[cfg(windows)]
pub fn disk_free_bytes(path: &Path) -> Result<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut free_bytes: u64 = 0;
    let result = unsafe {
        GetDiskFreeSpaceExW(
            windows::core::PCWSTR(wide.as_ptr()),
            Some(&mut free_bytes),
            None,
            None,
        )
    };
    if result.is_err() {
        return Err(anyhow::anyhow!(
            "Không lấy được dung lượng trống ổ đĩa cho {}",
            path.display()
        ));
    }
    Ok(free_bytes)
}

#[cfg(not(windows))]
pub fn disk_free_bytes(_path: &Path) -> Result<u64> {
    Err(anyhow::anyhow!("disk_free_bytes chỉ hỗ trợ Windows"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_downloads_dir_is_visible_subfolder_of_windows_downloads() {
        let user = Path::new(r"C:\Users\x\Downloads");
        assert_eq!(
            downloads_dir_in(user),
            PathBuf::from(r"C:\Users\x\Downloads\Sublix Downloads")
        );
    }

    #[test]
    fn test_platform_detection() {
        assert_eq!(get_platform("https://www.youtube.com/watch?v=dQw4w9WgXcQ"), "youtube");
        assert_eq!(get_platform("https://youtu.be/dQw4w9WgXcQ"), "youtube");
        assert_eq!(get_platform("https://www.tiktok.com/@creator/video/12345"), "tiktok");
        assert_eq!(get_platform("https://www.douyin.com/video/12345"), "douyin");
        assert_eq!(get_platform("https://www.bilibili.com/video/BV1xx411c7mD"), "bilibili");
        assert_eq!(get_platform("https://www.facebook.com/watch/?v=123"), "facebook");
        assert_eq!(get_platform("https://fb.watch/123"), "facebook");
        assert_eq!(get_platform("https://x.com/user/status/123"), "twitter");
        assert_eq!(get_platform("https://twitter.com/user/status/123"), "twitter");
        assert_eq!(get_platform("https://www.instagram.com/reel/123"), "instagram");
        assert_eq!(get_platform("https://vimeo.com/123"), "vimeo");
        assert_eq!(get_platform("https://soundcloud.com/artist/song"), "soundcloud");
        assert_eq!(get_platform("https://www.reddit.com/r/videos/comments/123"), "reddit");
        assert_eq!(get_platform("https://www.twitch.tv/streamer"), "twitch");

        // False positive prevention tests
        assert_eq!(get_platform("https://www.fox.com/news"), "generic_video");
        assert_eq!(get_platform("https://evil-facebook.com.scam.io/clip"), "generic_video");
        assert_eq!(get_platform("https://myyoutube.org.attacker.com/v"), "generic_video");
    }

    #[test]
    fn test_chinese_platform_detection() {
        // Nền tảng Trung Quốc — yt-dlp 2026.08.19 có extractor cho hầu hết.
        assert_eq!(get_platform("https://www.bilibili.com/video/BV1xx411c7mD"), "bilibili");
        assert_eq!(get_platform("https://b23.tv/abcdef"), "bilibili");
        assert_eq!(get_platform("https://www.douyin.com/video/123"), "douyin");
        assert_eq!(get_platform("https://v.douyin.com/abc123/"), "douyin");
        assert_eq!(get_platform("https://www.kuaishou.com/short-video/3xabcdef"), "kuaishou");
        assert_eq!(get_platform("https://www.xiaohongshu.com/explore/123"), "xiaohongshu");
        assert_eq!(get_platform("https://xhslink.com/a/abcdef"), "xiaohongshu");
        assert_eq!(get_platform("https://www.ixigua.com/123456"), "ixigua");
        assert_eq!(get_platform("https://www.huya.com/12345"), "huya");
        assert_eq!(get_platform("https://www.douyu.com/12345"), "douyu");
        assert_eq!(get_platform("https://v.youku.com/v_show/id_xNTg1.html"), "youku");
        assert_eq!(get_platform("https://www.iqiyi.com/v_19rr7depxo.html"), "iqiyi");
        assert_eq!(get_platform("https://weibo.com/tv/show/1234567890"), "weibo");
        assert_eq!(get_platform("https://www.acfun.cn/v/ac12345"), "acfun");
        assert_eq!(get_platform("https://tv.cctv.com/2020/01/01/VIDE.shtml"), "cctv");
        assert_eq!(get_platform("https://v.qq.com/x/cover/abc123.html"), "vqq");
        assert_eq!(get_platform("https://www.mgtv.com/b/334442/1234567.html"), "mgtv");
        assert_eq!(get_platform("https://www.migu.cn/video/12345678"), "migu");
        assert_eq!(get_platform("https://www.nicovideo.jp/watch/sm9"), "niconico");
        assert_eq!(get_platform("https://wppilot.com/channels/abc"), "wppilot");

        // Không được khớp nhầm do hậu tố tên miền.
        assert_eq!(get_platform("https://www.notbilibili.com.evil.io/v/1"), "generic_video");
        assert_eq!(get_platform("https://fake-huya.example.com/1"), "generic_video");
    }

    #[test]
    fn test_subtitle_lang_patterns_youtube_unchanged() {
        // YouTube / mặc định: GIỮ NGUYÊN hành vi cũ (vi,en,ja,zh).
        let p = subtitle_lang_patterns("youtube", &[]);
        assert_eq!(p, vec!["vi", "en", "ja", "zh"]);
        let p2 = subtitle_lang_patterns("generic_video", &[]);
        assert_eq!(p2, vec!["vi", "en", "ja", "zh"]);
        // Danh sách rỗng → dùng mặc định.
        assert_eq!(
            subtitle_lang_patterns("bilibili", &[]),
            vec![
                "vi", "vi.*", "en", "en.*", "ja", "ja.*", "zh", "zh.*", "ai.*"
            ]
        );
    }

    #[test]
    fn test_subtitle_lang_patterns_bilibili_region_codes() {
        // yt-dlp so khớp --sub-langs bằng regex FULLMATCH → "en" KHÔNG khớp
        // "en-US" của Bilibili, nên phải có "en.*" và "zh.*" (và "ai.*" cho
        // phụ đề AI tự sinh có mã "ai-zh"/"ai-en").
        let p = subtitle_lang_patterns("bilibili", &["en".to_string(), "zh".to_string()]);
        assert!(p.contains(&"en".to_string()));
        assert!(p.contains(&"en.*".to_string()));
        assert!(p.contains(&"zh".to_string()));
        assert!(p.contains(&"zh.*".to_string()));
        assert!(p.contains(&"ai.*".to_string()));
        // Không được lấy track "danmaku" (XML bình luận, không phải phụ đề).
        assert!(!p.iter().any(|x| x.contains("danmaku")));
        assert!(!p.iter().any(|x| x == "*" || x == ".*"));
    }

    #[test]
    fn captured_link_403_does_not_ask_for_cookies_file() {
        let mut req: DownloadRequest = serde_json::from_value(serde_json::json!({
            "id": "x", "url": "https://cdn.vn/a.m3u8", "format": "max",
            "browser_cookies": null, "extract_subtitles": false
        }))
        .expect("request");
        let stderr = "ERROR: unable to download: HTTP Error 403: Forbidden".to_string();
        assert!(download_error_message(&req, stderr.clone()).contains("cookies.txt"));
        req.referer = Some("https://a.vn/xem".to_string());
        let msg = download_error_message(&req, stderr);
        assert!(msg.contains("từ chối") && !msg.contains("cookies.txt"));
    }

    #[test]
    fn test_platform_error_hint_vietnamese() {
        // Các chuỗi lỗi dưới đây là output THẬT của yt-dlp 2026.08.19 chạy
        // thật trên máy (xem báo cáo) — không phải ví dụ bịa.
        let h = platform_error_hint(
            "bilibili",
            "ERROR: [BiliBili] 1bE421w78J: Unable to download webpage: HTTP Error 412: \
             Precondition Failed (caused by <HTTPError 412: Precondition Failed>)",
        )
        .expect("hint for bilibili 412");
        assert!(h.contains("412"));

        let h2 = platform_error_hint(
            "douyin",
            "ERROR: [Douyin] 6961737553342991651: Fresh cookies (not necessarily logged in) are needed",
        )
        .expect("hint for douyin cookies");
        assert!(h2.contains("cookie"));
        assert!(h2.contains("Douyin"));

        let h3 = platform_error_hint(
            "ixigua",
            "ERROR: [Ixigua] 735829305529146885: Cookies (not necessarily logged in) are needed",
        )
        .expect("hint for ixigua cookies");
        assert!(h3.contains("cookie"));
        assert!(h3.contains("Xigua"));

        let h4 = platform_error_hint(
            "bilibili",
            "ERROR: [BiliBili] BV1bE421w78J: Subtitles are only available when logged in.",
        )
        .expect("hint for bilibili login");
        assert!(h4.contains("cookie"));

        // Nền tảng chưa được yt-dlp hỗ trợ.
        let drm = platform_error_hint("generic_video", "ERROR: [generic] x: This video is DRM protected")
            .expect("DRM hint");
        assert!(drm.contains("DRM"));
        let unknown = platform_error_hint("generic_video", "ERROR: Unsupported URL: https://a.vn/x")
            .expect("generic hint");
        assert!(unknown.contains("Bắt video từ trang"));
        let h5 = platform_error_hint("kuaishou", "ERROR: Unsupported URL: https://www.kuaishou.com/x")
            .expect("hint unsupported");
        assert!(h5.contains("yt-dlp"));
        // Lỗi lạ → không đoán bừa.
        assert!(platform_error_hint("youtube", "ERROR: something else entirely").is_none());
    }

    #[test]
    fn test_subtitle_lang_patterns_mgtv_underscore_codes() {
        // MangoTV dùng mã `zh_hk` (gạch dưới) → `zh.*` phải khớp.
        let p = subtitle_lang_patterns("mgtv", &[]);
        assert!(p.contains(&"zh".to_string()));
        assert!(p.contains(&"zh.*".to_string()));
        // Không có mã "ai-*" trên MangoTV.
        assert!(!p.contains(&"ai.*".to_string()));
    }

    #[test]
    fn test_subtitle_manifest_records_platform_source() {
        let dir = std::env::temp_dir().join(format!("sublix_manifest_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::create_dir_all(&dir);
        let fname = "Video [BV1bE421w78J].mp4";
        fs::write(dir.join("Video [BV1bE421w78J].zh-CN.srt"), b"x").expect("write srt");

        // Manifest ghi đúng nền tảng.
        mark_downloaded_subtitles(
            &dir,
            fname,
            "https://www.bilibili.com/video/BV1bE421w78J",
            &["zh-CN".to_string()],
            "bilibili",
        );
        assert_eq!(
            subtitle_source(&dir, "BV1bE421w78J", "zh-CN").as_deref(),
            Some("bilibili")
        );
        // Không phải phụ đề YouTube nữa.
        assert!(!is_youtube_subtitle(&dir, "BV1bE421w78J", "zh-CN"));
        // Ngôn ngữ chưa ghi → None.
        assert_eq!(subtitle_source(&dir, "BV1bE421w78J", "en"), None);

        // Manifest cũ (source="youtube") vẫn đọc được → tương thích ngược.
        let entries = read_subtitle_manifest(&dir);
        let mut legacy = entries;
        legacy.push(serde_json::json!({
            "video_id": "uQnmfEka3vw",
            "lang": "en",
            "source": "youtube",
            "url": "https://www.youtube.com/watch?v=uQnmfEka3vw",
            "file": "V [uQnmfEka3vw].en.srt",
            "downloaded_at": 0,
        }));
        fs::write(
            dir.join(SUBTITLE_MANIFEST_FILENAME),
            serde_json::to_string_pretty(&legacy).expect("json"),
        )
        .expect("write manifest");
        assert!(is_youtube_subtitle(&dir, "uQnmfEka3vw", "en"));
        assert_eq!(
            subtitle_source(&dir, "uQnmfEka3vw", "en").as_deref(),
            Some("youtube")
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_platform_source_label() {
        assert_eq!(platform_source_label("youtube"), Some("YouTube"));
        assert_eq!(platform_source_label("bilibili"), Some("Bilibili"));
        assert_eq!(platform_source_label("douyin"), Some("Douyin"));
        assert_eq!(platform_source_label("nope"), None);
    }

    #[test]
    fn test_url_validation_and_security() {
        // Valid URLs
        assert!(is_valid_http_url("https://www.youtube.com/watch?v=123"));
        assert!(is_valid_http_url("http://example.com/video.mp4"));
        assert!(is_valid_http_url("https://sub.domain.co.uk/path?a=1&b=2"));

        // Shell-injection attack vectors & malformed inputs
        assert!(!is_valid_http_url("--dump-json"));
        assert!(!is_valid_http_url("-x"));
        assert!(!is_valid_http_url("javascript:alert(1)"));
        assert!(!is_valid_http_url("file:///C:/Windows/System32"));
        assert!(!is_valid_http_url("ftp://example.com/file"));
        assert!(!is_valid_http_url("https://localhost")); // no dot in host
        assert!(!is_valid_http_url("https://foo\0bar.com")); // null byte
        assert!(!is_valid_http_url(""));
        assert!(!is_valid_http_url("   "));
    }

    #[test]
    fn test_format_argument_builders() {
        let mp3_args = build_format_args("audio-mp3");
        assert!(mp3_args.contains(&"-x".to_string()));
        assert!(mp3_args.contains(&"mp3".to_string()));

        let m4a_args = build_format_args("audio-m4a");
        assert!(m4a_args.contains(&"-x".to_string()));
        assert!(m4a_args.contains(&"m4a".to_string()));

        let f1080 = build_format_args("1080p");
        assert_eq!(f1080, vec!["-f", "bestvideo[height<=1080]+bestaudio/best[height<=1080]/best"]);

        let f4k = build_format_args("4k");
        assert_eq!(f4k, vec!["-f", "bestvideo[height>=2160]+bestaudio/bestvideo[height>=1440]+bestaudio/best"]);

        let max_args = build_format_args("max");
        assert_eq!(max_args, vec!["-f", "bestvideo+bestaudio/best"]);

        let default_args = build_format_args("other");
        assert_eq!(default_args, vec!["-S", "res:1080,ext:mp4:m4a,size:br"]);
    }

    #[test]
    fn test_file_extension_helpers() {
        let original = Path::new("C:\\Users\\TTC\\Downloads\\my_video.mp4");
        let part = with_extension(original, "part");
        assert_eq!(part, PathBuf::from("C:\\Users\\TTC\\Downloads\\my_video.mp4.part"));

        let ytdl = with_extension(original, "ytdl");
        assert_eq!(ytdl, PathBuf::from("C:\\Users\\TTC\\Downloads\\my_video.mp4.ytdl"));
    }

    #[test]
    fn test_extract_json_object_handles_noise_and_empty() {
        // Clean payload parses directly.
        let clean = r#"{"id": "abc", "title": "Hello"}"#;
        let value = extract_json_object(clean).expect("clean JSON should parse");
        assert_eq!(value["id"], "abc");

        // Banner lines before the payload are skipped.
        let prefixed = format!("Downloading remote components...\nDownloaded\n{clean}");
        let value = extract_json_object(&prefixed).expect("prefixed JSON should parse");
        assert_eq!(value["title"], "Hello");

        // Trailing informational lines after the payload are ignored.
        let suffixed = format!("{clean}\n[debug] finished");
        let value = extract_json_object(&suffixed).expect("suffixed JSON should parse");
        assert_eq!(value["id"], "abc");

        // Empty / non-JSON stdout (the user-facing EOF bug) yields None.
        assert!(extract_json_object("").is_none());
        assert!(extract_json_object("   \r\n").is_none());
        assert!(extract_json_object("WARNING: nothing to dump").is_none());
    }

    #[test]
    fn test_subtitle_only_failure_detection() {
        let sub_429 =
            "ERROR: Unable to download video subtitles for 'vi': HTTP Error 429: Too Many Requests";
        assert!(is_subtitle_only_failure(true, sub_429, true));
        assert!(!is_subtitle_only_failure(false, sub_429, true)); // subtitles not requested
        assert!(!is_subtitle_only_failure(true, sub_429, false)); // no media output on disk
        assert!(!is_subtitle_only_failure(true, "ERROR: Video unavailable", true));
        assert!(!is_subtitle_only_failure(true, "", true));
    }

    #[test]
    fn test_scan_subtitle_langs_and_filename_id() {
        let dir = std::env::temp_dir().join(format!("sublix_subs_scan_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::create_dir_all(&dir);
        fs::write(dir.join("Video [uQnmfEka3vw].en.srt"), b"x").expect("write en");
        fs::write(dir.join("Video [uQnmfEka3vw].vi.srt"), b"x").expect("write vi");
        fs::write(dir.join("Video [uQnmfEka3vw].ja.vtt"), b"x").expect("write vtt decoy");
        fs::write(dir.join("Other [AAAAAAAAAAA].en.srt"), b"x").expect("write decoy");
        let langs = scan_subtitle_langs(&dir, "Video [uQnmfEka3vw].mp4");
        assert_eq!(langs, vec!["en".to_string(), "vi".to_string()]);
        assert_eq!(
            extract_bracketed_video_id("Ti [abc] ghi [uQnmfEka3vw].mp4").as_deref(),
            Some("uQnmfEka3vw")
        );
        assert_eq!(extract_bracketed_video_id("no-brackets.mp4"), None);
        assert!(scan_subtitle_langs(&dir, "no-brackets.mp4").is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_fragment_leftovers_only_match_this_job() {
        let dir = std::env::temp_dir().join(format!("sublix_frag_{}", std::process::id()));
        fs::create_dir_all(&dir).expect("tạo thư mục test");
        let dest = dir.join("a [1].mp4");
        for name in ["a [1].mp4.part-Frag7", "a [1].mp4.part-Frag8.part", "b [2].mp4.part-Frag7"] {
            fs::write(dir.join(name), b"x").expect("ghi file test");
        }
        let mut found: Vec<String> = fragment_leftovers(&dest)
            .iter()
            .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
            .collect();
        found.sort();
        assert_eq!(found, ["a [1].mp4.part-Frag7", "a [1].mp4.part-Frag8.part"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_extract_video_id() {
        assert_eq!(
            extract_video_id("https://www.youtube.com/watch?v=dQw4w9WgXcQ").as_deref(),
            Some("dQw4w9WgXcQ")
        );
        assert_eq!(
            extract_video_id("https://youtu.be/dQw4w9WgXcQ?t=5").as_deref(),
            Some("dQw4w9WgXcQ")
        );
        assert_eq!(
            extract_video_id("https://www.youtube.com/shorts/abcdefghijk").as_deref(),
            Some("abcdefghijk")
        );
        assert_eq!(extract_video_id("https://www.tiktok.com/@a/video/123"), None);
        assert_eq!(extract_video_id("not a url"), None);
    }

    #[test]
    fn test_recover_output_file_finds_media_by_video_id() {
        let dir = std::env::temp_dir().join(format!("sublix_recover_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let target = dir.join("My Video [dQw4w9WgXcQ].mp4");
        fs::write(&target, b"x").expect("write target");
        fs::write(dir.join("Other [AAAAAAAAAAA].mp4"), b"x").expect("write decoy");
        fs::write(dir.join("My Video [dQw4w9WgXcQ].mp4.part"), b"x").expect("write part");
        let found = recover_output_file(&dir, "https://www.youtube.com/watch?v=dQw4w9WgXcQ");
        assert_eq!(found, Some(target));
        // Non-YouTube URLs must not recover anything.
        assert_eq!(recover_output_file(&dir, "https://vimeo.com/12345"), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_find_ytdlp_binary() {
        let bin_res = find_ytdlp(None);
        assert!(bin_res.is_ok(), "yt-dlp should be discoverable on dev machine: {:?}", bin_res.err());
        let bin_path = bin_res.unwrap();
        assert!(bin_path.exists(), "Resolved yt-dlp path must exist on disk: {}", bin_path.display());
    }

    #[test]
    #[cfg(windows)]
    fn test_disk_space_checker() {
        let current_dir = std::env::current_dir().unwrap();
        let free = disk_free_bytes(&current_dir);
        assert!(free.is_ok(), "disk_free_bytes failed: {:?}", free.err());
        assert!(free.unwrap() > 1024 * 1024, "Free disk space should be > 1MB");
    }
}
