// codechi:test zit
use super::*;
use crate::community::decode_base64::decode_base64;
use crate::community::encode_base64::encode_base64;
use crate::community::manager_lane::server_signature::server_signature;
use crate::community::manager_lane::verify_proof::verify_proof;

/// RFC 7677's AuthMessage for user "user", password "pencil".
const AUTH: &str = concat!(
    "n=user,r=rOprNGfwEbeRWgbNEkqO,",
    "r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0,",
    "s=W22ZaJ0SNY7soEsUEjb6gQ==,i=4096,",
    "c=biws,r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0"
);

#[test]
fn rfc_7677_verifier_checks_the_rfc_proof_and_signs_as_the_rfc() {
    let salt = decode_base64("W22ZaJ0SNY7soEsUEjb6gQ==").unwrap();
    let verifier = make_verifier("pencil", &salt, 4096).unwrap();
    assert_eq!(verifier.algorithm, "scram-sha-256");
    assert_eq!(verifier.iterations, 4096);
    assert_eq!(verifier.salt, salt);
    let proof = decode_base64("dHzbZapWIk4jUhN+Ute9ytag9zjfMHgsqmmiz7AndVQ=").unwrap();
    assert!(verify_proof(&proof, &verifier.stored_key, AUTH.as_bytes()));
    assert_eq!(encode_base64(&server_signature(&verifier.server_key, AUTH.as_bytes()).unwrap()),
        "6rriTRBi23WpRR/wtup+mMhUZUn/dB5nLTJRsjl95G4=");
}

#[test]
fn decomposed_and_precomposed_passwords_make_one_verifier() {
    let decomposed = make_verifier("caf\u{65}\u{301}", &[1; 16], 2).unwrap();
    let precomposed = make_verifier("caf\u{e9}", &[1; 16], 2).unwrap();
    for verifier in [&decomposed, &precomposed] {
        assert_eq!(verifier.stored_key.len(), 32);
        assert_eq!(verifier.server_key.len(), 32);
    }
    assert_eq!(decomposed, precomposed);
    assert_ne!(Some(precomposed), make_verifier("cafe", &[1; 16], 2));
}

#[test]
fn zero_iterations_make_no_verifier() {
    assert_eq!(make_verifier("pencil", &[1; 16], 0), None);
}
