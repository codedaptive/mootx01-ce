import Foundation

// MARK: - EstateError

/// Errors thrown by `Estate` lifecycle and signing-identity methods. Distinct
/// from `LocusKitError` (substrate-layer SQLite and migration faults), these
/// cover manifest compatibility, owner credentials, and identity key custody.
///
/// Rust's `IdentityKeyStore` and `IdentityFolderRequired` have no Swift case: Swift
/// uses the Keychain for durable identity storage and never requires a caller-supplied folder.
public enum EstateError: Error, Sendable, Equatable, CustomStringConvertible {
    /// The backing SQLite store could not be opened or created.
    /// Includes the underlying diagnostic message so callers can log
    /// the substrate failure without re-wrapping LocusKitError.
    case substrateUnavailable(String)

    /// A manifest key does not match the expected value. `key` names
    /// the manifest key (e.g. "bitmap_layout_version"); `found` and
    /// `expected` are the string values compared. Per spec § 8.1:
    /// "ManifestMismatch — operation requires a manifest value not
    /// present (or incompatible)."
    case manifestMismatch(key: String, found: String, expected: String)

    /// `OwnerCredentials.ownerIdentifier` was empty. Raised before
    /// any database call is made so callers receive a structurally
    /// distinct error rather than a generic substrate failure.
    case emptyOwnerIdentifier

    /// A Keychain `SecItem` call returned a non-success status code.
    /// Thrown by `KeychainEstateIdentityKeyStore` when `SecItemAdd`,
    /// `SecItemCopyMatching`, or `SecItemDelete` fail. A duplicate item is
    /// reported as `identityKeyExists(estateID:)` instead.
    /// `status` is the raw `OSStatus` value (Int32) from the failing call,
    /// readable as a human-readable string via `SecCopyErrorMessageString`.
    case keychainError(status: Int32)

    /// The identity key store refused to overwrite an existing key for this estate.
    case identityKeyExists(estateID: UUID)

    /// This estate instance cannot sign for the given reason.
    case identityKeyUnavailable(estateID: UUID, reason: IdentityKeyUnavailableReason)

    /// A diagnostic containing estate IDs and public keys, never private key bytes.
    /// The text matches Rust's `Display` for every case with a Rust twin (`keychainError` is Swift-only).
    public var description: String {
        switch self {
        case .substrateUnavailable(let message):
            return "SubstrateUnavailable: \(message)"
        case .manifestMismatch(let key, let found, let expected):
            return "ManifestMismatch: key='\(key)' found='\(found)' expected='\(expected)'"
        case .emptyOwnerIdentifier:
            return "EmptyOwnerIdentifier"
        case .keychainError(let status):
            return "keychainError(status: \(status))"
        case .identityKeyExists(let estateID):
            return "estate \(estateID.uuidString.lowercased()) already has a stored identity key"
        case .identityKeyUnavailable(let estateID, let reason):
            let id = estateID.uuidString.lowercased()
            switch reason {
            case .notFederating:
                return "estate \(id) was opened without federation; it has no signing identity"
            case .absent:
                return "estate \(id) has no identity key in its key store"
            case .mismatch(let manifestPublicKey, let storedPublicKey):
                return "estate \(id) identity key does not match the manifest ed25519_public_key (manifest \(manifestPublicKey), stored \(storedPublicKey))"
            }
        }
    }
}
