//! The child half: the test the parent re-executes with a case variable set,
//! the case fixtures it builds, and the mount requests each case serves.

use std::path::{Path, PathBuf};

use aria_mcp::estate_registry::EstateOpening;
use aria_mcp::runtime::{EstateMountSpec, MountProvenance};
use aria_mcp::server::RuntimeEstate;
use genius_locus_kit::{EstateManifestEncryption, EstateRecord};

use super::support::{
    current_estate, directory_digest, failing, plaintext, record_in, recorded, BANNER, CHILD_CASE_KEY,
    CHILD_ENTERED, CHILD_ROOT_KEY, DIGEST_PREFIX, FOREIGN_MANIFEST_NAME, REPORTED_PREFIX,
};
#[cfg(unix)]
use super::support::directory_listing;

/// G1's command-line PostgreSQL mount argument, in the key-value form the contract
/// names. Its open fails at once (no server listens behind it, and the driver's
/// key-value keys are lowercase), and its password must never reach stderr.
const POSTGRES_ARGUMENT: &str = "Password=s3cret;Host=127.0.0.1";

/// G1's command-line mount C, `--mount gamma`, is the first `--mount` on the
/// command line.
const GAMMA_POSITION: usize = 1;

/// `POSTGRES_ARGUMENT` is the second `--mount` on G1's command line.
const POSTGRES_POSITION: usize = 2;

/// G1's second command-line PostgreSQL mount argument, in the libpq key-value form
/// with spaces around `=` and a quoted password holding a space. The driver parses
/// the quoted password and then refuses the unknown key `Bogus`, so the open fails
/// before any connection is attempted.
const QUOTED_POSTGRES_ARGUMENT: &str = "host=127.0.0.1 password = 'qu0t3d p4ss' Bogus=1";

/// `QUOTED_POSTGRES_ARGUMENT` is the third `--mount` on G1's command line.
const QUOTED_POSTGRES_POSITION: usize = 3;

/// G1's mount D is recorded in the catalog as `delta` and also given on the command
/// line as `--mount {RECORDED_AND_COMMAND_LINE_ARGUMENT}`. The kit does not check
/// that the two name one estate, so the argument differs from the recorded name and
/// carries a password: the skip line must name `delta` and mask the argument.
const RECORDED_AND_COMMAND_LINE_ARGUMENT: &str = "host=h password=x";

/// `RECORDED_AND_COMMAND_LINE_ARGUMENT` is the fourth `--mount` on G1's command line.
const RECORDED_AND_COMMAND_LINE_POSITION: usize = 4;

// MARK: - Child

/// Child half. Without the case variable it does nothing, so a normal test run
/// passes it trivially.
#[test]
fn serve_mount_skip_child() {
    let Ok(case) = std::env::var(CHILD_CASE_KEY) else {
        return;
    };
    let root = PathBuf::from(std::env::var_os(CHILD_ROOT_KEY).expect("scratch root from the parent"));
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(root.clone()));
    eprintln!("{CHILD_ENTERED}");
    if case == "typed-skip-report" {
        aria_mcp::runtime::install_mount_skip_reporter(crate::mount_skip_report_support::report_skip);
    } else {
        aria_mcp::runtime::install_mount_skip_reporter(report_skip);
    }
    let (default, mounts) = match case.as_str() {
        "typed-skip-report" => crate::mount_skip_report_support::fixtures(&root),
        "skip-failing-and-repeated-directory" => case_failing_and_repeated_directory(&root),
        "skip-copied-default" => case_copied_default(&root),
        "failing-default" => case_failing_default(&root),
        "stdio-with-mounts" => case_stdio_with_mounts(&root),
        #[cfg(unix)]
        "skip-symlinked-directories" => case_symlinked_directories(&root),
        #[cfg(unix)]
        "skip-repeated-estate-files" => case_repeated_estate_files(&root),
        "skip-failed-first-run" => case_failed_first_run(&root),
        other => panic!("unknown child case {other:?}"),
    };
    aria_mcp::runtime::run_mounted(BANNER, "", None, default, false, mounts, 1_700_000_000_000);
    panic!("run_mounted returned in case {case}");
}

/// The child's skip reporter prints the typed report's line as `REPORTED <line>`,
/// so the parent can compare it with what stderr carried.
fn report_skip(report: &aria_mcp::runtime::MountSkipReport) {
    eprintln!("{REPORTED_PREFIX}{}", report.line);
}

/// A mount of `estate` given on the command line as `--mount {argument}`, the
/// `position`th `--mount` (1-based), with no pid marker.
fn command_line(estate: RuntimeEstate, argument: &str, position: usize) -> EstateMountSpec {
    EstateMountSpec {
        estate,
        marker: None,
        provenance: MountProvenance::CommandLine { argument: argument.to_owned(), position },
    }
}

/// A mount of `estate` recorded in the catalog as `name` and also given on the
/// command line as `--mount {argument}`, the `position`th `--mount` (1-based), with
/// no pid marker.
fn recorded_and_command_line(estate: RuntimeEstate, name: &str, argument: &str, position: usize) -> EstateMountSpec {
    EstateMountSpec {
        estate,
        marker: None,
        provenance: MountProvenance::RecordedAndCommandLine {
            name: name.to_owned(),
            argument: argument.to_owned(),
            position,
        },
    }
}

/// A plaintext SQLite mount of `record`, recorded under the record's name.
fn recorded_sqlite(record: &EstateRecord) -> EstateMountSpec {
    recorded(plaintext(record), &record.name)
}

fn case_failing_and_repeated_directory(root: &Path) -> (RuntimeEstate, Vec<EstateMountSpec>) {
    let default = record_in(root, "home");
    let good = record_in(root, "alpha");
    let failing_record = record_in(root, "beta");
    let both = record_in(root, "delta");
    let repeat = EstateRecord::new("gamma", &good.directory);
    current_estate(&default, "default");
    current_estate(&good, "alpha");
    let postgres = |argument: &str| RuntimeEstate::Postgresql {
        connection_string: argument.to_owned(),
        opening: EstateOpening::REGISTERED,
    };
    (
        plaintext(&default),
        vec![
            recorded_sqlite(&good),
            recorded(failing(&failing_record), "beta"),
            command_line(plaintext(&repeat), "gamma", GAMMA_POSITION),
            command_line(postgres(POSTGRES_ARGUMENT), POSTGRES_ARGUMENT, POSTGRES_POSITION),
            command_line(postgres(QUOTED_POSTGRES_ARGUMENT), QUOTED_POSTGRES_ARGUMENT, QUOTED_POSTGRES_POSITION),
            recorded_and_command_line(
                failing(&both),
                "delta",
                RECORDED_AND_COMMAND_LINE_ARGUMENT,
                RECORDED_AND_COMMAND_LINE_POSITION,
            ),
        ],
    )
}

/// G2: a mount that is a byte copy of the default's directory at another path, so it
/// carries the default's estate UUID, followed by a good mount.
fn case_copied_default(root: &Path) -> (RuntimeEstate, Vec<EstateMountSpec>) {
    let default = record_in(root, "home");
    let copy = record_in(root, "copy");
    let good = record_in(root, "alpha");
    current_estate(&default, "default");
    current_estate(&good, "alpha");
    std::fs::create_dir_all(&copy.directory).expect("the copy's directory is created");
    for entry in std::fs::read_dir(&default.directory).expect("the default's directory lists") {
        let entry = entry.expect("a directory entry reads");
        let name = entry.file_name();
        // `-shm` is SQLite's shared-memory index, mapped on open; it holds no estate state.
        if entry.file_type().expect("the entry's type reads").is_file() && !name.to_string_lossy().ends_with("-shm") {
            std::fs::copy(entry.path(), copy.directory.join(&name)).expect("the estate file copies");
        }
    }
    eprintln!("{DIGEST_PREFIX}copy {}", directory_digest(&copy.directory));
    (plaintext(&default), vec![recorded_sqlite(&copy), recorded_sqlite(&good)])
}

fn case_failing_default(root: &Path) -> (RuntimeEstate, Vec<EstateMountSpec>) {
    let default = record_in(root, "home");
    let good = record_in(root, "alpha");
    (failing(&default), vec![recorded_sqlite(&good)])
}

/// G4: a good mount on the stdio transport (no `MOOTX01_HTTP_PORT`).
fn case_stdio_with_mounts(root: &Path) -> (RuntimeEstate, Vec<EstateMountSpec>) {
    let good = record_in(root, "alpha");
    (RuntimeEstate::InMemory { opening: EstateOpening::TRANSIENT }, vec![recorded_sqlite(&good)])
}

/// G5: a good default and a good mount A, then a mount D whose directory is a
/// symlink onto the default's directory and a mount E whose directory is a symlink
/// onto A's. Each alias names a served estate's files under another path, so only
/// the canonical-path comparison sees the repeat.
#[cfg(unix)]
fn case_symlinked_directories(root: &Path) -> (RuntimeEstate, Vec<EstateMountSpec>) {
    let default = record_in(root, "home");
    let good = record_in(root, "alpha");
    let default_alias = record_in(root, "delta");
    let good_alias = record_in(root, "epsilon");
    current_estate(&default, "default");
    current_estate(&good, "alpha");
    std::os::unix::fs::symlink(&default.directory, &default_alias.directory)
        .expect("the alias of the default's directory is created");
    std::os::unix::fs::symlink(&good.directory, &good_alias.directory)
        .expect("the alias of mount A's directory is created");
    (
        plaintext(&default),
        vec![recorded_sqlite(&good), recorded_sqlite(&default_alias), recorded_sqlite(&good_alias)],
    )
}

/// G6: a good default and a good mount A, then a mount F in its own directory whose
/// `estate.sqlite` is a hard link to the default's file, and a mount H in its own
/// directory whose `estate.sqlite` is a symlink onto A's file. The directories
/// differ, so only the estate-file comparison sees the repeat: the canonical path
/// for the symlink, the file identity (device and inode) for the hard link.
#[cfg(unix)]
fn case_repeated_estate_files(root: &Path) -> (RuntimeEstate, Vec<EstateMountSpec>) {
    let default = record_in(root, "home");
    let good = record_in(root, "alpha");
    let linked = record_in(root, "zeta");
    let symlinked = record_in(root, "eta");
    current_estate(&default, "default");
    current_estate(&good, "alpha");
    std::fs::create_dir_all(&linked.directory).expect("mount F's directory is created");
    std::fs::hard_link(default.database_path(), linked.database_path())
        .expect("mount F's estate file is a hard link to the default's");
    std::fs::create_dir_all(&symlinked.directory).expect("mount H's directory is created");
    std::os::unix::fs::symlink(good.database_path(), symlinked.database_path())
        .expect("mount H's estate file is a symlink onto mount A's");
    // The linking mounts' own directories as they stand before the serve. Only the
    // listing is recorded: F's `estate.sqlite` is the default's file, whose bytes
    // the default's host writes legitimately while it serves.
    for record in [&linked, &symlinked] {
        eprintln!("{DIGEST_PREFIX}{}-listing {}", record.name, directory_listing(&record.directory));
    }
    (
        plaintext(&default),
        vec![recorded_sqlite(&good), recorded_sqlite(&linked), recorded_sqlite(&symlinked)],
    )
}

/// G7: a good default and a good mount A, then a recorded plaintext mount `beta`
/// whose directory holds an `estate.json` written for a record named
/// `FOREIGN_MANIFEST_NAME` (a directory renamed by hand) and no `estate.sqlite` or
/// `db.key`. The posture checks pass (a plaintext request, no file, no key), and the
/// read-only manifest check then refuses the foreign name before the open, so the
/// mount is skipped with no change to its directory: no database and no federation
/// identity key. The directory's digest is printed before the serve as
/// `DIGEST beta <digest>`.
fn case_failed_first_run(root: &Path) -> (RuntimeEstate, Vec<EstateMountSpec>) {
    let default = record_in(root, "home");
    let good = record_in(root, "alpha");
    let failing = record_in(root, "beta");
    current_estate(&default, "default");
    current_estate(&good, "alpha");
    std::fs::create_dir_all(&failing.directory).expect("mount beta's directory is created");
    let manifest = genius_locus_kit::EstateManifest::new(
        FOREIGN_MANIFEST_NAME,
        genius_locus_kit_migrations::composite_schema_version(),
        genius_locus_kit::estate_format::EstateFormatVersion::CURRENT,
        EstateManifestEncryption::Plaintext,
        "2026-10-29T00:00:00Z",
    );
    genius_locus_kit::EstateCatalog::write_manifest(
        &manifest,
        &EstateRecord::new(FOREIGN_MANIFEST_NAME, &failing.directory),
    )
    .expect("the foreign manifest is written into beta's directory");
    eprintln!("{DIGEST_PREFIX}beta {}", directory_digest(&failing.directory));
    (plaintext(&default), vec![recorded_sqlite(&good), recorded_sqlite(&failing)])
}
