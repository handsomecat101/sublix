//! Chạy ffmpeg cho 1 phương án transcode + đọc tiến độ.

use anyhow::{Context, Result};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::dubbing::find_ffmpeg;
use super::job::update_job;
use super::process::kill_pid_tree;

/// Chạy ffmpeg 1 lần (ghi ra file tạm rồi đổi tên sang tên cache khi xong).
pub(super) fn run_ffmpeg_transcode(
    id: u64,
    args: &[String],
    out: &Path,
    duration_s: f64,
    cancel: &Arc<AtomicBool>,
) -> Result<()> {
    // Ghi ra file tạm để file cache không bị "xem như đã xong" khi job bị huỷ.
    let tmp_out = out.with_file_name(format!(
        "{}.tmp{}.mp4",
        out.file_stem().and_then(|s| s.to_str()).unwrap_or("preview"),
        id
    ));
    let log_path = tmp_out.with_extension("ffmpeg.log");
    let _ = fs::remove_file(&tmp_out);

    let mut argv: Vec<String> = vec![
        "-hide_banner".to_string(),
        "-nostats".to_string(),
        "-progress".to_string(),
        "pipe:1".to_string(),
    ];
    argv.extend(args.iter().cloned());
    // Thay output cuối cùng bằng file tạm.
    if let Some(last) = argv.last_mut() {
        *last = tmp_out.to_string_lossy().to_string();
    }

    // Đã bị huỷ trước khi spawn ⇒ không gọi ffmpeg nữa.
    if cancel.load(Ordering::SeqCst) {
        anyhow::bail!("Đã dừng tiến trình theo yêu cầu của bạn.");
    }

    let ffmpeg = find_ffmpeg();
    let mut cmd = Command::new(&ffmpeg);
    cmd.args(&argv);
    cmd.stdout(Stdio::piped());
    match fs::File::create(&log_path) {
        Ok(file) => {
            cmd.stderr(Stdio::from(file));
        }
        Err(_) => {
            cmd.stderr(Stdio::null());
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .context("Không khởi chạy được ffmpeg (thiếu file ffmpeg?)")?;
    let pid = child.id();
    update_job(id, |job| job.pid = pid);

    // Đọc stdout (-progress pipe:1) để tính % hoàn thành.
    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            let line = match line {
                Ok(l) => l,
                Err(_) => break,
            };
            if cancel.load(Ordering::SeqCst) {
                // Giết ngay (phòng khi lệnh huỷ tới muộn, chưa kịp kill PID).
                kill_pid_tree(pid);
                break;
            }
            if let Some(seconds) = parse_progress_time(&line) {
                let percent = if duration_s > 0.0 {
                    ((seconds / duration_s) * 100.0).clamp(0.0, 99.0)
                } else {
                    0.0
                };
                update_job(id, |job| job.percent = percent as f32);
            }
        }
    }

    let status = child
        .wait()
        .context("Không chờ được tiến trình ffmpeg")?;
    update_job(id, |job| job.pid = 0);

    if cancel.load(Ordering::SeqCst) {
        let _ = fs::remove_file(&tmp_out);
        anyhow::bail!("Đã dừng tiến trình theo yêu cầu của bạn.");
    }
    if !status.success() {
        let tail = read_log_tail(&log_path, 6);
        let _ = fs::remove_file(&tmp_out);
        anyhow::bail!(
            "ffmpeg thất bại (exit {:?}){}\n{}",
            status.code(),
            if tail.is_empty() { "" } else { ": " },
            tail
        );
    }

    // ⚠️ Đo được: lệnh fail VẪN tạo ra file 0 byte ⇒ chỉ kiểm exit code/exists
    // là sẽ trả về file rỗng ⇒ WebView2 không phát được ⇒ đúng triệu chứng PO.
    // ⇒ Bắt buộc kiểm tra size > 0.
    let written = fs::metadata(&tmp_out).map(|m| m.len()).unwrap_or(0);
    if written == 0 {
        let tail = read_log_tail(&log_path, 6);
        let _ = fs::remove_file(&tmp_out);
        anyhow::bail!(
            "ffmpeg không ghi ra video (file 0 byte){}\n{}",
            if tail.is_empty() { "" } else { ": " },
            tail
        );
    }

    // Đổi tên file tạm → tên cache (xoá bản cũ trước vì Windows rename không ghi đè).
    if out.exists() {
        let _ = fs::remove_file(out);
    }
    fs::rename(&tmp_out, out).with_context(|| {
        format!(
            "Không đổi tên được file preview tạm {} → {}",
            tmp_out.display(),
            out.display()
        )
    })?;
    let _ = fs::remove_file(&log_path);
    Ok(())
}

/// Parse 1 dòng `-progress` của ffmpeg ⇒ thời gian đã encode (giây).
/// `out_time` = HH:MM:SS.micro; `out_time_us` = micro giây (ffmpeg hay đặt tên
/// `out_time_ms` nhưng thực tế là micro giây ⇒ dùng `out_time`/`out_time_us`).
pub fn parse_progress_time(line: &str) -> Option<f64> {
    let line = line.trim();
    if let Some(v) = line.strip_prefix("out_time=") {
        return parse_hhmmss(v);
    }
    if let Some(v) = line.strip_prefix("out_time_us=") {
        return v.trim().parse::<f64>().ok().map(|us| us / 1_000_000.0);
    }
    None
}

fn parse_hhmmss(value: &str) -> Option<f64> {
    let mut parts = value.trim().split(':');
    let hours: f64 = parts.next()?.trim().parse().ok()?;
    let minutes: f64 = parts.next()?.trim().parse().ok()?;
    let seconds: f64 = parts.next()?.trim().parse().ok()?;
    Some(hours * 3600.0 + minutes * 60.0 + seconds)
}

fn read_log_tail(path: &Path, lines: usize) -> String {
    let content = fs::read_to_string(path).unwrap_or_default();
    let tail: Vec<&str> = content.lines().rev().take(lines).collect();
    tail.into_iter()
        .rev()
        .collect::<Vec<&str>>()
        .join(" | ")
}
