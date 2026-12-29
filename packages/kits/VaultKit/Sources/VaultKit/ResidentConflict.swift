import Foundation

// Outcome type for VaultResidentService's bidirectional reconcile cycle.
// The policy is estate-is-authority: when the vault and estate both changed
// the same note since the last sync, the estate version is kept and the vault
// text is not imported (never the reverse). An exportable estate version then
// overwrites the vault note; the privacy fence keeps a non-exportable one out,
// so that vault text stays. Conflicts are surfaced in ResidentConflict records;
// blocked deletions use BlockedVaultDeletion — neither is silently discarded.

/// A conflict event whose estate version remains authoritative: a note changed on
/// both sides since its last sync, or an edit to a previously synced vault path
/// left behind when an export moved its lineage. A human rename or copy keeping
/// moot_id at a new path is a vault-side change, not a conflict unless the estate
/// body also changed, and it never moves the lineage's synced path, so a later
/// vault-only edit to either file imports. Conflicting vault text is not
/// imported. For a double change on an exportable drawer the service writes the
/// estate version through the export privacy fence; a non-exportable version
/// stays out of the vault. The event is retained even if a write-back fails. The
/// caller surfaces it; it is never silently discarded.
public struct ResidentConflict: Sendable, Equatable {
    /// The estate drawer lineage whose content won the conflict.
    public let lineageID: UUID
    /// Vault-relative path of the contested note (e.g. "Projects/Sprint.md").
    public let vaultPath: String
    /// The authoritative estate body at detection. It reaches the vault only through
    /// the export, so only when the drawer is exportable; otherwise it is kept in
    /// process.
    public let estateContent: String
    /// When the conflict was detected.
    public let detectedAt: Date

    public init(lineageID: UUID, vaultPath: String, estateContent: String, detectedAt: Date) {
        self.lineageID = lineageID
        self.vaultPath = vaultPath
        self.estateContent = estateContent
        self.detectedAt = detectedAt
    }
}
