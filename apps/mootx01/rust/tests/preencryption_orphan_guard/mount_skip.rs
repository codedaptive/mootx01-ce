// codechi:test rit
//! A `--mount` of an orphaned registered estate is skipped and reported, and the
//! serve carries on with the good mount beside it.

use std::net::TcpListener;

use super::refusal::refusal_text;
use super::scratch::Scratch;
use super::tree::{aside_path, entry_exists, Watched, ESTATE_DATABASE};

/// The registered estate that `serve --mount` names in the mount test. It is not the
/// active estate, so it is only ever opened as a mount.
const MOUNTED_ESTATE: &str = "lab";

/// The registered estate mounted beside `MOUNTED_ESTATE` in the mount test. It is
/// good, so its opening proves the serve carried on past the skipped mount.
const GOOD_MOUNT: &str = "work";

/// The marker a mount's host writes into its estate directory once the mount is open.
const PID_MARKER: &str = "estate.pid";

/// The stderr prefix a skipped `--mount` of `MOUNTED_ESTATE` puts before the refusal
/// sentence (R-301, S-216 R2). It names the mounted estate and is not fatal. It carries
/// no posture wording and no unmount hint: the recovery is the rename the sentence
/// names, so the line ends with the sentence.
fn mount_prefix() -> String {
    format!("mootx01 serve: mount '{MOUNTED_ESTATE}' skipped: ")
}

/// A `--mount` whose registered estate is an orphan is skipped and reported (R-301), and
/// the serve carries on: the good mount beside it opens. The served estate is in memory,
/// so the run writes nothing on disk for it. The orphaned estate keeps the manifest that
/// `db create` wrote, because the mount's manifest check runs before the orphan check and
/// needs it. The report names the aside path, with no posture wording and no unmount
/// hint, and the orphaned estate's directory is left byte-for-byte as it was. The serve
/// is stopped by the test, so its exit status is not checked (S-216 R8).
///
/// Over 5 s by design: it starts a real resident and waits for the good mount's host,
/// which is the only proof the serve carried on (about 23 s on a loaded machine; see
/// `scratch::resident_start` and `SERVE_START_DEADLINE`).
#[test]
fn preencryption_orphan_mount_is_skipped_and_the_serve_carries_on() {
    let scratch = Scratch::new();
    for name in [MOUNTED_ESTATE, GOOD_MOUNT] {
        let created = scratch.run(
            &format!("db-create-{name}"),
            &["db", "create", name, "--no-encrypt", "--no-sensitive-tiers"],
        );
        assert_eq!(
            created.status.and_then(|status| status.code()),
            Some(0),
            "setup: db create {name} must succeed:\n{}",
            created.describe()
        );
    }
    let estate = scratch.databases().join(MOUNTED_ESTATE);
    let aside = aside_path(&estate);
    std::fs::rename(estate.join(ESTATE_DATABASE), &aside)
        .expect("setup: move the mounted estate's file aside");
    assert!(
        !entry_exists(&estate.join(ESTATE_DATABASE)),
        "setup: the canonical estate file must be absent"
    );
    assert!(entry_exists(&aside), "setup: the aside copy must be present");
    let before = Watched::take(&scratch, &estate);

    // An explicit free port, not `--http auto`: tests run in parallel, and two hunts
    // from 4242 could pick the same port.
    let port = TcpListener::bind("127.0.0.1:0")
        .expect("setup: bind a loopback port")
        .local_addr()
        .expect("setup: read the bound address")
        .port()
        .to_string();
    let marker = scratch.databases().join(GOOD_MOUNT).join(PID_MARKER);

    let (opened, run) = scratch.run_until_file(
        "serve-mount",
        &["serve", "--in-memory", "--http", &port, "--mount", MOUNTED_ESTATE, "--mount", GOOD_MOUNT],
        &marker,
    );

    assert!(
        opened,
        "serve --mount must carry on past the orphaned mount and open {GOOD_MOUNT}:\n{}",
        run.describe()
    );
    let expected = format!("{}{}", mount_prefix(), refusal_text(&aside));
    assert!(
        run.stderr.lines().any(|line| line == expected),
        "serve --mount must report the skipped mount on stderr as one line:\n{expected}\n{}",
        run.describe()
    );
    assert!(
        !run.stderr.contains("mootx01 serve fatal"),
        "a skipped mount is not fatal:\n{}",
        run.describe()
    );
    assert!(!entry_exists(&estate.join(PID_MARKER)), "a skipped mount gets no {PID_MARKER}");
    before.assert_snapshots_unchanged("serve --mount", &scratch, &estate);
}
