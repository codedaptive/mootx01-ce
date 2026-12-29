import Foundation

/// The vault file access the resident service and its watcher use, so the resident
/// logic runs against the real vault or an in-memory one with identical parsing.
protocol ResidentVaultFiles: Sendable {
    /// The vault root. Names the vault in logs, errors and receipts.
    var vaultURL: URL { get }
    /// True when the vault root exists and is a directory.
    func isDirectory() -> Bool
    /// Every `.md` file's vault-relative path and modification date, for the watcher
    /// snapshot: hidden files and symbolic links are skipped; a missing date is `Date.distantPast`.
    func markdownModificationDates() -> [String: Date]
    /// The vault's notes, exactly as `ObsidianAdapter().toIR(vaultURL:includingPaths:)` reads them,
    /// except that an in-memory vault still lists `index.md.md` and `log.md.md`, which `toIR` skips.
    func notes(includingPaths: Set<String>?) throws -> [NoteIR]
    /// The exact UTF-8 text at a vault-relative path, never following a link.
    func text(at relativePath: String) throws -> String
    /// Write exactly as `ObsidianAdapter().fromIR(_:to:progress:withholding:)` does.
    func write(_ notes: [NoteIR], progress: VaultProgress?, withholding: Set<String>) throws
    /// The vault's export manifest (`VaultExportManifest.relativePath`), or `nil`
    /// when there is none; refuses as `VaultExportManifest.read(vaultURL:)` does.
    func readManifest() throws -> VaultExportManifest?
    /// Apply `stamps` to the vault's export manifest under its lock, as
    /// `VaultExportManifest.merge(_:stampedAt:vaultURL:)` does.
    func mergeManifest(_ stamps: [String: VaultExportManifestEntry], stampedAt: Date) throws
}
