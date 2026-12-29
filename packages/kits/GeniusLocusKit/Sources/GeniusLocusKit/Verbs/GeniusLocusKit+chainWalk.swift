// GeniusLocusKit+chainWalk.swift
//
// The handle-scoped atomics of composed recall (DECISION_REVISION_TRACE_RECALL
// § 3): the operators that read the estate. Each is one GLK verb over reads
// GLK already owns, and hands what it read to the pure operators in
// `ComposedRecall/ComposedRecallOperators.swift`:
//
//   chainWalk        one batched tunnel read per depth step
//                    (`activeTunnels(in:kinds:touching:direction:)`)
//   boundRows        the frame-aware by-id load at `.structured` (no body)
//   tunnelsAmong     one outgoing batched tunnel read, both ends in the set
//   scoreUnitsBM25   one scoped CorpusKit BM25 read over every member
//   spanScores /     the span encoder's query vector, the members' resident
//   scoreUnitsSpan   span rows, `SpanRerankStage.score` (no body)
//   scoreUnitsFact   `factsMatchingText`, then `memoriesForFacts`
//   applyRevisions   one batched `supersedes` read plus a structured load
//   hydrateUnits     the counted hydration gate: the only body read
//
// Each verb is its own `GeniusLocusKit+<verb>.swift` file (`spanScores` and
// `scoreUnitsSpan` share one); `memberIDs` is in GeniusLocusKit+memberIDs.swift.
//
// Bodies are read once, by `hydrateUnits`, for what is returned; every other
// verb works on ids, times, tunnel ends and indexed signal reads.

import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// Ids reached from `anchors` along active tunnels of `kinds`, breadth
    /// first, to `depth` steps: one batched tunnel read per step over the
    /// step's frontier. `.outgoing` follows a tunnel from its source to its
    /// target, `.incoming` from its target to its source, `.both` either way.
    /// Each step's new ids are sorted ascending (UTF-8 byte order) and
    /// appended; an id already reached, and every anchor, is never returned.
    /// A room-level end (no drawer) is not followed. Ids compare
    /// case-insensitively and keep the spelling the tunnel stores (the first
    /// spelling read, in the read's `filedAt` then id order).
    ///
    /// `ceiling` is a DENIAL-OF-SERVICE GUARD, not a ranking knob: the walk
    /// stops when the result holds `ceiling` ids, keeping the first
    /// `ceiling` in step order. `depth <= 0`, `ceiling <= 0` or no kinds
    /// read nothing.
    func chainWalk(
        _ handle: EstateHandle,
        anchors: [String],
        kinds: Set<TunnelKind>,
        direction: TunnelReadDirection,
        depth: Int,
        ceiling: Int = ComposedRecallOperators.chainWalkCeiling
    ) async throws -> [String] {
        _ = try estate(for: handle)
        try requireMountedForRead(handle)
        guard depth > 0, ceiling > 0, !kinds.isEmpty else { return [] }
        var visited: Set<String> = []
        var frontier: [String] = []
        for anchor in anchors where visited.insert(anchor.lowercased()).inserted { frontier.append(anchor) }
        var result: [String] = []
        for _ in 0..<depth {
            guard !frontier.isEmpty else { break }
            let inFrontier = Set(frontier.map { $0.lowercased() })
            let tunnels = try await activeTunnels(
                in: handle, kinds: kinds, touching: frontier, direction: direction)
            var found: [String: String] = [:]
            func reach(_ far: String?) {
                guard let far else { return }
                let key = far.lowercased()
                if !visited.contains(key) && found[key] == nil { found[key] = far }
            }
            for tunnel in tunnels {
                if direction != .incoming, let source = tunnel.sourceDrawerId,
                   inFrontier.contains(source.lowercased()) {
                    reach(tunnel.targetDrawerId)
                }
                if direction != .outgoing, let target = tunnel.targetDrawerId,
                   inFrontier.contains(target.lowercased()) {
                    reach(tunnel.sourceDrawerId)
                }
            }
            let step = found.values.sorted(by: ComposedRecallOperators.idPrecedes)
            for id in step { visited.insert(id.lowercased()) }
            let room = ceiling - result.count
            if step.count >= room {
                result.append(contentsOf: step.prefix(room))
                break
            }
            result.append(contentsOf: step)
            frontier = step
        }
        return result
    }
}
