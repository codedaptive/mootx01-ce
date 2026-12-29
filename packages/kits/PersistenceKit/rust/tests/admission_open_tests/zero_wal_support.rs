//! Setup for the zero-length-main cases: the committed `-wal` fixture, its observation and the refusal text.

use super::*;

/// The first four bytes of a WAL file's header (big-endian magic 0x377f0682 or
/// 0x377f0683; the last bit selects the checksum byte order).
pub(super) const WAL_MAGICS: [[u8; 4]; 2] = [[0x37, 0x7f, 0x06, 0x82], [0x37, 0x7f, 0x06, 0x83]];

/// A ZERO-LENGTH main file beside a NON-EMPTY, valid, committed `-wal`. This is
/// an artificial corruption/recovery fixture, not a shape claimed to be common:
/// the G4 crashed writer (an estate built under `encryption`, then two rows
/// committed by a raw connection keyed with `key` that closes with
/// `SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE`, every handle dropped) is built, then ONLY
/// the main file is truncated to 0 bytes with plain file IO. The `-wal` is never
/// opened again, so its frames stay exactly as the writer committed them. By the
/// contract this is not the `Empty` identity (that needs the `-wal` absent or
/// empty), and S-228 requires an existing `-wal` to stay byte-identical. Returns
/// the path, the backup location and the `-wal` bytes pinned before any call
/// under test.
pub(super) fn zero_length_main_beside_committed_wal(
    scratch: &ScratchDir,
    encryption: EstateEncryptionConfig,
    key: Option<&[u8]>,
) -> (PathBuf, InstallKeyBackup, Vec<u8>) {
    let backup = backup_in(scratch);
    let path = estates_in(scratch).join("estate.sqlite");
    build_estate(&path, &backup, encryption);
    {
        let conn = raw_conn(&path, key);
        conn.set_db_config(rusqlite::config::DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
            .expect("the crashed writer closes without a checkpoint");
        conn.execute_batch(
            r#"INSERT INTO "items" ("id", "val") VALUES ('wal-1', 'in the wal');
               INSERT INTO "items" ("id", "val") VALUES ('wal-2', 'in the wal')"#,
        )
        .expect("commit rows into the -wal");
    }
    std::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .expect("open the main file for truncation")
        .set_len(0)
        .expect("truncate only the main file to zero bytes");
    assert_eq!(std::fs::metadata(&path).expect("stat main").len(), 0, "precondition: the main file is zero bytes");
    let wal = bytes(&sidecar(&path, "-wal"));
    // 32 bytes is the WAL header alone; more means at least one frame.
    assert!(wal.len() > 32, "precondition: the -wal holds committed frames, not only its header ({} B)", wal.len());
    assert!(WAL_MAGICS.iter().any(|m| wal[..4] == m[..]), "precondition: the -wal carries the WAL magic");
    (path, backup, wal)
}

/// What is at the main file and the `-wal` now, against the pinned `-wal`.
pub(super) fn zero_main_wal_observed(path: &Path, wal_pinned: &[u8]) -> String {
    let main = std::fs::metadata(path).map(|m| format!("{} B", m.len())).unwrap_or_else(|_| "absent".into());
    let wal = std::fs::read(sidecar(path, "-wal"));
    let wal_text = match &wal {
        Ok(b) => format!("{} B, identical to pinned: {}", b.len(), b.as_slice() == wal_pinned),
        Err(_) => "absent".into(),
    };
    format!("main {main}; -wal {wal_text} (pinned {} B)", wal_pinned.len())
}

/// The text the admission's refusal of a zero-length main file beside a `-wal`
/// that holds data carries.
pub(super) const ZERO_MAIN_WAL_TEXT: &str = "zero-length main file beside a -wal";
