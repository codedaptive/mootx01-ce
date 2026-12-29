import Foundation

/// Import-only adapter that serves the resident gate's screened notes without
/// rereading vault files after the privacy and lineage checks.
struct ResidentImportSnapshotAdapter: VaultAdapter {

    /// The immutable notes approved for this import batch.
    let notes: [NoteIR]

    /// Return the screened snapshot without accessing the filesystem.
    func toIR(vaultURL: URL) throws -> [NoteIR] {
        notes
    }

    /// Refuse writes: resident exports use `ResidentExportRecorderAdapter`.
    func fromIR(_ notes: [NoteIR], to vaultURL: URL) throws {
        throw VaultKitError.adapterError("Resident import snapshots do not support vault writes")
    }
}
