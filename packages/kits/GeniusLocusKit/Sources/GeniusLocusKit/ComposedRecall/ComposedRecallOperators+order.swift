import Foundation
import LocusKit

extension ComposedRecallOperators {
    // MARK: order

    /// Order rows by `key`. The rows are a set: a repeated id is kept once,
    /// at its first occurrence.
    ///
    /// - `.eventTime`: oldest first, or newest first when `newestFirst`,
    ///   in whole epoch seconds; ties by id ascending in both directions.
    /// - `.chainPosition(kind)`: a `kind` tunnel among the rows puts its
    ///   target before its source. Chains start at heads, the rows no
    ///   in-set `kind` tunnel names as a source, taken in event-time order
    ///   (ties by id); from each head the walk is depth first, a row's
    ///   successors in event-time order, a row already placed skipped.
    ///   Rows on no chain are heads with no successors, so they fall in by
    ///   event time. Rows left unplaced (only rows on a cycle) start further
    ///   walks in event-time order. `newestFirst` reverses the result.
    ///   Tunnels of other kinds, self-loops and tunnels with an end outside
    ///   the rows are ignored.
    public static func order(
        _ rows: [ComposedRow], key: SequenceKey, tunnels: [Tunnel], newestFirst: Bool
    ) -> [ComposedRow] {
        let rows = distinct(rows)
        switch key {
        case .eventTime:
            return rows.sorted { a, b in
                let ta = wholeSeconds(a.eventTime), tb = wholeSeconds(b.eventTime)
                if ta != tb { return newestFirst ? ta > tb : ta < tb }
                return idPrecedes(a.id, b.id)
            }
        case .chainPosition(let kind):
            let chained = chainOrder(rows, kind: kind, tunnels: tunnels)
            return newestFirst ? Array(chained.reversed()) : chained
        }
    }

    /// The chain-position order of distinct `rows` (see `order`).
    static func chainOrder(_ rows: [ComposedRow], kind: TunnelKind, tunnels: [Tunnel]) -> [ComposedRow] {
        let byTime = rows.indices.sorted { a, b in
            let ta = wholeSeconds(rows[a].eventTime), tb = wholeSeconds(rows[b].eventTime)
            if ta != tb { return ta < tb }
            return idPrecedes(rows[a].id, rows[b].id)
        }
        var rank = Array(repeating: 0, count: rows.count)
        for (position, index) in byTime.enumerated() { rank[index] = position }
        var indexByID: [String: Int] = [:]
        for (index, row) in rows.enumerated() { indexByID[row.id.lowercased()] = index }

        var successors = Array(repeating: [Int](), count: rows.count)
        var hasPredecessor = Array(repeating: false, count: rows.count)
        for tunnel in tunnels where tunnel.kind == kind {
            guard let s = tunnel.sourceDrawerId.flatMap({ indexByID[$0.lowercased()] }),
                  let t = tunnel.targetDrawerId.flatMap({ indexByID[$0.lowercased()] }),
                  s != t else { continue }
            successors[t].append(s)
            hasPredecessor[s] = true
        }
        for index in successors.indices {
            successors[index] = Array(Set(successors[index])).sorted { rank[$0] < rank[$1] }
        }

        var placed = Array(repeating: false, count: rows.count)
        var out: [ComposedRow] = []
        // Depth first with an explicit stack: successors are pushed in
        // reverse event-time order so the earliest is popped first; a row is
        // placed when popped, and a row popped twice (two paths reach it) is
        // placed once.
        func walk(from start: Int) {
            var stack = [start]
            while let index = stack.popLast() {
                if placed[index] { continue }
                placed[index] = true
                out.append(rows[index])
                for next in successors[index].reversed() where !placed[next] { stack.append(next) }
            }
        }
        for index in byTime where !hasPredecessor[index] && !placed[index] { walk(from: index) }
        for index in byTime where !placed[index] { walk(from: index) }
        return out
    }
}
