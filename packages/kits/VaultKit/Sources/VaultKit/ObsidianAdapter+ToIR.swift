import Foundation

extension ObsidianAdapter {

    public func toIR(vaultURL: URL) throws -> [NoteIR] {
        try toIR(vaultURL: vaultURL, includingPaths: nil)
    }

    /// Read a vault directory into canonical notes, optionally restricted to
    /// a selected set of vault-relative paths.
    ///
    /// The walk opens the vault root, then lists and opens every folder and
    /// note relative to its open parent folder without following links
    /// (`collectNotes`), so a link anywhere below the root, or a folder or note
    /// swapped for one during the walk, is skipped and never read through. It
    /// still visits every entry — a stat-level scan where the navigation-file
    /// guard and the link checks run — but a file outside `includingPaths` is
    /// never read from disk and never parsed. A root that cannot be opened as
    /// a folder reads as no notes.
    /// The read, the frontmatter split, and the link/tag scans are the per-note
    /// cost, so selection here is what makes a reconcile proportional to the
    /// notes that actually need importing rather than to vault size.
    ///
    /// - Parameter includingPaths: vault-relative paths with forward slashes
    ///   and the `.md` extension (e.g. `"Chem/Benzene.md"`), matching the
    ///   export manifest's key format. `nil` reads the whole vault.
    public func toIR(vaultURL: URL, includingPaths: Set<String>?) throws -> [NoteIR] {
        try toIR(vaultURL: vaultURL, includingPaths: includingPaths, beforeRead: { _ in })
    }

    /// The vault read behind `toIR(vaultURL:includingPaths:)`.
    ///
    /// - Parameter beforeRead: runs with each selected note's URL just before
    ///   it is read; a hook for the tests that swap an entry between the type
    ///   check and the read. A no-op by default.
    func toIR(
        vaultURL: URL, includingPaths: Set<String>?, beforeRead: (URL) -> Void
    ) throws -> [NoteIR] {
        // A root that cannot be opened as a folder has no notes to read.
        guard let root = try? openVaultRoot(vaultURL) else { return [] }
        var notes: [NoteIR] = []
        try ObsidianAdapter.collectNotes(
            in: root, relativeFolder: [], vaultURL: vaultURL,
            includingPaths: includingPaths, beforeRead: beforeRead, into: &notes
        )
        // Deterministic order so repeated reads and round-trip equality
        // are stable regardless of filesystem enumeration order.
        notes.sort { $0.stableSourceKey < $1.stableSourceKey }
        return notes
    }
}
