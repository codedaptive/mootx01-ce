// codechi:test zut
use super::path_is_within::path_is_within;
use std::path::Path;

#[test]
fn path_is_within_compares_whole_components() {
    for (root, candidate, expected) in [
        ("/x/vault", "/x/vault", true),
        ("/x/vault", "/x/vault/.moot", true),
        ("/x/vault", "/x/vault-evil/.moot", false),
        ("/x/vault", "/x", false),
        ("/", "/x/vault", true),
    ] {
        assert_eq!(
            path_is_within(Path::new(root), Path::new(candidate)),
            expected,
            "root={root}, candidate={candidate}"
        );
    }
}

#[cfg(windows)]
#[test]
fn path_is_within_compares_windows_verbatim_components() {
    for (root, candidate, expected) in [
        (r"\\?\C:\vault", r"\\?\C:\vault\.moot", true),
        (r"\\?\C:\vault", r"\\?\C:\vault-evil\.moot", false),
        (r"C:\vault", r"\\?\C:\vault\.moot", false),
    ] {
        assert_eq!(
            path_is_within(Path::new(root), Path::new(candidate)),
            expected,
            "root={root}, candidate={candidate}"
        );
    }
}
