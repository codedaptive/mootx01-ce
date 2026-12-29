// codechi:test zut
//! Tests of the span row `ext` encoding.

use super::*;

#[test]
fn span_ext_round_trips_and_is_byte_stable() {
    let text = encode_span_ext(60, 120, "ab\"c\\d\u{1}");
    assert_eq!(text, "{\"cv\":\"ab\\\"c\\\\d\\u0001\",\"e\":120,\"s\":60}");
    assert_eq!(decode_span_ext(&text), Some((60, 120, "ab\"c\\d\u{1}".to_string())));
    // Key order is not assumed on read.
    assert_eq!(decode_span_ext("{\"s\":0,\"cv\":\"x\",\"e\":7}"), Some((0, 7, "x".to_string())));
    assert_eq!(decode_span_ext("{\"s\":0}"), None);
}
