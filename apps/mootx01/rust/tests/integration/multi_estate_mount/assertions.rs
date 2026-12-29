//! Assertions on exit codes, output bytes, refused serves and skipped mounts.

use std::path::Path;
use std::process::Output;

use super::commands::{stderr_of, stdout_of};
use super::scratch_tree::Scratch;
use super::serve_runs::{Bounded, SERVE_LIMIT};

/// The exit code, stdout and stderr of a command that exits on its own.
pub(super) fn assert_exit(out: &Output, code: i32, stdout: &str, stderr: &str) {
    assert_eq!(
        out.status.code(),
        Some(code),
        "exit code\nstdout:\n{}\nstderr:\n{}",
        stdout_of(out),
        stderr_of(out)
    );
    assert_eq!(stdout_of(out), stdout, "stdout bytes\nstderr:\n{}", stderr_of(out));
    assert_eq!(stderr_of(out), stderr, "stderr bytes");
}

/// A usage error: exit 64, nothing on stdout, and a stderr that names what is
/// missing. The usage wording is not pinned by the contract, so stderr is checked
/// for these words rather than for exact bytes.
pub(super) fn assert_usage_error(out: &Output, mentions: &[&str]) {
    assert_eq!(
        out.status.code(),
        Some(64),
        "a usage error exits 64\nstdout:\n{}\nstderr:\n{}",
        stdout_of(out),
        stderr_of(out)
    );
    assert_eq!(stdout_of(out), "", "a usage error prints nothing on stdout");
    let stderr = stderr_of(out);
    for word in mentions {
        assert!(stderr.contains(word), "stderr names {word:?}:\n{stderr}");
    }
}

/// A refused serve exits `code` at once, prints nothing on stdout, names the
/// refusal exactly on stderr, and leaves no port file (no resident started).
pub(super) fn assert_refused(scratch: &Scratch, bounded: &Bounded, code: i32, stderr: &str) {
    let Some(status) = bounded.status else {
        panic!(
            "mootx01 serve was still running after {SERVE_LIMIT:?}: it served instead of refusing\nstdout:\n{}\nstderr:\n{}",
            bounded.stdout, bounded.stderr
        );
    };
    assert_eq!(status.code(), Some(code), "exit code\nstdout:\n{}\nstderr:\n{}", bounded.stdout, bounded.stderr);
    assert_eq!(bounded.stdout, "", "stdout bytes");
    assert_eq!(bounded.stderr, stderr, "stderr bytes");
    assert!(
        !scratch.daemon_port_file().exists(),
        "a refused serve writes no daemon.port"
    );
}

/// Every file directly in `directory`, by name, with its bytes. An estate directory
/// holds files only, so one level is the whole estate. A mount that is skipped must
/// leave this unchanged.
pub(super) fn directory_files(directory: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(directory)
        .expect("read the estate directory")
        .map(|entry| entry.expect("read an estate directory entry"))
        .map(|entry| {
            let bytes = std::fs::read(entry.path()).expect("read an estate file");
            (entry.file_name().to_string_lossy().into_owned(), bytes)
        })
        .collect();
    files.sort();
    files
}

pub(super) fn assert_skipped_and_served(opened: bool, stderr: &str, skipped: &str, skipped_dir: &Path, before: &[(String, Vec<u8>)]) {
    assert_skip_reported_and_served(opened, stderr, skipped);
    assert!(!skipped_dir.join("estate.pid").exists(), "a skipped mount gets no estate.pid");
    assert_eq!(directory_files(skipped_dir), before, "nothing is written for a skipped mount");
}

pub(super) fn assert_absent_mount_skipped_and_served(opened: bool, stderr: &str, skipped: &str, absent_dir: &Path) {
    assert_skip_reported_and_served(opened, stderr, skipped);
    assert!(!absent_dir.exists(), "a skipped mount's missing directory is not created");
}

fn assert_skip_reported_and_served(opened: bool, stderr: &str, skipped: &str) {
    assert!(
        opened,
        "the serve must start and open the good mount beside the skipped one; serve stderr:\n{stderr}"
    );
    assert_eq!(
        stderr.lines().filter(|line| *line == skipped).count(),
        1,
        "the skipped mount is reported once, as this line:\n{skipped}\nserve stderr:\n{stderr}"
    );
    assert!(!stderr.contains("mootx01 serve fatal"), "a skipped mount is not fatal: {stderr}");
}
