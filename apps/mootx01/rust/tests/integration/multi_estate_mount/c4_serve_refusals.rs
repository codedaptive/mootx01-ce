// codechi:test zit
//! § 5.17: the frozen, stdio, selector and unregistered `serve --mount` refusals.

use super::assertions::assert_refused;
use super::fixtures::{catalog_bytes, create_plaintext};
use super::messages::refuse_unregistered_mount;
use super::scratch_tree::Scratch;
use super::serve_runs::run_bounded;

/// § 5.17 refusal 1: `--mount` with the frozen posture, from `--frozen` or `MOOTX01_FROZEN=1`.
const REFUSE_FROZEN_MOUNT: &str = "mootx01 serve fatal: --mount cannot be combined with --frozen / MOOTX01_FROZEN=1 \u{2014} a frozen serve mounts only the default estate.\n";

/// § 5.17 refusal 2: `--mount` with no HTTP transport.
const REFUSE_STDIO_MOUNT: &str = "mootx01 serve fatal: --mount needs the resident daemon (--http / MOOTX01_HTTP_PORT); a stdio serve opens only the default estate.\n";

/// § 5.17 refusal 3, path selector value.
fn refuse_selector_mount(value: &str) -> String {
    format!("mootx01 serve fatal: `--mount` takes a registered name: '{value}'.\n")
}

// MARK: - § 5.17: serve --mount

/// § 5.17: the frozen-mount refusal wins over the stdio and in-memory refusals.
#[test]
fn c4_serve_frozen_flag_refuses_mount_before_the_stdio_refusal() {
    for (args, registered) in [
        (&["serve", "--frozen", "--mount", "work"][..], true),
        (&["serve", "--frozen", "--in-memory", "--mount", "ghost"][..], false),
    ] {
        let s = Scratch::new();
        if registered {
            create_plaintext(&s, "work");
        }
        let before = registered.then(|| catalog_bytes(&s));
        let b = run_bounded(&s, args, &[]);
        assert_refused(&s, &b, 1, REFUSE_FROZEN_MOUNT);
        if let Some(before) = before {
            assert_eq!(catalog_bytes(&s), before, "a refused serve leaves the catalog unchanged");
        } else {
            assert!(!s.config().exists(), "a refused serve creates no configuration directory");
        }
    }
}

/// § 5.17 refusal 1 through the environment: MOOTX01_FROZEN=1 is the same posture as
/// `--frozen`.
#[test]
fn c4_serve_frozen_env_refuses_mount() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let before = catalog_bytes(&s);
    let b = run_bounded(&s, &["serve", "--mount", "work"], &[("MOOTX01_FROZEN", "1")]);
    assert_refused(&s, &b, 1, REFUSE_FROZEN_MOUNT);
    assert_eq!(catalog_bytes(&s), before, "a refused serve leaves the catalog unchanged");
}

/// § 5.17 refusal 1 before the existing frozen-with-HTTP refusal: the mount message is the
/// one named when HTTP is also requested.
#[test]
fn c4_serve_frozen_with_http_refuses_mount_before_the_frozen_http_refusal() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let before = catalog_bytes(&s);
    let b = run_bounded(&s, &["serve", "--frozen", "--http", "auto", "--mount", "work"], &[]);
    assert_refused(&s, &b, 1, REFUSE_FROZEN_MOUNT);
    assert_eq!(catalog_bytes(&s), before, "a refused serve leaves the catalog unchanged");
}

/// § 5.17 refusal 2: `--mount` over stdio is refused.
#[test]
fn c4_serve_mount_over_stdio_is_refused() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let before = catalog_bytes(&s);
    let b = run_bounded(&s, &["serve", "--mount", "work"], &[]);
    assert_refused(&s, &b, 1, REFUSE_STDIO_MOUNT);
    assert_eq!(catalog_bytes(&s), before, "a refused serve leaves the catalog unchanged");
}

/// § 5.17 refusal 2: an empty MOOTX01_HTTP_PORT counts as no HTTP transport.
#[test]
fn c4_serve_mount_with_an_empty_http_port_env_is_refused_as_stdio() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let before = catalog_bytes(&s);
    let b = run_bounded(&s, &["serve", "--mount", "work"], &[("MOOTX01_HTTP_PORT", "")]);
    assert_refused(&s, &b, 1, REFUSE_STDIO_MOUNT);
    assert_eq!(catalog_bytes(&s), before, "a refused serve leaves the catalog unchanged");
}

/// § 5.17 refusal 3, selector: a path value is refused before any estate is resolved. The
/// serve uses `--http auto`, so the refusal must come before the port hunt.
#[test]
fn c4_serve_mount_path_selector_is_refused() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let before = catalog_bytes(&s);
    let value = s.databases().join("lab").display().to_string();
    let b = run_bounded(&s, &["serve", "--http", "auto", "--mount", &value], &[]);
    assert_refused(&s, &b, 1, &refuse_selector_mount(&value));
    assert_eq!(catalog_bytes(&s), before, "a refused serve leaves the catalog unchanged");
}

/// § 5.17 refusal 3, argv order: of two unregistered names, the first one given is named.
#[test]
fn c4_serve_mount_unregistered_names_are_refused_in_argv_order() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let before = catalog_bytes(&s);
    let b = run_bounded(&s, &["serve", "--http", "auto", "--mount", "ghost", "--mount", "nope"], &[]);
    assert_refused(&s, &b, 1, &refuse_unregistered_mount("ghost"));
    assert_eq!(catalog_bytes(&s), before, "a refused serve leaves the catalog unchanged");
}

/// § 5.17 refusal 3, resolution: `--mount` names are looked up in the install catalog even
/// when `--db` selects a different estate. The `--db` path here is a transient
/// estate named `lab`, which is not registered, so `--mount lab` must still be
/// refused as unregistered. A resolution against the selected catalog would accept
/// it, because the transient record carries that name.
#[test]
fn c4_serve_mount_resolves_against_the_install_catalog_even_with_db() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let before = catalog_bytes(&s);
    let db = s.databases().join("lab").display().to_string();
    let b = run_bounded(&s, &["serve", "--db", &db, "--http", "auto", "--mount", "lab"], &[]);
    assert_refused(&s, &b, 1, &refuse_unregistered_mount("lab"));
    assert_eq!(catalog_bytes(&s), before, "a refused serve leaves the catalog unchanged");
}
