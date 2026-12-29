// codechi:test zut
use super::*;

#[test]
fn decodes_standard_base64_with_padding() {
    for (text, bytes) in [("", &b""[..]), ("Zg==", &b"f"[..]), ("Zm8=", &b"fo"[..]), ("Zm9v", &b"foo"[..]), ("+/8=", &[251, 255][..])] {
        assert_eq!(decode_base64(text), Some(bytes.to_vec()));
    }
}

#[test]
fn rejects_nonstandard_or_malformed_base64() {
    for text in ["Zg", "Zg=", "Zg===", "Z g==", "Zg==\n", "-_8=", "=m9v", "Zm=v", "Zg==AAAA"] {
        assert_eq!(decode_base64(text), None, "{text:?}");
    }
}
