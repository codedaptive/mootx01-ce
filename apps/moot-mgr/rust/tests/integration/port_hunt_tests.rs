// port_hunt_tests.rs — spec §12 port selection for the moot-mgr resident host.
//
// Default (non-explicit) port hunts upward by retrying the bind on the next
// candidate; an explicitly requested port is exact — busy fails. The §12
// mgr.port file is maintained only where the config names one (`port_file`),
// recorded with the BOUND port and removed on clean stop, but only when this host
// wrote it.

use std::net::TcpListener;

use crate::common;

use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::{ResidentHost, ResidentHostConfig};

const NOW: f64 = 1_700_000_000.0;

fn scratch(tag: &str) -> String {
    let d = std::env::temp_dir().join(format!("moot-mgr-hunt-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.to_string_lossy().into_owned()
}

fn cfg(dir: &str, port: u16, tag: &str) -> ResidentHostConfig {
    ResidentHostConfig::new(
        ManagerConfig::new(format!("{dir}/stats.sqlite"), 7 * 24 * 60 * 60, 3600),
        port,
        "0123456789abcdef0123456789abcdef",
        common::control_socket_path(tag),
        format!("{dir}/estates"),
    )
}

#[test]
fn default_port_hunts_past_a_busy_port() {
    let dir = scratch("hunt");
    // Occupy a port, then ask the host for that port NON-explicitly.
    let holder = TcpListener::bind("127.0.0.1:0").unwrap();
    let busy = holder.local_addr().unwrap().port();

    let mut config = cfg(&dir, busy, "hunt");
    config.http_port_explicit = false;
    common::seed_install_key(&config);
    let mut host = ResidentHost::new(config, NOW);
    host.start().expect("non-explicit host must hunt past the busy port");
    let bound = host.bound_http_port();
    assert_ne!(bound, busy, "must not claim the occupied port");
    assert!(bound > busy, "hunting goes upward");
    host.stop();
    drop(holder);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn explicit_port_does_not_hunt() {
    let dir = scratch("explicit");
    let holder = TcpListener::bind("127.0.0.1:0").unwrap();
    let busy = holder.local_addr().unwrap().port();

    // Memberwise construction is explicit by contract.
    let config = cfg(&dir, busy, "explicit");
    assert!(config.http_port_explicit);
    common::seed_install_key(&config);
    let socket = config.control_socket_path.clone();
    let mut host = ResidentHost::new(config, NOW);
    let err = host.start().expect_err("explicit busy port must fail, never hunt");
    let msg = format!("{err:?}");
    assert!(msg.contains("HTTP read-API bind failed"), "unexpected error: {msg}");
    assert!(
        !std::path::Path::new(&socket).exists(),
        "an HTTP bind refusal stops start() before the control socket is made"
    );
    drop(holder);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn port_file_written_with_bound_port_and_removed_on_stop() {
    let dir = scratch("portfile");
    // Route the §12 port file into the scratch dir; the live machine's
    // configuration directory is never touched.
    let port_file = std::path::Path::new(&dir).join("mgr.port");
    let mut config = cfg(&dir, 0, "portfile"); // OS-assigned
    config.port_file = Some(port_file.clone());
    common::seed_install_key(&config);
    let mut host = ResidentHost::new(config, NOW);
    host.start().expect("host must start");
    let bound = host.bound_http_port();

    let recorded: u16 = std::fs::read_to_string(&port_file)
        .expect("mgr.port must exist while running")
        .trim()
        .parse()
        .expect("mgr.port must hold a port number");
    assert_eq!(recorded, bound, "port file records the BOUND port");

    host.stop();
    assert!(!port_file.exists(), "mgr.port removed on clean stop");
    let _ = std::fs::remove_dir_all(&dir);
}

// Unix-only: the test makes mgr.port read-only with PermissionsExt mode bits,
// which have no Windows equivalent here. The PermissionsExt import sits inside
// the fn, so the gate covers it.
#[cfg(unix)]
#[test]
fn stop_leaves_a_port_file_it_did_not_write() {
    use std::os::unix::fs::PermissionsExt;

    let dir = scratch("sentinel");
    // Another instance's mgr.port is already in place and read-only, so this
    // host's own write in start() fails with EACCES. start() logs "(continuing)"
    // and succeeds without having written the file; stop() must leave it alone.
    let port_file = std::path::Path::new(&dir).join("mgr.port");
    std::fs::write(&port_file, "sentinel\n").unwrap();
    std::fs::set_permissions(&port_file, std::fs::Permissions::from_mode(0o444)).unwrap();
    // Precondition: the write this test depends on must actually be refused.
    // Opening without truncation leaves the contents untouched; running as root
    // bypasses mode bits, so this guard fails loudly there instead of passing vacuously.
    assert!(
        std::fs::OpenOptions::new().write(true).open(&port_file).is_err(),
        "precondition: read-only mgr.port must refuse writes (running as root?)"
    );

    let mut config = cfg(&dir, 0, "sentinel"); // OS-assigned
    config.port_file = Some(port_file.clone());
    common::seed_install_key(&config);
    let mut host = ResidentHost::new(config, NOW);
    host.start().expect("host must start even when the port file cannot be written");

    host.stop();

    // Observe, restore permissions, and remove the scratch dir before asserting,
    // so a failing assertion does not leak a read-only file into the temp dir.
    let still_exists = port_file.exists();
    let contents = std::fs::read_to_string(&port_file).ok();
    let _ = std::fs::set_permissions(&port_file, std::fs::Permissions::from_mode(0o644));
    let _ = std::fs::remove_dir_all(&dir);

    assert!(still_exists, "stop() must not remove a mgr.port this host never wrote");
    assert_eq!(
        contents.as_deref(),
        Some("sentinel\n"),
        "a foreign mgr.port must be left with its contents intact"
    );
}
