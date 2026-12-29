// codechi:test zit
use super::require_read_back;
use crate::error::StorageError;

#[test]
fn require_read_back_rows() {
    let rows: [(&str, &str, i64, i64, Option<&str>); 6] = [
        ("normal reads 1", "synchronous", 1, 1, None),
        ("normal reads 2", "synchronous", 2, 1, Some("sqlite open: synchronous is 2, not 1")),
        ("full reads 2", "synchronous", 2, 2, None),
        ("full reads 1", "synchronous", 1, 2, Some("sqlite open: synchronous is 1, not 2")),
        ("full reads 0", "synchronous", 0, 2, Some("sqlite open: synchronous is 0, not 2")),
        ("fullfsync reads 0", "fullfsync", 0, 1, Some("sqlite open: fullfsync is 0, not 1")),
    ];
    for (name, pragma, got, want, expected) in rows {
        match (require_read_back(pragma, got, want), expected) {
            (Ok(()), None) => {}
            (Err(StorageError::BackendError { underlying }), Some(text)) => assert_eq!(underlying, text, "{name}"),
            (result, expected) => panic!("{name}: got {result:?}, expected {expected:?}"),
        }
    }
}
