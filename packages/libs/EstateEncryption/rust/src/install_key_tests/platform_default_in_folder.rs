// codechi:test zut

use super::support::*;
use crate::*;
use std::path::PathBuf;

#[cfg(not(windows))]
#[test]
fn platform_default_from_home_in_folder_names_the_folder_or_refuses_it() {
    let directory = |path: &str| Ok(InstallKeyBackup::Directory(PathBuf::from(path)));
    let unavailable = |path: &str, detail: &str| {
        Err(MigrationError::InstallKeyUnavailable {
            path: path.to_string(),
            detail: detail.to_string(),
        })
    };
    let rows = [
        (Some("/tmp/h"), ".mootx01-key-backup", directory("/tmp/h/.mootx01-key-backup")),
        (Some("/tmp/h"), ".ccsrv-key-backup", directory("/tmp/h/.ccsrv-key-backup")),
        (
            None,
            ".ccsrv-key-backup",
            unavailable(
                "$HOME/.ccsrv-key-backup",
                "HOME is not set, so there is no place to keep the install key backup; set HOME to your home directory and start again",
            ),
        ),
        (
            Some("rel\nx"),
            ".ccsrv-key-backup",
            unavailable("$HOME/.ccsrv-key-backup", &relative_home_detail(r"rel\u{a}x")),
        ),
        (
            Some("/tmp/h"),
            "",
            unavailable(
                "$HOME/",
                r#"the install key backup folder name "" is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
        (
            Some("/tmp/h"),
            ".",
            unavailable(
                "$HOME/.",
                r#"the install key backup folder name "." is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
        (
            Some("/tmp/h"),
            "..",
            unavailable(
                "$HOME/..",
                r#"the install key backup folder name ".." is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
        (
            Some("/tmp/h"),
            "a/b",
            unavailable(
                "$HOME/a/b",
                r#"the install key backup folder name "a/b" is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
        (
            Some("/tmp/h"),
            r"a\b",
            unavailable(
                r"$HOME/a\b",
                r#"the install key backup folder name "a\b" is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
        (
            Some("/tmp/h"),
            "x\u{1b}y",
            unavailable(
                r"$HOME/x\u{1b}y",
                r#"the install key backup folder name "x\u{1b}y" is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
        (
            Some("/tmp/h"),
            "x\u{202E}y",
            unavailable(
                r"$HOME/x\u{202e}y",
                r#"the install key backup folder name "x\u{202e}y" is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
        (
            None,
            "..",
            unavailable(
                "$HOME/..",
                r#"the install key backup folder name ".." is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
    ];
    for (home, folder_name, expected) in rows {
        assert_eq!(
            platform_default_from_home_in_folder(home.map(std::ffi::OsString::from), folder_name),
            expected,
            "HOME={home:?} folder_name={folder_name:?}"
        );
    }
}
