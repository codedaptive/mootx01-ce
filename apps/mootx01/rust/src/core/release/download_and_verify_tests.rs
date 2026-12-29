// codechi:test rit
use super::*;
use super::super::test_support::RemoveOnDrop;

#[test]
fn secure_upgrade_temp_dir_is_unique_and_private() {
    let first = secure_upgrade_temp_dir().unwrap();
    let _first_guard = RemoveOnDrop(first.clone());
    let second = secure_upgrade_temp_dir().unwrap();
    let _second_guard = RemoveOnDrop(second.clone());
    assert_ne!(first, second);
    assert!(first.is_dir());
    assert!(second.is_dir());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&first).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_eq!(
            std::fs::metadata(&second).unwrap().permissions().mode() & 0o777,
            0o700
        );
    }
}
