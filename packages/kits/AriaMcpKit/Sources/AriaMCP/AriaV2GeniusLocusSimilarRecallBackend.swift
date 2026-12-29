// AriaV2GeniusLocusSimilarRecallBackend.swift — the production similar-recall backend.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

/// Production binding to the similar-recall recipe. The recipe probes the
/// estate's registered corpus lane; an estate without one returns no matches.
public struct AriaV2GeniusLocusSimilarRecallBackend: AriaV2SimilarRecallBackend {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle

    public init(kit: GeniusLocusKit, handle: EstateHandle) {
        self.kit = kit
        self.handle = handle
    }

    public func recall(
        _ request: AriaV2SimilarRecallRequest,
        context: AriaV2MemoryOperationContext
    ) async throws -> SimilarRecall.Output {
        guard request.estateID == nil || request.estateID == context.estateID,
              context.estateID == handle.estateUUID else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "The requested estate is not available to this caller.")
        }
        // The sensitivity ceiling ANDed with the call's start_date / end_date
        // window, applied before the fetch.
        let filter = try await AriaV2EventWindow.apply(.sensitivityAtMost(context.maximumSensitivity))
        let output = try await SimilarRecall().run(
            input: .init(
                query: request.query,
                limit: request.limit,
                filter: filter),
            estate: handle,
            kit: kit)
        try await AriaV2Withheld.recall(kit: kit, handle: handle, frame: .init(
            filterChain: [filter],
            hydrationLevel: .full, limit: 50, ordering: .byEventTimeDesc), now: context.now())
        return output
    }
}
