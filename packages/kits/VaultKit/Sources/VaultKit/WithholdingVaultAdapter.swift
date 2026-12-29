import Foundation

/// A vault adapter that can leave held note paths untouched on export.
///
/// `VaultBridge` exports with a non-empty withholding set only through an adapter
/// of this kind, and refuses the export before writing anything otherwise.
protocol WithholdingVaultAdapter: VaultAdapter {

    /// Write every note except those at the withheld vault-relative paths.
    /// The full note set still supplies link resolution and folder indexes, so a
    /// withheld note's links and index entries render as in an export without holds.
    ///
    /// - Parameters:
    ///   - notes: the full projection.
    ///   - vaultURL: the root directory to write under.
    ///   - progress: optional per-item progress callback.
    ///   - withholding: vault-relative note paths (e.g. `"Chem/Benzene.md"`) to leave unwritten.
    func fromIR(
        _ notes: [NoteIR], to vaultURL: URL, progress: VaultProgress?, withholding: Set<String>
    ) throws
}
