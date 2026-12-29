// codechi:test rit
//! Shared historical audit-chronology fixtures (S-152).
//!
//! The historical shape needs double-quoted strings on while its chronological index is written: an index
//! that names a column the table does not have yet stores that name as a string literal (S-72). Production
//! connections open with DQS off (S-44, S-74). The generators use that routed open, then enable DQS
//! on the test-only connection so the absent column names resolve as literals. The nine variant shapes come from
//! `Tests/Conformance/historical_flat_fixtures.sql`; the separate reserve-12 shape comes from
//! `Tests/Conformance/historical_reserve12.sql`. Consumers copy the checked-in bytes and use the production open.
//!
//! Generation is explicit and test-only. `generate_historical_flat_fixtures` is `#[ignore]`d and runs only
//! through the make command recorded in `Tests/Conformance/historical_fixtures.provenance.txt`. All original
//! nine sections must build successfully in scratch before their publication begins. Publication copies those
//! files sequentially into `Tests/Conformance` and then writes their provenance; a copy or provenance failure
//! can leave that nine-fixture set partially replaced.
//!
//! `generate_historical_reserve12_fixture` is separately ignored and publishes only the reserve-12 database.
//! Its recipe, command and manually published engine/geometry/checksum metadata are recorded beside it.
//! The reserve setter needs FFI because rusqlite has no wrapper for this file control; it borrows the routed
//! connection's live handle before any page write. The engine identity probe reads SQLite's static source ID.

use std::ffi::CStr;
use std::path::{Path, PathBuf};

use rusqlite::config::DbConfig;
use rusqlite::{Connection, OpenFlags};
use uuid::Uuid;

use crate::common::ScratchDir;

/// The SQL source of the original nine fixtures, compiled in so tests use the current recipe.
pub const SQL_SOURCE: &str = include_str!("../../Tests/Conformance/historical_flat_fixtures.sql");

/// The original nine variants, in the SQL variant map's number order (variant 1 is `HIST_SWIFT`).
pub const VARIANTS: [&str; 9] = [
    "HIST_SWIFT",
    "HIST_RUST",
    "SENTINEL",
    "SENTINEL_ZERO",
    "STALE_ROW",
    "STALE_CHRONO",
    "OLD_SHAPE",
    "SENTINEL_RUST",
    "STALE_ROW_RUST",
];

/// The make command that regenerates the original nine fixtures and their provenance. The command runs
/// their ignored generator test alone, with its output shown, and runs no other test.
pub const GENERATE_COMMAND: &str = r#"make test-one DIR=packages/kits/PersistenceKit/rust CARGO_TEST_ARGS="--test main historical_fixtures::generate_historical_flat_fixtures -- --ignored --nocapture""#;

const MARKER: &str = "-- @variant ";

/// The SQL of one variant: the lines after its `-- @variant NAME` marker, up to the next marker.
pub fn section(name: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in SQL_SOURCE.lines() {
        if let Some(found) = line.strip_prefix(MARKER) {
            if inside {
                break;
            }
            inside = found == name;
            continue;
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    assert!(!out.is_empty(), "no section named {name} in the historical SQL source");
    out
}

/// `Tests/Conformance` in this package, from the crate directory `rust/`.
pub fn conformance_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("Tests").join("Conformance")
}

/// The file name of a variant's fixture: `historical_<variant lowercased>.flat.sqlite`. "flat" means plaintext;
/// the fixture carries no key.
pub fn fixture_file_name(variant: &str) -> String {
    format!("historical_{}.flat.sqlite", variant.to_ascii_lowercase())
}

/// The checked-in fixture file for a variant.
pub fn fixture_path(variant: &str) -> PathBuf {
    conformance_dir().join(fixture_file_name(variant))
}

/// The 1-based number of a variant in `VARIANTS` and in the SQL variant map.
pub fn variant_number(variant: &str) -> u32 {
    let index = VARIANTS.iter().position(|v| *v == variant).expect("a known historical variant");
    index as u32 + 1
}

/// Row `role` of variant `variant` (1-based, see `variant_number`). The SQL writes this exact text, so a
/// test can name a fixture row without reading the file to find it.
pub fn row_id(variant: u32, role: u32) -> Uuid {
    Uuid::parse_str(&format!("{variant:08x}-0000-4000-8000-{role:012x}")).expect("a fixture row id")
}

/// The event ID of row `role` of variant `variant`, in the same numbering as `row_id`.
pub fn event_id(variant: u32, role: u32) -> Uuid {
    Uuid::parse_str(&format!("{variant:08x}-0000-4000-9000-00000000e{role:03}")).expect("a fixture event id")
}

/// Reads the DQS settings of a connection and checks both against `expected`.
pub fn assert_dqs(conn: &Connection, expected: bool, when: &str) {
    let dml = conn.db_config(DbConfig::SQLITE_DBCONFIG_DQS_DML).expect("read DQS DML");
    let ddl = conn.db_config(DbConfig::SQLITE_DBCONFIG_DQS_DDL).expect("read DQS DDL");
    assert_eq!((dml, ddl), (expected, expected), "DQS at {when}");
}

/// Opens `path` through the production routed open, turns DQS on with the test-only post-open set, and runs
/// one variant's section. The routed open is DQS off, so the set is the only thing that makes the section's
/// unresolved names string literals. The returned connection is still open; the caller closes it.
pub fn build_section_with_dqs_on(path: &str, variant: &str) -> Connection {
    let conn = persistence_kit::sqlite_open_v2(path, OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .expect("routed raw open");
    assert_dqs(&conn, false, "the routed open, before the test-only set");
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DML, true).expect("DQS DML on");
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DDL, true).expect("DQS DDL on");
    assert_dqs(&conn, true, "after the test-only post-open set");
    conn.execute_batch(&section(variant))
        .unwrap_or_else(|e| panic!("section {variant} must build with DQS on: {e}"));
    conn
}

/// The linked engine's identity, for the provenance file and the S-152 probe report.
pub fn engine_identity(conn: &Connection) -> String {
    let sqlite: String = conn.query_row("SELECT sqlite_version()", [], |r| r.get(0)).expect("sqlite_version()");
    let cipher: String = conn.query_row("PRAGMA cipher_version", [], |r| r.get(0)).expect("PRAGMA cipher_version");
    // SAFETY: sqlite3_sourceid returns a pointer to a static NUL-terminated string in the linked library. It is
    // read here only and never freed or written.
    let source = unsafe { CStr::from_ptr(rusqlite::ffi::sqlite3_sourceid()) }.to_string_lossy().into_owned();
    format!("sqlite_version={sqlite} sqlite_source_id={source} cipher_version={cipher}")
}

/// Regenerates the original nine fixture files and their provenance in `Tests/Conformance`. Ignored: it
/// writes into the source tree, so it runs only through `GENERATE_COMMAND`.
#[test]
#[ignore = "regenerates the shared fixtures in Tests/Conformance; run only with the make command in historical_fixtures.provenance.txt"]
fn generate_historical_flat_fixtures() {
    let scratch = ScratchDir::new("pk_hist_gen");
    let mut built: Vec<(&str, String)> = Vec::new();
    for variant in VARIANTS {
        let path = scratch.file(&fixture_file_name(variant));
        let conn = build_section_with_dqs_on(&path, variant);
        drop(conn);
        assert!(!Path::new(&format!("{path}-wal")).exists(), "{variant} left a -wal file after close");
        assert!(!Path::new(&format!("{path}-shm")).exists(), "{variant} left a -shm file after close");
        built.push((variant, path));
    }

    // Every section built. Only now does the checked-in set change.
    for (variant, path) in &built {
        std::fs::copy(path, fixture_path(variant))
            .unwrap_or_else(|e| panic!("copy the {variant} fixture into Tests/Conformance: {e}"));
    }

    let identity = {
        let conn = persistence_kit::sqlite_open_v2(&built[0].1, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .expect("SQLite initialization must succeed")
            .expect("read-only provenance open");
        engine_identity(&conn)
    };

    let mut text = String::new();
    text.push_str("# Historical flat fixtures: provenance (written by generate_historical_flat_fixtures).\n");
    text.push_str(&format!("make command: {GENERATE_COMMAND}\n"));
    text.push_str(&format!(
        "source: Tests/Conformance/historical_flat_fixtures.sql ({} bytes)\n",
        SQL_SOURCE.len()
    ));
    text.push_str(&format!("engine: {identity}\n"));
    text.push_str("build: each section on a routed connection (DQS off), then DQS DML and DDL set on (test-only post-open set), section run, connection closed. Plaintext, no key, no WAL left behind.\n");
    text.push_str("checksums: historical_fixtures.sha256 is maintained manually, not written by the generator. Run all commands from the repository root.\n");
    text.push_str("checksum regeneration command: shasum -a 256 packages/kits/PersistenceKit/Tests/Conformance/historical_flat_fixtures.sql packages/kits/PersistenceKit/Tests/Conformance/historical_hist_swift.flat.sqlite packages/kits/PersistenceKit/Tests/Conformance/historical_hist_rust.flat.sqlite packages/kits/PersistenceKit/Tests/Conformance/historical_sentinel.flat.sqlite packages/kits/PersistenceKit/Tests/Conformance/historical_sentinel_zero.flat.sqlite packages/kits/PersistenceKit/Tests/Conformance/historical_stale_row.flat.sqlite packages/kits/PersistenceKit/Tests/Conformance/historical_stale_chrono.flat.sqlite packages/kits/PersistenceKit/Tests/Conformance/historical_old_shape.flat.sqlite packages/kits/PersistenceKit/Tests/Conformance/historical_sentinel_rust.flat.sqlite packages/kits/PersistenceKit/Tests/Conformance/historical_stale_row_rust.flat.sqlite\n");
    text.push_str("checksum publication: replace packages/kits/PersistenceKit/Tests/Conformance/historical_fixtures.sha256 with the regeneration command's stdout using an editor, retaining the repository-relative paths.\n");
    text.push_str("checksum verification command: shasum -a 256 -c packages/kits/PersistenceKit/Tests/Conformance/historical_fixtures.sha256\n");
    text.push_str("variant\tnumber\tfile\tbytes\n");
    for variant in VARIANTS {
        let bytes = std::fs::metadata(fixture_path(variant)).expect("fixture metadata").len();
        text.push_str(&format!("{variant}\t{}\t{}\t{bytes}\n", variant_number(variant), fixture_file_name(variant)));
    }
    std::fs::write(conformance_dir().join("historical_fixtures.provenance.txt"), text)
        .expect("write the provenance file");
}

#[test]
fn s152_sql_source_has_one_section_per_variant_in_number_order() {
    let found: Vec<&str> = SQL_SOURCE
        .lines()
        .filter_map(|line| line.strip_prefix(MARKER))
        .collect();
    assert_eq!(found, VARIANTS.to_vec(), "the SQL variant markers must match VARIANTS in order");
}

/// The independent reserve-12 recipe; it is not a section or variant of the original nine-fixture source.
const RESERVE12_SQL_SOURCE: &str = include_str!("../../Tests/Conformance/historical_reserve12.sql");

/// Rebuild only the reserve-12 database and print its engine and geometry for manual provenance publication.
const RESERVE12_GENERATE_COMMAND: &str = r#"make test-one DIR=packages/kits/PersistenceKit/rust CARGO_TEST_ARGS="--test main historical_fixtures::generate_historical_reserve12_fixture -- --ignored --exact --nocapture""#;

/// Builds real reserved-page geometry before writing the historical schema, then verifies a routed DQS-off
/// reopen before publishing only this database. Hashes and provenance are maintained beside its SQL recipe.
#[test]
#[ignore = "writes only historical_reserve12.flat.sqlite; run the command in historical_reserve12.provenance.txt"]
fn generate_historical_reserve12_fixture() {
    let scratch = ScratchDir::new("pk_reserve12_gen");
    let path = scratch.file(&fixture_file_name("RESERVE12"));
    persistence_kit::check_pre_encryption_orphan(Path::new(&path)).expect("no scratch pre-encryption orphan");
    let conn = persistence_kit::sqlite_open_v2(&path, OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .expect("routed reserve-12 creation open");
    assert_dqs(&conn, false, "reserve-12 creation before the test-only settings");
    assert_eq!(std::fs::metadata(&path).expect("new database metadata").len(), 0, "no page written yet");

    // There is no reserve-byte PRAGMA. SQLite consumes a C int and returns the previous requested reserve
    // through the same pointer; setting it before the first page write gives genuine 12-byte page reserves.
    let mut reserve: std::os::raw::c_int = 12;
    assert_eq!(
        // SAFETY: conn owns the live routed handle, with no statements or concurrent use. A null schema
        // selects main. The correctly aligned C int lives through this synchronous call; SQLite retains
        // neither pointer. File control changes only page geometry, not rusqlite's connection ownership.
        unsafe {
            rusqlite::ffi::sqlite3_file_control(
                conn.handle(),
                std::ptr::null(),
                rusqlite::ffi::SQLITE_FCNTL_RESERVE_BYTES,
                std::ptr::addr_of_mut!(reserve).cast(),
            )
        },
        rusqlite::ffi::SQLITE_OK,
        "set reserve bytes before the first page write"
    );
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DML, true).expect("fixture-only DQS DML on");
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DDL, true).expect("fixture-only DQS DDL on");
    assert_dqs(&conn, true, "reserve-12 historical DDL construction");
    conn.execute_batch(RESERVE12_SQL_SOURCE).expect("build the reserve-12 recipe");
    conn.close().expect("close the reserve-12 construction connection");
    for suffix in ["-wal", "-shm", "-journal"] {
        assert!(!Path::new(&format!("{path}{suffix}")).exists(), "reserve-12 left {suffix} after close");
    }

    let bytes = std::fs::read(&path).expect("read the generated reserve-12 database");
    assert!(bytes.len() >= 100 && bytes.starts_with(b"SQLite format 3\0"), "complete plaintext SQLite header");
    assert_eq!(bytes[20], 12, "the engine wrote the reserve byte");
    assert_eq!(u16::from_be_bytes([bytes[16], bytes[17]]), 4096, "the recipe's page size");
    let page_count = u32::from_be_bytes(bytes[28..32].try_into().expect("four-byte page count"));
    assert_eq!(bytes.len(), 4096 * usize::try_from(page_count).expect("page count fits usize"), "complete pages");

    let conn = persistence_kit::sqlite_open_v2(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("SQLite initialization must succeed")
        .expect("routed read-only reserve-12 reopen");
    assert_dqs(&conn, false, "reserve-12 read-only reopen");
    assert_eq!(conn.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0)).expect("integrity check"), "ok");
    assert_eq!(conn.query_row("PRAGMA page_count", [], |r| r.get::<_, u32>(0)).expect("page count"), page_count);
    assert_eq!(
        conn.query_row("SELECT count(*) FROM _storagekit_audit NOT INDEXED", [], |r| r.get::<_, i64>(0))
            .expect("read the historical rows with DQS off"),
        2
    );
    println!("make command: {RESERVE12_GENERATE_COMMAND}");
    println!("engine: {}", engine_identity(&conn));
    println!("bytes={} page_size=4096 page_count={page_count} reserve_bytes=12 usable_bytes_per_page=4084", bytes.len());
    conn.close().expect("close the read-only reserve-12 connection");
    assert_eq!(std::fs::read(&path).expect("reread the generated database"), bytes, "read-only reopen kept the bytes");
    std::fs::copy(&path, fixture_path("RESERVE12")).expect("publish only historical_reserve12.flat.sqlite");
}
