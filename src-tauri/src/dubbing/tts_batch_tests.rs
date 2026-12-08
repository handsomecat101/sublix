//! Test THUẦN cho phần lô TTS (không chạy model, không spawn Python).
//! Chạy: `cargo test --lib tts_batch`

use super::*;

/// Câu lỗi giữ nguyên: 1 câu hỏng ⇒ câu đó `ok=false`, câu khác vẫn `ok=true`.
#[test]
fn batch_error_does_not_break_other_items() {
    let entries = vec![
        (
            0usize,
            ItemOutcome { ok: true, audio: Some("data:audio/mp3;base64,AAA".into()), error: None },
        ),
        (1usize, ItemOutcome::failed("sidecar chết")),
        (
            2usize,
            ItemOutcome { ok: true, audio: Some("data:audio/mp3;base64,CCC".into()), error: None },
        ),
    ];
    let results = place_outcomes(3, &entries);
    assert_eq!(results.len(), 3);
    assert!(results[0].ok);
    assert_eq!(results[0].audio.as_deref(), Some("data:audio/mp3;base64,AAA"));
    assert!(results[1].ok == false);
    assert_eq!(results[1].error.as_deref(), Some("sidecar chết"));
    assert!(results[1].audio.is_none());
    assert!(results[2].ok);
}

/// Ghép kết quả theo thứ tự: kết quả lô về NGƯỢC thứ tự vẫn ra đúng thứ tự gốc.
#[test]
fn batch_results_keep_original_order() {
    let entries = vec![
        (2usize, ItemOutcome { ok: true, audio: Some("C".into()), error: None }),
        (0usize, ItemOutcome { ok: true, audio: Some("A".into()), error: None }),
        (1usize, ItemOutcome { ok: true, audio: Some("B".into()), error: None }),
    ];
    let results = place_outcomes(3, &entries);
    assert_eq!(results[0].audio.as_deref(), Some("A"));
    assert_eq!(results[1].audio.as_deref(), Some("B"));
    assert_eq!(results[2].audio.as_deref(), Some("C"));
}

/// Câu thiếu kết quả ⇒ `ok=false` + error giải thích (không panic).
#[test]
fn batch_missing_item_marked_error() {
    let entries = vec![(
        0usize,
        ItemOutcome { ok: true, audio: Some("A".into()), error: None },
    )];
    let results = place_outcomes(2, &entries);
    assert!(results[0].ok);
    assert!(!results[1].ok);
    assert!(results[1].error.is_some());
}

/// Nhóm theo engine/giọng đúng: các giọng Kokoro gom 1 lô, Edge ở lô riêng.
#[test]
fn batch_groups_by_engine() {
    let engines = vec![
        BatchEngine::Kokoro, // 0
        BatchEngine::PerLine, // 1 (edge)
        BatchEngine::Kokoro, // 2
        BatchEngine::Kokoro, // 3
        BatchEngine::PerLine, // 4
    ];
    let groups = plan_groups(&engines);
    assert_eq!(groups.len(), 2, "Kokoro 1 lô + Edge 1 lô");

    let kokoro = groups.iter().find(|g| g.engine == BatchEngine::Kokoro).expect("lô Kokoro");
    assert_eq!(kokoro.indices, vec![0, 2, 3], "giọng Kokoro gom chung, giữ thứ tự gốc");

    let edge = groups.iter().find(|g| g.engine == BatchEngine::PerLine).expect("lô Edge");
    assert_eq!(edge.indices, vec![1, 4], "Edge ở lô riêng, không lẫn với Kokoro");
}

/// Câu `Skip` (dịch lỗi) không vào lô nào.
#[test]
fn batch_skip_items_not_grouped() {
    let engines = vec![BatchEngine::Kokoro, BatchEngine::Skip, BatchEngine::Kokoro];
    let groups = plan_groups(&engines);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].indices, vec![0, 2]);
}

/// Mỗi engine batch là 1 lô riêng (Kokoro / VieNeu / ZeroTTS không trộn).
#[test]
fn batch_engines_are_not_mixed() {
    let engines = vec![
        BatchEngine::Kokoro,
        BatchEngine::VieNeu,
        BatchEngine::ZeroTts,
        BatchEngine::Kokoro,
    ];
    let groups = plan_groups(&engines);
    assert_eq!(groups.len(), 3);
    assert_eq!(groups[0].engine, BatchEngine::Kokoro);
    assert_eq!(groups[0].indices, vec![0, 3]);
    assert_eq!(groups[1].engine, BatchEngine::VieNeu);
    assert_eq!(groups[1].indices, vec![1]);
    assert_eq!(groups[2].engine, BatchEngine::ZeroTts);
    assert_eq!(groups[2].indices, vec![2]);
}

/// Phân loại engine theo tiền tố voice.
#[test]
fn batch_engine_prefix_classification() {
    assert_eq!(engine_prefix("kokoro:tuan_ngoc"), BatchEngine::Kokoro);
    assert_eq!(engine_prefix("vietneu:vi_bac_nam"), BatchEngine::VieNeu);
    assert_eq!(engine_prefix("zerotts:maichi"), BatchEngine::ZeroTts);
    assert_eq!(engine_prefix("vi-VN-HoaiMyNeural"), BatchEngine::PerLine);
    assert_eq!(engine_prefix("gcloud:vi-VN-Chirp3-HD-Aoede"), BatchEngine::PerLine);
    assert_eq!(engine_prefix("fptai:banmai"), BatchEngine::PerLine);
}
