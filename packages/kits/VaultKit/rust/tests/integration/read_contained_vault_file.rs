//! The contained vault-file read on real files.

use crate::common::TempPath;
use vault_kit::test_seams::read_contained_vault_file;
use vault_kit::test_seams::read_contained_vault_file_after_open;
use vault_kit::VaultKitError;

fn vault() -> TempPath {
    TempPath::dir("vaultkit-read-contained")
}

#[test]
fn regular_file_inside_vault_returns_its_text() {
    let guard = vault();
    std::fs::create_dir_all(guard.path().join("Wing")).unwrap();
    std::fs::write(guard.path().join("Wing/note.md"), "body text").unwrap();

    assert_eq!(read_contained_vault_file(guard.path(), "Wing/note.md").unwrap(), "body text");
}

#[test]
fn traversal_is_refused() {
    let guard = vault();

    let result = read_contained_vault_file(guard.path(), "../note.md");

    assert!(matches!(result, Err(VaultKitError::AdapterError(_))));
}

#[cfg(unix)]
#[test]
fn symlink_at_target_is_refused() {
    let guard = vault();
    let vault = guard.path().join("vault");
    std::fs::create_dir_all(&vault).unwrap();
    std::fs::write(guard.path().join("outside.md"), "outside").unwrap();
    std::os::unix::fs::symlink(guard.path().join("outside.md"), vault.join("note.md")).unwrap();

    let result = read_contained_vault_file(&vault, "note.md");

    assert!(matches!(result, Err(VaultKitError::AdapterError(message))
        if message == "vault export path targets a symbolic link"));
}

#[cfg(unix)]
#[test]
fn folder_link_before_combining_mark_name_is_refused() {
    let guard = vault();
    let vault = guard.path().join("vault");
    let outside = guard.path().join("outside");
    std::fs::create_dir_all(&vault).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("\u{301}b.md"), "outside").unwrap();
    std::os::unix::fs::symlink(&outside, vault.join("a")).unwrap();

    let result = read_contained_vault_file(&vault, "a/\u{301}b.md");

    assert!(matches!(&result, Err(VaultKitError::AdapterError(message))
        if message == "vault export path resolves outside the vault root after symlink expansion"), "{result:?}");
}

#[cfg(unix)]
#[test]
fn dangling_symlink_at_target_is_refused() {
    let guard = vault();
    let vault = guard.path().join("vault");
    std::fs::create_dir_all(&vault).unwrap();
    std::os::unix::fs::symlink(guard.path().join("missing.md"), vault.join("note.md")).unwrap();

    let result = read_contained_vault_file(&vault, "note.md");

    assert!(matches!(result, Err(VaultKitError::AdapterError(message))
        if message == "vault export path targets a symbolic link"));
}

#[cfg(unix)]
#[test]
fn link_swapped_in_after_open_is_refused() {
    let guard = vault();
    let vault = guard.path().join("vault");
    let outside = guard.path().join("outside.md");
    std::fs::create_dir_all(&vault).unwrap();
    std::fs::write(vault.join("note.md"), "inside").unwrap();
    std::fs::write(&outside, "outside").unwrap();

    let result = read_contained_vault_file_after_open(&vault, "note.md", &mut |file_path| {
        std::fs::remove_file(file_path).unwrap();
        std::os::unix::fs::symlink(&outside, file_path).unwrap();
    });

    assert!(matches!(&result, Err(VaultKitError::AdapterError(message))
        if message == "vault export path resolves outside the vault root after symlink expansion"), "{result:?}");
}

#[cfg(unix)]
#[test]
fn file_replaced_after_open_is_refused() {
    let guard = vault();
    std::fs::write(guard.path().join("note.md"), "first").unwrap();
    std::fs::write(guard.path().join("other.md"), "second").unwrap();

    let result = read_contained_vault_file_after_open(guard.path(), "note.md", &mut |file_path| {
        std::fs::rename(guard.path().join("other.md"), file_path).unwrap();
    });

    assert!(matches!(&result, Err(VaultKitError::AdapterError(message))
        if message == "vault export path changed while it was opened"), "{result:?}");
}

#[cfg(unix)]
#[test]
fn file_removed_after_open_is_refused() {
    let guard = vault();
    std::fs::write(guard.path().join("note.md"), "first").unwrap();

    let result = read_contained_vault_file_after_open(guard.path(), "note.md", &mut |file_path| {
        std::fs::remove_file(file_path).unwrap();
    });

    assert!(matches!(&result, Err(VaultKitError::AdapterError(message))
        if message == "vault export path changed while it was opened"), "{result:?}");
}

#[cfg(unix)]
#[test]
fn socket_at_target_is_refused() {
    let guard = vault();
    // A unix socket path is limited to about 104 bytes, so bind through a short, uniquely named link
    // under `/tmp`. The link is named apart from the vault, so it never collides with the vault even
    // when the temp dir is `/tmp`.
    let short_vault = std::path::Path::new("/tmp").join(format!("vkr-{}", uuid::Uuid::new_v4().simple()));
    std::os::unix::fs::symlink(guard.path(), &short_vault).unwrap();
    let listener = std::os::unix::net::UnixListener::bind(short_vault.join("note.md"));
    std::fs::remove_file(&short_vault).unwrap();
    let _listener = listener.unwrap();

    let result = read_contained_vault_file(guard.path(), "note.md");

    assert!(matches!(&result, Err(VaultKitError::AdapterError(message))
        if message == "vault export path targets a non-regular file"), "{result:?}");
}

#[test]
fn directory_at_target_is_refused() {
    let guard = vault();
    std::fs::create_dir_all(guard.path().join("note.md")).unwrap();

    let result = read_contained_vault_file(guard.path(), "note.md");

    assert!(matches!(result, Err(VaultKitError::AdapterError(_))));
}

#[test]
fn missing_file_gives_io_error() {
    let guard = vault();

    let result = read_contained_vault_file(guard.path(), "absent.md");

    assert!(matches!(result, Err(VaultKitError::Io(_))));
}
