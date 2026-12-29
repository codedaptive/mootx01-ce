// codechi:test zit
// installed_share_tests.rs — the installed-share resolver's own rules.

use moot_product_identity::installed_share::{install_dir, mootai_executable, share_dir};
use std::path::{Path, PathBuf};

/// A directory name that does not exist, for the missing inputs of R-215.
#[cfg(unix)]
fn unique_missing_name() -> String {
    format!("mpi-r215-{}-{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos())
}

/// Off Windows the leaf is exactly `mootai`, with no extension.
#[cfg(not(windows))]
#[test]
fn the_mootai_leaf_is_bare_off_windows() {
    let resolved = mootai_executable(Path::new("/installed-share-mootai/bin/mootx01"));
    assert_eq!(resolved.file_name().and_then(|n| n.to_str()), Some("mootai"));
    assert_eq!(resolved, PathBuf::from("/installed-share-mootai/bin/mootai"));
}

/// On Windows the leaf carries the `.exe` extension.
#[cfg(windows)]
#[test]
fn the_mootai_leaf_carries_exe_on_windows() {
    let resolved = mootai_executable(Path::new(r"C:\installed-share-mootai\bin\mootx01.exe"));
    assert_eq!(resolved.file_name().and_then(|n| n.to_str()), Some("mootai.exe"));
}

/// A path that does not exist cannot be canonicalized, so it is folded lexically.
#[test]
fn a_missing_executable_is_folded_lexically() {
    let missing = Path::new("/installed-share-missing/a/bin/../bin/mootx01");
    assert_eq!(share_dir(missing), PathBuf::from("/installed-share-missing/a/share/mootx01"));
}

/// R-215: a missing relative input is taken against the working directory before its `..` folds.
#[cfg(unix)]
#[test]
fn a_missing_relative_input_folds_against_the_working_directory() {
    let cwd = std::env::current_dir().unwrap();
    let unique = unique_missing_name();
    assert!(!cwd.join(&unique).exists());
    let input = PathBuf::from(format!("bin/../{unique}/mootx01"));
    assert_eq!(install_dir(&input), cwd.join(&unique));
}

/// R-215: a missing relative input whose `..` leaves the working directory answers the parent joined to the name.
#[cfg(unix)]
#[test]
fn a_missing_relative_input_can_leave_the_working_directory() {
    let cwd = std::env::current_dir().unwrap();
    let parent = cwd.parent().unwrap();
    let unique = unique_missing_name();
    assert!(!parent.join(&unique).exists());
    let input = PathBuf::from(format!("../{unique}/mootx01"));
    assert_eq!(install_dir(&input), parent.join(&unique));
}


/// R-215: a missing absolute input whose `..` climbs above the root folds to the root.
#[cfg(unix)]
#[test]
fn a_missing_input_above_the_root_folds_to_the_root() {
    let unique = unique_missing_name();
    assert!(!Path::new("/").join(&unique).exists());
    let input = PathBuf::from(format!("/../{unique}/mootx01"));
    assert_eq!(install_dir(&input), PathBuf::from("/").join(&unique));
}
