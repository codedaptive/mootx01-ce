// codechi:test rit
use super::*;
use crate::test_support::ScratchDir;
use super::super::minisign_constants::MINISIGN_PUBLIC_KEY;

/// A planted regular file at the staging path is not overwritten. The stage
/// refuses, and the planted bytes survive. The file is world-writable, so a
/// plain write would succeed; only an exclusive create refuses.
#[test]
fn stage_minisign_public_key_refuses_a_planted_file() {
    let dir = ScratchDir::new("mootx01-stage-planted");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("staged.pub");
    std::fs::write(&path, b"planted").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666)).unwrap();
    }

    assert!(
        matches!(
            stage_minisign_public_key(&path),
            Err(ReleaseError::Checksum(msg))
                if msg.starts_with("could not stage minisign public key")
        ),
        "staging over a planted file must be refused"
    );
    assert!(path.exists(), "the planted file must still exist");
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"planted",
        "the planted content must be untouched"
    );
}

/// A planted symlink at the staging path is not followed. The stage refuses,
/// the symlink target keeps its bytes, and the symlink stays in place.
#[cfg(unix)]
#[test]
fn stage_minisign_public_key_refuses_a_planted_symlink() {
    use std::os::unix::fs::symlink;
    let dir = ScratchDir::new("mootx01-stage-symlink");
    std::fs::create_dir_all(&dir).unwrap();
    let target = dir.join("target");
    let path = dir.join("staged.pub");
    std::fs::write(&target, b"target").unwrap();
    symlink(&target, &path).unwrap();

    assert!(
        matches!(
            stage_minisign_public_key(&path),
            Err(ReleaseError::Checksum(msg))
                if msg.starts_with("could not stage minisign public key")
        ),
        "staging through a planted symlink must be refused"
    );
    assert_eq!(
        std::fs::read(&target).unwrap(),
        b"target",
        "the symlink target must not be written through"
    );
    assert!(
        std::fs::symlink_metadata(&path)
            .unwrap()
            .file_type()
            .is_symlink(),
        "the planted symlink must still be present"
    );
}

/// A fresh staging path gets the exact embedded key at mode 0600.
#[cfg(unix)]
#[test]
fn stage_minisign_public_key_creates_0600_with_the_exact_key() {
    use std::os::unix::fs::PermissionsExt;
    let dir = ScratchDir::new("mootx01-stage-fresh");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("fresh.pub");

    stage_minisign_public_key(&path).expect("a fresh path must stage");
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "the staged key must be owner-only");
    assert_eq!(
        std::fs::read(&path).unwrap(),
        MINISIGN_PUBLIC_KEY.as_bytes(),
        "the staged key must be the embedded key, byte for byte"
    );
}
