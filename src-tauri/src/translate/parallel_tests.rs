//! Test thuần cho `translate::parallel` — **KHÔNG gọi mạng**, **KHÔNG cần app**.
//!
//! Trọng tâm (TSK-TTS-FAST phần C):
//! 1. Ghép kết quả theo đúng thứ tự câu gốc khi chunk hoàn thành LỘN XỘN.
//! 2. Số luồng đồng thời KHÔNG vượt giới hạn.
//! 3. Danh sách rỗng / chunk rỗng ⇒ không lỗi.
//! 4. Cờ huỷ ⇒ trả partial, giữ đúng semantics bản tuần tự.

use super::parallel::{assemble_ordered, chunk_bounds, map_bounded, ChunkOutcome};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// Đo số luồng đồng thời tối đa trong lúc chạy `count` tác vụ.
fn measure_max_concurrency(count: usize, limit: usize) -> (usize, Vec<Option<usize>>) {
    let live = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));

    let live_c = Arc::clone(&live);
    let peak_c = Arc::clone(&peak);

    let out = map_bounded(count, limit, || false, move |idx| {
        let now = live_c.fetch_add(1, Ordering::SeqCst) + 1;
        // cập nhật đỉnh
        let mut cur = peak_c.load(Ordering::SeqCst);
        while now > cur {
            match peak_c.compare_exchange(cur, now, Ordering::SeqCst, Ordering::SeqCst) {
                Ok(_) => break,
                Err(actual) => cur = actual,
            }
        }
        // ngủ để các luồng có cơ hội chạy song song thật sự
        std::thread::sleep(Duration::from_millis(30));
        live_c.fetch_sub(1, Ordering::SeqCst);
        idx
    });

    (peak.load(Ordering::SeqCst), out)
}

#[test]
fn chunk_bounds_chia_dung_thu_tu_va_kich_thuoc() {
    let b = chunk_bounds(323, 15);
    assert_eq!(b.len(), 22, "323 câu / 15 = 22 chunk (+1 phần dư)");
    assert_eq!(b[0], (0, 15));
    assert_eq!(b[1], (15, 30));
    assert_eq!(b[21], (315, 323), "chunk cuối là phần dư");
    // các chunk liền nhau, không lỗ hổng, không chồng lấn
    for w in b.windows(2) {
        assert_eq!(w[0].1, w[1].0, "chunk phải nối tiếp nhau: {w:?}");
    }
}

#[test]
fn chunk_bounds_rong_va_chunk_size_zero_khong_loi() {
    assert!(chunk_bounds(0, 15).is_empty(), "danh sách rỗng => không chunk");
    assert!(chunk_bounds(10, 0).is_empty(), "chunk_size = 0 => không chia, không panic");
    assert_eq!(chunk_bounds(15, 15).len(), 1);
}

#[test]
fn map_bounded_rong_khong_loi() {
    let out = map_bounded(0usize, 4usize, || false, |i| i);
    assert!(out.is_empty());
}

#[test]
fn map_bounded_ghep_dung_thu_tu_khi_chunk_hoan_thanh_lon_xon() {
    // Chunk 0 NGỦ lâu nhất, chunk 3 nhanh nhất => hoàn thành lộn xộn.
    let out = map_bounded(4usize, 4usize, || false, |idx| {
        let delay_ms = (4 - idx) as u64 * 60; // idx 0 -> 240ms, idx 3 -> 60ms
        std::thread::sleep(Duration::from_millis(delay_ms));
        idx
    });

    assert_eq!(out.len(), 4);
    for (i, slot) in out.iter().enumerate() {
        assert_eq!(*slot, Some(i), "kết quả phải theo đúng thứ tự index (chunk {i})");
    }
}

#[test]
fn map_bounded_khong_vuot_gioi_han_luong() {
    let (peak, out) = measure_max_concurrency(12, 4);
    assert_eq!(out.len(), 12);
    assert!(peak <= 4, "đồng thời tối đa {peak} > 4 (vượt giới hạn)");
    assert!(peak >= 2, "phải chạy SONG SONG thật sự (peak = {peak})");
}

#[test]
fn map_bounded_gioi_han_1_luong_van_dung_thu_tu() {
    let (peak, out) = measure_max_concurrency(5, 1);
    assert_eq!(peak, 1, "giới hạn 1 => phải tuần tự");
    let vals: Vec<usize> = out.into_iter().map(|v| v.expect("phải có kết quả")).collect();
    assert_eq!(vals, vec![0, 1, 2, 3, 4]);
}

#[test]
fn map_bounded_dung_cau_huy_roi_chi_lay_phan_da_chay() {
    // should_stop trả true sau khi 2 tác vụ đã chạy => các tác vụ còn lại KHÔNG
    // được lấy => slot của chúng là None (phần đuôi).
    let done = Arc::new(AtomicUsize::new(0));
    let done_c = Arc::clone(&done);

    let out = map_bounded(6usize, 2usize, move || done_c.load(Ordering::SeqCst) >= 2, |idx| {
        done.fetch_add(1, Ordering::SeqCst);
        idx
    });

    assert_eq!(out.len(), 6);

    let ran: Vec<usize> = out
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.map(|v| {
            assert_eq!(i, v, "tác vụ đã chạy phải giữ đúng index");
            i
        }))
        .collect();
    assert!(!ran.is_empty(), "phải có ít nhất 1 tác vụ chạy trước khi huỷ");
    assert!(
        ran.len() < 6,
        "huỷ phải DỪNG phần còn lại, không chạy hết 6 tác vụ (ran = {ran:?})"
    );

    // Slot None luôn nằm ở ĐUÔI (tác vụ bị lấy theo thứ tự tăng dần ⇒ phần chưa
    // lấy là hậu tố) ⇒ kết quả đã chạy là TIỀN TỐ LIÊN TỤC (không lỗ hổng).
    let first_none = out.iter().position(|s| s.is_none());
    if let Some(pos) = first_none {
        assert!(
            out[pos..].iter().all(|s| s.is_none()),
            "sau chunk bị huỷ không được có chunk nào chạy (lỗ hổng chỉ số)"
        );
        assert_eq!(pos, ran.len(), "số chunk đã chạy phải khớp vị trí chunk đầu tiên bị bỏ");
    }
}

#[test]
fn assemble_ordered_giu_thu_tu_va_giu_partial() {
    // Chunk 2 hoàn thành trước nhưng vẫn phải nằm đúng chỗ.
    let outcomes = vec![
        Some(ChunkOutcome {
            translated: vec!["a1".into(), "a2".into()],
            source_len: 2,
        }),
        Some(ChunkOutcome {
            translated: vec!["b1".into()],
            source_len: 1,
        }),
        Some(ChunkOutcome {
            translated: vec!["c1".into(), "c2".into()],
            source_len: 2,
        }),
    ];
    let out = assemble_ordered(&outcomes);
    assert_eq!(out, vec!["a1", "a2", "b1", "c1", "c2"]);
}

#[test]
fn assemble_ordered_dung_tai_chunk_bi_huy() {
    // Chunk 1 = None (bị huỷ) => DỪNG, không ghép chunk 2 (giữ alignment chỉ số).
    let outcomes = vec![
        Some(ChunkOutcome {
            translated: vec!["a1".into(), "a2".into()],
            source_len: 2,
        }),
        None,
        Some(ChunkOutcome {
            translated: vec!["c1".into()],
            source_len: 1,
        }),
    ];
    let out = assemble_ordered(&outcomes);
    assert_eq!(out, vec!["a1", "a2"], "chunk bị huỷ => dừng, trả partial");
}

#[test]
fn assemble_ordered_chunk_thieu_ket_qua_thi_dung() {
    // Chunk trả ít hơn số câu gốc (huỷ giữa lúc dịch) => ghép phần đã có rồi dừng.
    let outcomes = vec![
        Some(ChunkOutcome {
            translated: vec!["a1".into(), "a2".into()],
            source_len: 2,
        }),
        Some(ChunkOutcome {
            translated: vec!["b1".into()],
            source_len: 3,
        }),
        Some(ChunkOutcome {
            translated: vec!["c1".into()],
            source_len: 1,
        }),
    ];
    let out = assemble_ordered(&outcomes);
    assert_eq!(out, vec!["a1", "a2", "b1"], "thiếu kết quả => dừng để giữ chỉ số");
}

#[test]
fn assemble_ordered_danh_sach_rong_khong_loi() {
    assert!(assemble_ordered(&[]).is_empty());
}
