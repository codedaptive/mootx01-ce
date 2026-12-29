// MARK: - OwnerCredentials

/// Credentials identifying the owner of an estate.
///
/// The substrate layer validates only that `owner_identifier` is
/// non-empty on open/create; full credential validation (iCloud account
/// matching, key escrow, etc.) is out of scope for LocusKit and lives
/// in the ARIA_MCP outer envelope.
///
/// Per spec § 7.8.1: `Estate::open` takes an `OwnerCredentials` so the
/// kit can stamp the manifest's `owner_identifier` row at create time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerCredentials {
    /// The owner's identifier — typically an iCloud account string.
    /// Must be non-empty; `Estate::open` and `Estate::create` return
    /// `EstateError::EmptyOwnerIdentifier` if it is empty.
    pub owner_identifier: String,
}
