// GeniusLocusKit+hydrateUnits.swift
//
// One handle-scoped atomic of composed recall. The set, and the rule that
// only `hydrateUnits` reads bodies, are in GeniusLocusKit+chainWalk.swift's header.

import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// The returned units' bodies: one counted hydration
    /// (`hydrateWithSensitivityCount`, `.full`) of every member under
    /// `frame` (its `limit` cleared, so the gate never drops a member for a
    /// page size), then each unit's members in order until `budgetChars`
    /// (Unicode scalars) is spent; the member that did not fit is reported
    /// as the unit's cut member. `withheld` is the frame's sensitivity-only
    /// exclusion count over the members. The only body read of composed
    /// recall.
    func hydrateUnits(
        _ handle: EstateHandle, units: [ComposedUnit], frame: RecallFrame, budgetChars: Int
    ) async throws -> ComposedHydration {
        let ids = Self.memberIDs(units)
        var bodies: [String: String] = [:]
        var withheld = 0
        if ids.isEmpty {
            _ = try estate(for: handle)
        } else {
            var frame = frame
            frame.limit = nil
            let result = try await hydrateWithSensitivityCount(handle, ids: ids, frame: frame, hydrationLevel: .full)
            for drawer in result.drawers where bodies[drawer.id.lowercased()] == nil {
                bodies[drawer.id.lowercased()] = drawer.content
            }
            withheld = result.withheldBySensitivity
        }
        return ComposedHydration(
            units: units.map { ComposedRecallOperators.budgeted($0, bodies: bodies, budgetChars: budgetChars) },
            withheld: withheld)
    }
}
