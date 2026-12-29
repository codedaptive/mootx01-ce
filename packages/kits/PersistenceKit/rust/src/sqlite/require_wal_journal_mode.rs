use crate::{StorageError, StorageResult};

pub(super) fn require_wal_journal_mode(reported: &str, has_file: bool) -> StorageResult<()> {
    if reported == "wal" || (reported == "memory" && !has_file) {
        return Ok(());
    }
    Err(StorageError::BackendError {
        underlying: format!("sqlite open: journal_mode is {reported}, not wal"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn require_wal_journal_mode_cases() {
        let cases: [(&str, bool, Result<(), &str>); 7] = [
            ("wal", true, Ok(())),
            ("wal", false, Ok(())),
            ("memory", false, Ok(())),
            ("delete", true, Err("sqlite open: journal_mode is delete, not wal")),
            ("memory", true, Err("sqlite open: journal_mode is memory, not wal")),
            ("truncate", true, Err("sqlite open: journal_mode is truncate, not wal")),
            ("delete", false, Err("sqlite open: journal_mode is delete, not wal")),
        ];
        for (reported, has_file, expected) in cases {
            let expected = expected.map_err(|text| StorageError::BackendError { underlying: text.to_string() });
            assert_eq!(require_wal_journal_mode(reported, has_file), expected, "{reported}, has_file {has_file}");
        }
    }
}
