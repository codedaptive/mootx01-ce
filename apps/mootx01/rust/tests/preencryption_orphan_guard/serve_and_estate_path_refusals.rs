// codechi:test zit
//! `serve` and the estate-path commands (`preference`, `facts`) refuse an orphaned
//! default estate and change nothing.

use super::refusal::{assert_refused, BARE_PREFIX, SERVE_PREFIX};
use super::scratch::Scratch;
use super::tree::{plant_orphan, Watched, DEFAULT_ESTATE};

/// The key-file step's message when HOME is unset. A run that prints it has reached
/// the install key before the guard refused, which the HOME-unset test forbids.
const HOME_UNSET_ERROR: &str = "HOME is not set";

#[test]
fn preencryption_orphan_refuses_serve() {
    let scratch = Scratch::new();
    let estate = scratch.databases().join(DEFAULT_ESTATE);
    let aside = plant_orphan(&estate);
    let before = Watched::take(&scratch, &estate);

    // No transport flag: stdio. stdin is /dev/null, so a serve that gets past the
    // posture step reaches end of input and exits. Nothing here is long-running.
    let run = scratch.run("serve", &["serve"]);

    assert_refused("serve", &run, &aside, SERVE_PREFIX);
    before.assert_unchanged("serve", &scratch, &estate);
}

/// The `preference` family resolves its estate through `estate_path`, which runs the
/// guard before the posture is resolved. For a registered estate with an absent
/// canonical file, that resolve can mint an install key and write a backup record
/// before the refusal. `preference list` on the default estate must refuse and leave
/// the estate directory and the key backup folder as they were.
#[test]
fn preencryption_orphan_refuses_preference() {
    let scratch = Scratch::new();
    let estate = scratch.databases().join(DEFAULT_ESTATE);
    let aside = plant_orphan(&estate);
    let before = Watched::take(&scratch, &estate);

    let run = scratch.run("preference-list", &["preference", "list"]);

    assert_refused("preference list", &run, &aside, BARE_PREFIX);
    before.assert_unchanged("preference list", &scratch, &estate);
}

/// The same refusal with HOME removed. The posture resolve fails on HOME when it places
/// a key backup, so if it ran first this run would print that error and never name the
/// aside path. The refusal must appear instead, and nothing may be written.
#[test]
fn preencryption_orphan_refuses_preference_home_unset() {
    let scratch = Scratch::new();
    let estate = scratch.databases().join(DEFAULT_ESTATE);
    let aside = plant_orphan(&estate);
    let before = Watched::take(&scratch, &estate);

    let run = scratch.run_home_unset("preference-list-home-unset", &["preference", "list"]);

    assert!(
        !run.stderr.contains(HOME_UNSET_ERROR),
        "preference list reported a HOME error instead of the refusal:\n{}",
        run.describe()
    );
    assert_refused("preference list with HOME unset", &run, &aside, BARE_PREFIX);
    before.assert_unchanged("preference list with HOME unset", &scratch, &estate);
}

/// `facts floor` reaches the guard through `preference::estate_path` as `preference`
/// does, and prints the refusal bare. It stands for `facts`, `jev-judge` and
/// `recall-effort`, which share that path.
#[test]
fn preencryption_orphan_refuses_facts() {
    let scratch = Scratch::new();
    let estate = scratch.databases().join(DEFAULT_ESTATE);
    let aside = plant_orphan(&estate);
    let before = Watched::take(&scratch, &estate);

    let run = scratch.run("facts-floor", &["facts", "floor"]);

    assert_refused("facts floor", &run, &aside, BARE_PREFIX);
    before.assert_unchanged("facts floor", &scratch, &estate);
}
