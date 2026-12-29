import Foundation

extension VaultKitError {
    /// The error's text, the same as Rust's `Display` for the twin variant,
    /// pinned by `Tests/VaultKitTests/Fixtures/vault_kit_error_text_vectors.json`.
    public var description: String {
        switch self {
        case let .unsupportedFormatVersion(version):
            return "VaultKit corpus document: unsupported formatVersion \(version)"
        case let .adapterError(message):
            return "VaultKit adapter error: \(message)"
        case let .seedFileInvalid(message):
            return "VaultKit seed file invalid: \(message)"
        case let .exportTargetExists(path):
            return "VaultKit export target already exists: \(path)"
        case let .exportBrickedEstate(drawerCount, reason):
            return "VaultKit export aborted — bricked estate (\(drawerCount) drawer rows in storage, 0 returned by recall): \(reason)"
        }
    }
}
