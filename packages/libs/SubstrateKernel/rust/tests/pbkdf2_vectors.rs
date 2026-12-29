// codechi:test zit
use substrate_kernel::pbkdf2;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn rfc7914_vector1_passwd_salt_c1_dk64() {
    let key = pbkdf2::derive_key(b"passwd", b"salt", 1, 64).expect("valid parameters");
    assert_eq!(
        hex(&key),
        "55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc49ca9cccf179b645991664b39d77ef317c71b845b1e30bd509112041d3a19783"
    );
}

#[test]
fn rfc7914_vector2_password_nacl_c80000_dk64() {
    let key = pbkdf2::derive_key(b"Password", b"NaCl", 80_000, 64).expect("valid parameters");
    assert_eq!(
        hex(&key),
        "4ddcd8f60b98be21830cee5ef22701f9641a4418d04c0414aeff08876b34ab56a1d425a1225833549adb841b51c9b3176a272bdebba1d078478f62b397f33c8d"
    );
}

#[test]
fn password_salt_c1_dk32() {
    let key = pbkdf2::derive_key(b"password", b"salt", 1, 32).expect("valid parameters");
    assert_eq!(hex(&key), "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b");
}

#[test]
fn password_salt_c2_dk32() {
    let key = pbkdf2::derive_key(b"password", b"salt", 2, 32).expect("valid parameters");
    assert_eq!(hex(&key), "ae4d0c95af6b46d32d0adff928f06dd02a303f8ef3c251dfd6e2d85a95474c43");
}

#[test]
fn password_salt_c4096_dk32() {
    let key = pbkdf2::derive_key(b"password", b"salt", 4096, 32).expect("valid parameters");
    assert_eq!(hex(&key), "c5e478d59288c841aa530db6845c4c8d962893a001ce4e11a4963873aa98134a");
}

#[test]
fn long_password_salt_c4096_dk40() {
    let key = pbkdf2::derive_key(
        b"passwordPASSWORDpassword",
        b"saltSALTsaltSALTsaltSALTsaltSALTsalt",
        4096,
        40,
    )
    .expect("valid parameters");
    assert_eq!(
        hex(&key),
        "348c89dbcbd32b2f32d814b8116e84cf2b17347ebc1800181c4e2a1fb8dd53e1c635518c7dac47e9"
    );
}

#[test]
fn zero_iterations_is_rejected() {
    assert_eq!(pbkdf2::derive_key(b"password", b"salt", 0, 32), None);
}

#[test]
fn zero_output_length_is_rejected() {
    assert_eq!(pbkdf2::derive_key(b"password", b"salt", 1, 0), None);
}

#[test]
#[cfg(target_pointer_width = "64")]
fn output_length_over_rfc_limit_is_rejected() {
    assert_eq!(
        pbkdf2::derive_key(b"password", b"salt", 1, 137_438_953_441),
        None
    );
}

// Swift's negative_output_length_is_rejected has no Rust twin because usize cannot be negative.
