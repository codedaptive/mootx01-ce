// codechi:test zut
//! `LoadedInstallKey`'s Debug output never shows the key bytes.

use crate::*;
use crate::test_support::KEY_A;

#[test]
fn loaded_install_key_debug_never_prints_key_bytes() {
    let loaded = LoadedInstallKey { key: KEY_A.to_vec(), source: InstallKeySource::KeyFile };
    let text = format!("{loaded:?}");
    assert!(!text.contains("165"), "{text}");
    assert!(text.contains("redacted"), "{text}");
}
