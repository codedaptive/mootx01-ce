import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// Write a diary entry to the estate addressed by `handle`.
    ///
    /// Used by `EstateDreamingSink` to record the dreaming daemon's per-cycle
    /// summary (NEURONKIT_SPEC § 4 I-1). Builds a `DrawerStore` lazily
    /// from the estate's retained `Storage` on first use and caches it per
    /// handle so repeated calls do not re-open schema.
    ///
    /// - Parameters:
    ///   - handle: the estate to write to. Must be open in this kit.
    ///   - entry: the diary entry to store. Its `filedAt` is stored as given.
    ///   - now: the caller's instant. It seeds the estate clock only when this
    ///     call builds the handle's diary store.
    /// - Throws:
    ///   - `GeniusLocusKitError.estateNotOpen` if the handle is stale.
    ///   - Any `LocusKitError` raised by `DrawerStore.addDiaryEntry`.
    func addDiaryEntry(
        in handle: EstateHandle, _ entry: DiaryEntry, now: Date
    ) async throws {
        // `now` is the caller's instant, never derived from `entry.filedAt`:
        // a filedAt-seeded clock could backdate the estate. It seeds the
        // estate clock only when this call builds the handle's cached diary
        // store; once the store is cached, it is ignored. The entry's
        // `filedAt` is stored as given.
        let store = try await ensureDiaryStore(for: handle, now: now)
        // Dreaming-daemon diary entries carry no embedding (the daemon emits
        // only text). The storage layer requires a non-empty embeddingModelID;
        // substitute "no-embedding" when the caller left the field empty so
        // autonomous diary writes are not blocked by the model-tagging constraint.
        let stored: DiaryEntry
        if entry.embeddingModelID.isEmpty {
            stored = DiaryEntry(
                id: entry.id,
                agentName: entry.agentName,
                entry: entry.entry,
                topic: entry.topic,
                wing: entry.wing,
                room: entry.room,
                filedAt: entry.filedAt,
                embeddingModelID: "no-embedding",
                tombstonedAt: entry.tombstonedAt,
                removedByBatch: entry.removedByBatch,
                operationalBitmap: entry.operationalBitmap,
                reward: entry.reward,
                rewardProvenance: entry.rewardProvenance
            )
        } else {
            stored = entry
        }
        try await store.addDiaryEntry(stored)
    }
}
