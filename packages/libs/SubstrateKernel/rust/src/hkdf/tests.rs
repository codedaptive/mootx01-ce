// codechi:test zit
// hkdf/tests.rs: RFC 4231, RFC 5869 and grant-domain vectors for hmac and HKDF.

use super::*;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

// MARK: - HMAC-SHA256 (RFC 4231 test cases)

// TC1: key = 0x0b * 20, data = "Hi There"
#[test]
fn hmac_sha256_rfc4231_tc1() {
    let key = vec![0x0bu8; 20];
    let data = b"Hi There";
    let mac = hmac(&key, data);
    assert_eq!(
        hex(&mac),
        "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7",
        "HMAC-SHA256 TC1 must match RFC 4231 §4.2"
    );
}

// TC2: key = "Jefe", data = "what do ya want for nothing?"
// Expected confirmed against Python hmac.new("Jefe", msg, sha256).hexdigest().
#[test]
fn hmac_sha256_rfc4231_tc2() {
    let key = b"Jefe";
    let data = b"what do ya want for nothing?";
    let mac = hmac(key, data);
    assert_eq!(
        hex(&mac),
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
        "HMAC-SHA256 TC2"
    );
}

// TC6: key = 0xaa * 131 (longer than the 64-byte block, so hmac takes the
// hashed-key branch), data = "Test Using Larger Than Block-Size Key - Hash Key First".
// Expected value taken from RFC 4231 §4.7 (https://www.rfc-editor.org/rfc/rfc4231.txt).
#[test]
fn hmac_sha256_rfc4231_tc6() {
    let key = vec![0xaau8; 131];
    let data = b"Test Using Larger Than Block-Size Key - Hash Key First";
    let mac = hmac(&key, data);
    assert_eq!(
        hex(&mac),
        "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54",
        "HMAC-SHA256 TC6 must match RFC 4231 §4.7"
    );
}

// MARK: - RFC 5869 HKDF vectors (Appendix A.1)

#[test]
fn rfc5869_vector_a1_prk() {
    let ikm = vec![0x0bu8; 22];
    let salt: Vec<u8> = (0x00u8..=0x0cu8).collect();
    let prk = extract(&salt, &ikm);
    assert_eq!(
        hex(&prk),
        "077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5",
        "A.1 PRK must match RFC 5869"
    );
}

#[test]
fn rfc5869_vector_a1_okm() {
    let ikm = vec![0x0bu8; 22];
    let salt: Vec<u8> = (0x00u8..=0x0cu8).collect();
    let info: Vec<u8> = (0xf0u8..=0xf9u8).collect();
    let prk = extract(&salt, &ikm);
    let okm = expand(&prk.try_into().unwrap(), &info, 42);
    assert_eq!(
        hex(&okm),
        "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865",
        "A.1 OKM must match RFC 5869"
    );
}

// MARK: - RFC 5869 A.2 (80-octet IKM, salt and info; L = 82)
//
// Source: RFC 5869 Appendix A.2, https://www.rfc-editor.org/rfc/rfc5869.txt
//   IKM  = 0x00..0x4f (80 octets)
//   salt = 0x60..0xaf (80 octets)
//   info = 0xb0..0xff (80 octets)
//   L    = 82
// The test uses extract/expand directly. The public derive_key takes a
// &str salt, which cannot carry these arbitrary bytes.

#[test]
fn rfc5869_vector_a2_prk() {
    let ikm: Vec<u8> = (0x00u8..=0x4fu8).collect();
    let salt: Vec<u8> = (0x60u8..=0xafu8).collect();
    let prk = extract(&salt, &ikm);
    assert_eq!(
        hex(&prk),
        "06a6b88c5853361a06104c9ceb35b45cef760014904671014a193f40c15fc244",
        "A.2 PRK must match RFC 5869"
    );
}

#[test]
fn rfc5869_vector_a2_okm() {
    let ikm: Vec<u8> = (0x00u8..=0x4fu8).collect();
    let salt: Vec<u8> = (0x60u8..=0xafu8).collect();
    let info: Vec<u8> = (0xb0u8..=0xffu8).collect();
    let prk = extract(&salt, &ikm);
    let okm = expand(&prk, &info, 82);
    assert_eq!(
        hex(&okm),
        "b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71cc30c58179ec3e87c14c01d5c1f3434f1d87",
        "A.2 OKM must match RFC 5869"
    );
}

// MARK: - RFC 5869 A.3 (zero-length info, implicit zero salt)

#[test]
fn rfc5869_vector_a3_okm() {
    let ikm = vec![0x0bu8; 22];
    // No salt → salt = 0x00 * HashLen (32 bytes) per RFC 5869 §2.2.
    let salt = vec![0x00u8; 32];
    let prk = extract(&salt, &ikm);
    let okm = expand(&prk.try_into().unwrap(), &[], 42);
    assert_eq!(
        hex(&okm),
        "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8",
        "A.3 OKM must match RFC 5869"
    );
}

// MARK: - Grant-domain conformance vector

// Grant-domain scope-key conformance vector. Every backend must derive
// these exact 32 bytes (parity gate for scope-key derivation across
// Apple Silicon and Linux x86_64/aarch64).
//   IKM = [0xAB; 32], salt = "mootx01.grant.scope-key.v1",
//   info = "scope|12345678-1234-1234-1234-123456789ABC", length = 32.
#[test]
fn grant_hkdf_scope_key_vector() {
    let ikm = vec![0xABu8; 32];
    let salt = "mootx01.grant.scope-key.v1";
    let info = b"scope|12345678-1234-1234-1234-123456789ABC";
    let derived = derive_key(&ikm, salt, info, 32);
    assert_eq!(
        hex(&derived),
        "fd23318310153a0ce2d588d1d226a612b45eec75e50d71515472eb333075d8e8",
        "grant-domain scope key must match cross-port (Swift) conformance vector"
    );
}

#[test]
fn derive_key_with_byte_salt_rfc5869_vectors() {
    let cases = [
        (
            "RFC 5869 A.1",
            vec![0x0b; 22],
            (0x00..=0x0c).collect::<Vec<u8>>(),
            (0xf0..=0xf9).collect::<Vec<u8>>(),
            42,
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865",
        ),
        (
            "RFC 5869 A.2",
            (0x00..=0x4f).collect(),
            (0x60..=0xaf).collect(),
            (0xb0..=0xff).collect(),
            82,
            "b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71cc30c58179ec3e87c14c01d5c1f3434f1d87",
        ),
        (
            "RFC 5869 A.3",
            vec![0x0b; 22],
            vec![],
            vec![],
            42,
            "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8",
        ),
    ];
    for (name, ikm, salt, info, length, expected) in cases {
        assert_eq!(
            derive_key_with_byte_salt(&ikm, &salt, &info, length),
            unhex(expected),
            "{name}"
        );
    }
}
