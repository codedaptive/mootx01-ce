// codechi:test zit
// sha256/tests.rs: NIST, padding-boundary and secure_zero unit tests.

use super::*;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

#[test]
fn nist_empty_string() {
    assert_eq!(hex(&hash(b"")),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
}

#[test]
fn nist_abc() {
    assert_eq!(hex(&hash(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

#[test]
fn nist_two_block() {
    // 56-byte input — exercises the multi-block path + padding boundary.
    let m = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
    assert_eq!(hex(&hash(m)),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
}

#[test]
fn nist_long_million_a() {
    // One million 'a' — the classic FIPS exerciser for block looping.
    let m = vec![b'a'; 1_000_000];
    assert_eq!(hex(&hash(&m)),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
}

#[test]
fn output_is_32_bytes() {
    assert_eq!(hash(b"anything").len(), 32);
}

// MARK: - Padding boundaries
//
// 55 bytes is the largest message whose 0x80 marker and 8-byte length
// field still fit in one 64-byte block. 56 bytes is the first length
// whose padding needs a second block. 64 bytes fills a block exactly,
// so its padding also goes into a second block. The existing vectors
// reach 0, 3, 56 and 1,000,000 bytes and do not reach 55 or 64.
// Vectors computed with the system SHA-256 (`shasum -a 256`) over the
// bytes 0x00..0x36 and 0x00..0x3f, and cross-checked with Python hashlib.

#[test]
fn padding_boundary_55_bytes_fits_one_block() {
    let m: Vec<u8> = (0u8..55).collect();
    assert_eq!(hex(&hash(&m)),
        "463eb28e72f82e0a96c0a4cc53690c571281131f672aa229e0d45ae59b598b59");
}

#[test]
fn padding_boundary_64_bytes_spills_to_second_block() {
    let m: Vec<u8> = (0u8..64).collect();
    assert_eq!(hex(&hash(&m)),
        "fdeab9acf3710362bd2658cdc9a29e8f9c757fcf9811603a8c447cd1d9151108");
}

// MARK: - secure_zero
//
// secure_zero sets every element of a buffer to T::default(). The
// contract wipes with volatile writes and a compiler fence so the
// optimiser cannot elide the wipe as a dead store. These tests check
// the observable result: every element reads back as default.

#[test]
fn secure_zero_wipes_u8_buffer() {
    let mut buf = [0xAAu8; 64];
    secure_zero(&mut buf);
    assert!(buf.iter().all(|&b| b == 0),
            "secure_zero must set every u8 to 0; got {:?}", buf);
}

#[test]
fn secure_zero_wipes_u32_buffer() {
    let mut buf = [0xDEADBEEFu32; 16];
    secure_zero(&mut buf);
    assert!(buf.iter().all(|&w| w == 0),
            "secure_zero must set every u32 to 0; got {:?}", buf);
}
