// codechi:test zut
//! Tests pinning the span content version digest.

use super::span_content_version;

#[test]
fn pins_utf8_fnv1a_not_a_replacement_digest() {
    assert_eq!(span_content_version(""), "cbf29ce484222325");
    assert_eq!(span_content_version("hello"), "a430d84680aabd0b");
    assert_ne!(span_content_version("cafe"), span_content_version("café"));
}
