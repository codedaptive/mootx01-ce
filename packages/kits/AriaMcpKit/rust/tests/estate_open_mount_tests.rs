// codechi:test rit
//! `EstateRegistry::open_mount` on the backends `estate_host_tests.rs` does not
//! reach (SQLite, PostgreSQL), and a host that launches the matrix refresh.
//!
//! The SQLite test sets HOME and the XDG directories to a scratch directory so
//! the open never reads or writes the operator's install. Environment
//! variables are process-global, so that test re-executes its body in a fresh
//! child before changing them; unrelated tests keep their original home.

use std::time::{Duration, Instant};

use aria_mcp::estate_host::{EstateHost, EstateHostOwnership};
use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use aria_mcp::server::RuntimeEstate;
use genius_locus_kit::EstateRecord;

use crate::hermetic_config::hermetic_config;
use crate::scratch;
use scratch::ScratchDir;

#[test]
fn sqlite_mount_opens_beside_the_default_stays_off_the_tool_surface_and_a_host_stop_closes_it() {
    // HOME and XDG directories feed product configuration reads in registry constructors and are inherited by children.
    if crate::reexec::run_in_child() {
        return;
    }

    let scratch = ScratchDir::new("aria-open-mount-sqlite");
    std::env::set_var("HOME", scratch.path());
    std::env::set_var("XDG_DATA_HOME", scratch.join("data"));
    std::env::set_var("XDG_CONFIG_HOME", scratch.join("config"));
    std::env::set_var("XDG_CACHE_HOME", scratch.join("cache"));

    let registry = EstateRegistry::new_inmemory();
    let record = EstateRecord::new("mounted", scratch.join("estates").join("mounted"));
    assert!(!record.directory.exists(), "precondition: the mount's directory is absent");
    let mount = registry
        .open_mount(RuntimeEstate::Sqlite {
            record: record.clone(),
            opening: EstateOpening::TRANSIENT,
            encryption_config: persistence_kit::EstateEncryptionConfig::plaintext(),
        })
        .expect("a SQLite mount must open into the shared coordinator");

    assert!(record.database_path().exists(), "the open must create the database");
    assert!(!record.manifest_path().exists(), "a mount writes no estate.json");
    // A different estate in the same coordinator, and not reachable by estate_id.
    assert_ne!(mount.estate_id, registry.default.estate_id);
    assert!(
        registry.handle_uuid_for(mount.estate_id).is_none(),
        "a mount must not be entered in the registry's extras"
    );
    assert!(registry.coord.lock().unwrap().handles().contains(&mount.handle));

    let handle = mount.handle;
    let (_pool, mut config) = hermetic_config(EstateHostOwnership::Host);
    // The launch thread requests a real refresh on a SQLite estate; the close in
    // stop cancels it and the thread is joined before stop returns.
    config.launches_matrix_refresh = true;
    let mut host = EstateHost::new(mount, config);
    host.start().expect("the mount host must start");
    let issued = Instant::now();
    let report = host.stop();
    assert!(issued.elapsed() < Duration::from_secs(60), "stop must not wait out the whole refresh");
    assert!(report.closed, "the host stop must close the mount: {report:?}");
    assert_eq!(report.close_error, None);
    assert!(!registry.coord.lock().unwrap().handles().contains(&handle));
    assert!(
        registry.coord.lock().unwrap().handles().contains(&registry.default.handle),
        "the default estate must stay open"
    );
}

#[test]
fn postgres_mount_error_never_carries_the_password_and_leaves_nothing_open() {
    let registry = EstateRegistry::new_inmemory();
    let before = registry.coord.lock().unwrap().handles().len();
    // Port 1 refuses at once, so the open fails fast without a network.
    let connection_string = "postgresql://mounter:s3cretpw@127.0.0.1:1/mounted".to_owned();
    let error = registry
        .open_mount(RuntimeEstate::Postgresql {
            connection_string,
            opening: EstateOpening::TRANSIENT,
        })
        .err()
        .expect("an unreachable PostgreSQL mount must be refused");
    assert!(!error.contains("s3cretpw"), "the error must not carry the password: {error}");
    assert_eq!(
        registry.coord.lock().unwrap().handles().len(),
        before,
        "a failed mount must leave no estate open"
    );
}
