// One (old, new) kit-id pair the 1.4 -> 1.5 capsule rewrites.

/// One (old, new) kit-id pair the 1.4 → 1.5 capsule rewrites in the
/// schema-version ledger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageLedgerKitIdRename {
    /// The ledger id the row carries before the capsule runs.
    pub from: &'static str,
    /// The ledger id the row carries afterwards.
    pub to: &'static str,
}
