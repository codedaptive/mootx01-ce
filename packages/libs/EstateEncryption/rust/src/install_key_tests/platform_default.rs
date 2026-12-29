// codechi:test zut
//! platform_default

use super::support::*;
use crate::*;
use std::path::PathBuf;

/// Names the environment role of a child process started by the test below. The
/// test body never sets or removes an environment variable itself: SQLite and
/// other C code read the process environment without a lock, so changing `HOME`
/// in a process where other tests run races them. Each case instead runs in its
/// own child process with `HOME` set or removed through `Command::env`.
#[cfg(not(windows))]
const PLATFORM_DEFAULT_ROLE: &str = "MOOTX01_PLATFORM_DEFAULT_ROLE";

/// The libtest name of the test below, passed to the child with `--exact`.
#[cfg(not(windows))]
const PLATFORM_DEFAULT_TEST: &str =
    "install_key_tests::platform_default::platform_default_is_the_home_dot_folder_and_missing_home_is_loud";

#[cfg(not(windows))]
#[test]
fn platform_default_is_the_home_dot_folder_and_missing_home_is_loud() {
    // A child process: the parent set the role and the HOME for this case.
    match std::env::var(PLATFORM_DEFAULT_ROLE).as_deref() {
        Ok("with-home") => {
            assert_eq!(
                InstallKeyBackup::platform_default().unwrap(),
                InstallKeyBackup::Directory(PathBuf::from("/home/someone/.mootx01-key-backup"))
            );
            return;
        }
        Ok("without-home") => {
            // K-9, the whole text, pinned verbatim.
            assert_eq!(
                InstallKeyBackup::platform_default().unwrap_err().to_string(),
                "install key at $HOME/.mootx01-key-backup is unavailable: HOME is not set, so \
                 there is no place to keep the install key backup; set HOME to your home \
                 directory and start again"
            );
            return;
        }
        _ => {}
    }

    // The parent: run each case in a child process of this test binary. `--exact`
    // selects only this test, and the child's stdout must say it ran one test, so
    // a renamed test cannot pass by running nothing.
    let exe = std::env::current_exe().expect("the test binary's path");
    for role in ["with-home", "without-home"] {
        let mut child = std::process::Command::new(&exe);
        child
            .args(["--exact", PLATFORM_DEFAULT_TEST, "--nocapture"])
            .env(PLATFORM_DEFAULT_ROLE, role);
        if role == "with-home" {
            child.env("HOME", "/home/someone");
        } else {
            child.env_remove("HOME");
        }
        let output = child.output().expect("start the platform_default child process");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success() && stdout.contains("1 passed; 0 failed"),
            "the {role} platform_default child did not pass:\n{stdout}{stderr}"
        );
    }
}

// ── Relative HOME refused (install-key-custody-2, B) ─────────────────────────
//
// These pass the HOME value to `platform_default_from_home` as an argument, so
// no test here changes the process environment (see PLATFORM_DEFAULT_ROLE above
// for why the environment must not be changed in this process).

/// B: a `HOME` that is not absolute is refused as `InstallKeyUnavailable` at
/// the existing `$HOME/.mootx01-key-backup` path, with the value in the detail. A
/// relative folder would resolve against whatever the current directory is at
/// the time, so the backup would move with the shell.
#[cfg(not(windows))]
#[test]
fn a_relative_home_is_refused_and_the_error_names_the_value() {
    for value in ["relative/home", ".", "~", "./x", "home"] {
        assert_eq!(
            platform_default_from_home(Some(std::ffi::OsString::from(value))).unwrap_err(),
            MigrationError::InstallKeyUnavailable {
                path: "$HOME/.mootx01-key-backup".to_string(),
                detail: relative_home_detail(value),
            },
            "HOME={value:?}"
        );
    }
}

/// B: an unset `HOME` and an empty `HOME` keep the existing missing-HOME error,
/// verbatim. The absolute-path check must not change this branch.
#[cfg(not(windows))]
#[test]
fn an_unset_or_empty_home_keeps_the_missing_home_error() {
    let missing = MigrationError::InstallKeyUnavailable {
        path: "$HOME/.mootx01-key-backup".to_string(),
        detail: "HOME is not set, so there is no place to keep the install key backup; set \
                 HOME to your home directory and start again"
            .to_string(),
    };
    assert_eq!(platform_default_from_home(None).unwrap_err(), missing, "unset HOME");
    assert_eq!(
        platform_default_from_home(Some(std::ffi::OsString::new())).unwrap_err(),
        missing,
        "empty HOME"
    );
}

/// B: control characters in a relative `HOME` are written as `\u{hex}` in the
/// detail, so the value cannot put an escape sequence or a line break into the
/// message. The covered ranges are U+0000-U+001F and U+007F-U+009F, plus the bidi
/// controls and line and paragraph separators pinned by
/// `a_relative_home_with_bidi_controls_is_escaped_in_the_detail`. Every other
/// character, non-ASCII included, is written as given.
#[cfg(not(windows))]
#[test]
fn a_relative_home_with_control_characters_is_escaped_in_the_detail() {
    let vectors = [
        ("a\u{1b}]0;x\u{7}b", r"a\u{1b}]0;x\u{7}b"),
        ("rel\nx", r"rel\u{a}x"),
        ("rel\tx\u{7f}\u{9b}", r"rel\u{9}x\u{7f}\u{9b}"),
        ("rel/\u{e9}", "rel/\u{e9}"),
    ];
    for (value, shown) in vectors {
        assert_eq!(
            platform_default_from_home(Some(std::ffi::OsString::from(value))).unwrap_err(),
            MigrationError::InstallKeyUnavailable {
                path: "$HOME/.mootx01-key-backup".to_string(),
                detail: relative_home_detail(shown),
            },
            "HOME={value:?}"
        );
    }
}

/// F3: the relative-HOME detail escapes the bidi controls and the line and
/// paragraph separators as well as the C0 and C1 controls. A bidi override in a
/// `HOME` value would reorder the text of the message, and U+2028 or U+2029 would
/// break it across lines, so each is written as `\u{hex}`. The set is the display
/// set (`is_escaped_scalar`). ZWJ (U+200D) and the hyphen (U+2010) are outside it
/// and are written as given.
#[cfg(not(windows))]
#[test]
fn a_relative_home_with_bidi_controls_is_escaped_in_the_detail() {
    let vectors = [
        ("a\u{202E}b", r"a\u{202e}b"),
        ("x\u{2066}y\u{2069}z\u{200F}\u{061C}", r"x\u{2066}y\u{2069}z\u{200f}\u{61c}"),
        ("p\u{2028}q", r"p\u{2028}q"),
        ("r\u{200D}s\u{2010}t", "r\u{200D}s\u{2010}t"),
    ];
    for (value, shown) in vectors {
        assert_eq!(
            platform_default_from_home(Some(std::ffi::OsString::from(value))).unwrap_err(),
            MigrationError::InstallKeyUnavailable {
                path: "$HOME/.mootx01-key-backup".to_string(),
                detail: relative_home_detail(shown),
            },
            "HOME={value:?}"
        );
    }
}
