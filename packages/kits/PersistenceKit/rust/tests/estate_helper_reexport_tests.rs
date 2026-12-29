#[test]
fn is_escaped_scalar_matches_estate_encryption() {
    let cases = [
        ('\u{0}', true),
        ('\u{1F}', true),
        (' ', false),
        ('A', false),
        ('\u{7E}', false),
        ('\u{7F}', true),
        ('\u{9F}', true),
        ('\u{A0}', false),
        ('\u{61C}', true),
        ('\u{200D}', false),
        ('\u{200E}', true),
        ('\u{200F}', true),
        ('\u{2028}', true),
        ('\u{2029}', true),
        ('\u{202A}', true),
        ('\u{202E}', true),
        ('\u{202F}', false),
        ('\u{2066}', true),
        ('\u{2069}', true),
        ('\u{206A}', false),
        ('é', false),
        ('😀', false),
    ];
    for (scalar, expected) in cases {
        let actual = persistence_kit::is_escaped_scalar(scalar);
        assert_eq!(actual, expected, "U+{:04X}", scalar as u32);
        assert_eq!(
            actual,
            estate_encryption::is_escaped_scalar(scalar),
            "U+{:04X} against EstateEncryption",
            scalar as u32
        );
    }
}

#[cfg(not(windows))]
#[test]
fn platform_default_from_home_matches_estate_encryption() {
    use std::ffi::OsString;

    let cases = [
        None,
        Some(""),
        Some("relative/home"),
        Some("/Users/someone"),
        Some("rel\u{202E}ative"),
    ];
    for home in cases {
        assert_eq!(
            persistence_kit::platform_default_from_home(home.map(OsString::from)),
            estate_encryption::platform_default_from_home(home.map(OsString::from)),
            "HOME {home:?}"
        );
    }
    assert_eq!(
        persistence_kit::platform_default_from_home(Some(OsString::from("/Users/someone"))),
        Ok(persistence_kit::InstallKeyBackup::Directory(
            std::path::Path::new("/Users/someone")
                .join(estate_encryption::INSTALL_KEY_BACKUP_DIRECTORY_NAME)
        ))
    );
}
