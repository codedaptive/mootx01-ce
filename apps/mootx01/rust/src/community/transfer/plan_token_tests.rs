// codechi:test zut
use super::*;

#[test]
fn token_splits_only_at_first_colon() {
    assert_eq!(extract_plan_uuid("abc:123:456"), Some("abc".into()));
    assert_eq!(extract_plan_fingerprint("abc:123:456"), "123:456");
}
#[test]
fn token_requires_two_nonempty_parts() {
    for token in ["", "abc", ":abc", "abc:", ":"] {
        assert_eq!(extract_plan_uuid(token), None, "{token:?}");
        assert_eq!(extract_plan_fingerprint(token), "", "{token:?}");
    }
}
