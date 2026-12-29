// codechi:test rit
// Kept whole under the small-files conversion: one behaviour's tests, under 300 lines.
//! Tests for the rule that a sensitivity-tier password is read from
//! the controlling terminal (`/dev/tty`), never from stdin.
//!
//! Every spawn runs the real `mootx01` binary in a session of its own
//! (`setsid`), so the child has no controlling terminal. With stdin piped
//! there is no terminal at all, so a password read refuses with a message
//! containing "only from a terminal", prints no prompt, and takes nothing
//! from stdin. The prompts are written to stderr, which is why the "no prompt"
//! assertions read stderr.
//!
//! Tests 1-3 pin that refusal on the three password paths: `db set-password`,
//! `db delete`, and `unlock`. Test 4 is a regression guard: `db create` with
//! piped stdin reads no password and leaves the tiers sealed.

#![cfg(unix)]

use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use aria_mcp::sensitivity_grant_ledger::SensitivityTier;
use mootx01_cli::core::sensitivity_hashes::{self, TierHash};
use tempfile::TempDir;

/// The refusal every password read must give when no terminal is available.
const REFUSAL: &str = "only from a terminal";

/// The prompts the password reads print. A refused read must print none of
/// them: a prompt with no terminal behind it asks the user to type a password
/// that will never be read.
const SET_NEW_RESTRICTED_PROMPT: &str = "New restricted-tier password: ";
const SET_REPEAT_RESTRICTED_PROMPT: &str = "Repeat the restricted-tier password: ";
const RESTRICTED_PROMPT: &str = "Restricted-tier password: ";
const SECRET_PROMPT: &str = "Secret-tier password: ";

/// A fresh HOME and XDG_DATA_HOME for one test. The configuration directory
/// is `$XDG_DATA_HOME/mootx01` on Unix, so every file a spawn writes and every
/// sidecar a test seeds lands inside `_root` and nowhere on the machine.
struct Scratch {
    _root: TempDir,
    home: PathBuf,
    data: PathBuf,
}

impl Scratch {
    fn new() -> Self {
        let root = TempDir::new().expect("create scratch directory");
        let home = root.path().join("home");
        let data = root.path().join("data");
        std::fs::create_dir_all(&home).expect("create scratch HOME");
        std::fs::create_dir_all(&data).expect("create scratch XDG_DATA_HOME");
        Scratch { _root: root, home, data }
    }

    /// The configuration directory the binary reads and writes: `$XDG_DATA_HOME/mootx01`.
    fn config_dir(&self) -> PathBuf {
        self.data.join("mootx01")
    }

    /// The tier-password sidecar inside the configuration directory.
    fn sidecar(&self) -> PathBuf {
        sensitivity_hashes::hashes_path(&self.config_dir())
    }

    /// Where `db create <name>` puts a registered estate: `<config>/databases/<name>`.
    fn estate_dir(&self, name: &str) -> PathBuf {
        self.config_dir().join("databases").join(name)
    }

    /// Store `password` as the install's `tier` password through the library,
    /// the same credential `db set-password` would have written.
    fn seed(&self, tier: SensitivityTier, password: &str) {
        let dir = self.config_dir();
        let mut hashes = sensitivity_hashes::load(&dir).expect("load sidecar for seeding");
        hashes.set_tier(tier, TierHash::for_password(password).expect("derive seeded credential"));
        sensitivity_hashes::save(&dir, &hashes).expect("save seeded sidecar");
    }
}

/// Run `mootx01 <args>` in a session of its own, with `stdin_text` piped to
/// its stdin and stdout and stderr captured.
fn run(scratch: &Scratch, args: &[&str], stdin_text: &str) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mootx01"));
    cmd.args(args)
        .env("HOME", &scratch.home)
        .env("XDG_DATA_HOME", &scratch.data)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // No MOOTX01_* variable selects the estate catalog or the sidecar, but a
    // developer's shell may set one for other reasons. Scrubbing them all
    // keeps each run hermetic: its catalog and sidecar are the scratch
    // directory's and nothing else's.
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("MOOTX01_") {
            cmd.env_remove(key);
        }
    }
    // SAFETY: the closure runs in the forked child before exec and calls only
    // `setsid`, which is async-signal-safe. The new session has no controlling
    // terminal, so `open("/dev/tty")` in the child fails with ENXIO whatever
    // terminal the test runner itself has.
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = cmd.spawn().expect("spawn mootx01");
    {
        let mut stdin = child.stdin.take().expect("stdin is piped");
        // A child that refuses without reading closes its end early, so this
        // write can fail with a broken pipe. That is the refusal working, not
        // a harness error, so the result is ignored.
        let _ = stdin.write_all(stdin_text.as_bytes());
    }
    child.wait_with_output().expect("wait for mootx01")
}

fn stdout_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// `db set-password restricted` with no terminal refuses: no prompt is
/// printed, and no restricted hash is written from the piped lines.
#[test]
fn set_password_refuses_without_a_terminal() {
    let scratch = Scratch::new();
    let out = run(&scratch, &["db", "set-password", "restricted"], "pw-one\npw-one\n");
    let err = stderr_of(&out);

    assert!(
        err.contains(REFUSAL),
        "set-password must refuse with \"{REFUSAL}\"; stderr was: {err:?}"
    );
    assert!(
        !err.contains(SET_NEW_RESTRICTED_PROMPT) && !err.contains(SET_REPEAT_RESTRICTED_PROMPT),
        "a refused set-password must print no prompt; stderr was: {err:?}"
    );
    assert!(
        !out.status.success(),
        "a refused set-password must exit non-zero; status was {:?}",
        out.status
    );
    assert!(
        !scratch.sidecar().exists(),
        "no restricted hash may be written from piped stdin; {} exists",
        scratch.sidecar().display()
    );
}

/// `db delete` with no terminal refuses at the secret-tier check, before the
/// typed confirmation and before any file is touched. The piped line is not
/// taken as the secret password, and the estate survives: its directory is
/// still there and `db list` still names it.
// slow: Seeds the real set-password credential (260,000 PBKDF2 rounds in the integration build).
#[test]
fn delete_refuses_without_a_terminal() {
    let scratch = Scratch::new();

    // Setup: a registered estate. With stdin piped, `db create` leaves both
    // tiers sealed and reads no password. `work` is not the active estate;
    // the catalog's first record, `default`, is.
    let created = run(&scratch, &["db", "create", "work"], "");
    assert!(
        created.status.success(),
        "setup: db create work must succeed; stderr was: {:?}",
        stderr_of(&created)
    );
    assert!(
        scratch.estate_dir("work").is_dir(),
        "setup: the estate directory must exist before the delete attempt"
    );
    // Setup: the owner's secret password, as `db set-password secret` would leave it.
    scratch.seed(SensitivityTier::Secret, "right-pw");

    let out = run(&scratch, &["db", "delete", "work", "--yes"], "right-pw\n");
    let err = stderr_of(&out);
    assert!(
        err.contains(REFUSAL),
        "delete must refuse with \"{REFUSAL}\"; stderr was: {err:?}"
    );
    assert!(
        !err.contains(SECRET_PROMPT),
        "a refused delete must print no secret-tier prompt; stderr was: {err:?}"
    );
    assert!(
        !out.status.success(),
        "a refused delete must exit non-zero; status was {:?}",
        out.status
    );
    assert!(
        scratch.estate_dir("work").is_dir(),
        "a refused delete must leave the estate directory in place: {}",
        scratch.estate_dir("work").display()
    );

    let list = run(&scratch, &["db", "list"], "");
    assert!(
        list.status.success(),
        "setup: db list must succeed; stderr was: {:?}",
        stderr_of(&list)
    );
    let listed = stdout_of(&list);
    assert!(
        listed.lines().any(|line| line.trim_start().starts_with("work ")),
        "a refused delete must leave work registered; db list printed: {listed:?}"
    );
}

/// `unlock restricted` with no terminal refuses before any daemon contact:
/// no prompt is printed and no grant is issued. The piped line is not
/// checked as the password, so a wrong password and a right one fail alike.
// slow: Seeds the real set-password credential (260,000 PBKDF2 rounds in the integration build).
#[test]
fn unlock_refuses_without_a_terminal() {
    let scratch = Scratch::new();
    scratch.seed(SensitivityTier::Restricted, "right-pw");

    let out = run(&scratch, &["unlock", "restricted"], "wrong-pw\n");
    let err = stderr_of(&out);
    assert!(
        err.contains(REFUSAL),
        "unlock must refuse with \"{REFUSAL}\"; stderr was: {err:?}"
    );
    assert!(
        !err.contains(RESTRICTED_PROMPT),
        "a refused unlock must print no restricted-tier prompt; stderr was: {err:?}"
    );
    assert!(
        !out.status.success(),
        "a refused unlock must exit non-zero; status was {:?}",
        out.status
    );
    assert!(
        !stdout_of(&out).contains("tier granted"),
        "a refused unlock must issue no grant; stdout was: {:?}",
        stdout_of(&out)
    );
}

/// Regression guard, green before and after the fix: `db create` with piped
/// stdin reads no password. The estate is created, both tiers stay sealed,
/// and no sidecar is written.
#[test]
fn create_with_piped_stdin_stays_sealed() {
    let scratch = Scratch::new();
    let out = run(&scratch, &["db", "create", "work"], "pw\npw\npw\npw\n");
    let err = stderr_of(&out);

    assert!(
        out.status.success(),
        "db create with piped stdin must succeed; status {:?}; stderr was: {err:?}",
        out.status
    );
    assert!(
        stdout_of(&out).contains("Created estate 'work'"),
        "db create must report the estate it created; stdout was: {:?}",
        stdout_of(&out)
    );
    assert!(
        err.contains("stdin is not a terminal"),
        "db create must say the tiers stay sealed because stdin is not a terminal; stderr was: {err:?}"
    );
    assert!(
        !scratch.sidecar().exists(),
        "piped stdin must not write a tier-password sidecar; {} exists",
        scratch.sidecar().display()
    );
}
