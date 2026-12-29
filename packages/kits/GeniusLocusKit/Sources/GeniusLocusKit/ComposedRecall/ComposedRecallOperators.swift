// ComposedRecallOperators.swift
//
// The pure atomics of composed recall (DECISION_REVISION_TRACE_RECALL § 3).
// This file holds the `ComposedRecallOperators` namespace, its constants and
// the shared tie helpers. The value types the three slots pass between them
// sit beside it, one per file (`ComposedRow.swift`, `ComposedUnit.swift`,
// ...), and each operator over values already read has its own
// `ComposedRecallOperators+<name>.swift`: `order`, `split`, `orderUnits`,
// `scoreUnits` (the per-unit aggregation the score verbs share), `threshold`,
// `applyRevisions` (the revision rule), `pick` and `budgeted`; the shared
// `wholeSeconds` floor is in `ComposedRecallOperators+wholeSeconds.swift`. Nothing here
// reads an estate; the handle-scoped verbs that do (chain walk, bound,
// tunnels among, the three score reads, revisions, hydration) live in
// `Verbs/GeniusLocusKit+chainWalk.swift` and its siblings and hand their
// reads to these functions.
//
// Rules every operator keeps:
// - deterministic: no clock is read; `asOf` is a parameter; ties break by
//   id ascending in UTF-8 byte order;
// - a score only decides membership: `threshold` keeps a subset and never
//   reorders, `pick` reads the order the sequence produced;
// - drawer ids compare case-insensitively, and every returned id keeps
//   the spelling it arrived with.

import Foundation
import LocusKit

// MARK: - Operators

/// The pure composed-recall operators.
public enum ComposedRecallOperators {

    /// Ceiling on the ids one chain walk returns: a DENIAL-OF-SERVICE GUARD,
    /// not a ranking knob. Equal to the recall pool's `recallPoolCeiling`
    /// (65,536), as the scoped recall's tunnel cap is.
    public static let chainWalkCeiling = 65_536

    /// Facts the fact score reads per query from `factsMatchingText`: the
    /// scoped recall's seed-fact depth (`ScopedRecall.defaultSeedFacts`).
    public static let factSeedDepth = 10

    /// Memories taken per matched fact from `memoriesForFacts`: the scoped
    /// recall's per-fact depth (`ScopedRecall.defaultFactMatches`).
    public static let factMatchesPerFact = 10

    /// UTF-8 byte order, the tie order every operator uses.
    static func idPrecedes(_ a: String, _ b: String) -> Bool {
        a.utf8.lexicographicallyPrecedes(b.utf8)
    }

    /// `rows` with each id kept once, at its first occurrence (ids compare
    /// case-insensitively).
    static func distinct(_ rows: [ComposedRow]) -> [ComposedRow] {
        var seen: Set<String> = []
        return rows.filter { seen.insert($0.id.lowercased()).inserted }
    }
}
