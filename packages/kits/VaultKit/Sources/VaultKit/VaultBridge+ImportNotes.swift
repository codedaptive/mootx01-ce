import Foundation
import GeniusLocusKit

// VaultBridge.importNotes, the shared import core.
extension VaultBridge {

    /// The shared import core: capture canonical notes into an estate via
    /// the capture seam. `importVault` and `importMemPalace` differ only
    /// in which adapter produced the notes; everything from the existing-
    /// state snapshot to the audit receipt is identical and lives here.
    ///
    /// The estate's import exclusion (`EstateImportExclusion`) is held from the
    /// dedup snapshot through the last capture and tunnel write
    /// (`importNotesWindow`), and released before the encode enqueue tail
    /// (`importNotesTail`), which waits for the drain and takes the exclusion
    /// again only around the receipt.
    func importNotes(
        _ notes: [NoteIR],
        into handle: EstateHandle,
        source: String,
        now: Date,
        progress: VaultProgress? = nil,
        mode: EncodeSpeed = .foreground
    ) async throws -> ImportReport {
        let report = try await EstateImportExclusion.shared.withExclusion(handle.estateUUID) {
            try await importNotesWindow(notes, into: handle, now: now, mode: mode, precomputedDrawerState: nil)
        }
        return try await importNotesTail(report, into: handle, source: source, now: now, tail: .inReply)
    }
}
