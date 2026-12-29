// AriaV2GeniusLocusOrchestrationProvider+Arguments.swift — the estate check and argument-to-engine mappings.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension AriaV2GeniusLocusOrchestrationProvider {
    func requireSelectedEstate(_ context: AriaV2OrchestrationContext) throws {
        guard handle.estateUUID == context.estateID else {
            throw AriaV2OrchestrationLowerError.selectedEstateMismatch
        }
    }

    func recallFrame(
        filter: String?,
        limit: Int?,
        ordering: String?,
        hydrationLevel: HydrationLevel
    ) throws -> RecallFrame {
        .init(
            filterChain: try Self.filterChain(filter),
            hydrationLevel: hydrationLevel,
            limit: limit,
            ordering: try Self.ordering(ordering)
        )
    }

    private static func filterChain(_ filter: String?) throws -> [Filter] {
        switch filter {
        case nil: return []
        case "unconfirmed": return [.unconfirmed]
        case "userConfirmed": return [.userConfirmed]
        case "exportable": return [.exportable]
        case "contained": return [.contained]
        case "pinned": return [.hasFeatureFlag(.isPinned)]
        case let filter?: throw AriaV2OrchestrationLowerError.unsupportedFilter(filter)
        }
    }

    private static func ordering(_ ordering: String?) throws -> Ordering {
        switch ordering {
        case nil, "byEventTimeDesc", "byRelevanceDesc": return .byEventTimeDesc
        case "byEventTimeAsc": return .byEventTimeAsc
        case "byRoomAsc": return .byRoomAsc
        case let ordering?: throw AriaV2OrchestrationLowerError.unsupportedOrdering(ordering)
        }
    }

    static func hydration(_ hydration: String?) throws -> HydrationLevel {
        switch hydration {
        case nil, "structured": return .structured
        case "full": return .full
        case "bitmapOnly": return .bitmapOnly
        case let hydration?: throw AriaV2OrchestrationLowerError.unsupportedHydration(hydration)
        }
    }

    static func sensitivity(_ sensitivity: String?) throws -> AdjectiveSensitivity {
        switch sensitivity {
        case nil, "normal": return .normal
        case "elevated": return .elevated
        case "restricted": return .restricted
        case "secret": return .secret
        case let sensitivity?: throw AriaV2OrchestrationLowerError.unsupportedSensitivity(sensitivity)
        }
    }
}
