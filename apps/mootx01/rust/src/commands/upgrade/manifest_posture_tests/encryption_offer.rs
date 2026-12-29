// codechi:test rit
use super::*;

#[test]
fn encryption_offer_applies_skips_off_and_non_plaintext() {
    use EstateFileState::{Absent, Ciphertext, Empty, Plaintext as PlaintextFile};
    use EstateManifestEncryption::{Encrypted, Off, Plaintext};
    let scratch = crate::test_support::ScratchDir::new("encryption-offer");
    let cases = [
        ("plaintext-none", PlaintextFile, None, false, true),
        ("plaintext-plaintext", PlaintextFile, Some(Plaintext), false, true),
        ("plaintext-encrypted", PlaintextFile, Some(Encrypted), false, true),
        ("plaintext-off", PlaintextFile, Some(Off), false, false),
        ("plaintext-refused", PlaintextFile, Some(Encrypted), true, false),
        ("ciphertext-none", Ciphertext, None, false, false),
        ("absent-none", Absent, None, false, false),
        ("empty-off", Empty, Some(Off), false, false),
    ];
    let mut failures = Vec::new();
    for (name, state, declaration, refused, expected) in cases {
        let record = registered_sqlite(&scratch, name);
        if let Some(declaration) = declaration {
            declare(&record, EstateFormatVersion::CURRENT, declaration);
        }
        if refused {
            let mut manifest: serde_json::Value =
                serde_json::from_slice(&std::fs::read(record.manifest_path()).unwrap()).unwrap();
            manifest["unexpected"] = serde_json::json!("unknown");
            std::fs::write(record.manifest_path(), serde_json::to_vec(&manifest).unwrap()).unwrap();
        }
        let actual = encryption_offer_applies(&record, state);
        if actual == expected {
            eprintln!("{name}: passed");
        } else {
            failures.push(format!("{name}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
