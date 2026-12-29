//! Shared setup for the serve mount skip tests: the child protocol's keys and
//! line prefixes, the fixture records and requests, the estate fixture builder,
//! the directory digests, and the expected skip-line text.

use std::path::Path;

use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use aria_mcp::runtime::{EstateMountSpec, MountProvenance};
use aria_mcp::server::RuntimeEstate;
use genius_locus_kit::EstateRecord;

/// Set in the child's environment to the case it runs; only then does the child
/// test build fixtures and call `run_mounted`.
pub(super) const CHILD_CASE_KEY: &str = "ARIA_MCP_SERVE_MOUNT_SKIP_CASE";

/// Carries the scratch root (the child's configuration directory) to the child.
pub(super) const CHILD_ROOT_KEY: &str = "ARIA_MCP_SERVE_MOUNT_SKIP_ROOT";

/// The banner the child passes to `run_mounted`; skip and fatal lines start with it.
pub(super) const BANNER: &str = "mootx01";

/// The line the child prints once it has entered its body. The harness never prints
/// it, so a child filter that names no test fails the parent instead of passing it.
pub(super) const CHILD_ENTERED: &str = "serve mount skip child entered";

/// The prefix of the child's fixture lines: `FIXTURE <label> <uuid>`.
pub(super) const FIXTURE_PREFIX: &str = "FIXTURE ";

/// The prefix of the child's directory digest lines: `DIGEST <label> <digest>`,
/// printed after the fixtures are built and closed and before `run_mounted`.
pub(super) const DIGEST_PREFIX: &str = "DIGEST ";

/// The prefix of the lines the child's skip reporter prints: `REPORTED <line>`,
/// one for each typed report `install_mount_skip_reporter`'s reporter receives.
pub(super) const REPORTED_PREFIX: &str = "REPORTED ";

/// The owner the fixtures' maintenance opens name. An audit label only.
const OWNER: &str = "serve-mount-skip-fixture";

/// The fixed past instant the fixtures' maintenance opens are given as
/// `now_millis`.
const OPEN_MILLIS: i64 = 1_790_300_000_000;

pub(super) const REASON_PLAINTEXT_REQUEST_ON_NON_PLAINTEXT: &str = "the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture.";

/// The name `case_failed_first_run` writes into mount `beta`'s `estate.json`, so the
/// catalog refuses that manifest for the record `beta`.
pub(super) const FOREIGN_MANIFEST_NAME: &str = "other";

/// The registered record named `name` under `estates/` in the scratch root.
pub(crate) fn record_in(root: &Path, name: &str) -> EstateRecord {
    EstateRecord::new(name, root.join("estates").join(name))
}

/// A plaintext SQLite request for `record` under the registered opening.
pub(crate) fn plaintext(record: &EstateRecord) -> RuntimeEstate {
    RuntimeEstate::Sqlite {
        record: record.clone(),
        opening: EstateOpening::REGISTERED,
        encryption_config: persistence_kit::EstateEncryptionConfig::plaintext(),
    }
}

pub(crate) fn failing(record: &EstateRecord) -> RuntimeEstate {
    std::fs::create_dir_all(&record.directory).expect("the estate directory is created");
    std::fs::write(record.database_path(), [0xA5; 32]).expect("the non-SQLite fixture is written");
    plaintext(record)
}

/// A mount of `estate` recorded in the catalog as `name`, with no pid marker.
pub(crate) fn recorded(estate: RuntimeEstate, name: &str) -> EstateMountSpec {
    EstateMountSpec { estate, marker: None, provenance: MountProvenance::Recorded { name: name.to_owned() } }
}

/// Creates a complete plaintext estate at the current format for `record` through
/// the maintenance open, prints its UUID as `FIXTURE <label> <uuid>`, and closes it.
pub(crate) fn current_estate(record: &EstateRecord, label: &str) {
    std::fs::create_dir_all(&record.directory).expect("the estate directory is created");
    let path = record.database_path().to_string_lossy().into_owned();
    let (registry, _report) =
        EstateRegistry::new_sqlite_for_maintenance_with_report_at(&path, OWNER, OPEN_MILLIS)
            .expect("the maintenance open creates the estate at the current format");
    let estate_id = registry.default.estate_id;
    drop(registry);
    eprintln!("{FIXTURE_PREFIX}{label} {estate_id}");
}

/// The state of `directory`'s own entries, on one line: for each entry, sorted by
/// name, `name:size:sha256` (a directory or other non-file entry is `name:dir` or
/// `name:other`), joined with `|`. Equality checks the final entry names, kinds
/// and regular-file bytes, not metadata, nested contents or intervening writes.
/// Symlinks are not followed.
pub(super) fn directory_digest(directory: &Path) -> String {
    use sha2::{Digest, Sha256};
    let mut entries: Vec<String> = std::fs::read_dir(directory)
        .expect("the directory lists")
        .map(|entry| {
            let entry = entry.expect("a directory entry reads");
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = entry.file_type().expect("the entry's type reads");
            if kind.is_file() {
                let bytes = std::fs::read(entry.path()).expect("the file reads");
                let hash: String = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
                format!("{name}:{}:{hash}", bytes.len())
            } else if kind.is_dir() {
                format!("{name}:dir")
            } else {
                format!("{name}:other")
            }
        })
        .collect();
    entries.sort();
    entries.join("|")
}

/// The names and kinds of `directory`'s own entries, on one line: for each entry,
/// sorted by name, `name:file`, `name:dir`, `name:symlink` or `name:other`, joined
/// with `|`. Symlinks are not followed and file contents are not read, so a file
/// another estate writes legitimately keeps its listing.
#[cfg(unix)]
pub(super) fn directory_listing(directory: &Path) -> String {
    let mut entries: Vec<String> = std::fs::read_dir(directory)
        .expect("the directory lists")
        .map(|entry| {
            let entry = entry.expect("a directory entry reads");
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = entry.file_type().expect("the entry's type reads");
            let word = if kind.is_symlink() {
                "symlink"
            } else if kind.is_file() {
                "file"
            } else if kind.is_dir() {
                "dir"
            } else {
                "other"
            };
            format!("{name}:{word}")
        })
        .collect();
    entries.sort();
    entries.join("|")
}

/// The quoted database path an open refusal names for `record`.
pub(super) fn path_text(record: &EstateRecord) -> String {
    format!("{:?}", record.database_path().to_string_lossy())
}

/// The skip line for a mount recorded in the catalog as `name`.
pub(super) fn recorded_skip(name: &str, message: &str) -> String {
    format!("{BANNER} serve: mount '{name}' skipped: {message}; run `{BANNER} db unmount {name}`.")
}

/// The message for a mount whose directory is already served.
pub(super) fn directory_repeated(directory: &Path) -> String {
    format!("the estate directory {} is already served; an estate is served once", directory.display())
}
