// codechi:test zut
use super::*;

#[test]
fn rfc_4231_case_1() {
    let actual = hmac_sha256(&[0x0b; 20], b"Hi There").unwrap();
    let hex: String = actual.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(hex, "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7");
}

#[test]
fn rfc_4231_case_2() {
    let actual = hmac_sha256(b"Jefe", b"what do ya want for nothing?").unwrap();
    let hex: String = actual.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(hex, "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
}
