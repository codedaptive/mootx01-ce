// CrossEncoderLimits.swift — GeniusLocusKit
//
// Part of the retrieval-time cross-encoder stage; CrossEncoderStage.swift's
// header describes the stage.

import Foundation
import CorpusKit
import LocusKit

/// The three adjustable maxima the column scorer runs under: the recall
/// effort level's values are the defaults (`CrossEncoderEffort`; low is the
/// profile's own); a manifest key replaces one, raising `pool` and `head` up
/// to `poolCeiling` (so an estate can score every row of its candidate pool)
/// or lowering them; `spans` never rises above the profile.
public struct CrossEncoderLimits: Sendable, Equatable {
    /// The most candidates the stage pools or scores, whatever the level or
    /// the manifest: the ultra level's pool, and the bound on one recall's
    /// pair-scoring work (a buffer can hold more rows than this).
    public static let poolCeiling = 512
    /// Candidates the stage takes from the candidate buffer, in the
    /// candidate pick's order.
    public let pool: Int
    /// Candidates, from the front of the pool, that are scored.
    public let head: Int
    /// Spans per scored candidate paired with the query.
    public let spans: Int

    public init(pool: Int, head: Int, spans: Int) {
        self.pool = max(0, pool)
        self.head = max(0, min(head, self.pool))
        self.spans = max(0, spans)
    }

    /// The profile's own maxima.
    public init(profile: CrossEncoderProfile) {
        self.init(pool: profile.pool, head: profile.head, spans: profile.spans)
    }

    /// The recall effort level's limits (`.low` equals `init(profile: .minilmL6)`).
    public init(effort: CrossEncoderEffort) {
        self.init(pool: effort.pool, head: effort.head, spans: effort.spans)
    }
}
