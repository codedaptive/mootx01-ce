//! `BlockedVaultImportReason`: why a vault import is on the resident service's
//! `blocked_imports` list (S-545).

/// Why a vault import is on the resident service's `blocked_imports` list (S-545).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockedVaultImportReason {
    /// The inbound screen rejected the note. Its text stays in the vault, and
    /// export to its path is held while the rejection stands.
    ScreenRejected,
    /// The note was imported after a restart with no usable stamp in the export
    /// manifest, so a conflict with an estate change could not be ruled out (S-36).
    /// Nothing waits on it: export to the path goes on.
    ImportedWithoutStamp,
}
