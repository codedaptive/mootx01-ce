// codechi:test zit
//! commands/required_models/tests/directory_digest.rs — `directory_digest` against the tooling's
//! twin, and its refusal of a symlink.

use crate::commands::required_models::directory_digest;
use crate::test_support::required_models_fixture::{tmp, write};

#[test]
fn directory_digest_matches_the_tooling_twin_and_refuses_a_symlink() {
    let root = tmp("digest");
    let package = root.join("pkg");
    write(&[("a.txt", "alpha"), ("sub/b.bin", "beta\n"), ("Z.txt", "z")], &package);
    // python3 manifest_tools.directory_sha256 over the same three files.
    assert_eq!(directory_digest(&package).unwrap(), "610018e9ef501d8cfb706b2abcd3f3ca46a22ec7ed0631276b3d98c8d713f55f");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("a.txt", package.join("link")).unwrap();
        assert!(directory_digest(&package).is_err());
    }
}
