// codechi:test rit
use super::*;

#[test]
fn manifest_posture_keeps_off_for_every_file_state() {
    use EstateFileState::{Absent, Ciphertext, Empty, Plaintext as PlaintextFile};
    use EstateManifestEncryption::{Encrypted, Off, Plaintext};

    let cases = [
        (Absent, None, Encrypted),
        (Absent, Some(Plaintext), Plaintext),
        (Absent, Some(Off), Off),
        (Empty, None, Encrypted),
        (Empty, Some(Plaintext), Plaintext),
        (Empty, Some(Off), Off),
        (Ciphertext, Some(Off), Off),
        (PlaintextFile, Some(Off), Off),
        (Ciphertext, Some(Plaintext), Encrypted),
        (PlaintextFile, Some(Encrypted), Plaintext),
        (Ciphertext, None, Encrypted),
        (PlaintextFile, None, Plaintext),
    ];
    let mut failures = Vec::new();
    for (state, declared, expected) in cases {
        let actual = manifest_posture(state, declared);
        if actual == expected {
            eprintln!("{state:?}, {declared:?}: passed");
        } else {
            failures.push(format!("{state:?}, {declared:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
