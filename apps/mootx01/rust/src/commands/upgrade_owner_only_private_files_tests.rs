// codechi:test zit
use std::io::{self, ErrorKind};
use std::path::PathBuf;

use super::{private_file_paths, OwnerOnlyFileFailure};

#[test]
fn private_file_paths_include_hash_first_then_estate_keys_in_order() {
    let config = PathBuf::from("/config");
    let a = PathBuf::from("/a");
    let b = PathBuf::from("/b");

    assert_eq!(
        private_file_paths(&config, &[a, b]),
        vec![
            PathBuf::from("/config/sensitivity_hashes.json"),
            PathBuf::from("/a/db.key"),
            PathBuf::from("/b/db.key"),
        ]
    );
}

#[test]
fn failure_display_names_path_and_source() {
    let failure = OwnerOnlyFileFailure {
        path: PathBuf::from("private file"),
        source: io::Error::new(ErrorKind::PermissionDenied, "access denied"),
    };

    assert_eq!(failure.to_string(), "private file: access denied");
}
