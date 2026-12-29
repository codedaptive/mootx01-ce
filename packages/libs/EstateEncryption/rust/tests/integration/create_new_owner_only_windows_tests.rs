use estate_encryption::create_new_owner_only;

#[test]
fn create_new_owner_only_keeps_the_os_code_for_missing_folders() {
    let cases: [(&str, &[&str], i32); 2] = [
        ("missing containing folder", &["owner-only-file"], 2), // ERROR_FILE_NOT_FOUND
        ("missing folder above it", &["missing-folder", "owner-only-file"], 3), // ERROR_PATH_NOT_FOUND
    ];
    let mut failed = Vec::new();

    for (row, (name, path, expected)) in cases.into_iter().enumerate() {
        let root = std::env::temp_dir()
            .join(format!("ee-folder-open-code-{}-{row}", std::process::id()));
        let result = std::panic::catch_unwind(|| {
            assert!(!root.exists(), "{name}: root exists before the call");
            let error = create_new_owner_only(&path.iter().fold(root.clone(), |dir, part| dir.join(part)))
                .expect_err("creating a file in a missing folder must fail");
            assert!(!root.exists(), "{name}: root exists after the call");
            assert_eq!(error.raw_os_error(), Some(expected), "{name}");
        });
        if result.is_err() {
            eprintln!("FAIL: {name}");
            failed.push(name);
        } else {
            eprintln!("PASS: {name}");
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
