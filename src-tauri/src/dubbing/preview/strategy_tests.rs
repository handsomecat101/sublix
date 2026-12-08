use super::*;

fn info(video_codec: &str, audio_codec: &str) -> MediaInfo {
    MediaInfo {
        duration_s: 100.0,
        width: 1920,
        height: 1080,
        video_codec: video_codec.to_string(),
        audio_codec: audio_codec.to_string(),
        // container chưa biết ⇒ coi như KHÔNG tương thích ⇒ vẫn phải encode.
        container_ext: String::new(),
    }
}

fn info_in(video_codec: &str, audio_codec: &str, ext: &str) -> MediaInfo {
    MediaInfo {
        container_ext: ext.to_string(),
        ..info(video_codec, audio_codec)
    }
}

#[test]
fn choose_strategy_h264_aac_la_remux() {
    assert_eq!(
        choose_strategy(&info("h264", "aac"), true),
        TranscodeStrategy::Remux
    );
    assert_eq!(
        choose_strategy(&info("avc1", "aac"), false),
        TranscodeStrategy::Remux
    );
}

#[test]
fn choose_strategy_h264_opus_la_remux_with_audio() {
    assert_eq!(
        choose_strategy(&info("h264", "opus"), true),
        TranscodeStrategy::RemuxWithAudio
    );
    assert_eq!(
        choose_strategy(&info("h264", "vorbis"), false),
        TranscodeStrategy::RemuxWithAudio
    );
}

#[test]
fn choose_strategy_codec_lai_can_gpu_hoac_cpu() {
    assert_eq!(
        choose_strategy(&info("av1", "opus"), true),
        TranscodeStrategy::GpuEncode
    );
    assert_eq!(
        choose_strategy(&info("av1", "opus"), false),
        TranscodeStrategy::CpuEncodeBounded
    );
    assert_eq!(
        choose_strategy(&info("hevc", "aac"), false),
        TranscodeStrategy::CpuEncodeBounded
    );
    assert_eq!(
        choose_strategy(&info("h265", "aac"), true),
        TranscodeStrategy::GpuEncode
    );
    assert_eq!(
        choose_strategy(&info("vp9", "opus"), true),
        TranscodeStrategy::GpuEncode
    );
}

#[test]
fn choose_strategy_khong_co_video_la_not_needed() {
    assert_eq!(
        choose_strategy(&info("", ""), true),
        TranscodeStrategy::NotNeeded
    );
}

#[test]
fn choose_strategy_for_file_bỏ_transcode_khi_webview2_phat_duoc() {
    // AV1 trong webm ⇒ WebView2 phát native ⇒ không transcode.
    assert_eq!(
        choose_strategy_for_file(&info("av1", "opus"), "webm", true),
        TranscodeStrategy::NotNeeded
    );
    // AV1 trong mkv ⇒ container không hỗ trợ ⇒ vẫn phải encode.
    assert_eq!(
        choose_strategy_for_file(&info("av1", "opus"), "mkv", true),
        TranscodeStrategy::GpuEncode
    );
    // H.264 trong mp4 ⇒ phát native ⇒ không transcode (tiết kiệm hẳn 1 lần encode).
    assert_eq!(
        choose_strategy_for_file(&info("h264", "aac"), "mp4", true),
        TranscodeStrategy::NotNeeded
    );
    // H.264 trong mkv ⇒ container lạ ⇒ remux sang mp4.
    assert_eq!(
        choose_strategy_for_file(&info("h264", "aac"), "mkv", true),
        TranscodeStrategy::Remux
    );
}

#[test]
fn choose_strategy_container_hop_le_tra_not_needed() {
    // Codec + container đều phát được native ⇒ NotNeeded (không tốn GPU).
    assert_eq!(
        choose_strategy(&info_in("av1", "opus", "webm"), true),
        TranscodeStrategy::NotNeeded
    );
    assert_eq!(
        choose_strategy(&info_in("vp9", "opus", "webm"), true),
        TranscodeStrategy::NotNeeded
    );
    assert_eq!(
        choose_strategy(&info_in("h264", "aac", "mp4"), true),
        TranscodeStrategy::NotNeeded
    );
    // Codec lạ trong container lạ ⇒ vẫn phải encode.
    assert_eq!(
        choose_strategy(&info_in("hevc", "aac", "mkv"), true),
        TranscodeStrategy::GpuEncode
    );
    assert_eq!(
        choose_strategy(&info_in("hevc", "aac", "mkv"), false),
        TranscodeStrategy::CpuEncodeBounded
    );
}

#[test]
fn cpu_thread_budget_dung_ngân_sách() {
    assert_eq!(cpu_thread_budget(16), 4);
    assert_eq!(cpu_thread_budget(4), 2);
    assert_eq!(cpu_thread_budget(64), 8);
    assert_eq!(cpu_thread_budget(1), 2);
}

#[test]
fn preview_height_khong_vuot_qua_720() {
    assert_eq!(preview_height(1080), 720);
    assert_eq!(preview_height(2160), 720);
    assert_eq!(preview_height(480), 480);
    assert_eq!(preview_height(0), 720);
}

#[test]
fn is_webview2_compatible_theo_codec_va_container() {
    assert!(is_webview2_compatible("h264", "mp4"));
    assert!(is_webview2_compatible("avc1", "MP4"));
    assert!(is_webview2_compatible("av1", "webm"));
    assert!(is_webview2_compatible("vp9", "webm"));
    assert!(!is_webview2_compatible("hevc", "mp4"));
    assert!(!is_webview2_compatible("h264", "mkv"));
    assert!(!is_webview2_compatible("mpeg4", "avi"));
}
