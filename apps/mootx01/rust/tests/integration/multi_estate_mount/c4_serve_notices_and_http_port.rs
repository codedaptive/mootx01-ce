// codechi:test rit
//! § 5.17: recorded-mount notices and invalid `--http` or `MOOTX01_HTTP_PORT` with or without a mount.

use super::assertions::assert_refused;
use super::fixtures::{catalog_bytes, create_plaintext, create_plaintext_bounded, set_mounted};
use super::messages::refuse_unregistered_mount;
use super::scratch_tree::Scratch;
use super::serve_runs::{free_port, run_bounded, serve_until_file, serve_until_line, SERVE_LIMIT};

/// § 5.17 notice: recorded mounts that a non-active `--db` does not apply.
const NOTICE_RECORDED_NOT_APPLIED_LAB: &str =
    "mootx01 serve: recorded mounts not applied: serving 'lab', not the active estate";

/// § 5.17 notice: a non-active `--db` does not apply the recorded mounts, and says so
/// on stderr once. The serve starts, so it is read until that line appears.
#[test]
fn c4_serve_names_recorded_mounts_not_applied_to_a_non_active_estate() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    create_plaintext(&s, "lab");
    set_mounted(&s, &["work"]);
    let before = catalog_bytes(&s);
    let (found, stderr) = serve_until_line(&s, &["serve", "--db", "lab", "--http", "auto"], NOTICE_RECORDED_NOT_APPLIED_LAB);
    assert!(
        found,
        "serve --db lab names the recorded mounts it does not apply, within {SERVE_LIMIT:?}; stderr was:\n{stderr}"
    );
    assert_eq!(catalog_bytes(&s), before, "serve never writes the catalog");
}

#[test]
fn c4_db_path_of_the_active_estate_applies_recorded_mounts_without_the_notice() {
    let s = Scratch::new();
    create_plaintext(&s, "lab");
    set_mounted(&s, &["lab"]);
    let db = s.estate_dir("default").display().to_string();
    let port = free_port().to_string();
    let marker = s.estate_dir("lab").join("estate.pid");
    let (opened, stderr) = serve_until_file(&s, &["serve", "--db", &db, "--http", &port], &[], &marker);
    assert!(
        !stderr.contains("mootx01 serve: recorded mounts not applied: serving 'default', not the active estate"),
        "the active estate must not get the non-active notice; stderr:\n{stderr}"
    );
    assert!(opened, "the recorded mount's estate.pid never appeared; serve stderr:\n{stderr}");
}

/// Invalid `--http` is a usage error with or without a mount, even when frozen.
#[test]
fn c4_serve_invalid_http_is_a_usage_error_with_or_without_mount() {
    for args in [
        &["serve", "--http", "nope"][..],
        &["serve", "--frozen", "--http", "nope"][..],
        &["serve", "--http", "nope", "--mount", "alpha"][..],
        &["serve", "--frozen", "--http", "nope", "--mount", "lab"][..],
    ] {
        let s = Scratch::new();
        let b = run_bounded(&s, args, &[]);
        assert_refused(&s, &b, 64, "Error: '--http' expects a port number or 'auto', got 'nope'.\n");
        assert!(!s.catalog_file().exists(), "a parse refusal creates no catalog");
        assert!(!s.databases().exists());
    }
}

#[test]
fn c4_serve_invalid_http_port_env_is_refused_with_exit_one() {
    let mut failures = Vec::new();
    for value in ["abc", "+80"] {
        for with_mount in [false, true] {
            let result = std::panic::catch_unwind(|| {
                let s = Scratch::new();
                if with_mount {
                    create_plaintext_bounded(&s, "lab");
                }
                let before = with_mount.then(|| catalog_bytes(&s));
                let args: &[&str] = if with_mount {
                    &["serve", "--in-memory", "--mount", "lab"]
                } else {
                    &["serve", "--in-memory"]
                };
                let b = run_bounded(&s, args, &[("MOOTX01_HTTP_PORT", value)]);
                assert_eq!(b.status.and_then(|status| status.code()), Some(1), "value={value:?}, with_mount={with_mount}, stderr:\n{}", b.stderr);
                assert_eq!(b.stdout, "");
                assert!(b.stderr.lines().any(|line| line ==
                    format!("mootx01 fatal: MOOTX01_HTTP_PORT='{value}' is not a valid TCP port (0–65535).")),
                    "value={value:?}, with_mount={with_mount}, stderr must carry the invalid environment-port refusal: {}", b.stderr);
                assert!(!b.stderr.contains("mootx01: starting Rust MCP server"));
                if let Some(before) = before {
                    assert_eq!(catalog_bytes(&s), before);
                    assert!(!s.estate_dir("lab").join("estate.pid").exists());
                }
                assert!(!s.daemon_port_file().exists());
            });
            if result.is_err() {
                failures.push((value, with_mount));
            }
        }
    }

    let s = Scratch::new();
    let b = run_bounded(&s, &["serve", "--in-memory", "--mount", "ghost"],
        &[("MOOTX01_HTTP_PORT", "abc")]);
    assert_refused(&s, &b, 1, &refuse_unregistered_mount("ghost"));
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
