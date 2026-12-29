// codechi:test zit
//! The posture-target gate: `--reuse-db` adopts the default estate, and the
//! plaintext declaration lands on it, not on the estate active before the reuse.

use super::support::{run_install_with, Scratch, DISABLED_PREFIX, ESTATE_DATABASE, ESTATE_MANIFEST};

/// Runs `mootx01 <args>` in the scratch tree to completion and returns its output.
fn mootx01(scratch: &Scratch, args: &[&str]) -> std::process::Output {
    scratch.command(args).output().expect("run mootx01")
}

/// Writes `<config>/daemon.port` naming a port nothing listens on. The reuse
/// path refuses while a resident answers on the recorded port, and without this
/// file it would look at 4242 on the developer's machine.
fn free_daemon_port(scratch: &Scratch) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("setup: bind a free port");
    let port = listener.local_addr().expect("setup: read the free port").port();
    drop(listener);
    std::fs::write(scratch.config().join("daemon.port"), port.to_string())
        .expect("setup: write daemon.port");
}

/// Another estate is active, so the default estate is not the one install reads
/// first. `--reuse-db` adopts the default estate and makes it the active one, and
/// the posture choice must land on the default estate. The posture block reads
/// the active record after that adoption, so the choice cannot land on `lab`,
/// which was active before the reuse.
#[test]
fn reuse_no_encrypt_records_plaintext_on_the_default_estate_when_another_estate_was_active() {
    let scratch = Scratch::new();
    let created = mootx01(&scratch, &["db", "create", "lab", "--no-encrypt", "--no-sensitive-tiers"]);
    assert_eq!(
        created.status.code(),
        Some(0),
        "setup: db create lab must succeed:\n{}",
        String::from_utf8_lossy(&created.stderr)
    );
    let opened = mootx01(&scratch, &["db", "open", "lab"]);
    assert_eq!(
        opened.status.code(),
        Some(0),
        "setup: db open lab must make lab the active estate:\n{}",
        String::from_utf8_lossy(&opened.stderr)
    );
    // An empty database file is a new estate: the default estate exists,
    // so install offers the reuse choice, and its own file cannot be read as
    // ciphertext.
    let default = scratch.default_estate_dir();
    std::fs::create_dir_all(&default).expect("setup: create the default estate directory");
    std::fs::write(default.join(ESTATE_DATABASE), b"").expect("setup: empty default database");
    free_daemon_port(&scratch);

    // Waits for the first posture line of any kind, so a wrong-estate line is
    // captured and reported rather than timing out unseen.
    let lines = run_install_with(&scratch, &["--reuse-db"], "Estate encryption:");

    assert!(
        lines.iter().any(|line| line.starts_with(DISABLED_PREFIX)),
        "install --no-encrypt --reuse-db must record the plaintext choice on the default estate:\n{lines:#?}"
    );
    let text = std::fs::read_to_string(default.join(ESTATE_MANIFEST))
        .expect("the default estate must have a manifest after install");
    let manifest: serde_json::Value =
        serde_json::from_str(&text).expect("the default estate manifest is JSON");
    assert_eq!(
        manifest["encryption"], "plaintext",
        "the default estate must declare plaintext, not the estate that was active before the reuse:\n{text}"
    );
}
