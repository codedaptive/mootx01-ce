// codechi:test rit
// Kept whole past the small-files limits: upgrade.rs loads it by #[path] and it runs against live PostgreSQL.
//! `mootx01 upgrade` on a PostgreSQL estate (pg-estate-reopen, Rust port).
//!
//! Mechanics:
//! - Each test runs `super::run` in a child process of this test binary. The run
//!   prints to stdout, and in-process stdout capture is not available on stable
//!   Rust. The child points HOME and XDG_CONFIG_HOME at the scratch root, so the
//!   run never reads the developer's real estate catalog or install directory.
//! - Fixtures and checks use `psql` through `std::process::Command`. This crate
//!   has no PostgreSQL client dependency.
//! - Gate: `PERSISTENCEKIT_PG_URL`. Unset or empty, each test prints a skip line
//!   and returns. `make pg-up` exports the variable.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{
    EstateBackend, EstateCatalog, EstateManifest, EstateManifestEncryption, EstateRecord,
    EstateRecordKind,
};
use persistence_kit::{
    AuditEvent, BackendConfiguration, EstateConfiguration, PostgresStorage, Storage,
};
use substrate_types::hlc::HLC;
use uuid::Uuid;

use super::run;
use crate::core::estate_adoption::CONFIGURATION_TEST_LOCK;
use crate::exit;

/// Gate: the PostgreSQL server URL that `make pg-up` exports.
const PG_URL_ENV: &str = "PERSISTENCEKIT_PG_URL";
/// Set in a child process: the child runs one `upgrade::run` and reports it.
const CHILD_ENV: &str = "MOOT_UPGRADE_PG_CHILD";
/// Scratch root for a child: the catalog lives at `<root>/config`.
const ROOT_ENV: &str = "MOOT_UPGRADE_PG_ROOT";
/// Brackets the upgrade's own stdout inside the child's output, so the parent
/// reads only the lines the run printed.
const CHILD_BEGIN: &str = "MOOT_UPGRADE_PG_CHILD_BEGIN";
const CHILD_END: &str = "MOOT_UPGRADE_PG_CHILD_END";
const ESTATE_NAME: &str = "pg-reopen";
/// Manifest creation stamp. Any ISO8601 text serves; the value is not compared.
const CREATED: &str = "2026-10-18T00:00:00Z";

// ---------------------------------------------------------------------------
// Gate, child re-exec, and psql helpers
// ---------------------------------------------------------------------------

fn pg_url() -> Option<String> {
    std::env::var(PG_URL_ENV).ok().filter(|v| !v.trim().is_empty())
}

/// The admin URL for this test, or `None` after printing a skip line.
fn skip_without_pg(test: &str) -> Option<String> {
    let url = pg_url();
    if url.is_none() {
        println!("skip {test}: {PG_URL_ENV} is unset (run make pg-up)");
    }
    url
}

fn child_mode() -> bool {
    std::env::var_os(CHILD_ENV).is_some()
}

/// The child body: one `mootx01 upgrade` run against the estate the parent
/// registered in the scratch catalog, estate-only (the `--backfill-only` path).
fn child_upgrade_run() {
    let root = PathBuf::from(std::env::var_os(ROOT_ENV).expect("child scratch root"));
    EstateCatalog::set_configuration_directory_override(Some(root.join("config")));
    // The harness writes `test <name> ... ` without a newline in --nocapture
    // mode. The blank line ends that prefix so BEGIN sits on its own line.
    println!();
    println!("{CHILD_BEGIN}");
    let code = run(None, Some(ESTATE_NAME.to_string()), false, false, false, false, true);
    println!("{CHILD_END} exit_ok={}", code == ExitCode::from(exit::OK));
}

/// Lines the upgrade printed, plus whether it reported success.
struct UpgradeRun {
    lines: Vec<String>,
    exit_ok: bool,
}

/// Runs the upgrade in a child process of this test binary, selecting the test
/// named `test_name` with `--exact` so the child executes `child_upgrade_run`.
fn run_upgrade(fx: &Fixture, test_name: &str) -> UpgradeRun {
    let module = module_path!().split_once("::").expect("crate-qualified module path").1;
    let exact = format!("{module}::{test_name}");
    let output = Command::new(std::env::current_exe().expect("test binary path"))
        .args(["--exact", &exact, "--nocapture"])
        .env(CHILD_ENV, "1")
        .env(ROOT_ENV, fx.root.path())
        .env("HOME", fx.root.path())
        .env("XDG_CONFIG_HOME", fx.root.path().join("config"))
        .stdin(Stdio::null())
        .output()
        .expect("spawn upgrade child");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "upgrade child did not complete\n--- stdout\n{stdout}\n--- stderr\n{stderr}"
    );
    let mut lines = Vec::new();
    let mut exit_ok = false;
    let mut inside = false;
    for line in stdout.lines() {
        if line == CHILD_BEGIN {
            inside = true;
        } else if let Some(rest) = line.strip_prefix(CHILD_END) {
            exit_ok = rest.trim() == "exit_ok=true";
            break;
        } else if inside {
            lines.push(line.to_string());
        }
    }
    assert!(inside, "child never reached the upgrade call\n{stdout}");
    UpgradeRun { lines, exit_ok }
}

/// Runs one statement or script through `psql` and returns its tuples, unaligned
/// and without headers. `ON_ERROR_STOP` makes a failing fixture fail the test.
fn psql(url: &str, sql: &str) -> String {
    let output = Command::new("psql")
        .args(["-d", url, "-X", "-q", "-t", "-A", "-v", "ON_ERROR_STOP=1", "-c", sql])
        .stdin(Stdio::null())
        .output()
        .expect("run psql: the PostgreSQL client tools must be on PATH");
    assert!(
        output.status.success(),
        "psql failed for `{sql}`:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim_end_matches('\n').to_string()
}

/// `postgres://` URL with its database replaced. Mirrors the PersistenceKit
/// test helper; the admin URL is always the URI form `make pg-up` writes.
fn database_url(admin: &str, database: &str) -> String {
    let scheme_end = admin.find("://").expect("PERSISTENCEKIT_PG_URL is a postgres:// URL");
    let rest_start = scheme_end + 3;
    let rest = &admin[rest_start..];
    let authority_end = rest.find(['/', '?']).unwrap_or(rest.len());
    let query = rest[authority_end..]
        .find('?')
        .map(|q| &rest[authority_end + q..])
        .unwrap_or("");
    format!("{}{}/{}{}", &admin[..rest_start], &rest[..authority_end], database, query)
}

/// Writes the plaintext catalog and estate manifest for a PostgreSQL estate
/// whose connection string is `url`, under the scratch root.
///
/// Plaintext matches the non-file backend's manifest posture without asking
/// Rust's file-based install-key custody for a local SQLite key.
fn register_pg_estate(root: &Path, url: &str) {
    let _lock = CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    EstateCatalog::set_configuration_directory_override(Some(root.join("config")));
    let _reset = crate::test_support::ConfigurationOverrideReset;
    let dir = root.join("estates").join(ESTATE_NAME);
    std::fs::create_dir_all(&dir).expect("estate directory");
    let mut catalog = EstateCatalog::create().expect("create catalog");
    catalog
        .register(
            ESTATE_NAME,
            &dir,
            EstateBackend::Postgresql { connection_string: url.to_string() },
        )
        .expect("register PostgreSQL estate");
    let manifest = EstateManifest::new(
        ESTATE_NAME,
        genius_locus_kit_migrations::composite_schema_version(),
        EstateFormatVersion::CURRENT,
        EstateManifestEncryption::Plaintext,
        CREATED,
    );
    let record = EstateRecord::with(
        ESTATE_NAME,
        &dir,
        EstateRecordKind::Registered,
        EstateBackend::Postgresql { connection_string: url.to_string() },
    );
    EstateCatalog::write_manifest(&manifest, &record).expect("write estate manifest");
}

/// No server is needed: the deliberately unparseable configuration would fail
/// before connecting if any upgrade step tried to open PostgreSQL. Child-process
/// isolation keeps the real entry's catalog and file custody under scratch HOME.
#[test]
fn upgrade_absent_postgres_real_entry_does_not_provision_or_connect() {
    const TEST: &str = "upgrade_absent_postgres_real_entry_does_not_provision_or_connect";
    if child_mode() {
        child_upgrade_run();
        return;
    }
    let root = crate::test_support::ScratchDir::new("upgrade-absent-pg-entry");
    register_pg_estate(root.path(), "not a connection string");
    let record = EstateRecord::with(ESTATE_NAME, root.join("estates").join(ESTATE_NAME),
        EstateRecordKind::Registered,
        EstateBackend::Postgresql { connection_string: "not a connection string".into() });
    // Cover both an explicit plaintext declaration and a missing manifest. The
    // latter detects accidental SQLite key provisioning before the backend guard.
    for declared_plaintext in [true, false] {
        if !declared_plaintext {
            std::fs::remove_file(record.manifest_path()).unwrap();
        }
        let module = module_path!().split_once("::").unwrap().1;
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("{module}::{TEST}"), "--nocapture"])
            .env(CHILD_ENV, "1")
            .env(ROOT_ENV, root.path())
            .env("HOME", root.path())
            .env("XDG_CONFIG_HOME", root.join("config"))
            .stdin(Stdio::null()).output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success() && stdout.contains("exit_ok=false"),
            "invalid PostgreSQL configuration must refuse the migration opens:\n{stdout}\n{stderr}");
        let failure_line = stdout.lines().find(|l| l.starts_with("  ✗ PostgreSQL storage layout upgrade failed: "))
            .unwrap_or_else(|| panic!("stdout carries the storage layout step's failure line:\n{stdout}\n{stderr}"));
        assert!(failure_line.contains("invalid connection string"),
            "the fixture must refuse before connect, and the line carries that cause:\n{stdout}\n{stderr}");
        assert!(stderr.lines().any(|l| l.starts_with("upgrade estate step pg-storage-layout failed: ")
                && l.contains("invalid connection string")),
            "stderr carries the typed failure of the storage layout step:\n{stdout}\n{stderr}");
        assert!(!stdout.contains("PostgreSQL estate-ID schema") && !stdout.contains("vault-class backfill"),
            "nothing is archived and no later step runs:\n{stdout}\n{stderr}");
        assert!(!stdout.contains("postgres connect:") && !stderr.contains("postgres connect:"),
            "no network connection is attempted:\n{stdout}\n{stderr}");
        assert!(!record.database_path().exists());
        assert!(!record.directory.join("db.key").exists(), "no local SQLite key for PostgreSQL");
        assert!(!root.join(".mootx01-key-backup").exists(), "backup provider must not run");
        assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption,
            EstateManifestEncryption::Plaintext);
    }
}

/// One database per test, created on the admin URL and dropped on exit. The
/// scratch root holds the catalog and the estate directory.
struct Fixture {
    root: tempfile::TempDir,
    admin_url: String,
    db_name: String,
    url: String,
}

impl Fixture {
    fn new(admin_url: &str) -> Fixture {
        let root = tempfile::tempdir().expect("scratch root");
        let db_name = format!("moot_upgrade_pg_{}", Uuid::new_v4().simple());
        psql(admin_url, &format!("CREATE DATABASE \"{db_name}\""));
        let url = database_url(admin_url, &db_name);
        register_pg_estate(root.path(), &url);
        Fixture { root, admin_url: admin_url.to_string(), db_name, url }
    }

    fn sql(&self, sql: &str) -> String {
        psql(&self.url, sql)
    }
}

impl Drop for Fixture {
    /// Best effort: `WITH (FORCE)` ends any connection still open, and a failure
    /// here never masks the test's own result.
    fn drop(&mut self) {
        let _ = Command::new("psql")
            .args([
                "-d",
                &self.admin_url,
                "-X",
                "-q",
                "-c",
                &format!("DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)", self.db_name),
            ])
            .stdin(Stdio::null())
            .output();
    }
}

// ---------------------------------------------------------------------------
// Fixture values
// ---------------------------------------------------------------------------

/// The Swift-layout `hlc_packed` value: node in bits 56-63, logical count in
/// bits 40-55, physical time in bits 0-39. Physical times must fit in 40 bits.
fn packed_hlc(hlc: &HLC) -> i64 {
    (((hlc.node_id as u8 as u64) << 56)
        | ((hlc.logical_count as u16 as u64) << 40)
        | (hlc.physical_time as u64 & 0xFF_FFFF_FFFF)) as i64
}

/// An estate-ID schema name: `pk_` followed by 32 lowercase hex digits.
fn estate_id_schema() -> String {
    format!("pk_{}", Uuid::new_v4().simple())
}

/// The name the archive gives a relation inside `moot_archive`, computed by the server
/// as `'a_' || md5('schema.name')`. `name` is the relation's own name, so a table
/// and its index get different archived names.
fn archived_name(fx: &Fixture, schema: &str, name: &str) -> String {
    fx.sql(&format!("SELECT 'a_' || md5('{schema}.{name}')"))
}

/// Creates an estate-ID schema holding `items`, a table with a primary key and
/// three rows. The primary key gives the table its index, `items_pkey`, so the
/// archive moves two relations: the table and the index.
fn create_estate_id_table(fx: &Fixture, schema: &str) {
    fx.sql(&format!(
        r#"CREATE SCHEMA "{schema}";
           CREATE TABLE "{schema}"."items" ("label" TEXT PRIMARY KEY);
           INSERT INTO "{schema}"."items" VALUES ('a'), ('b'), ('c');"#
    ));
}

fn seed_packed_audit_table(fx: &Fixture, event_id: Uuid, row_id: Uuid, estate_uuid: Uuid, hlc: &HLC) {
    let packed = packed_hlc(hlc);
    fx.sql(&format!(
        r#"CREATE SCHEMA "moot";
           CREATE TABLE "moot"."_storagekit_audit" (
             "event_id" UUID NOT NULL,
             "hlc_packed" BIGINT NOT NULL,
             "estate_uuid" UUID NOT NULL,
             "row_id" UUID NOT NULL,
             "verb" TEXT NOT NULL,
             "before_adj" BIGINT,
             "before_op" BIGINT,
             "before_prov" BIGINT,
             "after_adj" BIGINT NOT NULL,
             "after_op" BIGINT NOT NULL,
             "after_prov" BIGINT NOT NULL,
             "before_udc" BIGINT,
             "before_qid" BIGINT,
             "after_udc" BIGINT NOT NULL,
             "after_qid" BIGINT NOT NULL,
             "actor" TEXT NOT NULL,
             "reason" TEXT,
             PRIMARY KEY ("event_id", "hlc_packed")
           );
           CREATE INDEX "idx_audit_row_id" ON "moot"."_storagekit_audit" ("row_id");
           CREATE INDEX "idx_audit_hlc" ON "moot"."_storagekit_audit" ("hlc_packed");
           INSERT INTO "moot"."_storagekit_audit" VALUES (
             '{event_id}', {packed}, '{estate_uuid}', '{row_id}', 'store',
             1, 2, 3, 4, 5, 6, 70, 71, 80, 81, 'packed-layout-row', 'legacy');"#
    ));
}

fn packed_column_count(fx: &Fixture) -> String {
    fx.sql(
        "SELECT count(*) FROM information_schema.columns \
         WHERE table_schema = 'moot' AND table_name = '_storagekit_audit' AND column_name = 'hlc_packed'",
    )
}

/// Opens the fixture's PostgreSQL estate as a new storage handle.
fn open_estate(fx: &Fixture) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: fx.url.clone(),
            pool_size: 2,
            connection_timeout_secs: 10.0,
            idle_timeout_secs: 60.0,
        },
    ))
    .expect("open the PostgreSQL estate")
}

/// The converted legacy row reads back with the event id, HLC and reason it was
/// written with.
fn assert_converted_legacy_row(event: &AuditEvent, event_id: Uuid, hlc: &HLC) {
    assert_eq!(event.event_id, event_id);
    assert_eq!(event.hlc.physical_time, hlc.physical_time);
    assert_eq!(event.hlc.logical_count, hlc.logical_count);
    assert_eq!(event.hlc.node_id, hlc.node_id);
    assert_eq!(event.reason.as_deref(), Some("legacy"));
}

/// The contract's success line for `n` moved relations.
fn moved_line(n: usize) -> String {
    format!(
        "  ✓ PostgreSQL estate-ID schemas: moved {n} relation(s) into moot_archive (manifest _moot_archive_manifest); nothing deleted"
    )
}

fn expected_archive_lines(schema: &str, archived: &str, index_archived: &str) -> Vec<String> {
    vec![
        moved_line(2),
        format!("    {schema}.items -> moot_archive.{archived}"),
        format!("    {schema}.items_pkey -> moot_archive.{index_archived}"),
    ]
}

fn is_archive_step_line(line: &str) -> bool {
    line.contains("PostgreSQL storage layout upgrade")
        || line.contains("PostgreSQL estate-ID schema")
        || (line.starts_with("    ") && line.contains(" -> moot_archive."))
}

fn archive_lines(run: &UpgradeRun) -> Vec<String> {
    run.lines.iter().filter(|l| is_archive_step_line(l)).cloned().collect()
}

fn archive_state(fx: &Fixture, schema: &str, archived: &str) -> String {
    let relations = fx.sql(&format!(
        "SELECT coalesce(string_agg(n.nspname || '.' || c.relname || ':' || c.relkind::text, ',' ORDER BY n.nspname, c.relname), '') \
         FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE n.nspname IN ('moot_archive', '{schema}')"
    ));
    let manifest = fx.sql(
        "SELECT coalesce(string_agg(source_schema || '|' || source_name || '|' || archived_name || '|' || relkind::text, ',' ORDER BY archived_name), '') \
         FROM \"moot_archive\".\"_moot_archive_manifest\"",
    );
    let rows = fx.sql(&format!("SELECT count(*) FROM \"moot_archive\".\"{archived}\""));
    format!("relations={relations}\nmanifest={manifest}\nrows={rows}")
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn upgrade_postgres_converts_packed_audit_layout_and_reopens() {
    const TEST: &str = "upgrade_postgres_converts_packed_audit_layout_and_reopens";
    if child_mode() {
        child_upgrade_run();
        return;
    }
    let Some(admin) = skip_without_pg(TEST) else { return };
    let fx = Fixture::new(&admin);

    let event_id = Uuid::new_v4();
    let row_id = Uuid::new_v4();
    let estate_uuid = Uuid::new_v4();
    let hlc = HLC { physical_time: 1_000_000_000_123, logical_count: 7, node_id: -3 };
    seed_packed_audit_table(&fx, event_id, row_id, estate_uuid, &hlc);

    let run = run_upgrade(&fx, TEST);
    assert!(run.exit_ok, "the upgrade must exit OK:\n{}", run.lines.join("\n"));
    assert!(
        !run.lines.iter().any(|l| l.contains("PostgreSQL storage layout upgrade failed")),
        "the storage layout upgrade must succeed on a packed-layout estate:\n{}",
        run.lines.join("\n")
    );
    assert_eq!(
        packed_column_count(&fx),
        "0",
        "the upgrade must convert hlc_packed away:\n{}",
        run.lines.join("\n")
    );

    // First handle: the estate opens after the upgrade and the converted row keeps
    // the HLC it was written with. The handle then writes a later row and is dropped.
    let later_id = Uuid::new_v4();
    {
        let storage = open_estate(&fx);
        let audit = storage.audit_log();
        let legacy = audit.events_for_row(row_id).expect("read the converted row");
        assert_eq!(legacy.len(), 1, "the legacy row survives the conversion");
        assert_converted_legacy_row(&legacy[0], event_id, &hlc);

        // A row written before the close sorts after the converted row.
        audit
            .append(AuditEvent {
                event_id: later_id,
                estate_uuid,
                row_id,
                hlc: HLC { physical_time: 1_000_000_000_456, logical_count: 0, node_id: -3 },
                verb: "store".into(),
                before_adjective: None,
                before_operational: None,
                before_provenance: None,
                after_adjective: 4,
                after_operational: 5,
                after_provenance: 6,
                before_lattice_anchor: None,
                after_lattice_anchor: 0,
                before_lattice_qid: None,
                after_lattice_qid: 0,
                actor: "upgrade-pg-test".into(),
                reason: None,
            })
            .expect("append before close");
    }

    // Reopen: a new handle on the same database reads both rows back in HLC order,
    // and the converted row still carries its HLC.
    let reopened = open_estate(&fx);
    let audit = reopened.audit_log();
    let ordered = audit.iterate(None, Some(row_id), 10).expect("iterate the row after reopen");
    let ids: Vec<Uuid> = ordered.iter().map(|e| e.event_id).collect();
    assert_eq!(ids, vec![event_id, later_id], "converted row sorts before the later row");
    assert_converted_legacy_row(&ordered[0], event_id, &hlc);
}

#[test]
fn upgrade_postgres_archives_estate_id_schema_into_moot_archive() {
    const TEST: &str = "upgrade_postgres_archives_estate_id_schema_into_moot_archive";
    if child_mode() {
        child_upgrade_run();
        return;
    }
    let Some(admin) = skip_without_pg(TEST) else { return };
    let fx = Fixture::new(&admin);
    let schema = estate_id_schema();
    let archived = archived_name(&fx, &schema, "items");
    let index_archived = archived_name(&fx, &schema, "items_pkey");
    create_estate_id_table(&fx, &schema);

    let run = run_upgrade(&fx, TEST);
    assert!(run.exit_ok, "the upgrade must exit OK:\n{}", run.lines.join("\n"));
    assert_eq!(
        archive_lines(&run),
        expected_archive_lines(&schema, &archived, &index_archived),
        "the archive must print the contract lines exactly, table first"
    );

    // The source relations are gone: the table and its index.
    assert_eq!(
        fx.sql(&format!(
            "SELECT count(*) FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
             WHERE n.nspname = '{schema}'"
        )),
        "0",
        "the source schema must hold no relations after the move"
    );
    // No rows deleted: the archived table keeps all three.
    assert_eq!(
        fx.sql(&format!("SELECT count(*) FROM \"moot_archive\".\"{archived}\"")),
        "3",
        "the archive moves rows, it deletes none"
    );
    // The manifest holds one row per moved relation, ordered by source name so the
    // table row precedes the index row.
    assert_eq!(
        fx.sql(
            "SELECT source_schema || '|' || source_name || '|' || archived_name || '|' || relkind::text \
             FROM \"moot_archive\".\"_moot_archive_manifest\" ORDER BY source_name"
        ),
        format!("{schema}|items|{archived}|r\n{schema}|items_pkey|{index_archived}|i"),
        "the manifest records both moves, table first"
    );
}

#[test]
fn upgrade_postgres_second_run_is_silent_and_changes_nothing() {
    const TEST: &str = "upgrade_postgres_second_run_is_silent_and_changes_nothing";
    if child_mode() {
        child_upgrade_run();
        return;
    }
    let Some(admin) = skip_without_pg(TEST) else { return };
    let fx = Fixture::new(&admin);

    // Seeded before the first run, so the second run is tested against a converted
    // audit table rather than an empty one.
    let event_id = Uuid::new_v4();
    let row_id = Uuid::new_v4();
    let hlc = HLC { physical_time: 1_000_000_000_123, logical_count: 7, node_id: -3 };
    seed_packed_audit_table(&fx, event_id, row_id, Uuid::new_v4(), &hlc);
    let schema = estate_id_schema();
    let archived = archived_name(&fx, &schema, "items");
    let index_archived = archived_name(&fx, &schema, "items_pkey");
    create_estate_id_table(&fx, &schema);

    // Precondition: the first run converts the audit table and moves the schema.
    let first = run_upgrade(&fx, TEST);
    assert!(first.exit_ok, "the first upgrade must exit OK:\n{}", first.lines.join("\n"));
    assert_eq!(
        archive_lines(&first),
        expected_archive_lines(&schema, &archived, &index_archived),
        "the first run must print the archive's lines"
    );
    assert_eq!(packed_column_count(&fx), "0", "the first run must convert the audit table");
    let baseline = archive_state(&fx, &schema, &archived);

    let second = run_upgrade(&fx, TEST);
    assert!(second.exit_ok, "the second upgrade must exit OK:\n{}", second.lines.join("\n"));
    let noisy = archive_lines(&second);
    assert!(
        noisy.is_empty(),
        "the second run must print nothing from the storage layout step: {noisy:?}"
    );
    assert_eq!(
        archive_state(&fx, &schema, &archived),
        baseline,
        "the second run must change nothing in moot_archive"
    );
}
