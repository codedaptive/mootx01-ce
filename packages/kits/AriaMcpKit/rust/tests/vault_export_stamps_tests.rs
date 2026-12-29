// codechi:test rit
use std::path::Path;
use aria_mcp::vault_export_stamps::export_stamps;
use vault_kit::VaultKitError;

#[test]
fn escaping_path_is_refused_before_io() {
    for path in ["/absolute.md", "a\\b.md", "", "a//b.md", "./a.md", "a/./b.md", "../a.md", "a/../b.md", "a/", "a//\u{0301}b.md"] {
        match export_stamps(Path::new("/a-vault-that-does-not-exist"), &[path.to_owned()]) {
            Err(VaultKitError::AdapterError(message)) => assert_eq!(message, "manifest stamp path escapes the vault root; stamp refused", "{path:?}"),
            other => panic!("expected path refusal for {path:?}, got {other:?}"),
        }
    }
}

#[cfg(windows)]
#[test]
fn drive_prefixed_path_is_refused_before_io() {
    for path in ["C:/secret.md", "C:secret.md", "\\\\?\\C:\\x.md"] {
        match export_stamps(Path::new("/a-vault-that-does-not-exist"), &[path.to_owned()]) {
            Err(VaultKitError::AdapterError(message)) => assert_eq!(message, "manifest stamp path escapes the vault root; stamp refused", "{path:?}"),
            other => panic!("expected path refusal for {path:?}, got {other:?}"),
        }
    }
}
