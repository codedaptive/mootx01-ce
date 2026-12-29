// codechi:test zut
use super::*;

#[test]
fn token_is_32_hex() {
    let t = random_token();
    assert_eq!(t.len(), 32);
    assert!(t.chars().all(|c| c.is_ascii_hexdigit()));
    // Two tokens must differ — catches a degenerate entropy fallback.
    assert_ne!(t, random_token());
}
