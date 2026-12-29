// codechi:test zut
use super::*;

#[test]
fn mgr_unit_carries_token_and_ordering() {
    let u = mgr_unit("/b/moot-mgr", "0123456789abcdef0123456789abcdef");
    assert!(u.contains("After=mootx01.service"));
    assert!(u.contains("Environment=MOOT_MGR_CONTROL_TOKEN=0123456789abcdef0123456789abcdef"));
    assert!(u.contains("ExecStart=/b/moot-mgr serve"));
    assert!(!u.contains("StandardOutput="));
    assert!(!u.contains("StandardError="));
}
