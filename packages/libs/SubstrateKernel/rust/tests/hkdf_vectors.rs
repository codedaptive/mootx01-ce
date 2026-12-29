// codechi:test zit
use substrate_kernel::hkdf;

#[test]
fn expand_length64_matches_prefix_of_length82() {
    let ikm: Vec<u8> = (0x00..0x50).collect();
    let info: Vec<u8> = (0xb0..=0xff).collect();
    // derive_key takes the salt as UTF-8; 80 ASCII "a" bytes, the same salt
    // the Swift twin passes to extract.
    let salt = "a".repeat(80);
    let exact = hkdf::derive_key(&ikm, &salt, &info, 64);
    let longer = hkdf::derive_key(&ikm, &salt, &info, 82);
    assert_eq!(exact.len(), 64);
    assert_eq!(exact, longer[..64]);
}

#[test]
#[should_panic(expected = "HKDF-SHA256 can produce at most 8160 bytes")]
fn derive_key_over8160_bytes_panics() {
    hkdf::derive_key(b"ikm", "salt", b"info", 8161);
}

#[test]
fn derive_key_string_salt_matches_byte_salt_over_utf8() {
    let cases = [
        (
            "grant scope key",
            vec![0xab; 32],
            "mootx01.grant.scope-key.v1".to_owned(),
            b"scope|12345678-1234-1234-1234-123456789ABC".to_vec(),
            32,
            Some("fd23318310153a0ce2d588d1d226a612b45eec75e50d71515472eb333075d8e8"),
        ),
        (
            "80-byte ASCII salt",
            (0x00..0x50).collect(),
            "a".repeat(80),
            (0xb0..=0xff).collect(),
            82,
            None,
        ),
    ];
    for (name, ikm, salt, info, length, expected) in cases {
        let string_key = hkdf::derive_key(&ikm, &salt, &info, length);
        let byte_key = hkdf::derive_key_with_byte_salt(&ikm, salt.as_bytes(), &info, length);
        assert_eq!(string_key, byte_key, "{name}");
        if let Some(expected) = expected {
            assert_eq!(
                string_key.iter().map(|byte| format!("{byte:02x}")).collect::<String>(),
                expected,
                "{name}"
            );
        }
    }
}
