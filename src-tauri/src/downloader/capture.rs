//! Cửa sổ bắt video: mở trang trong WebView2 riêng, nghe response mạng và liệt
//! kê manifest/file video để người dùng tự chọn tải.
//!
//! - Cửa sổ này KHÔNG nằm trong `capabilities/default.json`, nên trang ngoài
//!   không gọi được lệnh Tauri.
//! - Không chèn JS, không tự tải, không vượt anti-bot/DRM: chỉ quan sát những
//!   gì trình duyệt đã tải khi người dùng phát video.

use super::capture_rules::{self as rules, Candidate, CookieRow};
use anyhow::{anyhow, Context, Result};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use tracing::{info, warn};

const WINDOW_LABEL: &str = "capture";
const MAX_CANDIDATES: usize = 50;
const COOKIE_DIR: &str = "capture_cookies";

static CANDIDATES: LazyLock<Mutex<Vec<Candidate>>> = LazyLock::new(|| Mutex::new(Vec::new()));

fn reset_candidates() {
    if let Ok(mut list) = CANDIDATES.lock() {
        list.clear();
    }
}

/// Thêm hoặc làm mới 1 mục. Trả `true` khi danh sách đổi (cần báo giao diện).
fn remember(candidate: &Candidate) -> bool {
    let Ok(mut list) = CANDIDATES.lock() else {
        return false;
    };
    if let Some(existing) = list.iter_mut().find(|c| c.id == candidate.id) {
        let changed = *existing != *candidate;
        *existing = candidate.clone();
        return changed;
    }
    if list.len() >= MAX_CANDIDATES {
        list.remove(0);
    }
    list.push(candidate.clone());
    true
}

pub fn candidates() -> Vec<Candidate> {
    CANDIDATES.lock().map(|l| l.clone()).unwrap_or_default()
}

/// Mở (hoặc chuyển trang) cửa sổ bắt video.
pub fn open(app: &AppHandle, url: &str) -> Result<()> {
    if !super::is_valid_http_url(url) {
        return Err(anyhow!("Link không hợp lệ: chỉ chấp nhận URL http(s)://"));
    }
    let target = url::Url::parse(url.trim()).context("Link không hợp lệ")?;
    reset_candidates();
    if let Some(window) = app.get_webview_window(WINDOW_LABEL) {
        window.navigate(target).context("Không chuyển được trang")?;
        let _ = window.set_focus();
        return Ok(());
    }
    let window = WebviewWindowBuilder::new(app, WINDOW_LABEL, WebviewUrl::External(target))
        .title("Sublix — Bắt video (hãy bấm phát video trên trang)")
        .inner_size(1120.0, 780.0)
        .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
        .build()
        .context("Không mở được cửa sổ bắt video")?;
    let closed = app.clone();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            let _ = closed.emit("capture:closed", ());
        }
    });
    platform::attach(&window, app.clone())
}

pub fn close(app: &AppHandle) -> Result<()> {
    if let Some(window) = app.get_webview_window(WINDOW_LABEL) {
        window.close().context("Không đóng được cửa sổ bắt video")?;
    }
    Ok(())
}

fn cookie_dir(app: &AppHandle) -> Result<PathBuf> {
    Ok(app.path().app_local_data_dir().context("Không tìm thấy thư mục dữ liệu")?.join(COOKIE_DIR))
}

/// File cookie do chính cửa sổ này tạo (chỉ những file này mới được tự xoá).
pub fn is_temp_cookie_file(app: &AppHandle, path: &Path) -> bool {
    cookie_dir(app).map(|dir| path.starts_with(dir)).unwrap_or(false)
}

/// Dọn cookie tạm còn sót khi app khởi động (tắt app giữa lúc tải).
pub fn purge_temp_cookies(app: &AppHandle) {
    if let Ok(dir) = cookie_dir(app) {
        if dir.exists() {
            if let Err(e) = std::fs::remove_dir_all(&dir) {
                warn!("Không dọn được cookie tạm: {}", e);
            }
        }
    }
}

/// Ghi cookie của trang và của link video ra file tạm cho yt-dlp.
/// `Ok(None)` khi không có cookie nào, hoặc cửa sổ đã đóng.
pub fn export_cookies(app: &AppHandle, media_url: &str, page_url: &str) -> Result<Option<String>> {
    let Some(window) = app.get_webview_window(WINDOW_LABEL) else {
        return Ok(None);
    };
    let mut rows: Vec<CookieRow> = Vec::new();
    for uri in [page_url, media_url] {
        if !super::is_valid_http_url(uri) {
            continue;
        }
        for row in platform::read_cookies(&window, uri)? {
            let duplicate = rows
                .iter()
                .any(|r| r.domain == row.domain && r.path == row.path && r.name == row.name);
            if !duplicate {
                rows.push(row);
            }
        }
    }
    if rows.is_empty() {
        return Ok(None);
    }
    let dir = cookie_dir(app)?;
    std::fs::create_dir_all(&dir).context("Không tạo được thư mục cookie tạm")?;
    let unique = rules::url_key(&format!("{media_url}{:?}", std::time::SystemTime::now()));
    let path = dir.join(format!("{unique}.txt"));
    std::fs::write(&path, rules::netscape_file(&rows)).context("Không ghi được cookie tạm")?;
    info!("🍪 Đã xuất {} cookie tạm cho job bắt video", rows.len());
    Ok(Some(path.to_string_lossy().to_string()))
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;
    use tauri::webview::PlatformWebview;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2, ICoreWebView2CookieList, ICoreWebView2HttpResponseHeaders, ICoreWebView2_2,
        ICoreWebView2WebResourceResponseReceivedEventArgs,
    };
    use webview2_com::{take_pwstr, GetCookiesCompletedHandler, WebResourceResponseReceivedEventHandler};
    use windows_core::{w, Interface, BOOL, HSTRING, PCWSTR, PWSTR};

    type ComResult<T> = windows_core::Result<T>;

    unsafe fn read_text(get: impl FnOnce(*mut PWSTR) -> ComResult<()>) -> ComResult<String> {
        let mut value = PWSTR::null();
        get(&mut value)?;
        Ok(take_pwstr(value))
    }

    unsafe fn header(headers: &ICoreWebView2HttpResponseHeaders, name: PCWSTR) -> Option<String> {
        let mut present = BOOL(0);
        headers.Contains(name, &mut present).ok()?;
        if !present.as_bool() {
            return None;
        }
        read_text(|v| headers.GetHeader(name, v)).ok()
    }

    unsafe fn on_response(
        app: &AppHandle,
        sender: &ICoreWebView2,
        args: &ICoreWebView2WebResourceResponseReceivedEventArgs,
    ) -> ComResult<()> {
        let url = read_text(|v| args.Request()?.Uri(v))?;
        let response = args.Response()?;
        let mut status = 0;
        response.StatusCode(&mut status)?;
        let headers = response.Headers()?;
        let content_type = header(&headers, w!("Content-Type")).unwrap_or_default();
        let size = rules::total_size(
            header(&headers, w!("Content-Range")).as_deref(),
            header(&headers, w!("Content-Length")).as_deref(),
        );
        let Some(kind) = rules::classify(&url, &content_type, status, size) else {
            return Ok(());
        };
        let candidate = Candidate {
            id: rules::dedupe_key(&url),
            kind,
            // Với manifest, đây chỉ là dung lượng file danh sách, không phải video.
            size: size.filter(|_| kind == rules::MediaKind::File),
            content_type,
            page_url: read_text(|v| sender.Source(v)).unwrap_or_default(),
            page_title: read_text(|v| sender.DocumentTitle(v)).unwrap_or_default(),
            url,
        };
        if remember(&candidate) {
            info!("🎯 Bắt được {:?}: {}", candidate.kind, candidate.id);
            let _ = app.emit("capture:found", &candidate);
        }
        Ok(())
    }

    unsafe fn register(webview: &PlatformWebview, app: AppHandle) -> ComResult<()> {
        let core: ICoreWebView2_2 = webview.controller().CoreWebView2()?.cast()?;
        let handler = WebResourceResponseReceivedEventHandler::create(Box::new(move |sender, args| {
            if let (Some(sender), Some(args)) = (sender, args) {
                if let Err(e) = on_response(&app, &sender, &args) {
                    warn!("Không đọc được response trong cửa sổ bắt video: {}", e);
                }
            }
            Ok(())
        }));
        let mut token = 0_i64;
        core.add_WebResourceResponseReceived(&handler, &mut token)
    }

    pub fn attach(window: &WebviewWindow, app: AppHandle) -> Result<()> {
        window
            .with_webview(move |webview| {
                if let Err(e) = unsafe { register(&webview, app) } {
                    warn!("Không gắn được bộ nghe mạng: {}", e);
                }
            })
            .context("Không gắn được bộ nghe mạng")
    }

    unsafe fn cookie_rows(list: &ICoreWebView2CookieList) -> ComResult<Vec<CookieRow>> {
        let mut count = 0_u32;
        list.Count(&mut count)?;
        let mut rows = Vec::with_capacity(count as usize);
        for index in 0..count {
            let cookie = list.GetValueAtIndex(index)?;
            let (mut secure, mut session, mut expires) = (BOOL(0), BOOL(0), 0_f64);
            cookie.IsSecure(&mut secure)?;
            cookie.IsSession(&mut session)?;
            cookie.Expires(&mut expires)?;
            rows.push(CookieRow {
                domain: read_text(|v| cookie.Domain(v))?,
                path: read_text(|v| cookie.Path(v))?,
                secure: secure.as_bool(),
                expires: if session.as_bool() { 0 } else { expires as i64 },
                name: read_text(|v| cookie.Name(v))?,
                value: read_text(|v| cookie.Value(v))?,
            });
        }
        Ok(rows)
    }

    /// Phải gọi ngoài luồng UI: `with_webview` chạy trên luồng UI còn hàm này chờ kết quả.
    pub fn read_cookies(window: &WebviewWindow, uri: &str) -> Result<Vec<CookieRow>> {
        let (tx, rx) = mpsc::channel::<std::result::Result<Vec<CookieRow>, String>>();
        let uri = HSTRING::from(uri);
        window
            .with_webview(move |webview| unsafe {
                let failed = tx.clone();
                let handler = GetCookiesCompletedHandler::create(Box::new(move |result, list| {
                    let rows = result
                        .and_then(|()| match list {
                            Some(list) => cookie_rows(&list),
                            None => Ok(Vec::new()),
                        })
                        .map_err(|e| e.to_string());
                    let _ = tx.send(rows);
                    Ok(())
                }));
                let started = webview
                    .controller()
                    .CoreWebView2()
                    .and_then(|core| core.cast::<ICoreWebView2_2>())
                    .and_then(|core| core.CookieManager())
                    .and_then(|manager| manager.GetCookies(PCWSTR::from_raw(uri.as_ptr()), &handler));
                if let Err(e) = started {
                    let _ = failed.send(Err(e.to_string()));
                }
            })
            .context("Không đọc được cookie")?;
        rx.recv_timeout(Duration::from_secs(10))
            .context("Đọc cookie quá thời gian")?
            .map_err(|e| anyhow!("Không đọc được cookie: {e}"))
    }
}

#[cfg(not(windows))]
mod platform {
    use super::*;

    pub fn attach(_window: &WebviewWindow, _app: AppHandle) -> Result<()> {
        Err(anyhow!("Cửa sổ bắt video hiện chỉ hỗ trợ Windows"))
    }

    pub fn read_cookies(_window: &WebviewWindow, _uri: &str) -> Result<Vec<CookieRow>> {
        Ok(Vec::new())
    }
}
