// codechi:test zut

use crate::*;

#[test]
fn moots_backup_locations_are_unchanged() {
    assert_eq!(
        MOOTX01_INSTALL_KEY_BACKUP_PRODUCT,
        InstallKeyBackupProduct {
            folder_name: ".mootx01-key-backup",
            registry_segment: "MOOTx01",
        }
    );
    assert_eq!(
        install_key_backup_registry_subkey_for("MOOTx01"),
        Ok(r"Software\MOOTx01\InstallKeyBackup".to_string())
    );
}

#[test]
fn a_registry_segment_that_is_not_one_key_name_is_refused() {
    let refused = |path: &str, detail: &str| {
        Err(MigrationError::InstallKeyUnavailable {
            path: path.to_string(),
            detail: detail.to_string(),
        })
    };
    let rows = [
        (
            "",
            refused(
                r"Software\\InstallKeyBackup",
                r#"the install key backup registry segment "" is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
        (
            ".",
            refused(
                r"Software\.\InstallKeyBackup",
                r#"the install key backup registry segment "." is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
        (
            "..",
            refused(
                r"Software\..\InstallKeyBackup",
                r#"the install key backup registry segment ".." is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
        (
            "a/b",
            refused(
                r"Software\a/b\InstallKeyBackup",
                r#"the install key backup registry segment "a/b" is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
        (
            r"a\b",
            refused(
                r"Software\a\b\InstallKeyBackup",
                r#"the install key backup registry segment "a\b" is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
        (
            "x\u{1b}y",
            refused(
                r"Software\x\u{1b}y\InstallKeyBackup",
                r#"the install key backup registry segment "x\u{1b}y" is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
        (
            "x\u{202E}y",
            refused(
                r"Software\x\u{202e}y\InstallKeyBackup",
                r#"the install key backup registry segment "x\u{202e}y" is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
            ),
        ),
        ("CCSrv", Ok(r"Software\CCSrv\InstallKeyBackup".to_string())),
    ];
    for (segment, expected) in rows {
        assert_eq!(
            install_key_backup_registry_subkey_for(segment),
            expected,
            "registry_segment={segment:?}"
        );
    }
}

#[test]
fn platform_default_for_checks_the_segment_then_the_folder_name() {
    let rows = [
        (
            InstallKeyBackupProduct { folder_name: "..", registry_segment: ".." },
            r"Software\..\InstallKeyBackup",
            r#"the install key backup registry segment ".." is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
        ),
        (
            InstallKeyBackupProduct { folder_name: "a/b", registry_segment: "CCSrv" },
            "$HOME/a/b",
            r#"the install key backup folder name "a/b" is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#,
        ),
    ];
    for (product, path, detail) in rows {
        assert_eq!(
            InstallKeyBackup::platform_default_for(product),
            Err(MigrationError::InstallKeyUnavailable {
                path: path.to_string(),
                detail: detail.to_string(),
            }),
            "{product:?}"
        );
    }
}

#[cfg(windows)]
#[test]
fn a_second_products_registry_subkey_is_separate_from_moots() {
    let second = InstallKeyBackup::platform_default_for(InstallKeyBackupProduct {
        folder_name: ".ccsrv-key-backup",
        registry_segment: "CCSrv",
    });
    let moot = InstallKeyBackup::platform_default();
    assert_eq!(
        second,
        Ok(InstallKeyBackup::Registry {
            subkey: r"Software\CCSrv\InstallKeyBackup".to_string(),
        })
    );
    assert_eq!(
        moot,
        Ok(InstallKeyBackup::Registry {
            subkey: r"Software\MOOTx01\InstallKeyBackup".to_string(),
        })
    );
    assert_ne!(second, moot);
}
