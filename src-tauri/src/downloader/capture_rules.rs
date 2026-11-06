//! Quy tắc thuần cho cửa sổ bắt video: phân loại response mạng, khoá chống
//! trùng, đặt tên file, định dạng cookie. Không đụng WebView2 để test được.

use serde::{Deserialize, Serialize};

/// File nhỏ hơn mức này thường là đoạn init, quảng cáo ngắn hoặc phân đoạn lẻ.
const MIN_FILE_BYTES: u64 = 2 * 1024 * 1024;
const MAX_TITLE_CHARS: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaKind {
    Hls,
    Dash,
    File,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Candidate {
    /// Khoá ổn định theo host + path: token trong query đổi thì vẫn là 1 mục.
    pub id: String,
    pub url: String,
    pub kind: MediaKind,
    pub content_type: String,
    pub size: Option<u64>,
    pub page_url: String,
    pub page_title: String,
}

fn path_of(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url).ok()?;
    matches!(parsed.scheme(), "http" | "https").then(|| parsed.path().to_lowercase())
}

fn extension(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or("").rsplit_once('.').map_or("", |(_, ext)| ext)
}

/// Phân loại 1 response. `None` = không phải video đáng đưa vào danh sách.
pub fn classify(
    url: &str,
    content_type: &str,
    status: i32,
    size: Option<u64>,
) -> Option<MediaKind> {
    if status != 200 && status != 206 {
        return None;
    }
    let path = path_of(url)?;
    let ext = extension(&path);
    let mime = content_type.split(';').next().unwrap_or("").trim().to_lowercase();
    if mime.starts_with("text/html") {
        return None;
    }
    if matches!(
        mime.as_str(),
        "application/vnd.apple.mpegurl" | "application/x-mpegurl" | "audio/mpegurl" | "audio/x-mpegurl"
    ) || ext == "m3u8"
    {
        return Some(MediaKind::Hls);
    }
    if mime == "application/dash+xml" || ext == "mpd" {
        return Some(MediaKind::Dash);
    }
    let is_segment = matches!(ext, "ts" | "m4s" | "m4f" | "cmfv" | "cmfa" | "aac" | "vtt" | "key")
        || matches!(mime.as_str(), "video/mp2t" | "video/iso.segment" | "audio/aac");
    if is_segment {
        return None;
    }
    let is_media_mime = mime.starts_with("video/") || mime.starts_with("audio/");
    let is_binary_with_media_ext = matches!(mime.as_str(), "application/octet-stream" | "binary/octet-stream")
        && matches!(ext, "mp4" | "m4v" | "webm" | "mov" | "mkv" | "flv" | "mp3" | "m4a");
    if !is_media_mime && !is_binary_with_media_ext {
        return None;
    }
    if size.is_some_and(|s| s < MIN_FILE_BYTES) {
        return None;
    }
    Some(MediaKind::File)
}

/// Tổng dung lượng từ `Content-Range: bytes 0-1/12345`, rồi tới `Content-Length`.
pub fn total_size(content_range: Option<&str>, content_length: Option<&str>) -> Option<u64> {
    content_range
        .and_then(|r| r.rsplit('/').next())
        .and_then(|t| t.trim().parse().ok())
        .or_else(|| content_length.and_then(|l| l.trim().parse().ok()))
}

/// Khoá chống trùng trong danh sách: bỏ query vì token thay đổi liên tục.
pub fn dedupe_key(url: &str) -> String {
    match url::Url::parse(url) {
        Ok(u) => format!("{}{}", u.host_str().unwrap_or(""), u.path()),
        Err(_) => url.to_string(),
    }
}

/// Hash FNV-1a 8 ký tự, dùng thay `[%(id)s]` cho link trực tiếp (BUG-H32): yt-dlp
/// suy id từ tên file nên mọi `.../index.m3u8` đều ra id `index`.
pub fn url_key(url: &str) -> String {
    let hash = url.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    format!("{:08x}", (hash ^ (hash >> 32)) as u32)
}

/// Biến tiêu đề trang thành phần tên file an toàn cho `-o` của yt-dlp trên Windows.
pub fn safe_title(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .chars()
        .map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c })
        .collect();
    let joined = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let short: String = joined.chars().take(MAX_TITLE_CHARS).collect();
    let trimmed = short.trim_matches(|c: char| c == '.' || c == ' ');
    (!trimmed.is_empty()).then(|| trimmed.replace('%', "%%"))
}

/// Một cookie đọc từ WebView2 trước khi ghi ra file.
#[derive(Debug, Clone, PartialEq)]
pub struct CookieRow {
    pub domain: String,
    pub path: String,
    pub secure: bool,
    /// Unix giây; 0 = cookie phiên.
    pub expires: i64,
    pub name: String,
    pub value: String,
}

/// Nội dung file `cookies.txt` định dạng Netscape cho yt-dlp.
pub fn netscape_file(rows: &[CookieRow]) -> String {
    let mut out = String::from("# Netscape HTTP Cookie File\n");
    for row in rows {
        let has_break = [&row.domain, &row.path, &row.name, &row.value]
            .iter()
            .any(|f| f.contains(['\t', '\r', '\n']));
        if has_break || row.domain.is_empty() {
            continue;
        }
        let domain = if row.domain.starts_with('.') {
            row.domain.clone()
        } else {
            format!(".{}", row.domain)
        };
        out.push_str(&format!(
            "{domain}\tTRUE\t{}\t{}\t{}\t{}\t{}\n",
            row.path,
            if row.secure { "TRUE" } else { "FALSE" },
            row.expires.max(0),
            row.name,
            row.value
        ));
    }
    out
}

/// Wikimedia yêu cầu công cụ tự động khai User-Agent mô tả rõ, nếu không trả 403.
/// Đây là khai đúng danh tính theo chính sách của họ, nên chỉ áp dụng cho tên miền của họ.
pub fn declared_user_agent(url: &str) -> Option<&'static str> {
    let parsed = url::Url::parse(url).ok()?;
    let host = parsed.host_str()?.to_lowercase();
    let is_wikimedia = ["wikimedia.org", "wikipedia.org"]
        .iter()
        .any(|d| host == *d || host.ends_with(&format!(".{d}")));
    is_wikimedia.then_some(concat!(
        "Sublix/",
        env!("CARGO_PKG_VERSION"),
        " (https://github.com/handsomecat101/sublix; desktop video tool) yt-dlp"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: u64 = 1024 * 1024;

    #[test]
    fn manifests_are_detected_by_mime_or_extension() {
        let k = classify("https://a.vn/x/index.m3u8?t=1", "text/plain", 200, None);
        assert_eq!(k, Some(MediaKind::Hls));
        let k = classify("https://a.vn/play", "application/vnd.apple.mpegurl; charset=utf-8", 200, None);
        assert_eq!(k, Some(MediaKind::Hls));
        let k = classify("https://a.vn/manifest", "application/dash+xml", 200, None);
        assert_eq!(k, Some(MediaKind::Dash));
    }

    #[test]
    fn segments_small_files_and_errors_are_ignored() {
        assert_eq!(classify("https://a.vn/seg1.ts", "video/mp2t", 200, Some(5 * MB)), None);
        assert_eq!(classify("https://a.vn/seg1.m4s", "video/mp4", 200, Some(5 * MB)), None);
        assert_eq!(classify("https://a.vn/init.mp4", "video/mp4", 200, Some(1024)), None);
        assert_eq!(classify("https://a.vn/v.mp4", "video/mp4", 403, Some(5 * MB)), None);
        assert_eq!(classify("https://a.vn/v.m3u8", "text/html", 200, None), None);
        assert_eq!(classify("blob:https://a.vn/1", "video/mp4", 200, None), None);
    }

    #[test]
    fn progressive_files_are_detected() {
        assert_eq!(classify("https://a.vn/v.mp4", "video/mp4", 206, Some(9 * MB)), Some(MediaKind::File));
        assert_eq!(classify("https://a.vn/v", "video/webm", 200, None), Some(MediaKind::File));
        let k = classify("https://a.vn/v.mp4", "application/octet-stream", 200, Some(9 * MB));
        assert_eq!(k, Some(MediaKind::File));
        assert_eq!(classify("https://a.vn/a.bin", "application/octet-stream", 200, Some(9 * MB)), None);
    }

    #[test]
    fn size_prefers_content_range_total() {
        assert_eq!(total_size(Some("bytes 0-1/5000"), Some("2")), Some(5000));
        assert_eq!(total_size(Some("bytes 0-1/*"), Some("2")), Some(2));
        assert_eq!(total_size(None, None), None);
    }

    #[test]
    fn declared_user_agent_only_for_wikimedia_hosts() {
        assert!(declared_user_agent("https://upload.wikimedia.org/a.webm").is_some());
        assert!(declared_user_agent("https://en.wikipedia.org/a").is_some());
        assert!(declared_user_agent("https://wikimedia.org.evil.vn/a").is_none());
        assert!(declared_user_agent("https://notwikimedia.org/a").is_none());
        assert!(declared_user_agent("https://vimeo.com/1").is_none());
    }

    #[test]
    fn dedupe_ignores_token_but_url_key_does_not_collide() {
        assert_eq!(dedupe_key("https://a.vn/x.m3u8?t=1"), dedupe_key("https://a.vn/x.m3u8?t=2"));
        assert_ne!(url_key("https://a.vn/index.m3u8"), url_key("https://b.vn/index.m3u8"));
        assert_eq!(url_key("https://a.vn/index.m3u8").len(), 8);
    }

    #[test]
    fn title_is_safe_for_windows_and_ytdlp_template() {
        assert_eq!(safe_title(" a/b: 100% tốt? ").as_deref(), Some("a b 100%% tốt"));
        assert_eq!(safe_title("...").as_deref(), None);
        assert_eq!(safe_title(&"x".repeat(200)).map(|t| t.len()), Some(80));
    }

    #[test]
    fn netscape_format_and_injection_guard() {
        let row = CookieRow {
            domain: "a.vn".into(),
            path: "/".into(),
            secure: true,
            expires: 1_900_000_000,
            name: "sid".into(),
            value: "abc".into(),
        };
        let bad = CookieRow { value: "x\ny".into(), ..row.clone() };
        let text = netscape_file(&[row, bad]);
        assert!(text.starts_with("# Netscape HTTP Cookie File\n"));
        assert!(text.contains(".a.vn\tTRUE\t/\tTRUE\t1900000000\tsid\tabc\n"));
        assert_eq!(text.lines().count(), 2);
    }
}
