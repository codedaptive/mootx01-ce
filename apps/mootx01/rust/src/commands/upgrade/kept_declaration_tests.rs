// codechi:test zut
use genius_locus_kit::EstateManifestEncryption::{Encrypted, Off, Plaintext};
use persistence_kit::estate_migration::EstateFileState;

use super::kept_declaration;

#[test]
fn only_a_plaintext_declaration_over_a_ciphertext_file_is_dropped() {
    for (row, state, declared, expected) in [
        ("ciphertext, plaintext", EstateFileState::Ciphertext, Some(Plaintext), None),
        ("ciphertext, encrypted", EstateFileState::Ciphertext, Some(Encrypted), Some(Encrypted)),
        ("ciphertext, off", EstateFileState::Ciphertext, Some(Off), Some(Off)),
        ("ciphertext, none", EstateFileState::Ciphertext, None, None),
        ("plaintext, plaintext", EstateFileState::Plaintext, Some(Plaintext), Some(Plaintext)),
        ("plaintext, encrypted", EstateFileState::Plaintext, Some(Encrypted), Some(Encrypted)),
        ("empty, plaintext", EstateFileState::Empty, Some(Plaintext), Some(Plaintext)),
        ("absent, plaintext", EstateFileState::Absent, Some(Plaintext), Some(Plaintext)),
    ] {
        assert_eq!(kept_declaration(state, declared), expected, "{row}");
    }
}
