import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// Read diary entries for `agentName` from the estate addressed by `handle`.
    ///
    /// Companion to `addDiaryEntry(in:_:now:)` for verification in tests and for
    /// monitoring surfaces that need to inspect the dreaming daemon's diary.
    /// Returns the most-recent `lastN` entries (newest first) written by
    /// `agentName`.
    ///
    /// - Parameters:
    ///   - handle: the estate to read from. Must be open in this kit.
    ///   - agentName: the agent whose diary entries to fetch.
    ///   - lastN: maximum number of entries to return (default 10).
    ///   - now: the caller's instant. It seeds the estate clock only when this
    ///     call builds the handle's diary store; the read itself stamps nothing.
    /// - Throws:
    ///   - `GeniusLocusKitError.estateNotOpen` if the handle is stale.
    ///   - Any `LocusKitError` raised by `DrawerStore.readDiary`.
    func readDiaryEntries(
        in handle: EstateHandle,
        agentName: String,
        lastN: Int = 10,
        now: Date
    ) async throws -> [DiaryEntry] {
        let store = try await ensureDiaryStore(for: handle, now: now)
        return try await store.readDiary(agentName: agentName, lastN: lastN)
    }
}
