extension ComposedRecallOperators {
    // MARK: hydration budget

    /// Lay one unit's admitted bodies into `budgetChars`: members in order,
    /// each body taken whole while it fits the remaining budget; the first
    /// that does not fit is the cut member and ends the unit. Length counts
    /// Unicode scalars, not grapheme clusters, so the cut does not depend on
    /// grapheme segmentation. A member absent from `bodies` (withheld or not
    /// loaded) spends nothing. `bodies` is keyed by lowercased drawer id.
    static func budgeted(_ unit: ComposedUnit, bodies: [String: String], budgetChars: Int) -> ComposedUnitBody {
        var spent = 0
        var kept: [ComposedMemberBody] = []
        for member in unit.members {
            guard let content = bodies[member.id.lowercased()] else { continue }
            let length = content.unicodeScalars.count
            if spent + length > budgetChars {
                return ComposedUnitBody(unit: unit, bodies: kept, cutMemberID: member.id)
            }
            spent += length
            kept.append(ComposedMemberBody(id: member.id, content: content))
        }
        return ComposedUnitBody(unit: unit, bodies: kept, cutMemberID: nil)
    }
}
