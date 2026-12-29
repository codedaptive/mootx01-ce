public enum EncryptionPosture: String, Sendable, Equatable {
    case plaintext
    case encrypted
    case unreadable
    case off
    case contradictsManifest = "contradicts-manifest"
}
