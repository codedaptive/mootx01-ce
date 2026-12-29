// codechi:test zut
use super::*;

#[test]
fn rfc_4648_standard_vectors() {
    for (input, expected) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ] {
        assert_eq!(encode_base64(input.as_bytes()), expected);
    }
    assert_eq!(encode_base64(&[251, 255]), "+/8=");
}

#[test]
fn rfc_4648_url_vectors_without_padding() {
    for (input, expected) in [
        ("", ""),
        ("f", "Zg"),
        ("fo", "Zm8"),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg"),
        ("fooba", "Zm9vYmE"),
        ("foobar", "Zm9vYmFy"),
    ] {
        assert_eq!(encode_base64url(input.as_bytes()), expected);
    }
    assert_eq!(encode_base64url(&[251, 255]), "-_8");
}
