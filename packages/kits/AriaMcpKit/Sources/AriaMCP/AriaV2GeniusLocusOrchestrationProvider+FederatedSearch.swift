// AriaV2GeniusLocusOrchestrationProvider+FederatedSearch.swift — grant-authorized federated recall.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension AriaV2GeniusLocusOrchestrationProvider {
    public func federatedSearch(
        _ request: AriaV2FederatedSearchRequest,
        context: AriaV2OrchestrationContext
    ) async throws -> AriaV2FederatedSearchData {
        try requireSelectedEstate(context)
        let frame = try recallFrame(
            filter: request.filter,
            limit: request.limit,
            ordering: request.ordering,
            hydrationLevel: try Self.hydration(request.hydrationLevel)
        )
        var seenSources: Set<UUID> = []
        var authorized: [FederatedRecallResult] = []
        for source in federationSources where source.estateUUID != handle.estateUUID {
            guard seenSources.insert(source.estateUUID).inserted else { continue }
            do {
                authorized.append(try await kit.federatedRecall(
                    frame, from: source, requestedBy: handle, now: context.now()))
            } catch let error as GeniusLocusKitError {
                if case .crossEstateReadRefused = error { continue }
                throw error
            }
        }
        guard authorized.count == 1 else {
            throw authorized.isEmpty
                ? AriaV2OrchestrationLowerError.noAuthorizedFederationSource
                : AriaV2OrchestrationLowerError.multipleAuthorizedFederationSources
        }
        let result = authorized[0]
        await AriaV2Withheld.record(result.withheldBySensitivity)
        return .init(
            sourceEstateID: result.sourceHandle.estateUUID,
            requesterEstateID: result.requesterHandle.estateUUID,
            grantID: result.grant.id,
            results: try result.drawers.map(Self.compactMemory)
        )
    }
}
