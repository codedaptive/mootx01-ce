// codechi:test zit
use super::*;
use crate::community::decode_base64::decode_base64;
use crate::community::manager_lane::pbkdf2_sha256::pbkdf2_sha256;
use crate::community::manager_lane::scram_keys::scram_keys;

/// RFC 7677's AuthMessage, and its client proof as the RFC prints it.
const AUTH: &str = concat!(
    "n=user,r=rOprNGfwEbeRWgbNEkqO,",
    "r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0,",
    "s=W22ZaJ0SNY7soEsUEjb6gQ==,i=4096,",
    "c=biws,r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0"
);
const PROOF: &str = "dHzbZapWIk4jUhN+Ute9ytag9zjfMHgsqmmiz7AndVQ=";

fn rfc_stored_key() -> Vec<u8> {
    let salt = decode_base64("W22ZaJ0SNY7soEsUEjb6gQ==").unwrap();
    scram_keys(&pbkdf2_sha256(b"pencil", &salt, 4096, 32).unwrap()).unwrap().stored_key.to_vec()
}

#[test]
fn rfc_7677_proof_verifies() {
    assert!(verify_proof(&decode_base64(PROOF).unwrap(), &rfc_stored_key(), AUTH.as_bytes()));
}

#[test]
fn stored_key_not_32_bytes_is_refused() {
    let proof = decode_base64(PROOF).unwrap();
    let stored = rfc_stored_key();
    assert!(!verify_proof(&proof, &stored[..31], AUTH.as_bytes()));
    let mut longer = stored.clone();
    longer.push(0);
    assert!(!verify_proof(&proof, &longer, AUTH.as_bytes()));
}

#[test]
fn proof_longer_than_32_bytes_is_refused() {
    let mut proof = decode_base64(PROOF).unwrap();
    proof.push(0);
    assert!(!verify_proof(&proof, &rfc_stored_key(), AUTH.as_bytes()));
}
