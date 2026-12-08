use super::*;

#[test]
fn parse_media_info_json_doc_dung_gia_tri() {
    let json = r#"{
        "streams": [{"codec_name": "av1", "width": 1920, "height": 1080}],
        "format": {"duration": "3370.123456"}
    }"#;
    let parsed = parse_media_info_json(json).expect("phải parse được");
    assert_eq!(parsed.video_codec, "av1");
    assert_eq!(parsed.width, 1920);
    assert_eq!(parsed.height, 1080);
    assert!((parsed.duration_s - 3370.123456).abs() < 0.001);
}

#[test]
fn parse_media_info_json_duration_dang_so_va_khong_co_video() {
    let json = r#"{"streams": [], "format": {"duration": 12.5}}"#;
    let parsed = parse_media_info_json(json).expect("phải parse được");
    assert_eq!(parsed.video_codec, "");
    assert!((parsed.duration_s - 12.5).abs() < 0.001);
}

#[test]
fn parse_media_info_json_hong_tra_none() {
    assert!(parse_media_info_json("{not json").is_none());
    assert!(parse_media_info_json("").is_none());
}

#[test]
fn parse_audio_codec_json_doc_dung() {
    let json = r#"{"streams": [{"codec_name": "opus"}]}"#;
    assert_eq!(parse_audio_codec_json(json), Some("opus".to_string()));
    assert!(parse_audio_codec_json("broken").is_none());
}
