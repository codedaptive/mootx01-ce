// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
// fatal_line_tests.rs (integration group) — the one fatal line the moot-mgr binary prints when
// it stops, built from a real failed resident-host start.
//
// The rule under test, and the text-only vectors T1 to T6 and T9 to T12, are in
// tests/fatal_line_tests.rs. T7 is shared with the Swift port; its name is the R-14 snake_case
// twin of the Swift name. It takes the serial lock, points the catalog seam at a scratch root
// and starts a host, so it runs in this group.

use std::path::{Path, PathBuf};
use std::sync::MutexGuard;

use genius_locus_kit::estate_catalog::{EstateCatalog, EstateManifest, EstateManifestEncryption};
use genius_locus_kit::estate_format::EstateFormatVersion;
use moot_mgr::fatal_line::{fatal_line, REDACTED_PATH};
use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::{ResidentHost, ResidentHostConfig};
use moot_mgr::NewEstatePostureSource;
use persistence_kit::install_key_path;

use crate::{common, serial};

/// The host start instant, in epoch seconds, as the uptime base.
const HOST_NOW: f64 = 1_700_000_000.0;
/// The control token: 32 characters, over the 16-character minimum the control surface honours.
const TOKEN: &str = "0123456789abcdef0123456789abcdef";
/// The `created` stamp written into the fixture manifest. The catalog never reads the clock.
const CREATED: &str = "2026-10-28T00:00:00Z";
/// The folder with spaces that holds the estates directory. Its words appear nowhere in the
/// fixed text of a fatal line, so any of them in the line is a leaked path.
const SPACED_FOLDER: &str = "Fatalq Zork Folder";
/// The context the serve path prints before the detail.
const SERVE_CONTEXT: &str = "cannot start resident host";

/// The space-separated segments of `path`, each of which must be absent from a redacted line.
fn segments(path: &Path) -> Vec<String> {
    path.to_string_lossy()
        .split(' ')
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn assert_no_segment(line: &str, path: &Path) {
    for segment in segments(path) {
        assert!(
            !line.contains(&segment),
            "the fatal line leaks segment {segment:?} of {}: {line}",
            path.display()
        );
    }
}

// MARK: - T7: a real failed resident-host start

/// One test's world: a scratch root that the catalog seam points at, and the serial lock.
/// The estates directory sits under a folder whose name has spaces. Dropping it resets the
/// seam, deletes the scratch root and the control socket, and only then releases the lock.
struct Case {
    root: PathBuf,
    socket: String,
    _serial: MutexGuard<'static, ()>,
}

impl Case {
    /// Take the serial lock, make an empty scratch root and point the catalog seam at it.
    fn new(tag: &str) -> Self {
        let serial = serial::global_lock();
        let root =
            std::env::temp_dir().join(format!("moot-mgr-fatal-line-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("create the scratch root");
        let socket = common::control_socket_path(tag);
        EstateCatalog::set_configuration_directory_override(Some(root.clone()));
        Case { root, socket, _serial: serial }
    }

    /// The estates directory, under the folder with spaces. Not created here.
    fn estates(&self) -> PathBuf {
        self.root.join(SPACED_FOLDER).join("estates")
    }

    /// Write a plaintext default estate at the seam, and put a directory at the estates
    /// directory's key path: a plaintext posture with an unreadable key fails the start
    /// (gate g3 of new_estate_posture_tests.rs).
    fn write_plaintext_default_over_unreadable_key(&self) {
        let catalog = EstateCatalog::create().expect("create the estate catalog");
        let record = catalog
            .record_named(EstateCatalog::DEFAULT_NAME)
            .expect("the catalog has a record named default");
        let manifest = EstateManifest::new(
            record.name.clone(),
            1,
            EstateFormatVersion::CURRENT,
            EstateManifestEncryption::Plaintext,
            CREATED,
        );
        EstateCatalog::write_manifest(&manifest, record).expect("write the default manifest");
        let key = install_key_path(&self.estates());
        std::fs::create_dir_all(&key).expect("a directory at the key path");
        std::fs::write(key.join("marker"), b"keep").expect("a marker inside");
    }

    /// A memberwise host config over this case's directories, reading the default estate.
    fn host_config(&self) -> ResidentHostConfig {
        let mut config = ResidentHostConfig::new(
            ManagerConfig::new(format!("{}/stats.sqlite", self.root.display()), 7 * 24 * 60 * 60, 3600),
            0,
            TOKEN,
            self.socket.clone(),
            self.estates().to_string_lossy().into_owned(),
        );
        config.posture_source = NewEstatePostureSource::DefaultEstate;
        config
    }
}

impl Drop for Case {
    fn drop(&mut self) {
        EstateCatalog::set_configuration_directory_override(None);
        let _ = std::fs::remove_file(&self.socket);
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// T7: a real failed start over an estates directory whose path has spaces. The fatal line
/// built from the error's Display and the config's private paths names no segment of the
/// estates directory or of the scratch root.
///
/// Time: in one `cargo test` process it can wait on the serial lock for the tests ahead of it,
/// so its wall time can pass 5 s; the body is one failed start with no estate opened.
#[test]
fn fatal_line_t7_failed_host_start_redacts_estates_path() {
    let case = Case::new("t7");
    case.write_plaintext_default_over_unreadable_key();
    let config = case.host_config();
    // Collected before the config moves into the host, as main.rs does.
    let private = config.private_paths();

    let mut host = ResidentHost::new(config, HOST_NOW);
    let err = host.start().expect_err("an unreadable key must stop the start");
    drop(host);

    let detail = err.to_string();
    // The fixture exercises redaction only if the unredacted detail names the estates path.
    assert!(
        segments(&case.estates()).iter().any(|s| detail.contains(s)),
        "precondition: the error names the estates directory: {detail}"
    );
    let line = fatal_line(SERVE_CONTEXT, &detail, &private);
    assert!(
        line.starts_with("moot-mgr: cannot start resident host: "),
        "unexpected prefix: {line}"
    );
    assert!(line.contains(REDACTED_PATH), "the estates path is redacted: {line}");
    assert_no_segment(&line, &case.estates());
    assert_no_segment(&line, &case.root);
}
