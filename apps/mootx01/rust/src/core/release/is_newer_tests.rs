// codechi:test zut
use super::*;

#[test]
fn semver_comparison() {
    assert_eq!(is_newer("1.0.1", "1.0.0"), Some(true));
    assert_eq!(is_newer("1.0.0", "1.0.0"), Some(false));
    assert_eq!(is_newer("0.9.9", "1.0.0"), Some(false));
    assert_eq!(is_newer("v2.0.0", "1.9.9"), Some(true));
    assert_eq!(is_newer("2.0.0-rc1", "1.9.9"), Some(true));
    assert_eq!(is_newer("1.1.0", "1.1.0-beta-03"), Some(true));
    assert_eq!(is_newer("1.1.0-beta-04", "1.1.0-beta-03"), Some(true));
    assert_eq!(is_newer("1.1.0-beta-02", "1.1.0-beta-03"), Some(false));
    assert_eq!(is_newer("1.1.0-beta-03", "1.1.0"), Some(false));
    assert_eq!(is_newer("0.8", "1.0.0"), Some(false)); // real two-segment tag
    assert_eq!(is_newer("1.1", "1.0.0"), Some(true));
    assert_eq!(is_newer("junk", "1.0.0"), None);
}
