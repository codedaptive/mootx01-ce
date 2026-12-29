import Foundation

extension ComposedRecallOperators {
    // MARK: order units

    /// Order units by their first or last time in whole epoch seconds,
    /// oldest first or newest first; ties by first member id ascending (an
    /// empty unit's id is the empty string), then by position.
    public static func orderUnits(_ units: [ComposedUnit], by: UnitOrder, newestFirst: Bool) -> [ComposedUnit] {
        func time(_ unit: ComposedUnit) -> Double { wholeSeconds(by == .firstTime ? unit.firstTime : unit.lastTime) }
        let indexed = Array(units.enumerated())
        return indexed.sorted { a, b in
            let ta = time(a.element), tb = time(b.element)
            if ta != tb { return newestFirst ? ta > tb : ta < tb }
            let ia = a.element.members.first?.id ?? "", ib = b.element.members.first?.id ?? ""
            if ia != ib { return idPrecedes(ia, ib) }
            return a.offset < b.offset
        }.map(\.element)
    }
}
