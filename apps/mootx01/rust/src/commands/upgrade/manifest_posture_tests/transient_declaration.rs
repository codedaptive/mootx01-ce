// codechi:test rit
use super::*;

#[test]
fn posture_refusal_line_has_no_upgrade_advice() {
    use genius_locus_kit::EstatePostureMismatch::*;
    for (mismatch, expected) in [
        (EncryptedDeclaredOnTransientEstate,
         "mootx01 upgrade: estate posture refused: the estate's manifest declares an encrypted estate, \
          but the estate is transient: a transient estate carries no key and is never encrypted. \
          Nothing was created or written: open it as a registered estate."),
        (PlaintextRequestedOnNonPlaintextFile,
         "mootx01 upgrade: estate posture refused: the request declares a plaintext estate, but the file \
          is not a plaintext SQLite database (encrypted, or not a database). A mount does not change \
          the posture: if the file is encrypted, request the encrypted posture."),
    ] {
        assert_eq!(posture_refusal_line(&mismatch), expected, "{mismatch:?}");
    }
}

#[test]
fn transient_encrypted_declaration_is_refused_without_writing() {
    let scratch = crate::test_support::ScratchDir::new("transient-declaration");
    let mut record = registered_sqlite(&scratch, "transient");
    record.kind = EstateRecordKind::Transient;
    declare(&record, EstateFormatVersion::CURRENT, EstateManifestEncryption::Encrypted);
    let before = std::fs::read(record.manifest_path()).unwrap();
    let result = refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123,
        never_removed, || panic!("a transient estate cannot take a key"));
    assert!(matches!(result, Err(StepCause::Refused(StepRefusal::PostureRefused(
        genius_locus_kit::EstatePostureMismatch::EncryptedDeclaredOnTransientEstate)))));
    assert_eq!(std::fs::read(record.manifest_path()).unwrap(), before);
}
