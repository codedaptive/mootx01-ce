//! What the `convert` CLI tests share: the binary locator, the per-process scratch
//! directory, the source fixture, the runner and the breach checks.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use estate_encryption::{detect_estate_file_state, EstateFileState};

/// Exit status when the export itself fails after a valid key. The key is not the
/// cause, so this is never the key refusal's 2.
const EXPORT_FAILURE_EXIT: i32 = 1;

/// The stderr line for a destination that names the source file. The export
/// prints the error's Display text and a newline.
pub(super) const SAME_FILE_LINE: &str =
    "estate encryption attach failed: the destination is the source database\n";

pub(super) fn convert_binary() -> PathBuf {
    let exe = std::env::current_exe().expect("the test binary has a path");
    let dir = exe.parent().expect("the test binary sits in a folder");
    let name = format!("convert{}", std::env::consts::EXE_SUFFIX);
    dir.ancestors()
        .map(|ancestor| ancestor.join("examples").join(&name))
        .find(|bin| bin.is_file())
        .unwrap_or_else(|| panic!("{}", missing_binary_message(&conventional_binary(dir, &name))))
}

fn conventional_binary(dir: &Path, name: &str) -> PathBuf {
    dir.ancestors()
        .find(|ancestor| ancestor.file_name() == Some(OsStr::new("debug")))
        .or_else(|| dir.parent())
        .unwrap_or(dir)
        .join("examples")
        .join(name)
}

/// The failure text for a `convert` binary that is not built. It names the make
/// target that builds the example and then runs these tests, so the failure says
/// what to run.
pub(super) fn missing_binary_message(bin: &Path) -> String {
    format!(
        "convert example not built at {}; run `make test-convert-cli`, which builds it \
         before running these tests",
        bin.display()
    )
}

/// A scratch directory under the system temp dir, named for this process and
/// test so parallel tests never share one. It is removed on drop, including when
/// an assertion panics, so a failing run leaves nothing behind.
pub(super) struct Scratch(PathBuf);

impl Scratch {
    /// Creates an empty directory for `test`, replacing any leftover from an
    /// earlier run that died before its cleanup.
    pub(super) fn new(test: &str) -> Scratch {
        let dir = std::env::temp_dir()
            .join(format!("estate-convert-cli-{}-{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create the scratch directory");
        Scratch(dir)
    }

    /// The directory's path.
    pub(super) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Writes a plaintext estate at `dir/source.sqlite` holding the four gated
/// tables, with `rows` giving the row count of drawers, kg_facts, tunnels and
/// recall_trace in that order. The fixture is checked by the library's own
/// classifier, so a refusal in a test can only come from the key, never from an
/// unreadable source.
pub(super) fn plaintext_source(dir: &Path, rows: [usize; 4]) -> PathBuf {
    let path = dir.join("source.sqlite");
    let conn = estate_encryption::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open the source fixture");
    conn.execute_batch(
        "CREATE TABLE drawers (id TEXT PRIMARY KEY);
         CREATE TABLE kg_facts (id TEXT PRIMARY KEY);
         CREATE TABLE tunnels (id TEXT PRIMARY KEY);
         CREATE TABLE recall_trace (id TEXT PRIMARY KEY);",
    )
    .expect("create the gated tables");
    for (table, n) in ["drawers", "kg_facts", "tunnels", "recall_trace"]
        .into_iter()
        .zip(rows)
    {
        for i in 0..n {
            conn.execute(
                &format!("INSERT INTO {table} VALUES (?1);"),
                [format!("{table}-{i}")],
            )
            .expect("insert a fixture row");
        }
    }
    drop(conn);
    assert_eq!(
        detect_estate_file_state(&path),
        EstateFileState::Plaintext,
        "the source fixture must classify as plaintext"
    );
    path
}

/// Runs the example as `convert <source> <dest> <key_arg>` and captures stdout,
/// stderr and the exit status. The key goes to the binary as one raw argument,
/// so an empty, multibyte or non-UTF-8 key arrives exactly as written. Taking
/// `impl AsRef<OsStr>` lets a test pass bytes that are not UTF-8.
pub(super) fn run_convert(source: &Path, dest: &Path, key_arg: impl AsRef<OsStr>) -> Output {
    Command::new(convert_binary())
        .arg(source)
        .arg(dest)
        .arg(key_arg)
        .output()
        .expect("spawn the convert example")
}

/// Decodes a hex key to bytes. This is test input only, so callers pass hex that
/// is known to be good.
pub(super) fn decode_hex(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("test key is hex"))
        .collect()
}

/// Lossy UTF-8 text of a captured stream, owned, so assertions compare `String`s.
pub(super) fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Fails the test with every breach listed, or passes when there are none.
pub(super) fn expect_no_breaches(breaches: Vec<String>) {
    assert!(
        breaches.is_empty(),
        "{} breach(es) of the key refusal contract:\n{}",
        breaches.len(),
        breaches.join("\n")
    );
}

/// Every way one refused destination can break the contract, one entry per breach.
/// An empty list means the run complied: exit 1 (the export's failure, not the key
/// refusal's 2 and not a panic), the exact stderr line, empty stdout, and no leak of
/// the key hex on stderr. A full-length hex match and its first eight digits are
/// both checked, so a partial leak cannot pass.
pub(super) fn export_refusal_breaches(
    label: &str,
    out: &Output,
    expected_stderr: &str,
    key_hex: &str,
) -> Vec<String> {
    let mut breaches = Vec::new();
    let stderr = text(&out.stderr);
    if out.status.code() != Some(EXPORT_FAILURE_EXIT) {
        breaches.push(format!(
            "{label}: exit {:?}, want Some({EXPORT_FAILURE_EXIT})",
            out.status.code()
        ));
    }
    if stderr != expected_stderr {
        breaches.push(format!("{label}: stderr {stderr:?}, want {expected_stderr:?}"));
    }
    if !out.stdout.is_empty() {
        breaches.push(format!("{label}: stdout {:?}, want empty", text(&out.stdout)));
    }
    if stderr.contains(key_hex) || stderr.contains(&key_hex[..8]) {
        breaches.push(format!("{label}: stderr carries key hex: {stderr:?}"));
    }
    breaches
}
