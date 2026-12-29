import Foundation

// MARK: - OwnerCredentials

/// Credentials identifying the owner of an estate. The substrate layer
/// validates only that `ownerIdentifier` is non-empty on open/create;
/// full credential validation (iCloud account matching, key escrow,
/// etc.) is out of scope for LocusKit and lives in ARIA_MCP's outer
/// envelope.
///
/// Per spec § 7.8.1: `Estate.open(path:owner:)` takes an
/// `OwnerCredentials` so the kit can stamp the manifest's
/// `owner_identifier` row at create time.
public struct OwnerCredentials: Sendable, Equatable {
    /// The owner's identifier — typically an iCloud account string.
    /// Must be non-empty; Estate.open and Estate.create throw
    /// `EstateError.emptyOwnerIdentifier` if it is empty.
    public let ownerIdentifier: String

    public init(ownerIdentifier: String) {
        self.ownerIdentifier = ownerIdentifier
    }
}
