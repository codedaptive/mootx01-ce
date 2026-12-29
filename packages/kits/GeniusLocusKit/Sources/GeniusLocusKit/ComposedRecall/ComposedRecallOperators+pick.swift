extension ComposedRecallOperators {
    // MARK: pick

    /// Pick from units arriving newest first.
    ///
    /// - `.latest`: the first units with no `replacedBy`, up to `limit`.
    /// - `.trace`: every unit reversed to oldest first, then the first
    ///   `limit` of them.
    /// - `.change`: the latest unit (the first with no `replacedBy`) and
    ///   the unit it replaced: the lowest-index unit whose `replacedBy` is
    ///   the latest's index, else the next older unit; the two in arrival
    ///   order, then the first `limit`. No living unit, nothing.
    ///
    /// `limit <= 0` picks nothing.
    public static func pick(_ units: [ComposedUnit], mode: PickMode, limit: Int) -> [ComposedUnit] {
        guard limit > 0 else { return [] }
        switch mode {
        case .latest:
            return Array(units.filter { $0.replacedBy == nil }.prefix(limit))
        case .trace:
            return Array(units.reversed().prefix(limit))
        case .change:
            guard let latest = units.firstIndex(where: { $0.replacedBy == nil }) else { return [] }
            var picked = [latest]
            if let replaced = units.indices.first(where: { $0 != latest && units[$0].replacedBy == latest }) {
                picked.append(replaced)
            } else if latest + 1 < units.count {
                picked.append(latest + 1)
            }
            return Array(picked.sorted().prefix(limit).map { units[$0] })
        }
    }
}
