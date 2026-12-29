public enum EscrowRefusal: String, Sendable, Equatable {
    case keyAbsentForCiphertext = "key-absent-for-ciphertext"
    case keychainFatal = "keychain-fatal"
    case plaintextRequiresEncryptionUpgrade = "plaintext-requires-encryption-upgrade"
    case sourceUnreadable = "source-unreadable"
    case manifestContradictsFile = "manifest-contradicts-file"
}
