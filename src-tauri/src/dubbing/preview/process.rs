//! Tiến trình con ffmpeg của preview: PID registry riêng + huỷ được.

use anyhow::{anyhow, Context, Result};
use std::process::{Command, ExitStatus};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

/// PID tiến trình con của **phần trích xuất media** (peaks/filmstrip).
///
/// ⚠️ Registry RIÊNG, cố ý KHÔNG dùng `dubbing::ACTIVE_CHILD_PID`: huỷ bản xem
/// trước không được giết job dubbing đang chạy (và ngược lại).
static PREVIEW_CHILD_PID: AtomicU32 = AtomicU32::new(0);

/// Kill 1 tiến trình con + cây tiến trình (Windows: taskkill /T /F).
pub(super) fn kill_pid_tree(pid: u32) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
    }
}

/// Huỷ tiến trình trích xuất media đang chạy (nếu có). Trả `true` khi đã kill.
pub(super) fn cancel_current_preview_child() -> bool {
    let pid = PREVIEW_CHILD_PID.load(Ordering::SeqCst);
    if pid > 0 {
        kill_pid_tree(pid);
        return true;
    }
    false
}

/// Chạy 1 tiến trình con ffmpeg cho phần preview, có huỷ được (PID riêng).
pub(super) fn run_preview_child(
    mut cmd: Command,
    cancel: &AtomicBool,
) -> Result<ExitStatus> {
    let mut child = cmd
        .spawn()
        .context("Không thể khởi chạy tiến trình con (ffmpeg)")?;
    let pid = child.id();
    PREVIEW_CHILD_PID.store(pid, Ordering::SeqCst);
    loop {
        if cancel.load(Ordering::SeqCst) {
            PREVIEW_CHILD_PID.compare_exchange(pid, 0, Ordering::SeqCst, Ordering::SeqCst).ok();
            kill_pid_tree(pid);
            let _ = child.wait();
            anyhow::bail!("Đã dừng tiến trình theo yêu cầu của bạn.");
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                PREVIEW_CHILD_PID
                    .compare_exchange(pid, 0, Ordering::SeqCst, Ordering::SeqCst)
                    .ok();
                return Ok(status);
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(80)),
            Err(err) => {
                PREVIEW_CHILD_PID
                    .compare_exchange(pid, 0, Ordering::SeqCst, Ordering::SeqCst)
                    .ok();
                return Err(anyhow!("Lỗi chờ tiến trình con: {err}"));
            }
        }
    }
}
