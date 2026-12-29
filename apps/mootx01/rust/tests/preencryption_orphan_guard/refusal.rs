//! The outcome of one run and the refusal contract it is checked against.

use std::path::Path;
use std::process::ExitStatus;

/// The exit code of a refusal: `exit::FAILURE`, MOOTX01_CLI_SPEC § 4.1. The guard adds
/// no exit code of its own.
const REFUSAL_EXIT_CODE: i32 = 1;

/// The stderr prefix each command puts before the refusal sentence, as
/// MOOTX01_CLI_INTERFACE § 2.5 pins them. `db create`, `preference`, `facts`,
/// `jev-judge` and `recall-effort` print the sentence with no prefix.
pub(super) const BARE_PREFIX: &str = "";
pub(super) const INSTALL_PREFIX: &str = "mootx01: ";
pub(super) const UPGRADE_PREFIX: &str = "mootx01 upgrade: ";
pub(super) const SERVE_PREFIX: &str = "mootx01 serve fatal: estate encryption posture unavailable: ";

/// The outcome of one run.
pub(super) struct Run {
    /// `None` when the run was still going when the test stopped it: at its deadline, or
    /// once the file `run_until_file` waits for appeared.
    pub(super) status: Option<ExitStatus>,
    pub(super) stdout: String,
    pub(super) stderr: String,
}

impl Run {
    /// The status and both streams, for a failure message.
    pub(super) fn describe(&self) -> String {
        let status = match self.status {
            Some(status) => format!("exit {status}"),
            None => "still running; stopped by the test".to_string(),
        };
        format!("{status}\n--- stdout ---\n{}\n--- stderr ---\n{}", self.stdout, self.stderr)
    }
}

/// The refusal sentence for `recovery`, as `MigrationError::PreEncryptionOrphan`
/// renders it. MOOTX01_CLI_SPEC § 5.20 pins this text, with the aside path as
/// `<recovery>`.
pub(super) fn refusal_text(recovery: &Path) -> String {
    let recovery = recovery.display();
    format!(
        "the estate file is missing and {recovery} holds the estate as it was before \
         encryption. MOOTx01 will not create a new estate in its place. Nothing was \
         written. Rename {recovery} back to the estate's own name, without the \
         .pre-encryption suffix, then start again."
    )
}

/// Asserts the refusal contract for `entry`: the run exited with `REFUSAL_EXIT_CODE`
/// (not at the deadline, not another code), and stderr carries one line that is
/// `prefix` followed by the refusal sentence for `aside`.
pub(super) fn assert_refused(entry: &str, run: &Run, aside: &Path, prefix: &str) {
    assert_eq!(
        run.status.and_then(|status| status.code()),
        Some(REFUSAL_EXIT_CODE),
        "{entry} must refuse with exit code {REFUSAL_EXIT_CODE}:\n{}",
        run.describe()
    );
    let expected = format!("{prefix}{}", refusal_text(aside));
    assert!(
        run.stderr.lines().any(|line| line == expected),
        "{entry} must print the refusal on stderr as one line:\n{expected}\n{}",
        run.describe()
    );
}
