// codechi:test zut
//! The crate links the vendored libcrypto, and that libcrypto is OpenSSL 3.
//!
//! The version is read through openssl-sys, the same path the engine's codec
//! uses. A zero or non-3 result means the crate resolved a different libcrypto
//! from the one the amalgamation was compiled against.

#[test]
fn linked_libcrypto_is_openssl_3() {
    let version = sqlcipher::libcrypto_version_number();
    assert_ne!(version, 0, "OpenSSL_version_num returned 0: no libcrypto linked");
    // OpenSSL 3 encodes 0xMNN00PP0L: the major version occupies bits 28-31.
    assert_eq!(
        version >> 28,
        3,
        "expected vendored OpenSSL 3.x, got encoded version {version:#x}"
    );
}
