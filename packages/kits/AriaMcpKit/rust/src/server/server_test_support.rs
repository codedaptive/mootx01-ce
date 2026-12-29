//! Fixtures the `refresh_sqlite_manifest` tests share: `manifest_recheck_tests.rs` and
//! `manifest_recheck_pending_tests.rs` both build estates with these.

use crate::test_scratch::ScratchDir;
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{EstateCatalog, EstateManifest, EstateManifestEncryption, EstateRecord};
use persistence_kit::EstateEncryptionConfig;

/// The 16-byte header of a plaintext SQLite database. A file that begins with it is
/// `Plaintext` to `detect_estate_file_state`; any other file that exists is `Ciphertext`,
/// except a zero-length regular file, which is `Empty` when no sibling holds content.
pub(super) const PLAINTEXT_MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// The epoch-millisecond instant written into a manifest a test sets up. The manifest's
/// `created` field is not under test.
const NOW_MILLIS: i64 = 1_790_300_000_000;

/// The estate format an earlier build stamped: one minor version below the current format.
/// `older_manifest_at` writes it, and the pending refresh must leave it in place.
pub(super) const OLDER_FORMAT: EstateFormatVersion = EstateFormatVersion {
    major: EstateFormatVersion::CURRENT.major,
    minor: EstateFormatVersion::CURRENT.minor - 1,
};

/// The estate `recheck` under a fresh scratch directory. The estate directory is
/// created; no estate file and no manifest are.
pub(super) fn record_in(scratch: &ScratchDir) -> EstateRecord {
    let record = EstateRecord::new("recheck", scratch.join("estate"));
    std::fs::create_dir_all(&record.directory).expect("the estate directory is created");
    record
}

/// Writes an install key beside the estate. The recheck asks only whether an entry
/// occupies `db.key`, so the 32 bytes are a stand-in and no real key is minted.
pub(super) fn install_key_beside(record: &EstateRecord) {
    std::fs::write(record.directory.join(persistence_kit::INSTALL_KEY_FILE), [0x5Au8; 32])
        .expect("the install key stand-in is written");
}

/// The bytes of the install key beside the estate.
pub(super) fn key_bytes(record: &EstateRecord) -> Vec<u8> {
    std::fs::read(record.directory.join(persistence_kit::INSTALL_KEY_FILE)).expect("db.key reads")
}

/// Writes `estate.json` for `record` at `encryption`, as an earlier open of that estate
/// would have left it.
pub(super) fn earlier_manifest_at(record: &EstateRecord, encryption: EstateManifestEncryption) {
    let schema = genius_locus_kit_migrations::composite_schema_version();
    write_manifest_at(record, encryption, EstateFormatVersion::CURRENT, schema);
}

/// Writes `estate.json` for `record` as an earlier build left it: the format is
/// `OLDER_FORMAT`, the composite schema is one below the current one, and `encryption` is
/// as given. The catalog writes it through the same writer the refresh uses. Returns the
/// older schema version, so a test can check the file before the refresh.
pub(super) fn older_manifest_at(record: &EstateRecord, encryption: EstateManifestEncryption) -> u32 {
    let older_schema = genius_locus_kit_migrations::composite_schema_version() - 1;
    write_manifest_at(record, encryption, OLDER_FORMAT, older_schema);
    older_schema
}

fn write_manifest_at(
    record: &EstateRecord,
    encryption: EstateManifestEncryption,
    format: EstateFormatVersion,
    schema: u32,
) {
    let created = genius_locus_kit_migrations::iso8601_utc(NOW_MILLIS);
    let manifest = EstateManifest::new(record.name.clone(), schema, format, encryption, created);
    EstateCatalog::write_manifest(&manifest, record).expect("estate.json is written");
}

pub(super) fn encrypted_config() -> EstateEncryptionConfig {
    EstateEncryptionConfig::full_database_with_key(vec![0x5A; 32])
}

/// The bytes of `estate.json`, compared before and after a refused refresh.
pub(super) fn manifest_bytes(record: &EstateRecord) -> Vec<u8> {
    std::fs::read(record.manifest_path()).expect("estate.json reads")
}
