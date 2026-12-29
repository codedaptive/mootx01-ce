// codechi:test zit
use super::*;
use crate::community::encode_base64::encode_base64;
use crate::community::manager_lane::client_proof::client_proof;
use crate::community::manager_lane::pbkdf2_sha256::pbkdf2_sha256;
use crate::community::manager_lane::server_signature::server_signature;
use crate::community::manager_lane::verify_proof::verify_proof;

#[test]
fn rfc_7677_vector() {
    let salt = [0x5b, 0x6d, 0x99, 0x68, 0x9d, 0x12, 0x35, 0x8e,
                0xec, 0xa0, 0x4b, 0x14, 0x12, 0x36, 0xfa, 0x81];
    let salted = pbkdf2_sha256(b"pencil", &salt, 4096, 32).unwrap();
    let keys = scram_keys(&salted).unwrap();
    let auth = concat!(
        "n=user,r=rOprNGfwEbeRWgbNEkqO,",
        "r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0,",
        "s=W22ZaJ0SNY7soEsUEjb6gQ==,i=4096,",
        "c=biws,r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0"
    ).as_bytes();
    let proof = client_proof(&keys.client_key, &keys.stored_key, auth).unwrap();
    assert_eq!(encode_base64(&proof), "dHzbZapWIk4jUhN+Ute9ytag9zjfMHgsqmmiz7AndVQ=");
    assert_eq!(encode_base64(&server_signature(&keys.server_key, auth).unwrap()), "6rriTRBi23WpRR/wtup+mMhUZUn/dB5nLTJRsjl95G4=");
    assert!(verify_proof(&proof, &keys.stored_key, auth));
    let mut corrupted = proof.clone();
    corrupted[0] ^= 1;
    assert!(!verify_proof(&corrupted, &keys.stored_key, auth));
    assert!(!verify_proof(&[], &keys.stored_key, auth));
}
