use super::media_extract::unique_id;
use super::*;

#[test]
fn preview_cache_key_dung_va_khac_khi_mtime_khac() {
    let dir = std::env::temp_dir().join(format!("sublix_preview_test_{}", unique_id()));
    std::fs::create_dir_all(&dir).expect("tạo thư mục test");
    let file = dir.join("sample.bin");
    std::fs::write(&file, b"0123456789").expect("ghi file test");

    let key_a = preview_cache_key(&file).expect("phải đọc được metadata");
    assert_eq!(key_a.1, 10, "size phải khớp");
    assert!(key_a.0.contains("sample.bin"));

    // Cùng (path, size, mtime) ⇒ cùng khoá cache.
    let key_b = preview_cache_key(&file).expect("phải đọc được metadata");
    assert_eq!(key_a, key_b);
    assert_eq!(
        cache_key_string(&key_a.0, key_a.1, key_a.2),
        cache_key_string(&key_b.0, key_b.1, key_b.2)
    );

    // mtime khác ⇒ khoá cache khác (và tên file output khác).
    let key_c = cache_key_string(&key_a.0, key_a.1, key_a.2 + 1);
    assert_ne!(cache_key_string(&key_a.0, key_a.1, key_a.2), key_c);
    let out_a = preview_output_path(&file, key_a.1, key_a.2);
    let out_c = preview_output_path(&file, key_a.1, key_a.2 + 1);
    assert_ne!(out_a, out_c);
    assert!(out_a.to_string_lossy().contains("sublix_preview"));

    let _ = std::fs::remove_dir_all(&dir);
}
