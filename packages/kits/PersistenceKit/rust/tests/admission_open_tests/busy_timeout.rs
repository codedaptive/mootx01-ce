// codechi:test zit
//! Every open path takes an out-of-range busy timeout without panicking (`test-support`).

use super::*;

// ─────────────────────────────────────────────────────────────────
// Busy timeouts outside what SQLite takes (twin of the Swift edge cases)
// ─────────────────────────────────────────────────────────────────

/// `admit` of an existing estate with each out-of-range busy timeout admits it
/// and reads its ledger instead of panicking, and the connection takes the
/// clamp before and after `activate`. The storage is the admission open's own
/// (it reports the admitted state), so the clamp read is that open's.
#[cfg(feature = "test-support")]
fn assert_admit_takes_every_bound() {
    let scratch = ScratchDir::new("adm_busy_admit");
    let backup = backup_in(&scratch);
    let path = estates_in(&scratch).join("estate.sqlite");
    build_estate(&path, &backup, EstateEncryptionConfig::plaintext());
    let panicked = panicking_busy_timeouts(|busy, _| {
        let storage = admitted(with_busy(config(&path, &backup, EstateEncryptionConfig::plaintext()), busy));
        assert_eq!(
            storage.admitted_file_state(),
            Some(SqliteEstateFileState::Plaintext { journal: SqliteJournalFormat::Wal }),
            "the storage is the admission open's own"
        );
        assert_eq!(storage.schema_ledger_version_for(KIT), Ok(SchemaLedgerVersion::Version(KIT_VERSION)));
        assert_busy_clamped(&storage, busy, "admit");
        storage.activate().expect("activate");
        assert_busy_clamped(&storage, busy, "admit, then activate");
    });
    assert_eq!(panicked, Vec::<String>::new(), "no busy timeout may panic admit");
}

/// The ordinary constructor with each out-of-range busy timeout opens (a new
/// file and the same file again) and writes instead of panicking, and takes
/// the clamp. Its other settings and their order are unchanged; only the
/// conversion is guarded.
#[cfg(feature = "test-support")]
fn assert_ordinary_open_takes_every_bound() {
    let scratch = ScratchDir::new("adm_busy_ordinary");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let panicked = panicking_busy_timeouts(|busy, index| {
        let path = dir.join(format!("estate-{index}.sqlite"));
        for writer in ["first open", "second open"] {
            let config = with_busy(config(&path, &backup, EstateEncryptionConfig::plaintext()), busy);
            let storage = SqliteStorage::new(config).unwrap_or_else(|e| panic!("{writer} failed: {e:?}"));
            assert_busy_clamped(&storage, busy, writer);
            storage.open(&schema()).expect("open the kit");
            storage.row_store().insert(ITEMS, row(writer, writer)).expect("write");
        }
    });
    assert_eq!(panicked, Vec::<String>::new(), "no busy timeout may panic the ordinary constructor");
}

/// Each open path (the ordinary open, and `admit` before and after
/// `activate`) takes every out-of-range busy timeout without panicking, and
/// each connection reports the same clamped value.
#[cfg(feature = "test-support")]
#[test]
fn every_open_path_takes_the_bound_and_agrees() {
    assert_ordinary_open_takes_every_bound();
    assert_admit_takes_every_bound();
}
