//! G3 and G4: the whole-serve refusals stay fatal. A failing default estate and
//! mounts on the stdio transport end the process with status 1 and reach no skip
//! reporter.

use crate::scratch;
use scratch::ScratchDir;

use super::serve_child::{Outcome, ServeChild};
use super::support::{path_text, record_in, BANNER, REASON_PLAINTEXT_REQUEST_ON_NON_PLAINTEXT};

#[test]
fn a_failing_default_estate_still_exits_with_status_one() {
    let home = ScratchDir::new("serve-mount-skip-g3");
    let root = home.path().to_path_buf();
    let mut child = ServeChild::spawn("failing-default", &home, true);
    let outcome = child.first_outcome();
    child.assert_entered();
    if let Outcome::Listening(_) = outcome {
        panic!("a serve whose default estate fails must not listen; stderr:\n{}", child.stderr_text());
    }
    let status = child.exit_status();
    assert_eq!(status.code(), Some(1), "status {status}; stderr:\n{}", child.stderr_text());
    let refusal = format!(
        "aria-mcp: cannot open SQLite estate at {}: {REASON_PLAINTEXT_REQUEST_ON_NON_PLAINTEXT}",
        path_text(&record_in(&root, "home"))
    );
    assert!(
        child.stderr.iter().any(|line| line == &refusal),
        "stderr must carry the default's refusal {refusal:?}; stderr:\n{}",
        child.stderr_text()
    );
    child.assert_nothing_reported();
}

#[test]
fn mounts_on_the_stdio_transport_are_still_refused_with_status_one() {
    let home = ScratchDir::new("serve-mount-skip-g4");
    let mut child = ServeChild::spawn("stdio-with-mounts", &home, false);
    let outcome = child.first_outcome();
    child.assert_entered();
    if let Outcome::Listening(_) = outcome {
        panic!("a stdio serve must not listen; stderr:\n{}", child.stderr_text());
    }
    let status = child.exit_status();
    assert_eq!(status.code(), Some(1), "status {status}; stderr:\n{}", child.stderr_text());
    let fatal = format!(
        "{BANNER} fatal: mounted estates need the resident HTTP transport (MOOTX01_HTTP_PORT); a stdio serve runs no estate hosts"
    );
    assert!(
        child.stderr.iter().any(|line| line == &fatal),
        "stderr must carry {fatal:?}; stderr:\n{}",
        child.stderr_text()
    );
    child.assert_nothing_reported();
}
