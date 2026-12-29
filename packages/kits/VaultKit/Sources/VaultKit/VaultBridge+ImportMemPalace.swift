import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

// VaultBridge.importMemPalace, the direct import of one MemPalace palace.
extension VaultBridge {

    /// Import one MemPalace palace directly into an estate — all three
    /// MemPalace stores (`palace/chroma.sqlite3`, `tunnels.json`,
    /// `knowledge_graph.sqlite3`) read READ-ONLY by
    /// `MemPalaceChromaAdapter` and fed through the same idempotent
    /// capture path as `importVault` (stable keys, tunnel dedup, audit
    /// receipt). See the adapter for the complete field → `NoteIR` table.
    /// A KG entity or triple whose id is empty or NULL is counted in
    /// `itemsSkipped` and nothing is written for it.
    ///
    /// An import into an estate waits while another import into that estate holds it.
    ///
    /// - Parameters:
    ///   - palaceRoot: the palace root directory (e.g. `~/.mempalace`).
    ///   - handle: the estate to import into.
    ///   - now: the operation instant, supplied by the caller (determinism
    ///     rule) and stamped on the audit receipt.
    ///   - adapter: the MemPalace adapter; default reads the standard
    ///     collection names. Parameterized so tests can point at fixture
    ///     palaces with non-default collections.
    ///   - mode: encode SPEED (`.foreground` default / `.background`). The write
    ///     strategy (one bulk `captureBatch` transaction vs per-item streaming)
    ///     is chosen automatically by source size (`ImportPolicy`) — not by the
    ///     caller.
    /// - Returns: an `ImportReport`, same semantics as `importVault`.
    /// - Throws: `CancellationError` when the task is cancelled while it waits for another
    ///   import into the same estate, before anything is written.
    public func importMemPalace(
        at palaceRoot: URL,
        into handle: EstateHandle,
        now: Date,
        adapter: MemPalaceChromaAdapter = MemPalaceChromaAdapter(),
        progress: VaultProgress? = nil,
        mode: EncodeSpeed = .foreground
    ) async throws -> ImportReport {
        let notes = try adapter.toIR(vaultURL: palaceRoot)
        return try await importNotes(notes, into: handle, source: palaceRoot.path, now: now, mode: mode)
    }
}
