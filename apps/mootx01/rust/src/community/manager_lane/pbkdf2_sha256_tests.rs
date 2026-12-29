// codechi:test zut
use super::*;

#[test]
fn rfc_7914_passwd_salt_one_iteration_64_bytes() {
    let actual = pbkdf2_sha256(b"passwd", b"salt", 1, 64).unwrap();
    let hex: String = actual.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(hex, concat!(
        "55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc",
        "49ca9cccf179b645991664b39d77ef317c71b845b1e30bd509112041d3a19783",
    ));
}

#[test]
fn rfc_7914_password_nacl_80000_iterations_64_bytes() {
    let actual = pbkdf2_sha256(b"Password", b"NaCl", 80_000, 64).unwrap();
    let hex: String = actual.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(hex, concat!(
        "4ddcd8f60b98be21830cee5ef22701f9641a4418d04c0414aeff08876b34ab56",
        "a1d425a1225833549adb841b51c9b3176a272bdebba1d078478f62b397f33c8d",
    ));
}

#[test]
fn password_salt_one_iteration() {
    let actual = pbkdf2_sha256(b"password", b"salt", 1, 32).unwrap();
    let hex: String = actual.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(hex, "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b");
}

#[test]
fn password_salt_two_iterations() {
    let actual = pbkdf2_sha256(b"password", b"salt", 2, 32).unwrap();
    let hex: String = actual.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(hex, "ae4d0c95af6b46d32d0adff928f06dd02a303f8ef3c251dfd6e2d85a95474c43");
}

#[test]
fn password_salt_4096_iterations() {
    let actual = pbkdf2_sha256(b"password", b"salt", 4096, 32).unwrap();
    let hex: String = actual.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(hex, "c5e478d59288c841aa530db6845c4c8d962893a001ce4e11a4963873aa98134a");
}
