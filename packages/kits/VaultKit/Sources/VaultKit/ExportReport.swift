import Foundation

// ExportReport, the counts an export run returns, with its per-tier exclusions.
/// Counts returned by an export run, including the per-tier exclusion
/// counts the data-movement privacy tiers bulk-channel rules produced. Drawer
/// exclusions are reported, never silent (zero-loss reporting symmetry with C-13).
public struct ExportReport: Sendable, Equatable {

    /// Notes written to the vault, excluding paths a resident export withholds
    /// while an inbound rejection stands.
    public var notesExported: Int

    /// Secret-tier drawers the scope filters admitted but the bulk channel
    /// excluded. Secret never rides bulk export, under any scope.
    public var excludedSecretTier: Int

    /// Private-tier (`.restricted`) drawers excluded because the scope did
    /// not carry the explicit private-tier opt-in
    /// (`VaultExportScope.includesPrivateTier`).
    public var excludedPrivateTier: Int

    /// The scope the export ran under.
    public var scope: VaultExportScope

    /// Vault-relative paths of the notes this export wrote
    /// (`"Wing/Room/Slug.md"` form — `stableSourceKey + ".md"`, the exact
    /// path `ObsidianAdapter.fromIR` writes each note at). This is the
    /// export's receipt: the only notes whose disk content is known to agree
    /// with the estate's record at export time. The tool layer stamps its
    /// drift manifest from THIS list rather than re-enumerating the vault,
    /// since stamping a note the export did not write would certify vault↔estate
    /// agreement nobody verified. Paths a resident export withholds while an
    /// inbound rejection stands are absent from this list.
    public var notePaths: [String]

    public init(
        notesExported: Int = 0,
        excludedSecretTier: Int = 0,
        excludedPrivateTier: Int = 0,
        scope: VaultExportScope = .exportable,
        notePaths: [String] = []
    ) {
        self.notesExported = notesExported
        self.excludedSecretTier = excludedSecretTier
        self.excludedPrivateTier = excludedPrivateTier
        self.scope = scope
        self.notePaths = notePaths
    }
}
