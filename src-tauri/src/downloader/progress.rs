//! Đọc dòng tiến trình của yt-dlp (`--progress-template`) thành số liệu.
//!
//! BUG-H31: khi tải HLS/DASH phân mảnh, yt-dlp KHÔNG có `total_bytes` (in `NA`)
//! và `total_bytes_estimate` là số thực — vì vậy không được bắt buộc ô tổng là
//! số nguyên, nếu không cả dòng bị bỏ và tiến trình đứng ở 0 %.

/// Một dòng tiến trình đã tách. `None` nghĩa là yt-dlp in `NA` (chưa biết).
#[derive(Debug, Clone, PartialEq)]
pub struct ProgressLine {
    pub downloaded: u64,
    pub total: Option<u64>,
    pub speed: Option<String>,
    pub eta: Option<String>,
}

fn byte_count(cell: &str) -> Option<u64> {
    let value: f64 = cell.trim().parse().ok()?;
    (value.is_finite() && value >= 0.0).then_some(value as u64)
}

fn text_cell(cell: Option<&&str>) -> Option<String> {
    let text = cell?.trim();
    (!text.is_empty() && text != "NA" && text != "0").then(|| text.to_string())
}

/// Nhận dòng `đã_tải|tổng|ước_tính|tốc_độ|eta`, có hoặc không có tiền tố
/// `download:`. Ô đã tải phải là số để không dính nhầm câu log khác có dấu `|`.
pub fn parse_progress_line(line: &str) -> Option<ProgressLine> {
    let rest = line.strip_prefix("download:").unwrap_or(line);
    let parts: Vec<&str> = rest.split('|').collect();
    if parts.len() < 3 {
        return None;
    }
    let downloaded = byte_count(parts[0])?;
    let total = byte_count(parts[1])
        .filter(|t| *t > 0)
        .or_else(|| byte_count(parts[2]).filter(|t| *t > 0));
    Some(ProgressLine {
        downloaded,
        total,
        speed: text_cell(parts.get(3)),
        eta: text_cell(parts.get(4)),
    })
}

/// Phần trăm an toàn: không bao giờ NaN và không vượt 100 (tổng HLS chỉ là ước tính).
pub fn percent_of(downloaded: u64, total: u64) -> f32 {
    if total == 0 {
        return 0.0;
    }
    ((downloaded as f64 / total as f64) * 100.0).min(100.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_total_is_parsed() {
        let p = parse_progress_line("1024|2048|NA|407840.4|5").expect("dòng hợp lệ");
        assert_eq!(p.downloaded, 1024);
        assert_eq!(p.total, Some(2048));
        assert_eq!(p.speed.as_deref(), Some("407840.4"));
        assert_eq!(p.eta.as_deref(), Some("5"));
    }

    #[test]
    fn hls_line_uses_float_estimate_when_total_is_na() {
        // Đúng chuỗi yt-dlp in ra cho tải phân mảnh.
        let p = parse_progress_line("1048576|NA|73741824.5|407840.4|12").expect("dòng HLS");
        assert_eq!(p.total, Some(73_741_824));
        assert!((percent_of(p.downloaded, 73_741_824) - 1.42).abs() < 0.01);
    }

    #[test]
    fn unknown_values_stay_none() {
        let p = parse_progress_line("download:500|NA|NA|NA|NA").expect("dòng live");
        assert_eq!(p.downloaded, 500);
        assert_eq!((p.total, p.speed, p.eta), (None, None, None));
    }

    #[test]
    fn unrelated_lines_are_ignored() {
        assert_eq!(parse_progress_line("[download] Destination: a|b.mp4"), None);
        assert_eq!(parse_progress_line("NA|NA|NA|NA|NA"), None);
        assert_eq!(parse_progress_line("123"), None);
    }

    #[test]
    fn percent_never_exceeds_100_or_divides_by_zero() {
        assert_eq!(percent_of(200, 100), 100.0);
        assert_eq!(percent_of(5, 0), 0.0);
    }
}
