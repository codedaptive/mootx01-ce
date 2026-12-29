use crate::test_row::TestRow;
use sha2::{Digest, Sha256};
use std::path::Path;

/// The judge test set the lab figures were measured on (M-judge-1). A
/// different file is not measured.
const TEST_SET_SHA256: &str = "7151bca16f24b8c46794edb02b6b77021f6b1edbd46436585b9b069f253e26ba";

/// The test set's rows, after its bytes match the pinned sha256.
pub fn read_test_set(path: &Path) -> Vec<TestRow> {
    let bytes = std::fs::read(path).expect("test set is unreadable");
    let digest = format!("{:x}", Sha256::digest(&bytes));
    assert_eq!(digest, TEST_SET_SHA256, "test set sha256 {digest} is not the pinned {TEST_SET_SHA256}: not measured");
    String::from_utf8(bytes).expect("test set is not UTF-8")
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("test set row is invalid"))
        .collect()
}
