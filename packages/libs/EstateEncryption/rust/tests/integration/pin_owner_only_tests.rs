use estate_encryption::pin_owner_only;
use std::os::unix::fs::PermissionsExt as _;

#[test]
fn pin_owner_only_sets_mode_0600_on_a_wider_file() {
    let path = std::env::temp_dir()
        .join(format!("ee-pin-owner-only-{}", std::process::id()));
    let file = std::fs::File::create(&path).unwrap();
    file.set_permissions(std::fs::Permissions::from_mode(0o644)).unwrap();

    let pinned = pin_owner_only(&file);
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    std::fs::remove_file(&path).unwrap();

    pinned.unwrap();
    assert_eq!(mode, 0o600);
}
