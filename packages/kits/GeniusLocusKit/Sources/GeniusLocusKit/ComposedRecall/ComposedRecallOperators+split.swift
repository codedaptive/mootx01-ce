import Foundation
import LocusKit

extension ComposedRecallOperators {
    // MARK: split

    /// Split rows into units by `rule`. Rows must arrive oldest first (the
    /// order `order(_:key:tunnels:newestFirst: false)` returns); each unit
    /// keeps its rows in that order.
    ///
    /// - `.whole`: one unit.
    /// - `.timeGap(seconds)`: a new unit when a row's event time, in whole
    ///   epoch seconds, is more than `seconds` after the previous row's.
    /// - `.chainBreak(kind)`: a new unit when no `kind` tunnel, in either
    ///   direction, has the row and the previous row as its two ends.
    /// - `.roomChange`: a new unit when the row's wing or room differs
    ///   from the previous row's (a room name is unique within its wing).
    ///
    /// No rows, no units.
    public static func split(_ rows: [ComposedRow], rule: SplitRule, tunnels: [Tunnel]) -> [ComposedUnit] {
        guard let first = rows.first else { return [] }
        var joined: Set<String> = []
        if case .chainBreak(let kind) = rule {
            for tunnel in tunnels where tunnel.kind == kind {
                guard let s = tunnel.sourceDrawerId?.lowercased(),
                      let t = tunnel.targetDrawerId?.lowercased() else { continue }
                joined.insert(s + "\u{0}" + t)
                joined.insert(t + "\u{0}" + s)
            }
        }
        var groups: [[ComposedRow]] = [[first]]
        for index in rows.indices.dropFirst() {
            let previous = rows[index - 1]
            let row = rows[index]
            let breaks: Bool
            switch rule {
            case .whole:
                breaks = false
            case .timeGap(let seconds):
                breaks = wholeSeconds(row.eventTime) - wholeSeconds(previous.eventTime) > Double(seconds)
            case .chainBreak:
                breaks = !joined.contains(previous.id.lowercased() + "\u{0}" + row.id.lowercased())
            case .roomChange:
                breaks = row.wing != previous.wing || row.room != previous.room
            }
            if breaks { groups.append([row]) } else { groups[groups.count - 1].append(row) }
        }
        return groups.map { ComposedUnit(members: $0) }
    }
}
