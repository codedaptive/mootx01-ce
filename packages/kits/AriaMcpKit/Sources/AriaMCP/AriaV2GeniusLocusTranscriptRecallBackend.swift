// AriaV2GeniusLocusTranscriptRecallBackend.swift — the production transcript-recall backend.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

/// Production bridge to the committed strict recipe. No activation happens at
/// this boundary: the recipe's strict lower stage only observes active encoder
/// state and reports an unavailable outcome when its requirements are absent.
public struct AriaV2GeniusLocusTranscriptRecallBackend: AriaV2TranscriptRecallBackend {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle

    public init(kit: GeniusLocusKit, handle: EstateHandle) {
        self.kit = kit
        self.handle = handle
    }

    public func recall(
        _ request: AriaV2TranscriptRecallRequest,
        context: AriaV2MemoryOperationContext
    ) async throws -> TranscriptRecall.Output {
        guard request.estateID == nil || request.estateID == context.estateID,
              context.estateID == handle.estateUUID else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "The requested estate is not available to this caller.")
        }
        // The sensitivity ceiling ANDed with the call's start_date / end_date
        // window, applied before the fetch.
        let filter = try await AriaV2EventWindow.apply(.sensitivityAtMost(context.maximumSensitivity))
        // One request instant for the recipe and the withheld-count recall.
        let now = context.now()
        let output = try await TranscriptRecall().run(
            input: .init(
                query: request.query,
                filter: filter,
                now: now),
            estate: handle,
            kit: kit)
        try await AriaV2Withheld.recall(kit: kit, handle: handle, frame: .init(
            filterChain: [filter],
            hydrationLevel: .full, limit: 50, ordering: .byEventTimeDesc), now: now)
        guard output.outcome.status == .applied else { return output }
        return await admittedUnderGrant(output, query: request.query, filter: filter, context: context)
    }
}
