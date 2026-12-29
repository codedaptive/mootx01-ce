import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    // MARK: - Late body hydration capability

    /// LATE BODY HYDRATION — read the full content blob for a specific id set on
    /// the estate behind `handle`. Returns `id → content` for every id with a
    /// live row; ids with no row are absent from the map.
    ///
    /// This is the GLK-owned hydration capability the higher lanes (NeuronKit
    /// reductions via CognitionKit recipes) call back into after a body-free
    /// recall: they fetch a wide candidate pool body-free (`.bitmapOnly` /
    /// `.structured`), narrow it on the dense signal, and hydrate ONLY the
    /// survivors through this method. Keeping it here means NeuronKit and
    /// CognitionKit never reach the LocusKit store directly — they request
    /// hydration through GLK, the composition layer that owns the estate handle.
    ///
    /// - Parameters:
    ///   - handle: the estate to hydrate from. Must be open in this kit.
    ///   - ids: the survivor/top-k ids whose bodies to read.
    /// - Returns: `id → content` for the ids that resolve to a live row.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func hydrate(_ handle: EstateHandle, ids: [String]) async throws -> [String: String] {
        let estate = try estate(for: handle)
        let bodies = try await estate.hydrateBodies(ids: ids)
        return Dictionary(uniqueKeysWithValues: bodies.map { ($0.id, $0.content) })
    }

    /// FRAME-AWARE LATE HYDRATION — read specific drawer ids only when they
    /// satisfy the same bitmap/content filter pipeline used by normal recall.
    ///
    /// Recipes that build candidate ids from vector/tunnel lanes rather than
    /// the standard recall lanes must explicitly apply a recall frame
    /// before exposing hydrated bodies at the MCP boundary. `Estate` enforces
    /// tombstone exclusion and default state/trust/sensitivity filters inside
    /// `getDrawers(ids:matchingFrame:hydrationLevel:)`.
    func hydrate(
        _ handle: EstateHandle,
        ids: [String],
        matchingFrame frame: RecallFrame,
        hydrationLevel: HydrationLevel = .full
    ) async throws -> [Drawer] {
        let estate = try estate(for: handle)
        return try await estate.getDrawers(
            ids: ids, matchingFrame: frame, hydrationLevel: hydrationLevel
        ).admissible
    }
}
