// codechi:test rit
//! R-301 posture skip, the in-memory HTTP serve, and § 5.4: frozen serve with `--in-memory`.

use super::assertions::{assert_refused, assert_skipped_and_served, directory_files};
use super::fixtures::{catalog_bytes, create_plaintext};
use super::scratch_tree::Scratch;
use super::serve_runs::{free_port, run_bounded, serve_until_file, serve_until_line};

/// CLI SPEC § 5.4: `--in-memory` with the frozen posture, from `--frozen` or
/// `MOOTX01_FROZEN=1`. Refused right after the frozen `--mount` refusal and before any
/// catalog open, so the line names no estate and nothing is written.
const REFUSE_FROZEN_IN_MEMORY: &str = "mootx01 serve fatal: --in-memory cannot be combined with --frozen / MOOTX01_FROZEN=1 \u{2014} a frozen serve requires an existing estate.\n";

/// R-301 posture skip, the twin of Swift `mountWhosePostureFailsIsSkipped` (R-14):
/// a mount whose manifest is present but not JSON cannot have its at-rest posture
/// decided, so it is skipped with one stderr line that ends with the hint to drop
/// its `--mount` argument. The serve carries on with the served estate (its
/// `estate.pid` appears), nothing is fatal, and nothing is written for the mount.
#[test]
fn mount_whose_posture_fails_is_skipped() {
    let s = Scratch::new();
    create_plaintext(&s, "served");
    create_plaintext(&s, "broken");
    let manifest = s.estate_dir("broken").join("estate.json");
    std::fs::write(&manifest, b"not json").unwrap();
    let catalog = catalog_bytes(&s);
    let broken = directory_files(&s.estate_dir("broken"));
    let line = format!(
        "mootx01 serve: mount 'broken' skipped: estate encryption posture unavailable: \
         estate manifest refused before the open posture could be decided: estate manifest at {} \
         is unreadable: not a JSON object; remove `--mount broken` from the command.",
        manifest.display()
    );
    let port = free_port().to_string();
    let marker = s.estate_dir("served").join("estate.pid");
    let (opened, stderr) =
        serve_until_file(&s, &["serve", "--db", "served", "--http", &port, "--mount", "broken"], &[], &marker);
    assert_skipped_and_served(opened, &stderr, &line, &s.estate_dir("broken"), &broken);
    assert_eq!(catalog_bytes(&s), catalog, "serve never writes the catalog");
}

/// Runtime entry follows the CLI's port-file and estate-PID decisions. Waiting
/// for that line avoids checking absence before the PID-writing phase ran.
#[test]
fn in_memory_http_serve_writes_no_estate_pid() {
    let s = Scratch::new();
    let (started, stderr) = serve_until_line(&s, &["serve", "--in-memory", "--http", "auto"],
        "mootx01: starting Rust MCP server");
    assert!(started, "the in-memory HTTP serve never reached runtime entry:\n{stderr}");
    assert!(s.daemon_port_file().is_file(), "the HTTP port selection completed");
    assert!(!s.estate_dir("default").join("estate.pid").exists());
    assert!(!s.estate_dir("default").join("db.key").exists());
}

// MARK: - § 5.4: frozen serve with --in-memory

/// § 5.4: `--in-memory` under the frozen posture is refused right after
/// the frozen `--mount` refusal, before any catalog open. Each case has its own scratch
/// tree. A refused serve exits 1 with the refusal line, prints nothing on stdout, and
/// creates no configuration directory, so no catalog is written or read.
#[test]
fn frozen_in_memory_is_refused_before_anything_opens() {
    // `--frozen` on the command line.
    let s = Scratch::new();
    let b = run_bounded(&s, &["serve", "--frozen", "--in-memory"], &[]);
    assert_refused(&s, &b, 1, REFUSE_FROZEN_IN_MEMORY);
    assert!(!s.config().exists(), "a refused serve creates no configuration directory");

    // The frozen posture from the environment. `command` removes every inherited
    // MOOTX01_* variable, so MOOTX01_FROZEN is set here and only here.
    let s = Scratch::new();
    let b = run_bounded(&s, &["serve", "--in-memory"], &[("MOOTX01_FROZEN", "1")]);
    assert_refused(&s, &b, 1, REFUSE_FROZEN_IN_MEMORY);
    assert!(!s.config().exists(), "a refused serve creates no configuration directory");

    // `--db` names no estate, and the refusal still comes first: the catalog is not
    // opened to resolve the name (ARIA_MCP_SERVER_SPEC § 4 item 3 gives the same order).
    let s = Scratch::new();
    let b = run_bounded(&s, &["serve", "--frozen", "--in-memory", "--db", "nosuch"], &[]);
    assert_refused(&s, &b, 1, REFUSE_FROZEN_IN_MEMORY);
    assert!(!s.config().exists(), "a refused serve creates no configuration directory");
}
