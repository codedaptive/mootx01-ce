use super::support::*;
use crate::test_support::{entry_names, setup, KEY_A, KEY_B};
use crate::*;
use std::ffi::OsString;

#[test]
fn move_leaves_only_the_destination_record() {
    for (tag, already_there) in [("move-new", false), ("move-same-key", true)] {
        let (from, to, folder, backup) = setup_move(tag);
        plant_temp(&folder, &from);
        let expected = record_bytes(&KEY_A, to.to_str().unwrap());
        if already_there {
            std::fs::write(record_path(&folder, &to), &expected).unwrap();
        }

        move_install_key_backup(&from, &to, &backup).unwrap();

        let to_name = install_key_backup_record_name(&to).unwrap();
        assert_eq!(entry_names(&folder), vec![OsString::from(to_name)], "{tag}");
        assert_eq!(std::fs::read(record_path(&folder, &to)).unwrap(), expected, "{tag}");
        assert_eq!(std::fs::read(install_key_path(&from)).unwrap(), KEY_A, "{tag}");
        assert!(!to.exists(), "{tag}");
    }
}

#[test]
fn move_refuses_a_destination_record_it_cannot_use() {
    for (tag, foreign) in [("move-other-key", false), ("move-to-foreign", true)] {
        let (from, to, folder, backup) = setup_move(tag);
        plant_temp(&folder, &from);
        let to_record = record_path(&folder, &to);
        let path = to_record.display().to_string();
        let (owner, expected) = if foreign {
            let detail = FOREIGN_DETAIL.to_string();
            (FOREIGN_PATH, MigrationError::InstallKeyUnavailable { path, detail })
        } else {
            (to.to_str().unwrap(), MigrationError::InstallKeyExists { path })
        };
        let planted = record_bytes(&KEY_B, owner);
        std::fs::write(&to_record, &planted).unwrap();
        let before = entry_names(&folder);

        assert_eq!(move_install_key_backup(&from, &to, &backup).unwrap_err(), expected, "{tag}");

        assert_eq!(entry_names(&folder), before, "{tag}");
        assert_eq!(std::fs::read(&to_record).unwrap(), planted, "{tag}");
        assert_eq!(
            std::fs::read(record_path(&folder, &from)).unwrap(),
            record_bytes(&KEY_A, from.to_str().unwrap()),
            "{tag}"
        );
    }
}

#[test]
fn move_refuses_a_foreign_source_record_and_changes_nothing() {
    let (from, to, folder, backup) = setup_move("move-from-foreign");
    plant_temp(&folder, &from);
    let from_record = record_path(&folder, &from);
    let planted = record_bytes(&KEY_B, FOREIGN_PATH);
    std::fs::write(&from_record, &planted).unwrap();
    let before = entry_names(&folder);

    assert_eq!(
        move_install_key_backup(&from, &to, &backup).unwrap_err(),
        MigrationError::InstallKeyUnavailable {
            path: from_record.display().to_string(),
            detail: FOREIGN_DETAIL.to_string(),
        }
    );
    assert_eq!(entry_names(&folder), before);
    assert_eq!(std::fs::read(&from_record).unwrap(), planted);
}

#[test]
fn move_of_an_absent_record_succeeds_and_writes_nothing() {
    let (from, folder, backup) = setup("move-absent");
    move_install_key_backup(&from, &from.join("catalog"), &backup).unwrap();
    assert!(!folder.exists());
}

#[test]
fn move_of_an_absent_record_sweeps_its_staging_temp() {
    let (from, folder, backup) = setup("move-absent-temp");
    ensure_backup_folder(&folder).unwrap();
    plant_temp(&folder, &from);
    let to = from.parent().unwrap().join("catalog");

    move_install_key_backup(&from, &to, &backup).unwrap();

    assert_eq!(entry_names(&folder), Vec::<OsString>::new());
}

#[test]
fn move_onto_the_same_directory_leaves_the_record() {
    let (from, _, folder, backup) = setup_move("move-same-directory");
    move_install_key_backup(&from, &from.join("sub/.."), &backup).unwrap();
    assert_eq!(
        std::fs::read(record_path(&folder, &from)).unwrap(),
        record_bytes(&KEY_A, from.to_str().unwrap())
    );
}
