// codechi:test zut
#[cfg(unix)]
use estate_encryption::pre_encryption_aside;
#[cfg(unix)]
use estate_encryption::pre_encryption_aside_files;
#[cfg(unix)]
use std::ffi::OsString;
#[cfg(unix)]
use std::path::{Path, PathBuf};

#[cfg(unix)]
#[test]
fn pre_encryption_aside_public_name() {
    let rows: [(&str, Option<OsString>); 5] = [
        (
            "/d/estate.sqlite",
            Some(OsString::from("/d/estate.sqlite.pre-encryption")),
        ),
        (
            "/d/estate.sqlite/",
            Some(OsString::from("/d/estate.sqlite.pre-encryption")),
        ),
        (
            "/d/./estate.sqlite",
            Some(OsString::from("/d/estate.sqlite.pre-encryption")),
        ),
        ("/d/estate.sqlite/..", None),
        ("/", None),
    ];
    for (input, expected) in rows {
        assert_eq!(
            pre_encryption_aside(Path::new(input)).map(PathBuf::into_os_string),
            expected,
            "aside for {input}"
        );
    }
}

#[cfg(unix)]
#[test]
fn pre_encryption_aside_files_public_name() {
    let rows: [(&str, Option<[OsString; 3]>); 5] = [
        (
            "/d/estate.sqlite",
            Some([
                OsString::from("/d/estate.sqlite.pre-encryption"),
                OsString::from("/d/estate.sqlite.pre-encryption-wal"),
                OsString::from("/d/estate.sqlite.pre-encryption-shm"),
            ]),
        ),
        (
            "/d/./estate.sqlite",
            Some([
                OsString::from("/d/estate.sqlite.pre-encryption"),
                OsString::from("/d/estate.sqlite.pre-encryption-wal"),
                OsString::from("/d/estate.sqlite.pre-encryption-shm"),
            ]),
        ),
        ("/d/estate.sqlite/..", None),
        ("/", None),
        ("", None),
    ];
    for (input, expected) in rows {
        assert_eq!(
            pre_encryption_aside_files(Path::new(input)).map(|f| [
                f.aside.into_os_string(),
                f.wal.into_os_string(),
                f.shm.into_os_string(),
            ]),
            expected,
            "aside files for {input:?}"
        );
    }
}
