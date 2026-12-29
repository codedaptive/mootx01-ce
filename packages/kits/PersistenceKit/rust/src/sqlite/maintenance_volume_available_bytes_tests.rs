// codechi:test zut
use super::*;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

#[derive(Default)]
struct RecordingReader {
    calls: RefCell<Vec<(&'static str, PathBuf)>>,
}

impl VolumeCapacityReader for RecordingReader {
    fn important_usage_capacity(&self, dir: &Path) -> Option<i64> {
        self.calls.borrow_mut().push(("important_usage", dir.to_path_buf()));
        Some(111)
    }

    fn statvfs_available_bytes(&self, dir: &Path) -> Option<i64> {
        self.calls.borrow_mut().push(("statvfs", dir.to_path_buf()));
        Some(222)
    }
}

#[test]
fn volume_capacity_at_rows() {
    let rows: [(&str, &str, Option<i64>, Vec<(&str, &str)>, Option<i64>, Vec<(&str, &str)>); 3] = [
        (
            "file path: on macOS the important-usage key is asked for and statvfs is not asked",
            "/tmp/x/estate.sqlite",
            Some(111),
            vec![("important_usage", "/tmp/x")],
            Some(222),
            vec![("statvfs", "/tmp/x")],
        ),
        ("memory: no reader asked", ":memory:", None, vec![], None, vec![]),
        ("empty: no reader asked", "", None, vec![], None, vec![]),
    ];
    for (name, path, macos_value, macos_calls, other_value, other_calls) in rows {
        let (expected_value, expected_calls) = if cfg!(target_os = "macos") {
            (macos_value, macos_calls)
        } else {
            (other_value, other_calls)
        };
        let reader = RecordingReader::default();
        assert_eq!(volume_capacity_at(path, &reader), expected_value, "{name}");
        let expected_calls: Vec<(&str, PathBuf)> = expected_calls
            .into_iter()
            .map(|(method, dir)| (method, PathBuf::from(dir)))
            .collect();
        assert_eq!(reader.calls.into_inner(), expected_calls, "{name}");
    }
}
