// GeniusLocusKit+memberIDs.swift
//
// One handle-scoped atomic of composed recall. The set, and the rule that
// only `hydrateUnits` reads bodies, are in GeniusLocusKit+chainWalk.swift's header.

import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// Every member id of `units`, each once (case-insensitively), in unit
    /// then member order.
    internal static func memberIDs(_ units: [ComposedUnit]) -> [String] {
        var seen: Set<String> = []
        var ids: [String] = []
        for unit in units {
            for member in unit.members where seen.insert(member.id.lowercased()).inserted { ids.append(member.id) }
        }
        return ids
    }
}
