import Foundation

extension ExchangeAdapter {
    /// Read an export file into canonical notes.
    ///
    /// `VaultAdapter` conformance: for this adapter the "vault" is a
    /// single JSON export file, so `vaultURL` is the file's URL, not a
    /// directory. The corpus `name` is dropped by this protocol-shaped
    /// entry point (the protocol returns notes only); callers that need
    /// the name use `decode(_:)` and read `ExchangeExport.name`.
    ///
    /// - Parameter vaultURL: the export JSON file.
    /// - Returns: one `NoteIR` per entry, sorted by `stableSourceKey`.
    public func toIR(vaultURL: URL) throws -> [NoteIR] {
        let data = try Data(contentsOf: vaultURL)
        return try decode(data).notes
    }
}
