// EstateAdmin's new SQLite database refusal and token tests, R-14 twins of Swift's tests.
// R-365 puts these in the integration group: they call GLK's classifier on real files.
// They reach the private refusal through the test-support seam
// `EstateAdmin::new_sqlite_database_for_test`. They do not go through `make_storage`,
// which builds the path and calls `new_sqlite_database` once.

use std::path::Path;

use genius_locus_kit::estate_database_classifier::sqlite_file;
use moot_mgr::estate_admin::{AdminError, EstateAdmin};

#[test]
// R-14 twin of EstateAdminNewDatabaseTests.existingSQLiteFileIsRefusedBeforeStorageIsBuilt.
fn existing_sqlite_file_is_refused_before_storage_is_built() {
    let estates_dir = std::env::temp_dir()
        .join(format!("moot-mgr-rs-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&estates_dir).expect("create scratch estates directory");
    let dir = estates_dir.to_string_lossy().into_owned();
    let id = uuid::Uuid::new_v4();
    let path = format!("{}/{}.sqlite", dir.trim_end_matches('/'), id);
    let mut bytes = b"SQLite format 3\0".to_vec();
    bytes.resize(4096, 0);
    std::fs::write(&path, &bytes).expect("plant existing database");
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();

    match EstateAdmin::new_sqlite_database_for_test(&path) {
        Ok(_) => panic!("an existing database must be refused"),
        Err(error) => assert_eq!(
            error,
            AdminError::EngineFailure {
                reason: format!("source database is not new: {path} already holds a database"),
            }
        ),
    }
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(std::fs::metadata(&path).unwrap().modified().unwrap(), modified);
    for suffix in ["-wal", "-shm", "-journal"] {
        assert!(!Path::new(&format!("{path}{suffix}")).exists());
    }
    let names: std::collections::BTreeSet<_> = std::fs::read_dir(&estates_dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    let expected = [std::ffi::OsString::from(format!("{id}.sqlite"))]
        .into_iter()
        .collect();
    assert_eq!(names, expected);
    std::fs::remove_dir_all(&estates_dir).expect("remove scratch estates directory");
}

#[test]
// R-14 twin of EstateAdminNewDatabaseTests.directoryAtTheEstatePathIsRefusedAsUnclassified.
fn directory_at_the_estate_path_is_refused_as_unclassified() {
    let estates_dir = std::env::temp_dir()
        .join(format!("moot-mgr-rs-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&estates_dir).expect("create scratch estates directory");
    let dir = estates_dir.to_string_lossy().into_owned();
    let id = uuid::Uuid::new_v4();
    let path = format!("{}/{}.sqlite", dir.trim_end_matches('/'), id);
    std::fs::create_dir(&path).expect("plant directory at estate path");

    match EstateAdmin::new_sqlite_database_for_test(&path) {
        Ok(_) => panic!("a directory at the database path must be refused"),
        Err(AdminError::EngineFailure { reason }) => {
            assert!(reason.starts_with("source database could not be classified: "));
            assert!(reason.contains("is a directory"));
        }
        Err(error) => panic!("expected an engine failure, got {error:?}"),
    }
    assert!(Path::new(&path).is_dir());
    std::fs::remove_dir_all(&estates_dir).expect("remove scratch estates directory");
}

#[test]
// R-14 twin of EstateAdminNewDatabaseTests.freshSQLitePathMintsATokenForThatPath.
fn fresh_sqlite_path_mints_a_token_for_that_path() {
    let estates_dir = std::env::temp_dir()
        .join(format!("moot-mgr-rs-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&estates_dir).expect("create scratch estates directory");
    let path = estates_dir.join("first.sqlite");
    let sibling = estates_dir.join("second.sqlite");

    let token = EstateAdmin::new_sqlite_database_for_test(path.to_str().unwrap())
        .expect("mint token for fresh path");
    assert_eq!(token, sqlite_file(&path).unwrap().unwrap());
    assert_ne!(token, sqlite_file(&sibling).unwrap().unwrap());
    assert!(!path.exists());
    std::fs::remove_dir_all(&estates_dir).expect("remove scratch estates directory");
}
