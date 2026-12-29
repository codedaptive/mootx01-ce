// Shared by the integration program's tests (tests/integration/main.rs includes this module
// through `#[path]`). src/estate_admin/tests.rs and src/manager/tests.rs include daemon_stub.rs alone.
// It holds the install-key seed and the closed loopback daemon base, and declares the
// control socket path (control_socket_path.rs) and the daemon stub (daemon_stub.rs).
//
// `ResidentHost::start` loads the install key first and, under an encrypted posture
// (what a memberwise config reads), creates the first key only when that load is
// unrecoverable and nothing is at the key path (R-36; MOOT_MGR_SPEC §12, Start order).
// A test that needs a key in place
// before a start makes it here so the start loads that key. Memberwise configs name their
// own backup folder beside the scratch estates directory, so no test writes a
// record into the user's home.

use std::net::TcpListener;

use moot_mgr::resident_host::ResidentHostConfig;

mod control_socket_path;
pub mod daemon_stub;

pub use control_socket_path::control_socket_path;

/// Make the first install key for `cfg`'s estates directory. Creates the
/// directory and the backup beside it. Key custody is reached through
/// PersistenceKit's re-exports (`load_install_key` / `create_install_key`),
/// never the estate-encryption crate directly.
pub fn seed_install_key(cfg: &ResidentHostConfig) {
    let estates = std::path::Path::new(&cfg.estates_directory);
    std::fs::create_dir_all(estates).expect("estates directory");
    let backup = cfg
        .install_key_backup
        .as_ref()
        .expect("memberwise configs name their own backup folder");
    persistence_kit::create_install_key(estates, backup).expect("first install key");
}

/// A closed, OS-assigned loopback daemon base for a test that expects no daemon. The
/// listener is bound only to read its port, then dropped, so every proxy connect is
/// refused. The port may be handed out again between drop and connect, to another
/// process or to a listener another test binds in this process (closed-base tests run
/// concurrently with lock-free `DaemonStub` tests); tests accept that window, in which
/// the proxy would get an answer instead of a refusal.
pub fn closed_loopback_daemon_base() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
    let port = listener.local_addr().expect("loopback address").port();
    drop(listener);
    format!("http://127.0.0.1:{port}")
}
