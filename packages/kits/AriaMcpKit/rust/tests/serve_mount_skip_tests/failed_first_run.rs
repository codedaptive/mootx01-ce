//! G7: a first-run mount whose manifest names another estate is skipped with
//! its directory unchanged and no federation identity key minted.

use crate::scratch;
use scratch::ScratchDir;

use super::serve_child::{Outcome, ServeChild};
use super::served_listing::{admin_listing, assert_served};
use super::support::{directory_digest, record_in, recorded_skip, FOREIGN_MANIFEST_NAME};

// slow: end-to-end product validation (live estate) (7.611 s solo).
#[test]
fn a_failed_first_run_mount_leaves_its_directory_unchanged() {
    let home = ScratchDir::new("serve-mount-skip-g7");
    let root = home.path().to_path_buf();
    let mut child = ServeChild::spawn("skip-failed-first-run", &home, true);
    let outcome = child.first_outcome();
    child.assert_entered();
    let port = match outcome {
        Outcome::Listening(port) => port,
        Outcome::Exited => panic!(
            "the serve must skip mount beta and keep serving; it exited with {}; stderr:\n{}",
            child.exit_status(),
            child.stderr_text()
        ),
    };

    // Exactly one skip line, beta's, carrying the manifest refresh's refusal of the
    // foreign name.
    let failing = record_in(&root, "beta");
    let manifest_path = failing.manifest_path().display().to_string();
    let message = format!(
        "aria-mcp: estate manifest at {manifest_path} could not be written: estate manifest at {manifest_path} is unreadable: names estate '{FOREIGN_MANIFEST_NAME}' but the directory is 'beta'"
    );
    assert_eq!(child.skip_lines(), vec![recorded_skip("beta", &message)], "stderr:\n{}", child.stderr_text());
    child.assert_reported_equals_skip_lines();

    // The default and mount A only, both still open and hosted.
    let served = [child.fixture("default"), child.fixture("alpha")];
    assert_served(&admin_listing(port), &served, &child.stderr_text());

    // Nothing written for a failed mount: once the serve has stopped, beta's
    // directory holds exactly what it held before the serve (its `estate.json`, the
    // same bytes), and no estate database, sidecar or queue database.
    let before = child.digest("beta");
    child.stop();
    assert!(
        !failing.database_path().exists(),
        "the failed first-run open must not leave beta's estate.sqlite; stderr:\n{}",
        child.stderr_text()
    );
    assert_eq!(
        directory_digest(&failing.directory),
        before,
        "the failed first-run mount's directory must be unchanged; stderr:\n{}",
        child.stderr_text()
    );

    // The manifest is refused before the open, so no federation identity key is
    // minted for beta: the identity folder holds keys only for the served estates
    // (which mint theirs during their registered opens).
    let identity = root.join(moot_product_identity::storage::IDENTITY_FOLDER);
    let mut keyed: Vec<String> = std::fs::read_dir(&identity)
        .expect("the identity folder lists")
        .map(|entry| entry.expect("an identity entry reads").file_name().to_string_lossy().into_owned())
        .collect();
    keyed.sort();
    let unexpected: Vec<&String> = keyed
        .iter()
        .filter(|name| {
            !served.iter().any(|estate_id| name.starts_with(&estate_id.hyphenated().to_string()))
        })
        .collect();
    assert!(
        unexpected.is_empty(),
        "the identity folder must hold keys only for the served estates {served:?}, found {keyed:?}; stderr:\n{}",
        child.stderr_text()
    );
}
