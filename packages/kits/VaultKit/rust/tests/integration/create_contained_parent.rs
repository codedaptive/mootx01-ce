use crate::common::TempPath;
use vault_kit::test_seams::create_contained_parent;
#[cfg(unix)]
use vault_kit::VaultKitError;

#[test]
fn nested_parent_is_created_inside_the_vault() {
    let vault = TempPath::dir("vaultkit-contained-parent");
    let file = vault.path().join("a/b/note.md");

    create_contained_parent(vault.path(), &file).unwrap();

    assert!(vault.path().join("a/b").is_dir());
    assert!(!file.exists());
}

#[cfg(unix)]
#[test]
fn parent_symlinked_outside_the_vault_is_refused() {
    let vault = TempPath::dir("vaultkit-contained-parent");
    let outside = TempPath::dir("vaultkit-contained-outside");
    let link = vault.path().join("link");
    let file = link.join("note.md");
    std::os::unix::fs::symlink(outside.path(), &link).unwrap();

    let error = create_contained_parent(vault.path(), &file).unwrap_err();

    assert!(matches!(&error, VaultKitError::AdapterError(_)));
    assert_eq!(
        error.to_string(),
        "VaultKit adapter error: vault export path resolves outside the vault root after symlink expansion"
    );
    assert!(std::fs::read_dir(outside.path()).unwrap().next().is_none());
    assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
}

#[cfg(unix)]
macro_rules! refused_nested_parent_cases {
    ($(($name:ident, $link_name:literal, $target:literal, $absent:literal)),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let vault = TempPath::dir("vaultkit-contained-parent");
                let outside = TempPath::dir("vaultkit-contained-outside");
                let link = vault.path().join($link_name);
                std::os::unix::fs::symlink(outside.path().join($target), &link).unwrap();

                let error = create_contained_parent(vault.path(), &link.join("sub/note.md"))
                    .unwrap_err();

                assert!(!outside.path().join($absent).exists());
                assert!(std::fs::read_dir(outside.path()).unwrap().next().is_none());
                assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
                assert!(matches!(
                    &error,
                    VaultKitError::AdapterError(message)
                        if message == "vault export path resolves outside the vault root after symlink expansion"
                ), "{error:?}");
                assert_eq!(
                    error.to_string(),
                    "VaultKit adapter error: vault export path resolves outside the vault root after symlink expansion"
                );
            }
        )+
    };
}

#[cfg(unix)]
refused_nested_parent_cases!(
    (nested_symlink_outside_is_refused_before_creation, "link", ".", "sub"),
    (dangling_symlink_is_refused_before_creation, "dangling", "missing", "missing"),
);
