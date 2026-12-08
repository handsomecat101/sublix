use super::*;

#[test]
fn parse_progress_time_doc_dung() {
    assert!((parse_progress_time("out_time=00:01:30.500000").unwrap() - 90.5).abs() < 0.001);
    assert!((parse_progress_time("out_time_us=2000000").unwrap() - 2.0).abs() < 0.001);
    assert!(parse_progress_time("frame=120").is_none());
}
