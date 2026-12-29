// codechi:test zut
use super::setup_control_enabled;

#[test]
fn setup_control_is_disabled_on_macos() {
    assert!(!setup_control_enabled(true));
}

#[test]
fn setup_control_is_enabled_on_non_macos_platforms() {
    assert!(setup_control_enabled(false));
}
