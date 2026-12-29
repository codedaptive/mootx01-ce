import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    // MARK: - resolveNodeNames

    /// Resolve parent-node IDs to `(wing, room)` display-name pairs from
    /// the estate's node tree. Read-only convenience for callers that hold
    /// drawers and need human-readable room names without direct estate
    /// access. Delegates to `Estate.resolveNodeNames(parentNodeIds:)`.
    ///
    /// - Returns: a dictionary mapping each input parentNodeId, in the
    ///   spelling supplied, to its `(wing: String, room: String)` display
    ///   names; the node is matched in either stored spelling. IDs not found
    ///   in the node tree are absent from the result.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func resolveNodeNames(
        _ handle: EstateHandle,
        parentNodeIds: [String]
    ) async throws -> [String: (wing: String, room: String)] {
        let estate = try estate(for: handle)
        return try await estate.resolveNodeNames(parentNodeIds: parentNodeIds)
    }
}
