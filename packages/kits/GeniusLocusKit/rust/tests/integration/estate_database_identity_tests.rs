//! Which database a `NewEstateDatabase` token names: SQLite paths resolved
//! through real directories and symbolic links, and InMemory storages by
//! estate id. Integration (rule 11): the SQLite cases create real directories
//! and links under the system temp dir.

use genius_locus_kit::estate_database_classifier::{classify, sqlite_file, EstateDatabaseState, NewEstateDatabase};
use genius_locus_kit::estate_format::EstateFormatError;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use std::path::{Path, PathBuf};

/// A fresh directory under the system temp dir, removed on drop.
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("glk-token-identity-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).expect("scratch dir");
        Self(dir)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn new_token(storage: &dyn Storage) -> NewEstateDatabase {
    match classify(storage) {
        Ok(EstateDatabaseState::New(token)) => token,
        other => panic!("a never-opened storage is new, got {other:?}"),
    }
}

fn sqlite_token(path: &Path) -> NewEstateDatabase {
    sqlite_file(path).expect("classify the path").expect("an absent path is new")
}

#[test]
fn an_absent_path_whose_parent_does_not_exist_is_refused_with_no_token() {
    let scratch = Scratch::new();
    match sqlite_file(&scratch.0.join("missing").join("estate.sqlite")) {
        Err(EstateFormatError::Storage(reason)) => {
            assert!(reason.contains("cannot resolve the parent directory"), "{reason}")
        }
        other => panic!("expected a Storage refusal, got {other:?}"),
    }
}

#[test]
fn a_bare_file_name_is_refused_with_no_token() {
    assert!(matches!(sqlite_file(Path::new("glk-token-identity-bare.sqlite")), Err(EstateFormatError::Storage(_))));
}

#[test]
fn two_file_names_in_one_directory_are_two_databases() {
    let scratch = Scratch::new();
    assert_ne!(sqlite_token(&scratch.0.join("a.sqlite")), sqlite_token(&scratch.0.join("b.sqlite")));
}

#[test]
fn a_dot_segment_in_the_parent_names_the_same_database() {
    let scratch = Scratch::new();
    std::fs::create_dir(scratch.0.join("sub")).expect("sub dir");
    assert_eq!(
        sqlite_token(&scratch.0.join("sub").join("..").join("estate.sqlite")),
        sqlite_token(&scratch.0.join("estate.sqlite"))
    );
}

#[cfg(unix)]
#[test]
fn a_linked_parent_directory_names_the_same_database() {
    let scratch = Scratch::new();
    let real = scratch.0.join("real");
    std::fs::create_dir(&real).expect("real dir");
    let link = scratch.0.join("link");
    std::os::unix::fs::symlink(&real, &link).expect("link");
    assert_eq!(sqlite_token(&link.join("estate.sqlite")), sqlite_token(&real.join("estate.sqlite")));
}

#[test]
fn in_memory_storages_are_one_database_exactly_when_their_estate_ids_are_equal() {
    let id = uuid::Uuid::new_v4();
    let token = new_token(&InMemoryStorage::with_estate(id));
    assert_eq!(token, new_token(&InMemoryStorage::with_estate(id)));
    assert_eq!(token.is_for(&InMemoryStorage::with_estate(id)), Ok(true));
    assert_eq!(token.is_for(&InMemoryStorage::with_estate(uuid::Uuid::new_v4())), Ok(false));
}
