use std::path::PathBuf;

pub fn make_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("qk-test-{}-{}", tag, uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
