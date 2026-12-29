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
    /// Resolve the on/off preference of every route in `recallRoutes`, keyed
    /// by preference key, for `applyRecallRoutes(_:preferences:)`. One
    /// preferences-table read per route, so today exactly one read of exactly
    /// `crossEncoderRoutingKey`. Absent row, unrecognised value, a stale
    /// handle or a storage error all read as ON — ON is the ruled product
    /// default, so an absent row cannot silently disable a route.
    func provisionedRecallRoutePreferences(for handle: EstateHandle) async -> [String: Bool] {
        let table = try? preferenceTable(for: handle)
        var resolved: [String: Bool] = [:]
        for route in recallRoutes {
            let value = try? await table?.setting(route.preferenceKey)
            resolved[route.preferenceKey] = value != "off"
        }
        return resolved
    }
}
