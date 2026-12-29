// codechi:test zit
//! § 5.17: a `serve --mount` that opens the mounted estate, and `--mount` with no value.

use super::assertions::assert_exit;
use super::commands::run;
use super::fixtures::{create_plaintext, remove_manifest, set_mounted};
use super::scratch_tree::Scratch;
use super::serve_runs::{free_port, serve_until_file};

/// § 5.17 positive path: a `--mount` of a registered estate with its manifest present
/// starts the resident, which opens the mounted estate beside the served one. The mount's
/// host writes `estate.pid` into the mounted estate's own directory once it is open, so
/// that marker appearing is the proof the mount opened. The serve is then stopped.
/// Over 5 s by design: it waits for a real resident's mount host to start.
#[test]
fn c4_serve_mount_opens_the_mounted_estate_beside_the_served_one() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    create_plaintext(&s, "lab");
    let port = free_port().to_string();
    let marker = s.estate_dir("lab").join("estate.pid");
    let (found, stderr) = serve_until_file(&s, &["serve", "--http", &port, "--mount", "lab"], &[], &marker);
    assert!(found, "the mounted estate's estate.pid never appeared; serve stderr:\n{stderr}");
    assert!(!stderr.contains("mootx01 serve fatal"), "a serve that opened the mount must not refuse: {stderr}");
}

#[test]
fn c4_serve_recorded_mount_without_estate_json_is_served() {
    let s = Scratch::new();
    create_plaintext(&s, "lab");
    set_mounted(&s, &["lab"]);
    remove_manifest(&s, "lab");
    let port = free_port().to_string();
    let marker = s.estate_dir("lab").join("estate.pid");
    let (found, stderr) = serve_until_file(&s, &["serve", "--http", &port], &[], &marker);
    assert!(found, "a mount without estate.json must be served: its estate.pid never appeared; serve stderr:\n{stderr}");
    assert!(!stderr.contains(" skipped: "), "a mount without estate.json is not skipped: {stderr}");
    assert!(!stderr.contains("mootx01 serve fatal"), "a mount without estate.json is not fatal: {stderr}");
}

/// § 5.17 refusal 3 parses a `--mount` value as a selector, which drops a trailing
/// separator, so `--mount lab/` passes as the registered name `lab` (change review A-03).
/// That parsed name is what enters the mount set and the record lookup, so the serve
/// mounts `lab` and reports no skip. Over 5 s by design: it waits for a real resident's
/// mount host to start, as the test above does.
#[test]
fn c4_serve_mount_with_a_trailing_separator_mounts_the_named_estate() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    create_plaintext(&s, "lab");
    let port = free_port().to_string();
    let marker = s.estate_dir("lab").join("estate.pid");
    let (found, stderr) = serve_until_file(&s, &["serve", "--http", &port, "--mount", "lab/"], &[], &marker);
    assert!(found, "`--mount lab/` must mount lab: its estate.pid never appeared; serve stderr:\n{stderr}");
    assert!(!stderr.contains(" skipped: "), "a valid mount is not skipped: {stderr}");
    assert!(!stderr.contains("mootx01 serve fatal"), "a serve that opened the mount must not refuse: {stderr}");
}

/// `--mount default/` names the served estate, `default`, once the trailing separator
/// is dropped, so it leaves the mount set without a word, as `--mount default` does
/// (§ 5.17 mount-set vector 17; change review A-03). The next mount still opens, which
/// shows the serve got past the mount set. Over 5 s by design: it waits for a real
/// resident's mount host to start.
#[test]
fn c4_serve_mount_of_the_served_estate_with_a_trailing_separator_is_silently_dropped() {
    let s = Scratch::new();
    create_plaintext(&s, "lab");
    let port = free_port().to_string();
    let marker = s.estate_dir("lab").join("estate.pid");
    let (found, stderr) =
        serve_until_file(&s, &["serve", "--http", &port, "--mount", "default/", "--mount", "lab"], &[], &marker);
    assert!(found, "the mount after `--mount default/` must open; serve stderr:\n{stderr}");
    assert!(!stderr.contains(" skipped: "), "the served estate named with a trailing separator is dropped silently: {stderr}");
    assert!(!stderr.contains("mootx01 serve fatal"), "a dropped mount is not fatal: {stderr}");
}

/// § 5.17 argv: `--mount` with no value is a usage error. The message follows the
/// parser's existing `requires a value` form.
#[test]
fn c4_serve_mount_without_a_value_is_a_usage_error() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let out = run(&s, &["serve", "--http", "auto", "--mount"]);
    assert_exit(&out, 64, "", "Error: '--mount' requires a value.\n");
}
