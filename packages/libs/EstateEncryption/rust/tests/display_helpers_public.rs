// codechi:test zut
use estate_encryption::{escaped_for_display, is_escaped_scalar};
#[cfg(not(windows))]
use estate_encryption::{
    platform_default_from_home, platform_default_from_home_in_folder, InstallKeyBackup,
    MigrationError,
};
#[cfg(not(windows))]
use std::{ffi::OsString, path::PathBuf};

#[test]
fn escaped_for_display_public_path() {
    for (input, expected) in [
        ("plain", "plain"),
        ("a\\b", "a\\\\b"),
        ("x\u{1B}y", "x\\u{001B}y"),
        ("\u{2028}", "\\u{2028}"),
        ("caf\u{E9}", "caf\u{E9}"),
    ] {
        assert_eq!(escaped_for_display(input), expected, "input {input:?}");
    }
}

#[test]
fn is_escaped_scalar_public_path() {
    for (input, expected) in [
        ('\u{0}', true),
        ('\u{1F}', true),
        (' ', false),
        ('\u{7E}', false),
        ('\u{7F}', true),
        ('\u{9F}', true),
        ('\u{A0}', false),
        ('\u{61B}', false),
        ('\u{61C}', true),
        ('\u{61D}', false),
        ('\u{200D}', false),
        ('\u{200E}', true),
        ('\u{200F}', true),
        ('\u{2010}', false),
        ('\u{2027}', false),
        ('\u{2028}', true),
        ('\u{2029}', true),
        ('\u{202A}', true),
        ('\u{202E}', true),
        ('\u{202F}', false),
        ('\u{2065}', false),
        ('\u{2066}', true),
        ('\u{2069}', true),
        ('\u{206A}', false),
        ('\\', false),
    ] {
        assert_eq!(is_escaped_scalar(input), expected, "input {input:?}");
    }
}

#[cfg(not(windows))]
#[test]
fn platform_default_from_home_public_path() {
    for (home, expected) in [
        (Some("/home/someone"), Ok("/home/someone/.mootx01-key-backup")),
        (None, Err(false)),
        (Some(""), Err(false)),
        (Some("relative"), Err(true)),
    ] {
        let result = platform_default_from_home(home.map(OsString::from));
        match expected {
            Ok(path) => assert_eq!(
                result.unwrap(),
                InstallKeyBackup::Directory(PathBuf::from(path)),
                "home {home:?}"
            ),
            Err(false) => assert_eq!(
                result.unwrap_err().to_string(),
                "install key at $HOME/.mootx01-key-backup is unavailable: HOME is not set, so there is no place to keep the install key backup; set HOME to your home directory and start again",
                "home {home:?}"
            ),
            Err(true) => match result.unwrap_err() {
                MigrationError::InstallKeyUnavailable { path, detail } => {
                    assert_eq!(path, "$HOME/.mootx01-key-backup", "home {home:?}");
                    assert!(detail.contains("\"relative\""), "detail {detail:?}");
                }
                error => panic!("unexpected error for {home:?}: {error:?}"),
            },
        }
    }
}

#[cfg(not(windows))]
#[test]
fn platform_default_from_home_in_folder_public_path() {
    let home = || Some(OsString::from("/home/someone"));
    assert_eq!(
        platform_default_from_home_in_folder(home(), ".ccsrv-key-backup").unwrap(),
        InstallKeyBackup::Directory(PathBuf::from("/home/someone/.ccsrv-key-backup"))
    );
    assert!(matches!(
        platform_default_from_home_in_folder(home(), "a/b"),
        Err(MigrationError::InstallKeyUnavailable { path, .. }) if path == "$HOME/a/b"
    ));
}
