// codechi:test zit
//! `db create`, `install` and `upgrade` refuse an orphaned estate and change nothing.

use super::refusal::{assert_refused, BARE_PREFIX, INSTALL_PREFIX, UPGRADE_PREFIX};
use super::scratch::Scratch;
use super::tree::{plant_orphan, Watched, DEFAULT_ESTATE};

/// The estate created by `db create` in these tests. It is a bare name, so it is
/// registered and lands under the catalog's default location.
const ORPHANED_ESTATE: &str = "orphaned";

/// The transient estate named by a `<dir>/<name>` value for `upgrade --db`.
const TRANSIENT_ESTATE: &str = "orphaned";

#[test]
fn preencryption_orphan_refuses_db_create() {
    let scratch = Scratch::new();
    let estate = scratch.databases().join(ORPHANED_ESTATE);
    let aside = plant_orphan(&estate);
    let before = Watched::take(&scratch, &estate);

    let run = scratch.run("db-create", &["db", "create", ORPHANED_ESTATE, "--no-sensitive-tiers"]);

    assert_refused("db create", &run, &aside, BARE_PREFIX);
    before.assert_unchanged("db create", &scratch, &estate);
}

#[test]
fn preencryption_orphan_refuses_db_create_no_encrypt() {
    let scratch = Scratch::new();
    let estate = scratch.databases().join(ORPHANED_ESTATE);
    let aside = plant_orphan(&estate);
    let before = Watched::take(&scratch, &estate);

    let run = scratch.run(
        "db-create-no-encrypt",
        &["db", "create", ORPHANED_ESTATE, "--no-encrypt", "--no-sensitive-tiers"],
    );

    assert_refused("db create --no-encrypt", &run, &aside, BARE_PREFIX);
    before.assert_unchanged("db create --no-encrypt", &scratch, &estate);
}

#[test]
fn preencryption_orphan_refuses_install() {
    let scratch = Scratch::new();
    let estate = scratch.databases().join(DEFAULT_ESTATE);
    let aside = plant_orphan(&estate);
    let before = Watched::take(&scratch, &estate);

    // --no-daemon and --no-mgr keep a non-refusing run from starting a service that
    // would outlive the test. They do not touch the estate posture step.
    let run = scratch.run(
        "install",
        &["install", "--target", "claude-code", "--yes", "--no-daemon", "--no-mgr"],
    );

    assert_refused("install", &run, &aside, INSTALL_PREFIX);
    before.assert_unchanged("install", &scratch, &estate);
}

#[test]
fn preencryption_orphan_refuses_install_no_encrypt() {
    let scratch = Scratch::new();
    let estate = scratch.databases().join(DEFAULT_ESTATE);
    let aside = plant_orphan(&estate);
    let before = Watched::take(&scratch, &estate);

    let run = scratch.run(
        "install-no-encrypt",
        &[
            "install",
            "--no-encrypt",
            "--target",
            "claude-code",
            "--yes",
            "--no-daemon",
            "--no-mgr",
        ],
    );

    assert_refused("install --no-encrypt", &run, &aside, INSTALL_PREFIX);
    before.assert_unchanged("install --no-encrypt", &scratch, &estate);
}

#[test]
fn preencryption_orphan_refuses_upgrade() {
    let scratch = Scratch::new();
    // A `<dir>/<name>` value attaches a transient estate at `<dir>/<name>/`. It is
    // not registered, so `upgrade` runs only the estate migration steps.
    let estate = scratch.root.join("transient").join(TRANSIENT_ESTATE);
    let aside = plant_orphan(&estate);
    let before = Watched::take(&scratch, &estate);
    let selector = estate.display().to_string();

    // --backfill-only: estate steps only, with no binary download, prompts or service
    // restart, so a non-refusing run stays inside the estate directory.
    let run = scratch.run("upgrade", &["upgrade", "--backfill-only", "--db", &selector]);

    assert_refused("upgrade", &run, &aside, UPGRADE_PREFIX);
    before.assert_unchanged("upgrade", &scratch, &estate);
}

/// `upgrade --check` runs the guard before any step, so the check that reads the
/// available version is refused too. A run that did not refuse would go on to the
/// network and be stopped at the deadline.
#[test]
fn preencryption_orphan_refuses_upgrade_check() {
    let scratch = Scratch::new();
    let estate = scratch.databases().join(DEFAULT_ESTATE);
    let aside = plant_orphan(&estate);
    let before = Watched::take(&scratch, &estate);

    let run = scratch.run("upgrade-check", &["upgrade", "--check"]);

    assert_refused("upgrade --check", &run, &aside, UPGRADE_PREFIX);
    before.assert_unchanged("upgrade --check", &scratch, &estate);
}
