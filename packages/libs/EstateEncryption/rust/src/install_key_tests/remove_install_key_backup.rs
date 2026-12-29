use super::support::*;
use crate::test_support::{entry_names, setup, KEY_A, KEY_B};
use crate::*;
use std::ffi::OsString;

#[test]
fn remove_backup_takes_only_its_own_record_and_temps() {
    let foreign = [&KEY_B[..], b"/some/other/estates"].concat();
    for (tag, planted) in [("backup-own", None), ("backup-foreign", Some(foreign))] {
        let (keys, folder, backup) = setup(tag);
        establish(&keys, &backup, &KEY_A);
        std::fs::write(keys.join("default.sqlite"), b"estate").unwrap();
        let record = record_path(&folder, &keys);
        if let Some(raw) = &planted {
            std::fs::write(&record, raw).unwrap();
        }
        let name = install_key_backup_record_name(&keys).unwrap();
        for suffix in ["0123456789abcdef", "fedcba9876543210"] {
            std::fs::write(folder.join(format!(".{name}.{suffix}.tmp")), b"partial").unwrap();
        }

        remove_install_key_backup(&keys, &backup).unwrap();

        let kept: Vec<OsString> = planted.iter().map(|_| OsString::from(&name)).collect();
        assert_eq!(entry_names(&folder), kept, "{tag}");
        assert_eq!(std::fs::read(&record).ok(), planted, "{tag}");
        assert_eq!(std::fs::read(install_key_path(&keys)).unwrap(), KEY_A, "{tag}");
        assert_eq!(std::fs::read(keys.join("default.sqlite")).unwrap(), b"estate", "{tag}");
    }
}

#[test]
fn remove_backup_with_no_record_succeeds_and_creates_nothing() {
    let (keys, folder, backup) = setup("backup-no-folder");
    remove_install_key_backup(&keys, &backup).unwrap();
    assert!(!folder.exists());
    assert_eq!(entry_names(&keys), Vec::<OsString>::new());

    establish(&keys, &backup, &KEY_A);
    std::fs::remove_file(record_path(&folder, &keys)).unwrap();
    remove_install_key_backup(&keys, &backup).unwrap();
    assert_eq!(entry_names(&folder), Vec::<OsString>::new());
}
